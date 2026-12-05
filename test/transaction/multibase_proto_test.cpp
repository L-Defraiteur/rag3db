// multibase-proto (jamais vers master) : plusieurs bases dans un même Engine, qui partagent le
// tampon et les fils (docs/coeur-cpp/02-12-2026/01-etude-un-moteur-pour-beaucoup-de-bases.md).
// L'isolation : chaque base ne voit que ses lignes, même quand le tampon partagé évince et
// recharge. La pente : la mémoire résidente et le nombre de fils pour N bases vides, dans un Engine
// et seules.

#include <cstdint>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <memory>
#include <string>
#include <vector>

#include "gtest/gtest.h"
#include "main/connection.h"
#include "main/database.h"
#include "main/engine.h"
#include "processor/result/flat_tuple.h"

namespace rag3db::testing {
namespace {

std::string tempDir(const std::string& name) {
    const auto dir = std::filesystem::temp_directory_path() /
                     ("multibase-proto-" + std::to_string(getpid()) + "-" + name);
    std::filesystem::remove_all(dir);
    std::filesystem::create_directories(dir);
    return dir.string();
}

uint64_t statusField(const std::string& field) {
    std::ifstream status("/proc/self/status");
    std::string line;
    while (std::getline(status, line)) {
        if (line.rfind(field + ":", 0) == 0) {
            return std::stoull(line.substr(field.size() + 1));
        }
    }
    return 0;
}

void ok(main::Connection& conn, const std::string& query) {
    const auto result = conn.query(query);
    ASSERT_TRUE(result->isSuccess()) << query << "\n" << result->getErrorMessage();
}

std::string one(main::Connection& conn, const std::string& query) {
    const auto result = conn.query(query);
    if (!result->isSuccess()) {
        return "REFUS " + result->getErrorMessage();
    }
    return result->hasNext() ? result->getNext()->toString() : "AUCUNE";
}

main::SystemConfig config() {
    main::SystemConfig systemConfig;
    systemConfig.autoCheckpoint = false;
    return systemConfig;
}

TEST(MultibaseProto, ThreeDatabasesShareABufferAndSeeOnlyTheirRows) {
    const auto dir = tempDir("isolation");
    // Un petit tampon : 30 000 lignes de chaînes par base, trois bases, forcent l'éviction.
    main::Engine engine{main::EngineConfig{dir + "/spill", 32ull << 20, 1ull << 40, 4}};
    std::vector<std::unique_ptr<main::Database>> dbs;
    std::vector<std::unique_ptr<main::Connection>> conns;
    for (int k = 0; k < 3; k++) {
        dbs.push_back(std::make_unique<main::Database>(
            dir + "/base-" + std::to_string(k) + ".rag3db", config(), engine));
        conns.push_back(std::make_unique<main::Connection>(dbs.back().get()));
        ok(*conns.back(), "CREATE NODE TABLE T(id INT64 PRIMARY KEY, s STRING);");
        ok(*conns.back(), "UNWIND range(0, 29999) AS i CREATE (:T {id: i, s: 'base-" +
                              std::to_string(k) +
                              "-' + CAST(i AS STRING) + '-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx'});");
        ok(*conns.back(), "CHECKPOINT;");
    }
    for (int round = 0; round < 2; round++) {
        for (int k = 0; k < 3; k++) {
            const auto prefix = "base-" + std::to_string(k) + "-";
            EXPECT_EQ(one(*conns[k],
                          "MATCH (t:T) WHERE t.s STARTS WITH '" + prefix + "' RETURN count(*);"),
                "30000\n")
                << "[check: a-database-sees-all-its-rows] base " << k;
            EXPECT_EQ(one(*conns[k], "MATCH (t:T) WHERE NOT t.s STARTS WITH '" + prefix +
                                         "' RETURN count(*);"),
                "0\n")
                << "[check: a-database-sees-no-row-of-another] base " << k;
        }
    }
    // Fermer une base rend ses fichiers au tampon ; la rouvrir dans le même Engine.
    conns[1].reset();
    dbs[1].reset();
    dbs[1] = std::make_unique<main::Database>(dir + "/base-1.rag3db", config(), engine);
    conns[1] = std::make_unique<main::Connection>(dbs[1].get());
    EXPECT_EQ(one(*conns[1], "MATCH (t:T) WHERE t.s STARTS WITH 'base-1-' RETURN count(*);"),
        "30000\n")
        << "[check: a-reopened-database-sees-its-rows]";
    EXPECT_EQ(one(*conns[0], "MATCH (t:T) WHERE t.s STARTS WITH 'base-0-' RETURN count(*);"),
        "30000\n")
        << "[check: the-others-are-untouched-by-the-close]";
    conns.clear();
    dbs.clear();
    std::filesystem::remove_all(dir);
}

TEST(MultibaseProto, TheMarginalCostOfAnEmptyDatabase) {
    const auto dir = tempDir("pente");
    const auto rssBefore = statusField("VmRSS");
    const auto threadsBefore = statusField("Threads");
    {
        main::Engine engine{main::EngineConfig{dir + "/spill", 8ull << 30, 1ull << 43, 4}};
        std::vector<std::unique_ptr<main::Database>> dbs;
        for (int n : {1, 50, 200}) {
            while (static_cast<int>(dbs.size()) < n) {
                dbs.push_back(std::make_unique<main::Database>(
                    dir + "/e-" + std::to_string(dbs.size()) + ".rag3db", config(), engine));
            }
            std::cerr << "[multibase] Engine : " << n << " bases, RSS "
                      << (statusField("VmRSS") - rssBefore) / 1024 << " Mio, fils "
                      << statusField("Threads") - threadsBefore << "\n";
        }
        const auto perDatabase = (statusField("VmRSS") - rssBefore) / 200;
        EXPECT_LT(perDatabase, 4096u) << "[check: an-empty-database-costs-a-few-mib-in-an-engine] "
                                      << perDatabase << " Kio par base";
        EXPECT_LE(statusField("Threads") - threadsBefore, 8u)
            << "[check: the-threads-do-not-grow-with-the-databases]";
    }
    const auto rssAlone = statusField("VmRSS");
    const auto threadsAlone = statusField("Threads");
    {
        std::vector<std::unique_ptr<main::Database>> dbs;
        auto alone = config();
        alone.bufferPoolSize = 8ull << 30;
        alone.maxNumThreads = 4;
        for (int n : {1, 10}) {
            while (static_cast<int>(dbs.size()) < n) {
                dbs.push_back(std::make_unique<main::Database>(
                    dir + "/s-" + std::to_string(dbs.size()) + ".rag3db", alone));
            }
            std::cerr << "[multibase] seules : " << n << " bases, RSS "
                      << (statusField("VmRSS") - rssAlone) / 1024 << " Mio, fils "
                      << statusField("Threads") - threadsAlone << "\n";
        }
    }
    std::filesystem::remove_all(dir);
}

} // namespace
} // namespace rag3db::testing
