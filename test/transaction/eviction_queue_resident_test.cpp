#include <fstream>
#include <string>

#include "graph_test/private_graph_test.h"
#include "main/database.h"

// La file d'éviction ne touche pas ses pages à l'ouverture (ticket
// docs/coeur-cpp-hotfixs-tickets/tickets/2026-12-02-la-file-d-eviction-ecrit-8-octets-par-page-du-tampon-maximal-a-l-ouverture.md).
// Elle compte une case de 8 octets par page de 4 Kio du tampon maximal, et chaque case était écrite
// à la construction : une base vide ouverte à 32 Gio de tampon prenait 64 Mio de mémoire résidente
// pour elle seule. Le témoin : une première base, petite, charge ce qui ne se charge qu'une fois ;
// puis une base vide à 32 Gio de tampon ; son ouverture ne doit pas ajouter plus de 16 Mio de
// mémoire résidente.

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

class EvictionQueueResidentTest : public EmptyDBTest {};

TEST_F(EvictionQueueResidentTest, AnEmptyDatabaseDoesNotTouchItsEvictionQueue) {
    if (inMemMode) {
        GTEST_SKIP() << "an on-disk database";
    }
    if (residentKiB() < 0) {
        GTEST_SKIP() << "no /proc/self/status here";
    }
    constexpr uint64_t BUFFER_POOL = static_cast<uint64_t>(32) << 30;
    constexpr int64_t CEILING_KIB = 16 * 1024;
    {
        main::SystemConfig small(16 << 20, 2);
        main::Database warmup(databasePath + ".warmup", small);
    }
    const auto before = residentKiB();
    main::SystemConfig large(BUFFER_POOL, 2);
    main::Database database(databasePath + ".large", large);
    const auto added = residentKiB() - before;
    EXPECT_LE(added, CEILING_KIB)
        << "[check: eviction-queue-untouched] opening an empty database with a 32 GiB buffer pool "
        << "added " << added / 1024 << " MiB of resident memory (its eviction queue alone is "
        << BUFFER_POOL / 4096 * 8 / (1 << 20) << " MiB)";
}

} // namespace testing
} // namespace rag3db
