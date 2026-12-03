#pragma once

#include <bitset>
#include <cmath>

#include "common/data_chunk/data_chunk.h"
#include "processor/operator/base_partitioner_shared_state.h"
#include "storage/buffer_manager/memory_manager.h"
#include "storage/local_cached_column.h"

namespace rag3db {
namespace storage {
struct NodeTableScanState;
struct NodeGroupScanState;
class NodeGroup;
class NodeTable;
enum class TableScanSource : uint8_t;
} // namespace storage
namespace vector_extension {

struct EmbeddingColumnInfo {
    explicit EmbeddingColumnInfo(common::ArrayTypeInfo typeInfo) : typeInfo{std::move(typeInfo)} {}

    common::length_t getDimension() const { return typeInfo.getNumElements(); }
    // La taille d'un vecteur en octets : deux vecteurs identiques le sont octet pour octet. Pas par
    // PhysicalTypeUtils::getFixedTypeSize, que la bibliothèque du moteur n'exporte pas à
    // l'extension ; l'index n'admet que FLOAT et DOUBLE (HNSWIndexUtils::validateColumnType).
    uint64_t getNumBytes() const {
        const auto isDouble =
            typeInfo.getChildType().getPhysicalType() == common::PhysicalTypeID::DOUBLE;
        return getDimension() * (isDouble ? sizeof(double) : sizeof(float));
    }

    common::ArrayTypeInfo typeInfo;
};

struct EmbeddingHandle;

// This class is responsible for managing the lifetimes of retrieved embeddings
struct GetEmbeddingsScanState {
    GetEmbeddingsScanState() = default;
    virtual ~GetEmbeddingsScanState() = default;
    DELETE_BOTH_COPY(GetEmbeddingsScanState);
    DEFAULT_BOTH_MOVE(GetEmbeddingsScanState);

    virtual void* getEmbeddingPtr(const EmbeddingHandle& handle) = 0;

    // addEmbedding() is called when an embedding handle is allocated
    virtual void addEmbedding(const EmbeddingHandle& handle) = 0;

    // reclaimEmbedding() is called when an embedding handle does out of scope
    // and should reclaim any resources allocated for the embedding
    virtual void reclaimEmbedding(const EmbeddingHandle& handle) = 0;

    template<class TARGET>
    TARGET& cast() {
        return common::ku_dynamic_cast<TARGET&>(*this);
    }
};

struct EmbeddingHandle {
    explicit EmbeddingHandle(common::offset_t offset,
        GetEmbeddingsScanState* lifetimeManager = nullptr);
    ~EmbeddingHandle();
    DELETE_BOTH_COPY(EmbeddingHandle);
    EmbeddingHandle(EmbeddingHandle&&) noexcept;
    EmbeddingHandle& operator=(EmbeddingHandle&&) noexcept;

    void* getPtr() const { return isNull() ? nullptr : lifetimeManager->getEmbeddingPtr(*this); }
    bool isNull() const { return offsetInData == common::INVALID_OFFSET; }
    static EmbeddingHandle createNullHandle() { return EmbeddingHandle{common::INVALID_OFFSET}; }

    common::offset_t offsetInData;
    GetEmbeddingsScanState* lifetimeManager;
};

class HNSWIndexEmbeddings {
public:
    virtual ~HNSWIndexEmbeddings() = default;
    explicit HNSWIndexEmbeddings(common::ArrayTypeInfo typeInfo) : info{std::move(typeInfo)} {}

    virtual EmbeddingHandle getEmbedding(common::offset_t offset,
        GetEmbeddingsScanState& scanState) const = 0;
    virtual std::vector<EmbeddingHandle> getEmbeddings(std::span<const common::offset_t> offset,
        GetEmbeddingsScanState& scanState) const = 0;

    common::length_t getDimension() const { return info.getDimension(); }
    uint64_t getNumBytes() const { return info.getNumBytes(); }
    virtual std::unique_ptr<GetEmbeddingsScanState> constructScanState() const = 0;

protected:
    EmbeddingColumnInfo info;
};

class InMemEmbeddings final : public HNSWIndexEmbeddings {
public:
    InMemEmbeddings(transaction::Transaction* transaction, common::ArrayTypeInfo typeInfo,
        common::table_id_t tableID, common::column_id_t columnID);

    EmbeddingHandle getEmbedding(common::offset_t offset,
        GetEmbeddingsScanState& scanState) const override;
    std::vector<EmbeddingHandle> getEmbeddings(std::span<const common::offset_t> offset,
        GetEmbeddingsScanState& scanState) const override;

    std::unique_ptr<GetEmbeddingsScanState> constructScanState() const override;

private:
    storage::CachedColumn* data;
};

class OnDiskEmbeddingScanState final : public GetEmbeddingsScanState {
public:
    OnDiskEmbeddingScanState(const transaction::Transaction* transaction,
        storage::MemoryManager* mm, storage::NodeTable& nodeTable, common::column_id_t columnID,
        common::offset_t embeddingDim);

    void* getEmbeddingPtr(const EmbeddingHandle& handle) override;
    void addEmbedding(const EmbeddingHandle& handle) override;
    void reclaimEmbedding(const EmbeddingHandle& handle) override;

    storage::NodeTableScanState& getScanState() { return *scanState; }
    common::DataChunk& getScanChunk() { return scanChunk; }

    // Points the scan state at (source, nodeGroupIdx) of `nodeTable`. A search under an index walks
    // from neighbour to neighbour across every node group: rebuilding the scan state of a group at
    // each change (NodeTable::initScanState) cost 84 % of the replay of a WAL at open (ticket « un
    // arrêt laisse le catalogue ouvert et l'ouverture rejoue seize minutes »). In a write
    // transaction, or in the replay of the WAL at open (a recovery transaction), the states of the
    // groups already read are kept, each with the fingerprint of its group when it was built (the
    // group itself, its rows, its chunked groups), and taken back only while that fingerprint
    // holds: an append to the group, or another group object at that index, rebuilds it. No
    // checkpoint can replace the chunked groups of a group while a write transaction runs. A
    // read-only transaction keeps one state, rebuilt at each change, as before.
    void moveTo(transaction::Transaction* transaction, storage::NodeTable& nodeTable,
        storage::TableScanSource source, common::node_group_idx_t nodeGroupIdx);

private:
    struct GroupFingerprint {
        const storage::NodeGroup* nodeGroup = nullptr;
        common::row_idx_t numRows = 0;
        common::node_group_idx_t numChunkedGroups = 0;
        bool operator==(const GroupFingerprint&) const = default;
    };
    struct KeptGroupState {
        storage::TableScanSource source;
        common::node_group_idx_t nodeGroupIdx;
        GroupFingerprint fingerprint;
        storage::NodeGroup* nodeGroup;
        std::shared_ptr<storage::NodeGroup> nodeGroupKeepAlive;
        std::unique_ptr<storage::NodeGroupScanState> nodeGroupScanState;
        std::vector<common::column_id_t> columnIDs;
    };
    static GroupFingerprint fingerprintOf(const transaction::Transaction* transaction,
        const storage::NodeTable& nodeTable, storage::TableScanSource source,
        common::node_group_idx_t nodeGroupIdx);
    void keepCurrentState();

    std::unique_ptr<storage::NodeTableScanState> scanState;
    // The fingerprint of the group the scan state points at, and the states kept for the others.
    GroupFingerprint currentFingerprint;
    std::vector<KeptGroupState> keptStates;
    common::DataChunk scanChunk;

    // Used for managing used space in the output list data vector
    std::stack<common::offset_t> usedEmbeddingOffsets;
    std::bitset<common::DEFAULT_VECTOR_CAPACITY> allocatedOffsets;

    common::offset_t embeddingDim;
};

class OnDiskEmbeddings final : public HNSWIndexEmbeddings {
public:
    OnDiskEmbeddings(transaction::Transaction* transaction, storage::MemoryManager* mm,
        common::ArrayTypeInfo typeInfo, storage::NodeTable& nodeTable,
        common::column_id_t columnID);

    EmbeddingHandle getEmbedding(common::offset_t offset,
        GetEmbeddingsScanState& scanState) const override;
    std::vector<EmbeddingHandle> getEmbeddings(std::span<const common::offset_t> offset,
        GetEmbeddingsScanState& scanState) const override;
    std::unique_ptr<GetEmbeddingsScanState> constructScanState() const override;

private:
    transaction::Transaction* transaction;

    storage::MemoryManager* mm;
    storage::NodeTable& nodeTable;
    common::column_id_t columnID;
};

struct NodeWithDistance {
    common::offset_t nodeOffset;
    double_t distance;

    NodeWithDistance()
        : nodeOffset{common::INVALID_OFFSET}, distance{std::numeric_limits<double_t>::max()} {}
    NodeWithDistance(common::offset_t nodeOffset, double_t distance)
        : nodeOffset{nodeOffset}, distance{distance} {}
};

template<typename T, typename ReferenceType>
concept OffsetRangeLookup = requires(T t, common::offset_t offset) {
    { t.at(offset) } -> std::convertible_to<ReferenceType>;
    { t.getInvalidOffset() } -> std::convertible_to<common::offset_t>;
};

/**
 * @brief Utility class that allows iteration using range-based for loops. Instantiations of this
 * class just need to provide a class that performs the lookup based on the current offset
 *
 * @tparam ReferenceType the return type of the lookup
 * @tparam Lookup the class that contains the lookup operation at(offset)
 */
template<typename ReferenceType, OffsetRangeLookup<ReferenceType> Lookup>
struct CompressedOffsetSpan {
    struct Iterator {
        bool operator==(const Iterator& o) const { return !(*this != o); }
        bool operator!=(const Iterator& o) const { return offset != o.offset; }
        ReferenceType operator*() const {
            auto val = lookup.at(offset);
            return val == lookup.getInvalidOffset() ? common::INVALID_OFFSET : val;
        }
        void operator++() { ++offset; }

        const Lookup& lookup;
        common::offset_t offset;
    };

    Iterator begin() const { return Iterator{lookup, startOffset}; }
    Iterator end() const { return Iterator{lookup, endOffset}; }

    const Lookup& lookup;
    common::offset_t startOffset;
    common::offset_t endOffset;
};

struct CompressedOffsetsView {
    virtual ~CompressedOffsetsView() = default;

    virtual common::offset_t getNodeOffsetAtomic(common::offset_t csrOffset) const = 0;
    virtual void setNodeOffsetAtomic(common::offset_t csrOffset, common::offset_t nodeID) = 0;
    common::offset_t at(common::offset_t offset) const { return getNodeOffsetAtomic(offset); };

    // In the current implementation, race conditions can result in dstNode entries being skipped
    // during insertion. Skipped entries will be marked with this value
    virtual common::offset_t getInvalidOffset() const = 0;
};

using compressed_offsets_t = CompressedOffsetSpan<common::offset_t, const CompressedOffsetsView&>;
class CompressedNodeOffsetBuffer {
public:
    CompressedNodeOffsetBuffer(storage::MemoryManager* mm, common::offset_t numNodes,
        common::length_t maxDegree);

    compressed_offsets_t getNeighbors(common::offset_t nodeOffset, common::offset_t maxDegree,
        common::offset_t numNbrs) const;

    // NOLINTNEXTLINE(readability-make-member-function-const): Semantically non-const function.
    void setNodeOffset(common::offset_t csrOffset, common::offset_t nodeOffset) {
        view->setNodeOffsetAtomic(csrOffset, nodeOffset);
    }
    // NOLINTNEXTLINE(readability-make-member-function-const): Semantically non-const function.
    void setNodeOffsetToInvalid(common::offset_t csrOffset) {
        setNodeOffset(csrOffset, view->getInvalidOffset());
    }
    common::offset_t getNodeOffset(common::offset_t csrOffset) const {
        return view->getNodeOffsetAtomic(csrOffset);
    }

private:
    std::unique_ptr<storage::MemoryBuffer> buffer;
    std::unique_ptr<CompressedOffsetsView> view;
};

struct NodeToHNSWGraphOffsetMap {
    explicit NodeToHNSWGraphOffsetMap(common::offset_t numNodesInTable)
        : numNodesInGraph(numNodesInTable), numNodesInTable(numNodesInTable){};
    NodeToHNSWGraphOffsetMap(common::offset_t numNodesInTable,
        const common::NullMask* selectedNodes);

    common::offset_t getNumNodesInGraph() const { return numNodesInGraph; }
    common::offset_t nodeToGraphOffset(common::offset_t nodeOffset, bool exactMatch = true) const;
    common::offset_t graphToNodeOffset(common::offset_t graphOffset) const;
    bool isTrivialMapping() const { return graphToNodeMap == nullptr; }

    common::offset_t numNodesInGraph;
    common::offset_t numNodesInTable;
    std::unique_ptr<common::offset_t[]> graphToNodeMap;
};

class InMemHNSWGraph {
public:
    InMemHNSWGraph(storage::MemoryManager* mm, common::offset_t numNodes,
        common::length_t maxDegree);

    compressed_offsets_t getNeighbors(common::offset_t nodeOffset) const {
        const auto numNbrs = getCSRLength(nodeOffset);
        KU_ASSERT(numNbrs <= maxDegree);
        KU_ASSERT(nodeOffset < numNodes);
        return dstNodes.getNeighbors(nodeOffset, maxDegree, numNbrs);
    }

    common::length_t getMaxDegree() const { return maxDegree; }

    uint16_t getCSRLength(common::offset_t nodeOffset) const {
        KU_ASSERT(nodeOffset < numNodes);
        const auto val = csrLengths[nodeOffset].load();
        KU_ASSERT(val <= maxDegree);
        return val;
    }
    // NOLINTNEXTLINE(readability-make-member-function-const): Semantically non-const function.
    void setCSRLength(common::offset_t nodeOffset, uint16_t length) {
        KU_ASSERT(nodeOffset < numNodes);
        KU_ASSERT(length <= maxDegree);
        csrLengths[nodeOffset].store(length);
    }
    // Note: when the incremented csr length hits maxDegree, this function will block until there is
    // a shrink happening.
    uint16_t incrementCSRLength(common::offset_t nodeOffset) {
        KU_ASSERT(nodeOffset < numNodes);
        while (true) {
            auto val = csrLengths[nodeOffset].load();
            if (val < maxDegree && csrLengths[nodeOffset].compare_exchange_strong(val, val + 1)) {
                return val;
            }
        }
    }
    void setDstNode(common::offset_t csrOffset, common::offset_t dstNode) {
        KU_ASSERT(csrOffset < numNodes * maxDegree);
        dstNodes.setNodeOffset(csrOffset, dstNode);
    }

    void setDstNodeInvalid(common::offset_t csrOffset) {
        dstNodes.setNodeOffsetToInvalid(csrOffset);
    }

private:
    void resetCSRLengthAndDstNodes();

    common::offset_t getDstNode(common::offset_t csrOffset) const {
        return dstNodes.getNodeOffset(csrOffset);
    }

private:
    common::offset_t numNodes;
    std::unique_ptr<storage::MemoryBuffer> csrLengthBuffer;
    std::atomic<uint16_t>* csrLengths;
    CompressedNodeOffsetBuffer dstNodes;
    // Max allowed degree of a node in the graph before shrinking.
    common::length_t maxDegree;
};

} // namespace vector_extension
} // namespace rag3db
