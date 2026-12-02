// The commit of a transaction that created relationships finds each of its local rows by its index
// in the local node group (LocalRelTable::getChunkedGroupAndRow): to give it its final offset
// (RelTable::updateRelOffsets) and to log it to the WAL (logInsertionsToWAL). The lookup walked the
// chunked groups from the first one, for each row: quadratic in the rows of the transaction. The
// replay at open of a 12.9 MB WAL spent 61 % of its time there once the scan states of the vector
// index were kept (ticket docs/optimiseur/tickets/2026-11-21-un-arret-laisse-le-catalogue-ouvert-
// et-l-ouverture-rejoue-seize-minutes.md).

#include <cstdint>
#include <iostream>
#include <string>

#include "common/test_hooks.h"
#include "graph_test/private_graph_test.h"
#include "main/connection.h"

namespace rag3db::testing {
namespace {

// About ten chunked groups of 2 048 rows in the local group of the relationship table.
constexpr int64_t NUM_RELS = 20000;
constexpr int64_t NUM_NODES = 100;

class RelCommitRowLookup : public EmptyDBTest {
protected:
    void SetUp() override {
        EmptyDBTest::SetUp();
        createDBAndConn();
        ok("CREATE NODE TABLE N(id INT64 PRIMARY KEY);");
        ok("CREATE REL TABLE R(FROM N TO N, w INT64);");
        ok("UNWIND range(0, " + std::to_string(NUM_NODES - 1) + ") AS i CREATE (:N {id: i});");
    }

    void ok(const std::string& query) {
        const auto result = conn->query(query);
        ASSERT_TRUE(result->isSuccess()) << query << "\n" << result->getErrorMessage();
    }

    int64_t count(const std::string& query) {
        const auto result = conn->query(query);
        EXPECT_TRUE(result->isSuccess()) << query << "\n" << result->getErrorMessage();
        return result->isSuccess() && result->hasNext() ?
                   result->getNext()->getValue(0)->getValue<int64_t>() :
                   -1;
    }
};

TEST_F(RelCommitRowLookup, ACommitFindsEachLocalRelationshipWithoutWalkingTheGroups) {
    ok("BEGIN TRANSACTION;");
    ok("UNWIND range(0, " + std::to_string(NUM_RELS - 1) + ") AS i MATCH (a:N {id: i % " +
        std::to_string(NUM_NODES) + "}), (b:N {id: (i + 1) % " + std::to_string(NUM_NODES) +
        "}) CREATE (a)-[:R {w: i}]->(b);");
    common::TestHooks::resetChunkedGroupsSkippedToFindARow();
    ok("COMMIT;");
    const auto skipped = common::TestHooks::numChunkedGroupsSkippedToFindARow();
    std::cerr << "[rel-commit-row-lookup] " << skipped
              << " chunked groups passed over to find the rows of a commit of " << NUM_RELS
              << " relationships\n";
    EXPECT_EQ(skipped, 0u) << "[check: no-chunked-group-walked-per-row]";
    // Every relationship kept its own value and its own ends.
    EXPECT_EQ(count("MATCH ()-[r:R]->() RETURN count(*);"), NUM_RELS)
        << "[check: every-relationship-committed]";
    EXPECT_EQ(count("MATCH (a:N)-[r:R]->(b:N) WHERE a.id = r.w % " + std::to_string(NUM_NODES) +
                    " AND b.id = (r.w + 1) % " + std::to_string(NUM_NODES) +
                    " RETURN count(DISTINCT r.w);"),
        NUM_RELS)
        << "[check: every-relationship-has-its-ends]";
}

} // namespace
} // namespace rag3db::testing
