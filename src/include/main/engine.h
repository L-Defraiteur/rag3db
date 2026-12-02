#pragma once

#include <cstdint>
#include <memory>
#include <string>

#include "common/api.h"

namespace rag3db {
namespace common {
class VirtualFileSystem;
} // namespace common
namespace storage {
class BufferManager;
} // namespace storage
namespace processor {
class QueryProcessor;
} // namespace processor

namespace main {

// multibase-proto (jamais vers master) : un moteur qui porte plusieurs bases. Il possède le
// gestionnaire de tampon, sa file d'éviction et son plafond, et l'ordonnanceur et ses fils ; chaque
// base ouverte dedans garde ses fichiers, son WAL, son catalogue et ses transactions
// (docs/coeur-cpp/02-12-2026/01-etude-un-moteur-pour-beaucoup-de-bases.md).
struct EngineConfig {
    // Le fichier où le tampon déborde, commun aux bases de l'Engine.
    std::string spillPath;
    uint64_t bufferPoolSize = 1ull << 30;
    uint64_t maxDBSize = 1ull << 43;
    uint64_t maxNumThreads = 4;
};

class RAG3DB_API Engine {
public:
    explicit Engine(EngineConfig config);
    ~Engine();
    Engine(const Engine&) = delete;
    Engine& operator=(const Engine&) = delete;

    const EngineConfig& getConfig() const { return config; }
    storage::BufferManager* getBufferManager() const { return bufferManager.get(); }
    processor::QueryProcessor* getQueryProcessor() const { return queryProcessor.get(); }

private:
    EngineConfig config;
    std::unique_ptr<common::VirtualFileSystem> vfs;
    std::unique_ptr<storage::BufferManager> bufferManager;
    std::unique_ptr<processor::QueryProcessor> queryProcessor;
};

} // namespace main
} // namespace rag3db
