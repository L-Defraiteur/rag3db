#include "main/engine.h"

#include "common/file_system/virtual_file_system.h"
#include "processor/processor.h"
#include "storage/buffer_manager/buffer_manager.h"

namespace rag3db {
namespace main {

Engine::Engine(EngineConfig config) : config{std::move(config)} {
    vfs = std::make_unique<common::VirtualFileSystem>();
    // Le premier argument ne sert qu'à dire si la base est en mémoire : l'Engine déborde sur
    // disque.
    bufferManager =
        std::make_unique<storage::BufferManager>(this->config.spillPath, this->config.spillPath,
            this->config.bufferPoolSize, this->config.maxDBSize, vfs.get(), false /* readOnly */,
            this->config.maxDBSize /* tempRegionSize : partagée par toutes les bases */);
    queryProcessor = std::make_unique<processor::QueryProcessor>(this->config.maxNumThreads);
}

Engine::~Engine() = default;

} // namespace main
} // namespace rag3db
