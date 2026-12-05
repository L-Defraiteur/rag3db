#include <fstream>
#include <string>

#include "graph_test/private_graph_test.h"
#include "main/connection.h"
#include "main/database.h"

// Une table de nœuds vide ne coûte pas plusieurs Mio de mémoire résidente pour son index de clé primaire
// (ticket docs/embarquement/tickets/2026-12-02-les-index-de-cle-primaire-reservent-plusieurs-mio-par-table-vide.md).
// L'index a 256 sous-index de hachage ; une table vide en prenait 5,25 Mio (mesure native du
// 5 décembre 2026) : la page de stockage local de chaque sous-index, une page de PIP réservée en ligne par
// tableau sur disque, et 255 pages d'en-têtes en double là où 3 suffisent (addDiskArray). Le témoin : une
// base ouverte, une première table (ce qui ne se charge qu'une fois), puis vingt tables vides ; la pente
// ne doit pas dépasser 1 Mio par table.

namespace rag3db {
namespace testing {

static int64_t residentKiB() {
    std::ifstream status("/proc/self/status");
    for (std::string line; std::getline(status, line);) {
        if (line.rfind("VmRSS:", 0) == 0) {
            return std::stoll(line.substr(6));
        }
    }
    return -1;
}

class PkIndexResidentTest : public EmptyDBTest {};

TEST_F(PkIndexResidentTest, AnEmptyNodeTableCostsLessThanOneMiB) {
    if (inMemMode) {
        GTEST_SKIP() << "an on-disk database";
    }
    if (residentKiB() < 0) {
        GTEST_SKIP() << "no /proc/self/status here";
    }
    constexpr int NUM_TABLES = 20;
    constexpr int64_t CEILING_KIB_PER_TABLE = 1024;
    main::SystemConfig config(256 << 20, 2);
    main::Database database(databasePath + ".tables", config);
    main::Connection connection(&database);
    const auto create = [&](int k) {
        auto result = connection.query(
            "CREATE NODE TABLE T" + std::to_string(k) + "(id INT64 PRIMARY KEY, v INT64);");
        ASSERT_TRUE(result->isSuccess()) << result->getErrorMessage();
    };
    create(0);
    if (HasFatalFailure()) {
        return;
    }
    const auto before = residentKiB();
    for (auto k = 1; k <= NUM_TABLES; ++k) {
        create(k);
        if (HasFatalFailure()) {
            return;
        }
    }
    const auto perTable = (residentKiB() - before) / NUM_TABLES;
    EXPECT_LE(perTable, CEILING_KIB_PER_TABLE)
        << "[check: pk-index-empty-table-memory] each empty node table added " << perTable
        << " KiB of resident memory";
}

} // namespace testing
} // namespace rag3db
