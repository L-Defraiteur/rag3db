// Private SDK witness: no model, service, installed path, or existing database.
#include <filesystem>
#include <fstream>
#include <iostream>
#include <stdexcept>
#include "rag3db.hpp"
#include "include/common/build_id.h"

using namespace rag3db::main;

static std::unique_ptr<QueryResult> query(Connection& connection, const std::string& sql) {
    auto result = connection.query(sql);
    if (!result->isSuccess()) { throw std::runtime_error(result->getErrorMessage()); }
    return result;
}

int main(int argc, char** argv) {
    try {
        if (argc != 3 || std::filesystem::exists(argv[2])) {
            throw std::runtime_error("SDK path and a NEW private database path required");
        }
        const auto sdk = std::filesystem::canonical(argv[1]).string();
        if (sdk.find_first_of("'\\") != std::string::npos) { throw std::runtime_error("unsafe SDK path"); }
        const auto identity = [](Connection& connection) {
            auto result = query(connection, "CALL BUILD_ID() RETURN *");
            auto value = result->getNext()->getValue(0)->getValue<std::string>();
            if (value != RAG3DB_BUILD_ID) { throw std::runtime_error("loaded engine differs from pinned headers"); }
            std::cout << "BUILD_ID " << value << '\n';
        };
        {
            Database database(argv[2], SystemConfig(128ULL << 20, 2));
            Connection connection(&database);
            identity(connection);
            query(connection, "LOAD EXTENSION '" + sdk + "/libvector.rag3db_extension'");
            query(connection, "CREATE NODE TABLE Probe(id INT64, PRIMARY KEY(id))");
            query(connection, "CREATE (:Probe {id: 9007199254740993})");
            query(connection, "CHECKPOINT");
        }
        {
            Database database(argv[2], SystemConfig(128ULL << 20, 2));
            Connection connection(&database);
            identity(connection);
            auto result = query(connection, "MATCH (p:Probe) RETURN p.id");
            if (result->getNumTuples() != 1 || result->getNext()->getValue(0)->getValue<int64_t>() != 9007199254740993LL) {
                throw std::runtime_error("reopened value differs");
            }
            std::ifstream maps("/proc/self/maps");
            std::string line;
            bool engine = false, vector = false;
            while (std::getline(maps, line)) {
                if (line.find("librag3db.so") != std::string::npos || line.find("libvector.rag3db_extension") != std::string::npos) {
                    if (line.find(sdk + "/") == std::string::npos) { throw std::runtime_error("native mapping outside private SDK"); }
                    engine |= line.find("librag3db.so") != std::string::npos;
                    vector |= line.find("libvector.rag3db_extension") != std::string::npos;
                    std::cout << "MAP " << line << '\n';
                }
            }
            if (!engine || !vector) { throw std::runtime_error("missing native mappings"); }
        }
        std::cout << "SDK_LOAD_REOPEN VERT\n";
        return 0;
    } catch (const std::exception& error) {
        std::cerr << "SDK_LOAD_REOPEN ROUGE: " << error.what() << '\n';
        return 1;
    }
}
