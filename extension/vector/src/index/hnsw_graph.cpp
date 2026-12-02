#include "index/hnsw_graph.h"

#include <algorithm>
#include <cstring>
#include <cstdlib>
#include <cstdio>

#include "index/hnsw_index_utils.h"
#include "storage/local_cached_column.h"
#include "storage/table/list_chunk_data.h"
#include "storage/table/node_table.h"
#include "storage/table/rel_table.h"
#include "transaction/transaction.h"

using namespace rag3db::storage;

namespace rag3db {
namespace vector_extension {

EmbeddingHandle::EmbeddingHandle(common::offset_t offset, GetEmbeddingsScanState* lifetimeManager)
    : offsetInData(offset), lifetimeManager(lifetimeManager) {
    if (lifetimeManager) {
        KU_ASSERT(!isNull());
        lifetimeManager->addEmbedding(*this);
    }
}

EmbeddingHandle::~EmbeddingHandle() {
    if (!isNull() && lifetimeManager) {
        lifetimeManager->reclaimEmbedding(*this);
    }
}

// NOLINTNEXTLINE Uses move assignment operator to assign to fields
EmbeddingHandle::EmbeddingHandle(EmbeddingHandle&& o) noexcept {
    *this = std::move(o);
}

EmbeddingHandle& EmbeddingHandle::operator=(EmbeddingHandle&& o) noexcept {
    if (this != &o) {
        offsetInData = o.offsetInData;
        lifetimeManager = o.lifetimeManager;
        o.offsetInData = common::INVALID_OFFSET;
    }
    return *this;
}

struct InMemEmbeddingLocalState : GetEmbeddingsScanState {
    explicit InMemEmbeddingLocalState(const CachedColumn* data, const common::LogicalType& type)
        : data(data), type(type) {}

    void* getEmbeddingPtr(const EmbeddingHandle&) override;

    void addEmbedding(const EmbeddingHandle&) override {}
    void reclaimEmbedding(const EmbeddingHandle&) override {}

    const CachedColumn* data;
    const common::LogicalType& type;
};

void* InMemEmbeddingLocalState::getEmbeddingPtr(const EmbeddingHandle& handle) {
    void* val = nullptr;
    if (!handle.isNull()) {
        common::TypeUtils::visit(type, [&]<typename T>(T) {
            auto [nodeGroupIdx, offsetInGroup] =
                StorageUtils::getNodeGroupIdxAndOffsetInChunk(handle.offsetInData);
            KU_ASSERT(nodeGroupIdx < data->columnChunks.size());
            const auto& listChunk = data->columnChunks[nodeGroupIdx]->cast<ListChunkData>();
            val = &listChunk.getDataColumnChunk()
                       ->getData<T>()[listChunk.getListStartOffset(offsetInGroup)];
        });
        KU_ASSERT(val != nullptr);
    }
    return val;
}

InMemEmbeddings::InMemEmbeddings(transaction::Transaction* transaction,
    common::ArrayTypeInfo typeInfo, common::table_id_t tableID, common::column_id_t columnID)
    : HNSWIndexEmbeddings{std::move(typeInfo)} {
    auto& cacheManager = transaction->getLocalCacheManager();
    const auto key = CachedColumn::getKey(tableID, columnID);
    if (cacheManager.contains(key)) {
        data = transaction->getLocalCacheManager().at(key).cast<CachedColumn>();
    } else {
        throw common::RuntimeException("Miss cached column, which should never happen.");
    }
}

std::unique_ptr<GetEmbeddingsScanState> InMemEmbeddings::constructScanState() const {
    return std::make_unique<InMemEmbeddingLocalState>(data, info.typeInfo.getChildType());
}

static bool isNull(common::offset_t offset, CachedColumn* data) {
    auto [nodeGroupIdx, offsetInGroup] = StorageUtils::getNodeGroupIdxAndOffsetInChunk(offset);
    // A row past the cached column was committed after the cache was taken: the cache did not see
    // it, as it does not see a deleted row, so it has no vector here (ticket
    // 2026-11-08-le-create-vector-index-concurrent-lit-une-ligne-au-dela-de-la-colonne-en-cache).
    // The build is bounded by a row count read later, at its bind.
    if (nodeGroupIdx >= data->columnChunks.size()) {
        return true;
    }
    const auto& listChunk = data->columnChunks[nodeGroupIdx]->cast<ListChunkData>();
    if (offsetInGroup >= listChunk.getNumValues()) {
        return true;
    }
    return listChunk.isNull(offsetInGroup);
}

EmbeddingHandle InMemEmbeddings::getEmbedding(common::offset_t offset,
    GetEmbeddingsScanState& scanState) const {
    if (isNull(offset, data)) {
        return EmbeddingHandle::createNullHandle();
    }
    return EmbeddingHandle{offset, &scanState};
}

std::vector<EmbeddingHandle> InMemEmbeddings::getEmbeddings(
    std::span<const common::offset_t> offsets, GetEmbeddingsScanState& scanState) const {
    std::vector<EmbeddingHandle> ret;
    ret.reserve(offsets.size());
    for (common::offset_t offset : offsets) {
        ret.push_back(getEmbedding(offset, scanState));
    }
    return ret;
}

OnDiskEmbeddings::OnDiskEmbeddings(transaction::Transaction* transaction,
    storage::MemoryManager* mm, common::ArrayTypeInfo typeInfo, storage::NodeTable& nodeTable,
    common::column_id_t columnID)
    : HNSWIndexEmbeddings(std::move(typeInfo)), transaction(transaction), mm(mm),
      nodeTable(nodeTable), columnID(columnID) {}

std::unique_ptr<GetEmbeddingsScanState> OnDiskEmbeddings::constructScanState() const {
    return std::make_unique<OnDiskEmbeddingScanState>(transaction, mm, nodeTable, columnID,
        info.getDimension());
}

EmbeddingHandle OnDiskEmbeddings::getEmbedding(common::offset_t offset,
    GetEmbeddingsScanState& embeddingScanState) const {
    auto& scanState = embeddingScanState.cast<OnDiskEmbeddingScanState>().getScanState();
    if (!nodeTable.isVisibleNoLock(transaction, offset)) {
        return EmbeddingHandle::createNullHandle();
    }
    scanState.nodeIDVector->setValue(0, common::internalID_t{offset, nodeTable.getTableID()});
    scanState.nodeIDVector->state->getSelVectorUnsafe().setToUnfiltered(1);
    if (transaction->isUnCommitted(nodeTable.getTableID(), offset)) {
        embeddingScanState.cast<OnDiskEmbeddingScanState>().moveTo(transaction, nodeTable,
            TableScanSource::UNCOMMITTED,
            StorageUtils::getNodeGroupIdx(
                transaction->getLocalRowIdx(nodeTable.getTableID(), offset)));
    } else {
        embeddingScanState.cast<OnDiskEmbeddingScanState>().moveTo(transaction, nodeTable,
            TableScanSource::COMMITTED, StorageUtils::getNodeGroupIdx(offset));
    }
    const auto result = nodeTable.lookup<false>(transaction, scanState);
    KU_ASSERT(scanState.outputVectors.size() == 1 &&
              scanState.outputVectors[0]->state->getSelVector()[0] == 0);
    if (!result || scanState.outputVectors[0]->isNull(0)) {
        return EmbeddingHandle::createNullHandle();
    }
    const auto value = scanState.outputVectors[0]->getValue<common::list_entry_t>(0);
    KU_ASSERT(value.size == info.typeInfo.getNumElements());
    const EmbeddingHandle handle{value.offset, &embeddingScanState};
    // SONDE (branche embedding-cache-probe, jamais pour master) : le vecteur lu par l'état gardé
    // doit être celui qu'un état neuf lit ; sinon, la ligne et le groupe sur stderr, puis abort.
    static const bool probe = std::getenv("RAG3DB_PROBE_EMBEDDING_CACHE") != nullptr;
    if (probe) {
        OnDiskEmbeddingScanState fresh(transaction, mm, nodeTable, columnID, info.getDimension());
        auto& freshScan = fresh.getScanState();
        freshScan.nodeIDVector->setValue(0, common::internalID_t{offset, nodeTable.getTableID()});
        freshScan.nodeIDVector->state->getSelVectorUnsafe().setToUnfiltered(1);
        fresh.moveTo(transaction, nodeTable, scanState.source, scanState.nodeGroupIdx);
        const auto found = nodeTable.lookup<false>(transaction, freshScan);
        bool same = found && !freshScan.outputVectors[0]->isNull(0);
        if (same) {
            const auto freshValue = freshScan.outputVectors[0]->getValue<common::list_entry_t>(0);
            const EmbeddingHandle freshHandle{freshValue.offset, &fresh};
            same = std::memcmp(embeddingScanState.getEmbeddingPtr(handle),
                       fresh.getEmbeddingPtr(freshHandle), info.getNumBytes()) == 0;
        }
        if (!same) {
            fprintf(stderr,
                "[sonde cache] vecteur lu par l'état gardé différent de celui d'un état neuf : "
                "ligne %lu, source %d, groupe %lu, transaction %s\n",
                static_cast<unsigned long>(offset), static_cast<int>(scanState.source),
                static_cast<unsigned long>(scanState.nodeGroupIdx),
                transaction->isRecovery() ? "de reprise" :
                transaction->isWriteTransaction() ? "d'écriture" : "autre");
            fflush(stderr);
            std::abort();
        }
    }
    return handle;
}

std::vector<EmbeddingHandle> OnDiskEmbeddings::getEmbeddings(
    std::span<const common::offset_t> offsets, GetEmbeddingsScanState& embeddingScanState) const {
    auto& scanState = embeddingScanState.cast<OnDiskEmbeddingScanState>().getScanState();
    KU_ASSERT(scanState.nodeIDVector->state == scanState.outState);

    // We skip scanning deleted nodes
    common::sel_t numSelectedValues = 0;
    auto& selVector = scanState.nodeIDVector->state->getSelVectorUnsafe();
    selVector.setToFiltered();
    for (auto i = 0u; i < offsets.size(); i++) {
        if (nodeTable.isVisible(transaction, offsets[i])) {
            scanState.nodeIDVector->setValue(i,
                common::internalID_t{offsets[i], nodeTable.getTableID()});
            selVector[numSelectedValues] = i;
            ++numSelectedValues;
        }
    }
    selVector.setSelSize(numSelectedValues);

    KU_ASSERT(
        scanState.outputVectors[0]->dataType.getLogicalTypeID() == common::LogicalTypeID::ARRAY);
    [[maybe_unused]] const auto lookupSuccess =
        nodeTable.lookupMultiple<false>(transaction, scanState);
    KU_ASSERT(lookupSuccess);
    std::vector<EmbeddingHandle> embeddings;
    embeddings.reserve(offsets.size());
    KU_ASSERT(selVector.getSelSize() == numSelectedValues);
    for (common::sel_t i = 0u; i < selVector.getSelSize(); i++) {
        const auto pos = selVector[i];
        while (embeddings.size() < pos) {
            // Return a null embedding for deleted nodes
            embeddings.emplace_back(EmbeddingHandle::createNullHandle());
        }
        if (scanState.outputVectors[0]->isNull(pos)) {
            embeddings.emplace_back(EmbeddingHandle::createNullHandle());
        } else {
            const auto value = scanState.outputVectors[0]->getValue<common::list_entry_t>(pos);
            KU_ASSERT(value.size == info.typeInfo.getNumElements());
            embeddings.emplace_back(value.offset, &embeddingScanState);
        }
    }
    // Un vecteur par décalage demandé, toujours : les lignes invisibles qui suivent la dernière
    // ligne lue n'avaient pas le leur, et l'appelant, qui indexe par position, lisait après la
    // fin du tableau (SIGSEGV dans shrinkForNode, sonde de l'arbre principal, 5 octobre 2026).
    while (embeddings.size() < offsets.size()) {
        embeddings.emplace_back(EmbeddingHandle::createNullHandle());
    }
    return embeddings;
}

OnDiskEmbeddingScanState::OnDiskEmbeddingScanState(const transaction::Transaction* transaction,
    MemoryManager* mm, NodeTable& nodeTable, common::column_id_t columnID,
    common::offset_t embeddingDim)
    : embeddingDim(embeddingDim) {
    std::vector columnIDs{columnID};
    // The first ValueVector in scanChunk is reserved for nodeIDs.
    std::vector<common::LogicalType> types;
    types.emplace_back(common::LogicalType::INTERNAL_ID());
    types.emplace_back(nodeTable.getColumn(columnID).getDataType().copy());
    scanChunk = Table::constructDataChunk(mm, std::move(types));
    std::vector outVectors{&scanChunk.getValueVectorMutable(1)};
    scanState = std::make_unique<NodeTableScanState>(&scanChunk.getValueVectorMutable(0),
        outVectors, scanChunk.state);
    scanState->setToTable(transaction, &nodeTable, std::move(columnIDs));
}

OnDiskEmbeddingScanState::GroupFingerprint OnDiskEmbeddingScanState::fingerprintOf(
    const transaction::Transaction* transaction, const NodeTable& nodeTable, TableScanSource source,
    common::node_group_idx_t nodeGroupIdx) {
    const NodeGroup* nodeGroup = nodeTable.getScanNodeGroup(transaction, source, nodeGroupIdx);
    if (nodeGroup == nullptr) {
        return {};
    }
    return {nodeGroup, nodeGroup->getNumRows(), nodeGroup->getNumChunkedGroups()};
}

void OnDiskEmbeddingScanState::keepCurrentState() {
    if (scanState->source == TableScanSource::NONE || currentFingerprint.nodeGroup == nullptr) {
        return;
    }
    std::erase_if(keptStates, [&](const KeptGroupState& kept) {
        return kept.source == scanState->source && kept.nodeGroupIdx == scanState->nodeGroupIdx;
    });
    keptStates.push_back(KeptGroupState{scanState->source, scanState->nodeGroupIdx,
        currentFingerprint, scanState->nodeGroup, std::move(scanState->nodeGroupKeepAlive),
        std::move(scanState->nodeGroupScanState), scanState->columnIDs});
}

void OnDiskEmbeddingScanState::moveTo(transaction::Transaction* transaction, NodeTable& nodeTable,
    TableScanSource source, common::node_group_idx_t nodeGroupIdx) {
    const auto fingerprint = fingerprintOf(transaction, nodeTable, source, nodeGroupIdx);
    if (source == scanState->source && nodeGroupIdx == scanState->nodeGroupIdx &&
        fingerprint == currentFingerprint && fingerprint.nodeGroup != nullptr) {
        return;
    }
    // A write, or the replay of the WAL at open (a recovery transaction, alone in the database).
    const bool keep = transaction->isWriteTransaction() || transaction->isRecovery();
    if (keep) {
        keepCurrentState();
        const auto kept = std::ranges::find_if(keptStates, [&](const KeptGroupState& state) {
            return state.source == source && state.nodeGroupIdx == nodeGroupIdx;
        });
        if (kept != keptStates.end()) {
            if (kept->fingerprint == fingerprint && fingerprint.nodeGroup != nullptr) {
                scanState->source = source;
                scanState->nodeGroupIdx = nodeGroupIdx;
                scanState->nodeGroup = kept->nodeGroup;
                scanState->nodeGroupKeepAlive = std::move(kept->nodeGroupKeepAlive);
                scanState->nodeGroupScanState = std::move(kept->nodeGroupScanState);
                scanState->columnIDs = std::move(kept->columnIDs);
                currentFingerprint = fingerprint;
                keptStates.erase(kept);
                return;
            }
            // The group changed since its state was built: rebuild it.
            keptStates.erase(kept);
        }
    }
    if (scanState->nodeGroupScanState == nullptr) {
        scanState->nodeGroupScanState =
            std::make_unique<NodeGroupScanState>(scanState->columnIDs.size());
    }
    scanState->source = source;
    scanState->nodeGroupIdx = nodeGroupIdx;
    nodeTable.initScanState(transaction, *scanState);
    currentFingerprint = fingerprintOf(transaction, nodeTable, source, nodeGroupIdx);
}

void* OnDiskEmbeddingScanState::getEmbeddingPtr(const EmbeddingHandle& handle) {
    KU_ASSERT(!handle.isNull());
    void* val = nullptr;
    const auto dataVector = common::ListVector::getDataVector(scanState->outputVectors[0]);
    common::TypeUtils::visit(
        dataVector->dataType,
        [&]<VectorElementType T>(
            T) { val = reinterpret_cast<T*>(dataVector->getData()) + handle.offsetInData; },
        [&](auto) { KU_UNREACHABLE; });
    KU_ASSERT(val != nullptr);
    return val;
}

void OnDiskEmbeddingScanState::addEmbedding(const EmbeddingHandle& handle) {
    KU_ASSERT(!handle.isNull());
    KU_ASSERT(handle.offsetInData % embeddingDim == 0);
    const auto offsetToAdd = handle.offsetInData / embeddingDim;
    allocatedOffsets.set(offsetToAdd);
    KU_ASSERT(usedEmbeddingOffsets.empty() || offsetToAdd > usedEmbeddingOffsets.top());
    usedEmbeddingOffsets.push(offsetToAdd);
}

void OnDiskEmbeddingScanState::reclaimEmbedding(const EmbeddingHandle& handle) {
    KU_ASSERT(!handle.isNull());
    KU_ASSERT(handle.offsetInData % embeddingDim == 0);
    const auto offsetToRemove = handle.offsetInData / embeddingDim;
    allocatedOffsets.reset(offsetToRemove);

    /**
     * Reclaim space in output data vector
     * The general idea for managing the used space is:
     * - Each embedding is represented by its offset in the output list data vector
     * - When an embedding is allocated, it is marked as used in 'allocatedOffsets', it is unmarked
     * when it is freed.
     * - When an embedding is allocated, it is also pushed to a stack. The offsets of the stack
     * should be sorted in increasing order
     * - After each free, we pop unmarked offsets off the stack. We then shrink the output list data
     * vector based on the largest offset still on the stack.
     */
    while (!usedEmbeddingOffsets.empty() && !allocatedOffsets.test(usedEmbeddingOffsets.top())) {
        usedEmbeddingOffsets.pop();
    }
    const auto numDataElemsToResizeTo =
        usedEmbeddingOffsets.empty() ? 0 : (usedEmbeddingOffsets.top() + 1) * embeddingDim;
    for (auto* outputVector : scanState->outputVectors) {
        common::ListVector::resizeDataVector(outputVector, numDataElemsToResizeTo);
    }
}

namespace {
template<std::integral CompressedType>
struct TypedCompressedView final : CompressedOffsetsView {
    explicit TypedCompressedView(const uint8_t* data, common::offset_t numEntries)
        : dstNodes(reinterpret_cast<std::atomic<CompressedType>*>(const_cast<uint8_t*>(data)),
              numEntries),
          invalidOffset{std::numeric_limits<CompressedType>::max()} {}

    common::offset_t getNodeOffsetAtomic(common::offset_t idx) const override {
        return dstNodes[idx].load(std::memory_order_relaxed);
    }

    void setNodeOffsetAtomic(common::offset_t idx, common::offset_t nodeOffset) override {
        KU_ASSERT(nodeOffset <= invalidOffset);
        dstNodes[idx].store(static_cast<CompressedType>(nodeOffset), std::memory_order_relaxed);
    }

    common::offset_t getInvalidOffset() const override { return invalidOffset; }

    std::span<std::atomic<CompressedType>> dstNodes;
    common::offset_t invalidOffset;
};

common::offset_t minNumBytesToStore(common::offset_t value) {
    const auto bitWidth = std::bit_width(value);
    static constexpr decltype(bitWidth) bitsPerByte = 8;
    return std::bit_ceil(static_cast<common::offset_t>(common::ceilDiv(bitWidth, bitsPerByte)));
}
} // namespace

CompressedNodeOffsetBuffer::CompressedNodeOffsetBuffer(MemoryManager* mm, common::offset_t numNodes,
    common::length_t maxDegree) {
    const auto numEntries = numNodes * maxDegree;
    // leave one extra slot open for INVALID_ENTRY
    switch (minNumBytesToStore(numNodes + 1)) {
    case 8: {
        buffer = mm->allocateBuffer(false, numEntries * sizeof(std::atomic<uint64_t>));
        view = std::make_unique<TypedCompressedView<uint64_t>>(buffer->getData(), numEntries);
    } break;
    case 4: {
        buffer = mm->allocateBuffer(false, numEntries * sizeof(std::atomic<uint32_t>));
        view = std::make_unique<TypedCompressedView<uint32_t>>(buffer->getData(), numEntries);
    } break;
    case 2: {
        buffer = mm->allocateBuffer(false, numEntries * sizeof(std::atomic<uint16_t>));
        view = std::make_unique<TypedCompressedView<uint16_t>>(buffer->getData(), numEntries);
    } break;
    case 1: {
        buffer = mm->allocateBuffer(false, numEntries * sizeof(std::atomic<uint8_t>));
        view = std::make_unique<TypedCompressedView<uint8_t>>(buffer->getData(), numEntries);
    } break;
    default:
        KU_UNREACHABLE;
    }
}

compressed_offsets_t CompressedNodeOffsetBuffer::getNeighbors(common::offset_t nodeOffset,
    common::offset_t maxDegree, common::offset_t numNbrs) const {
    const auto startOffset = nodeOffset * maxDegree;
    return compressed_offsets_t{*view, startOffset, startOffset + numNbrs};
}

InMemHNSWGraph::InMemHNSWGraph(MemoryManager* mm, common::offset_t numNodes,
    common::length_t maxDegree)
    : numNodes{numNodes}, dstNodes(mm, numNodes, maxDegree), maxDegree{maxDegree} {
    csrLengthBuffer = mm->allocateBuffer(true, numNodes * sizeof(std::atomic<uint16_t>));
    csrLengths = reinterpret_cast<std::atomic<uint16_t>*>(csrLengthBuffer->getData());
    resetCSRLengthAndDstNodes();
}

void InMemHNSWGraph::resetCSRLengthAndDstNodes() {
    for (common::offset_t i = 0; i < numNodes; i++) {
        setCSRLength(i, 0);
    }
    for (common::offset_t i = 0; i < numNodes * maxDegree; i++) {
        setDstNodeInvalid(i);
    }
}

NodeToHNSWGraphOffsetMap::NodeToHNSWGraphOffsetMap(common::offset_t numNodesInTable,
    const common::NullMask* selectedNodes)
    : numNodesInGraph(selectedNodes->countNulls()), numNodesInTable(numNodesInTable),
      graphToNodeMap(std::make_unique<common::offset_t[]>(numNodesInGraph)) {
    common::offset_t curOffset = 0;
    for (common::offset_t i = 0; i < numNodesInTable; ++i) {
        if (selectedNodes->isNull(i)) {
            graphToNodeMap[curOffset] = i;
            ++curOffset;
        }
    }
}

common::offset_t NodeToHNSWGraphOffsetMap::nodeToGraphOffset(common::offset_t nodeOffset,
    [[maybe_unused]] bool exactMatch) const {
    if (isTrivialMapping()) {
        return nodeOffset;
    }
    const auto it =
        std::lower_bound(graphToNodeMap.get(), graphToNodeMap.get() + numNodesInGraph, nodeOffset);
    const common::offset_t pos = it - graphToNodeMap.get();
    KU_ASSERT(!exactMatch || pos >= numNodesInGraph || *it == nodeOffset);
    return pos;
}

common::offset_t NodeToHNSWGraphOffsetMap::graphToNodeOffset(common::offset_t graphOffset) const {
    return isTrivialMapping() ? graphOffset : graphToNodeMap[graphOffset];
}

} // namespace vector_extension
} // namespace rag3db
