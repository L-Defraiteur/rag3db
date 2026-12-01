#include <filesystem>
#include <string>

#include "graph_test/private_graph_test.h"
#include "main/connection.h"

// Les paramètres d'une macro dont le nom demande des accents graves (ticket
// docs/coeur-cpp-hotfixs-tickets/tickets/2026-11-22-des-noms-ecrits-dans-du-cypher-genere-sans-echappement.md,
// famille 3). Un EXPORT réécrit chaque macro en CREATE MACRO, qu'un IMPORT relit : les noms des paramètres
// y étaient écrits tels quels, quand le corps garde son texte d'origine, accents graves compris. Le témoin :
// une macro aux paramètres « a b » (positionnel) et « c`d » (par défaut) ; ses valeurs, puis EXPORT,
// DROP MACRO et IMPORT, et les mêmes valeurs relues.

namespace rag3db {
namespace testing {

class MacroSpecialNamesTest : public EmptyDBTest {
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
    void expectTheMacro(const std::string& when) {
        EXPECT_EQ(one("RETURN m(1);"), "3")
            << "[check: macro-special-names-" << when << "] the default parameter";
        EXPECT_EQ(one("RETURN m(1, `c``d` := 5);"), "6")
            << "[check: macro-special-names-" << when << "] a default parameter given by its name";
    }
};

TEST_F(MacroSpecialNamesTest, ParametersWithSpecialNamesSurviveExportAndImport) {
    ok("CREATE MACRO m(`a b`, `c``d` := 2) AS `a b` + `c``d`;");
    if (HasFatalFailure()) {
        return;
    }
    expectTheMacro("stored");
    const auto dir = databasePath + ".export";
    std::filesystem::remove_all(dir);
    ok("EXPORT DATABASE '" + dir + "';");
    ok("DROP MACRO m;");
    if (HasFatalFailure()) {
        return;
    }
    auto imported = conn->query("IMPORT DATABASE '" + dir + "';");
    ASSERT_TRUE(imported->isSuccess())
        << "[check: macro-special-names-import] " << imported->getErrorMessage();
    expectTheMacro("after-import");
    std::filesystem::remove_all(dir);
}

} // namespace testing
} // namespace rag3db
