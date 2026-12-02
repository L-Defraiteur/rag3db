// An insert under a vector index reads the embeddings of the graph nodes it visits
// (OnDiskEmbeddings::getEmbedding). Each read that fell in another node group than the previous one
// rebuilt the whole scan state of that group (NodeTable::initScanState): a search walks from
// neighbour to neighbour across every group, so it rebuilt one almost per embedding read. The
// replay of a 12.9 MB WAL (3 000 chunks of 768 dimensions) took 25 min at open, 84 % of it in that
// maintenance (ticket docs/optimiseur/tickets/2026-11-21-un-arret-laisse-le-catalogue-ouvert-et-
// l-ouverture-rejoue-seize-minutes.md).
//
// The first case counts the scan states built while one commit inserts rows under the index. The
// second guards correctness: rows written by several statements of one transaction, inserted in the
// graph at its commit while their embeddings are still local, are all found afterwards.

#include <cstdint>
#include <filesystem>
#include <iostream>
#include <string>

#include "common/test_hooks.h"
#include "graph_test/private_graph_test.h"
#include "main/connection.h"
#include "test_helper/test_helper.h"

namespace rag3db::testing {
namespace {

// Two node groups (a node group holds 131 072 rows): the graph searches of an insert walk across
// both, as on the base of the measured replay (138 494 chunks).
constexpr int64_t NUM_ROWS = 140000;

std::string vectorOf(int64_t id) {
    return "[" + std::to_string(id % 97) + ".0," + std::to_string(id % 89) + ".0," +
           std::to_string(id % 83) + ".0," + std::to_string(id % 79) + ".0," +
           std::to_string(id % 73) + ".0," + std::to_string(id % 71) + ".0," +
           std::to_string(id % 67) + ".0," + std::to_string(id) + ".0]";
}

class HnswCommitScanState : public EmptyDBTest {
protected:
    void SetUp() override {
        EmptyDBTest::SetUp();
        if (inMemMode) {
            GTEST_SKIP() << "on-disk database needed";
        }
        const auto extension =
            TestHelper::appendRag3dbRootPath("extension/vector/build/libvector.rag3db_extension");
        ASSERT_TRUE(std::filesystem::exists(extension))
            << "[check: setup] build rag3db_vector_extension before this test";
        // 140 000 rows and their index need more than the default pool of the tests.
        systemConfig->bufferPoolSize = 1ull << 30;
        createDBAndConn();
        ok("LOAD EXTENSION '" + extension + "';");
        ok("CALL auto_checkpoint=false;");
        ok("CREATE NODE TABLE Doc(id INT64 PRIMARY KEY, vec FLOAT[8]);");
        ok(insertRows(0, NUM_ROWS));
        ok("CALL CREATE_VECTOR_INDEX('Doc', 'doc_index', 'vec', metric := 'l2');");
        ok("CHECKPOINT;");
    }

    void ok(const std::string& query) {
        const auto result = conn->query(query);
        ASSERT_TRUE(result->isSuccess()) << query << "\n" << result->getErrorMessage();
    }

    static std::string insertRows(int64_t first, int64_t count) {
        // The vector of row i: (i%97, i%89, i%83, i%79, i%73, i%71, i%67, i).
        return "UNWIND range(" + std::to_string(first) + ", " + std::to_string(first + count - 1) +
               ") AS i CREATE (:Doc {id: i, vec: CAST([CAST(i % 97 AS FLOAT), CAST(i % 89 AS "
               "FLOAT), CAST(i % 83 AS FLOAT), CAST(i % 79 AS FLOAT), CAST(i % 73 AS FLOAT), "
               "CAST(i % 71 AS FLOAT), CAST(i % 67 AS FLOAT), CAST(i AS FLOAT)] AS FLOAT[8])});";
    }

    int64_t nearest(int64_t id) {
        const auto result = conn->query("CALL QUERY_VECTOR_INDEX('Doc', 'doc_index', CAST(" +
                                        vectorOf(id) + " AS FLOAT[8]), 1) RETURN node.id;");
        EXPECT_TRUE(result->isSuccess()) << result->getErrorMessage();
        return result->isSuccess() && result->hasNext() ?
                   result->getNext()->getValue(0)->getValue<int64_t>() :
                   -1;
    }
};

TEST_F(HnswCommitScanState, ACommitUnderAVectorIndexBuildsFewScanStates) {
    ok("BEGIN TRANSACTION;");
    ok(insertRows(NUM_ROWS, 500));
    common::TestHooks::resetNodeGroupScanStateInits();
    ok("COMMIT;");
    const auto built = common::TestHooks::numNodeGroupScanStateInits();
    std::cerr << "[hnsw-commit-scan-state] " << built
              << " node-group scan states built by one commit of 500 rows\n";
    // A handful per node group read by the commit (two committed groups, one local), not one per
    // change of group of the graph searches of 500 inserts.
    EXPECT_LE(built, 200u) << "[check: few-scan-states-per-commit] " << built
                           << " node-group scan states built by one commit of 500 rows";
    for (const auto id : {int64_t{0}, NUM_ROWS - 1, NUM_ROWS, NUM_ROWS + 499}) {
        EXPECT_EQ(nearest(id), id) << "[check: rows-found-after-the-commit] row " << id;
    }
}

TEST_F(HnswCommitScanState, RowsWrittenTogetherFindEachOtherAfterTheCommit) {
    // One transaction, several statements: at the commit, the new rows are inserted in the graph
    // while their own embeddings are still local, and each search reads both committed groups and
    // the local group, which grew between the statements. (A vector search does not see the rows
    // its own transaction wrote before the commit: a separate defect, ticket « une recherche
    // vectorielle ne voit pas les lignes que sa transaction a écrites ».)
    ok("BEGIN TRANSACTION;");
    ok(insertRows(NUM_ROWS, 100));
    ok(insertRows(NUM_ROWS + 100, 100));
    ok(insertRows(NUM_ROWS + 200, 100));
    ok("COMMIT;");
    for (int64_t id = NUM_ROWS; id < NUM_ROWS + 300; id += 7) {
        EXPECT_EQ(nearest(id), id)
            << "[check: a-row-written-in-the-transaction-is-found] row " << id;
    }
    for (int64_t id = 0; id < NUM_ROWS; id += 7919) {
        EXPECT_EQ(nearest(id), id) << "[check: an-older-row-is-still-found] row " << id;
    }
}

} // namespace
} // namespace rag3db::testing
