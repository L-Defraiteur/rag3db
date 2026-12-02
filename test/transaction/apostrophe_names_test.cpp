#include <filesystem>
#include <string>

#include "graph_test/private_graph_test.h"
#include "main/connection.h"

// Des noms écrits entre apostrophes dans du Cypher généré (ticket
// docs/coeur-cpp-hotfixs-tickets/tickets/2026-11-22-des-noms-ecrits-dans-du-cypher-genere-sans-echappement.md,
// famille 4). L'EXPORT écrit une séquence suivie de RETURN nextval('<nom>'), et une relation avec ses
// options from '<table>' et to '<table>' ; l'IMPORT les relit. Une apostrophe dans le nom cassait
// l'instruction. Le témoin : une séquence « s'q » avancée à 1, des tables « a'b » et « c'd », une relation
// « l'm » entre elles ; puis EXPORT, DROP et IMPORT, et les mêmes lignes relues, la séquence reprise à 2.

namespace rag3db {
namespace testing {

class ApostropheNamesTest : public EmptyDBTest {
protected:
    void SetUp() override {
        EmptyDBTest::SetUp();
        if (inMemMode) {
            GTEST_SKIP() << "needs an on-disk database: EXPORT and IMPORT";
        }
        createDBAndConn();
    }
    void ok(const std::string& query) {
        auto result = conn->query(query);
        ASSERT_TRUE(result->isSuccess()) << query << " : " << result->getErrorMessage();
    }
    std::string one(const std::string& query) {
        auto result = conn->query(query);
        EXPECT_TRUE(result->isSuccess()) << query << " : " << result->getErrorMessage();
        if (!result->isSuccess() || !result->hasNext()) {
            return "<none>";
        }
        return result->getNext()->getValue(0)->toString();
    }
};

TEST_F(ApostropheNamesTest, NamesWithAnApostropheSurviveExportAndImport) {
    ok("CREATE SEQUENCE `s'q`;");
    ok("CREATE NODE TABLE `a'b`(id INT64 PRIMARY KEY);");
    ok("CREATE NODE TABLE `c'd`(id INT64 PRIMARY KEY);");
    ok("CREATE REL TABLE `l'm`(FROM `a'b` TO `c'd`, w INT64);");
    ok("CREATE (:`a'b` {id: 1}), (:`c'd` {id: 2});");
    ok("MATCH (x:`a'b`), (y:`c'd`) CREATE (x)-[:`l'm` {w: 7}]->(y);");
    if (HasFatalFailure()) {
        return;
    }
    EXPECT_EQ(one("RETURN nextval('s\\'q');"), "1") << "[check: apostrophe-names-stored] the sequence";
    const auto dir = databasePath + ".export";
    std::filesystem::remove_all(dir);
    ok("EXPORT DATABASE '" + dir + "';");
    ok("DROP TABLE `l'm`;");
    ok("DROP TABLE `a'b`;");
    ok("DROP TABLE `c'd`;");
    ok("DROP SEQUENCE `s'q`;");
    if (HasFatalFailure()) {
        return;
    }
    auto imported = conn->query("IMPORT DATABASE '" + dir + "';");
    ASSERT_TRUE(imported->isSuccess())
        << "[check: apostrophe-names-import] " << imported->getErrorMessage();
    EXPECT_EQ(one("MATCH (:`a'b`)-[e:`l'm`]->(:`c'd`) RETURN e.w;"), "7")
        << "[check: apostrophe-names-after-import] the relationship between the two tables";
    EXPECT_EQ(one("RETURN nextval('s\\'q');"), "2")
        << "[check: apostrophe-names-after-import] the sequence goes on where it was";
    std::filesystem::remove_all(dir);
}

} // namespace testing
} // namespace rag3db
