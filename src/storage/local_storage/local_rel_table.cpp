#include "storage/local_storage/local_rel_table.h"

#include <algorithm>
#include <numeric>

#include "common/data_chunk/data_chunk_state.h"
#include "common/enums/rel_direction.h"
#include "common/exception/runtime.h"
#include "common/string_format.h"
#include "common/system_config.h"
#include "common/test_hooks.h"
#include "storage/table/rel_table.h"
#include "storage/wal/local_wal.h"
#include "transaction/transaction.h"

using namespace rag3db::common;
using namespace rag3db::transaction;

namespace rag3db {
namespace storage {

static std::vector<LogicalType> getTypesForLocalRelTable(const catalog::TableCatalogEntry& table) {
    std::vector<LogicalType> types;
    types.reserve(table.getNumProperties() + 2);
    // Pre-append src and dst node ID columns.
    types.push_back(LogicalType::INTERNAL_ID());
    types.push_back(LogicalType::INTERNAL_ID());
    for (auto& property : table.getProperties()) {
        types.push_back(property.getType().copy());
    }
    return types;
}

LocalRelTable::LocalRelTable(const catalog::TableCatalogEntry* tableEntry, const Table& table,
    MemoryManager& mm)
    : LocalTable{table} {
    localNodeGroup = std::make_unique<NodeGroup>(mm, 0, false,
        getTypesForLocalRelTable(*tableEntry), INVALID_ROW_IDX);
    positionOfColumn.resize(tableEntry->getNumColumnSlots(), INVALID_IDX);
    for (auto columnID = 0u; columnID < positionOfColumn.size(); columnID++) {
        positionOfColumn[columnID] = tableEntry->getPropertyPosition(columnID);
    }
    const auto& relTable = table.cast<RelTable>();
    for (auto relDirection : relTable.getStorageDirections()) {
        directedIndices.emplace_back(relDirection);
    }
}

bool LocalRelTable::insert(Transaction*, TableInsertState& state) {
    const auto& insertState = state.cast<RelTableInsertState>();

    std::vector<row_idx_vec_t*> rowIndicesToInsertTo;
    for (auto& directedIndex : directedIndices) {
        const auto& nodeIDVector = insertState.getBoundNodeIDVector(directedIndex.direction);
        KU_ASSERT(nodeIDVector.state->getSelVector().getSelSize() == 1);
        auto nodePos = nodeIDVector.state->getSelVector()[0];
        if (nodeIDVector.isNull(nodePos)) {
            return false;
        }
        auto nodeOffset = nodeIDVector.readNodeOffset(nodePos);
        rowIndicesToInsertTo.push_back(&directedIndex.index[nodeOffset]);
    }

    const auto numRowsInLocalTable = localNodeGroup->getNumRows();
    const auto relOffset = StorageConstants::MAX_NUM_ROWS_IN_TABLE + numRowsInLocalTable;
    const auto relIDVector = insertState.propertyVectors[0];
    KU_ASSERT(relIDVector->dataType.getPhysicalType() == PhysicalTypeID::INTERNAL_ID);
    const auto relIDPos = relIDVector->state->getSelVector()[0];
    relIDVector->setValue<internalID_t>(relIDPos, internalID_t{relOffset, table.getTableID()});
    relIDVector->setNull(relIDPos, false);
    std::vector<ValueVector*> insertVectors;
    insertVectors.push_back(&insertState.srcNodeIDVector);
    insertVectors.push_back(&insertState.dstNodeIDVector);
    for (auto i = 0u; i < insertState.propertyVectors.size(); i++) {
        insertVectors.push_back(insertState.propertyVectors[i]);
    }
    const auto numRowsToAppend = insertState.srcNodeIDVector.state->getSelVector().getSelSize();
    localNodeGroup->append(&DUMMY_TRANSACTION, insertVectors, 0, numRowsToAppend);

    for (auto* rowIndexToInsertTo : rowIndicesToInsertTo) {
        rowIndexToInsertTo->push_back(numRowsInLocalTable);
    }

    return true;
}

bool LocalRelTable::update(Transaction* transaction, TableUpdateState& state) {
    KU_ASSERT(transaction->isDummy());
    const auto& updateState = state.cast<RelTableUpdateState>();

    std::vector<row_idx_vec_t*> rowIndicesToUpdate;
    for (auto& directedIndex : directedIndices) {
        const auto& nodeIDVector = updateState.getBoundNodeIDVector(directedIndex.direction);
        KU_ASSERT(nodeIDVector.state->getSelVector().getSelSize() == 1);
        auto nodePos = nodeIDVector.state->getSelVector()[0];
        if (nodeIDVector.isNull(nodePos)) {
            return false;
        }
        auto nodeOffset = nodeIDVector.readNodeOffset(nodePos);
        rowIndicesToUpdate.push_back(&directedIndex.index[nodeOffset]);
    }

    const auto relIDPos = updateState.relIDVector.state->getSelVector()[0];
    if (updateState.relIDVector.isNull(relIDPos)) {
        return false;
    }
    const auto relOffset = updateState.relIDVector.readNodeOffset(relIDPos);
    const auto matchedRow = findMatchingRow(transaction, rowIndicesToUpdate, relOffset);
    if (matchedRow == INVALID_ROW_IDX) {
        return false;
    }
    KU_ASSERT(updateState.columnID != NBR_ID_COLUMN_ID);
    localNodeGroup->update(transaction, matchedRow,
        rewriteLocalColumnID(RelDataDirection::FWD /* This is a dummy direction */,
            updateState.columnID),
        updateState.propertyVector);
    return true;
}

bool LocalRelTable::delete_(Transaction* transaction, TableDeleteState& state) {
    const auto& deleteState = state.cast<RelTableDeleteState>();

    std::vector<row_idx_vec_t*> rowIndicesToDeleteFrom;
    // Bounds first, references after: a single-direction rel table (the HNSW
    // layer tables) has no reverse index, and `directedIndices[reverseIdx]`
    // was taken out of bounds before the check (aborts under
    // _GLIBCXX_ASSERTIONS, undefined behaviour otherwise).
    std::vector<std::pair<DirectedCSRIndex&, ValueVector&>> directedIndicesAndNodeIDVectors;
    auto directedIndexPos =
        RelDirectionUtils::relDirectionToKeyIdx(deleteState.detachDeleteDirection);
    if (directedIndexPos < directedIndices.size()) {
        directedIndicesAndNodeIDVectors.emplace_back(directedIndices[directedIndexPos],
            deleteState.srcNodeIDVector);
    }
    auto reverseDirectedIndexPos = RelDirectionUtils::relDirectionToKeyIdx(
        RelDirectionUtils::getOppositeDirection(deleteState.detachDeleteDirection));
    if (reverseDirectedIndexPos < directedIndices.size()) {
        directedIndicesAndNodeIDVectors.emplace_back(directedIndices[reverseDirectedIndexPos],
            deleteState.dstNodeIDVector);
    }
    for (auto& [csrIndex, nodeIDVector] : directedIndicesAndNodeIDVectors) {
        KU_ASSERT(nodeIDVector.state->getSelVector().getSelSize() == 1);
        auto nodePos = nodeIDVector.state->getSelVector()[0];
        if (nodeIDVector.isNull(nodePos)) {
            return false;
        }
        auto nodeOffset = nodeIDVector.readNodeOffset(nodePos);
        KU_ASSERT(csrIndex.index.contains(nodeOffset));
        rowIndicesToDeleteFrom.push_back(&csrIndex.index[nodeOffset]);
    }

    const auto relIDPos = deleteState.relIDVector.state->getSelVector()[0];
    if (deleteState.relIDVector.isNull(relIDPos)) {
        return false;
    }
    const auto relOffset = deleteState.relIDVector.readNodeOffset(relIDPos);
    const auto matchedRow = findMatchingRow(transaction, rowIndicesToDeleteFrom, relOffset);
    if (matchedRow == INVALID_ROW_IDX) {
        return false;
    }

    for (auto* rowIndexToDeleteFrom : rowIndicesToDeleteFrom) {
        std::erase(*rowIndexToDeleteFrom, matchedRow);
    }
    return true;
}

bool LocalRelTable::addColumn(TableAddColumnState& addColumnState) {
    localNodeGroup->addColumn(addColumnState, nullptr /* FileHandle */,
        nullptr /* newColumnStats */);
    // La nouvelle propriété prend le numéro de colonne suivant (RelTable::addColumn appelle la
    // table locale avant d'ajouter la colonne au stockage), et la dernière position ici, après
    // les deux colonnes de nœuds.
    // Le numéro de la colonne ajoutée est le prochain numéro attribué (RelTable::addColumn appelle
    // la table locale avant d'ajouter la colonne au stockage : c'est son nombre de numéros), pas
    // la fin de ce vecteur (plus court quand la dernière propriété a été supprimée).
    const auto columnID = table.cast<RelTable>().getNumColumns();
    if (positionOfColumn.size() <= columnID) {
        positionOfColumn.resize(columnID + 1, INVALID_IDX);
    }
    positionOfColumn[columnID] = localNodeGroup->getDataTypes().size() - 1 - 2;
    return true;
}

static bool remapNodeOffset(table_id_t tableID, offset_t& offset,
    const local_node_offset_map_t& offsetMap) {
    const auto mapping = offsetMap.find(tableID);
    if (mapping == offsetMap.end()) {
        return false;
    }
    const auto& [oldStartOffset, newStartOffset, numRows] = mapping->second;
    if (offset < oldStartOffset || offset >= oldStartOffset + numRows) {
        return false;
    }
    if (oldStartOffset == newStartOffset) {
        return false;
    }
    offset = newStartOffset + (offset - oldStartOffset);
    return true;
}

static bool remapNodeIDColumn(NodeGroup& nodeGroup, column_id_t columnID, table_id_t tableID,
    const local_node_offset_map_t& offsetMap, row_idx_t numRows) {
    auto remapped = false;
    row_idx_t numRowsSeen = 0;
    for (auto chunkedGroupIdx = 0u;
        chunkedGroupIdx < nodeGroup.getNumChunkedGroups() && numRowsSeen < numRows;
        chunkedGroupIdx++) {
        auto* chunkedGroup = nodeGroup.getChunkedNodeGroup(chunkedGroupIdx);
        auto& nodeIDChunk = chunkedGroup->getColumnChunk(columnID);
        for (auto rowIdx = 0u; rowIdx < chunkedGroup->getNumRows() && numRowsSeen < numRows;
            rowIdx++, numRowsSeen++) {
            auto offset = nodeIDChunk.getValue<offset_t>(rowIdx);
            if (remapNodeOffset(tableID, offset, offsetMap)) {
                nodeIDChunk.setValue<offset_t>(offset, rowIdx);
                remapped = true;
            }
        }
    }
    return remapped;
}

void LocalRelTable::remapNodeOffsets(const local_node_offset_map_t& offsetMap, row_idx_t numRows) {
    if (offsetMap.empty() || isEmpty() || numRows == 0) {
        return;
    }
    const auto& relTable = table.cast<RelTable>();
    const auto remappedSrc = remapNodeIDColumn(*localNodeGroup, LOCAL_BOUND_NODE_ID_COLUMN_ID,
        relTable.getFromNodeTableID(), offsetMap, numRows);
    const auto remappedDst = remapNodeIDColumn(*localNodeGroup, LOCAL_NBR_NODE_ID_COLUMN_ID,
        relTable.getToNodeTableID(), offsetMap, numRows);
    if (!remappedSrc && !remappedDst) {
        return;
    }
    // The indexes are keyed by the bound node offset: rebuild them from the rewritten columns.
    const auto rowsToIndex = getActiveRows();
    for (auto& index : directedIndices) {
        index.clear();
    }
    for (const auto relRowIdx : rowsToIndex) {
        const auto [chunkedGroup, rowIdxInGroup] = getChunkedGroupAndRow(relRowIdx);
        const auto srcNodeOffset = chunkedGroup->getColumnChunk(LOCAL_BOUND_NODE_ID_COLUMN_ID)
                                       .getValue<offset_t>(rowIdxInGroup);
        const auto dstNodeOffset = chunkedGroup->getColumnChunk(LOCAL_NBR_NODE_ID_COLUMN_ID)
                                       .getValue<offset_t>(rowIdxInGroup);
        for (auto& index : directedIndices) {
            const auto boundNodeOffset =
                index.direction == RelDataDirection::FWD ? srcNodeOffset : dstNodeOffset;
            index.index[boundNodeOffset].push_back(relRowIdx);
        }
    }
}

row_idx_vec_t LocalRelTable::getActiveRows() const {
    row_idx_vec_t rows;
    for (const auto& [_, rowIndices] : directedIndices[0].index) {
        rows.insert(rows.end(), rowIndices.begin(), rowIndices.end());
    }
    std::sort(rows.begin(), rows.end());
    return rows;
}

std::pair<ChunkedNodeGroup*, row_idx_t> LocalRelTable::getChunkedGroupAndRow(
    row_idx_t rowIdx) const {
    // The local node group is only appended to: its chunked groups are full but the last, and the
    // row is found by its index, not by walking the groups from the first one for each row
    // (quadratic in the rows of the transaction, at its commit and at the replay of its WAL).
    const auto chunkedGroupAndRow = localNodeGroup->findChunkedGroupAndRow(rowIdx);
    KU_ASSERT(chunkedGroupAndRow.first != nullptr &&
              chunkedGroupAndRow.second < chunkedGroupAndRow.first->getNumRows());
    return chunkedGroupAndRow;
}

void LocalRelTable::logInsertionsToWAL(LocalWAL& wal, MemoryManager& mm) const {
    const auto rowsToLog = getActiveRows();
    for (size_t batchStart = 0; batchStart < rowsToLog.size();
        batchStart += DEFAULT_VECTOR_CAPACITY) {
        const auto numRows =
            std::min<row_idx_t>(DEFAULT_VECTOR_CAPACITY, rowsToLog.size() - batchStart);
        auto state = std::make_shared<DataChunkState>();
        state->getSelVectorUnsafe().setToUnfiltered(numRows);
        std::vector<std::pair<const ChunkedNodeGroup*, row_idx_t>> rows;
        rows.reserve(numRows);
        for (auto rowIdx = 0u; rowIdx < numRows; rowIdx++) {
            rows.push_back(getChunkedGroupAndRow(rowsToLog[batchStart + rowIdx]));
        }
        std::vector<std::unique_ptr<ValueVector>> ownedVectors;
        std::vector<ValueVector*> vectors;
        ownedVectors.reserve(localNodeGroup->getDataTypes().size());
        vectors.reserve(localNodeGroup->getDataTypes().size());
        for (auto columnID = 0u; columnID < localNodeGroup->getDataTypes().size(); columnID++) {
            auto vector = std::make_unique<ValueVector>(
                localNodeGroup->getDataTypes()[columnID].copy(), &mm, state);
            for (auto rowIdx = 0u; rowIdx < numRows; rowIdx++) {
                const auto [chunkedGroup, rowIdxInGroup] = rows[rowIdx];
                ChunkState chunkState;
                chunkedGroup->getColumnChunk(columnID).lookup(&DUMMY_TRANSACTION, chunkState,
                    rowIdxInGroup, *vector, rowIdx);
            }
            vectors.push_back(vector.get());
            ownedVectors.push_back(std::move(vector));
        }
        wal.logTableInsertion(table.getTableID(), TableType::REL, numRows, vectors);
    }
}

bool LocalRelTable::checkIfNodeHasRels(ValueVector* srcNodeIDVector,
    RelDataDirection direction) const {
    KU_ASSERT(srcNodeIDVector->state->isFlat());
    const auto nodeIDPos = srcNodeIDVector->state->getSelVector()[0];
    const auto nodeOffset = srcNodeIDVector->getValue<nodeID_t>(nodeIDPos).offset;
    const auto& directedIndex =
        directedIndices[RelDirectionUtils::relDirectionToKeyIdx(direction)].index;
    return (directedIndex.contains(nodeOffset) && !directedIndex.at(nodeOffset).empty());
}

void LocalRelTable::initializeScan(TableScanState& state) {
    auto& relScanState = state.cast<RelTableScanState>();
    KU_ASSERT(relScanState.source == TableScanSource::UNCOMMITTED);
    KU_ASSERT(relScanState.localTableScanState);
    auto& localScanState = *relScanState.localTableScanState;
    localScanState.rowIndices.clear();
    localScanState.nextRowToScan = 0;
}

std::vector<column_id_t> LocalRelTable::rewriteLocalColumnIDs(RelDataDirection direction,
    const std::vector<column_id_t>& columnIDs) const {
    std::vector<column_id_t> localColumnIDs;
    localColumnIDs.reserve(columnIDs.size());
    for (auto i = 0u; i < columnIDs.size(); i++) {
        const auto columnID = columnIDs[i];
        localColumnIDs.push_back(rewriteLocalColumnID(direction, columnID));
    }
    return localColumnIDs;
}

column_id_t LocalRelTable::rewriteLocalColumnID(RelDataDirection direction,
    column_id_t columnID) const {
    if (columnID == NBR_ID_COLUMN_ID) {
        return direction == RelDataDirection::FWD ? LOCAL_NBR_NODE_ID_COLUMN_ID :
                                                    LOCAL_BOUND_NODE_ID_COLUMN_ID;
    }
    if (columnID == INVALID_COLUMN_ID || columnID == ROW_IDX_COLUMN_ID) {
        return columnID;
    }
    if (columnID >= positionOfColumn.size() || positionOfColumn[columnID] == INVALID_IDX)
        [[unlikely]] {
        throw RuntimeException(stringFormat("Column {} of table {} has no place in the relations "
                                            "this transaction holds for it.",
            columnID, table.getTableName()));
    }
    // Après les deux colonnes de nœuds.
    return positionOfColumn[columnID] + 2;
}

std::vector<column_id_t> LocalRelTable::getCommittedPropertyColumnIDs() const {
    std::vector<column_id_t> columnIDs(localNodeGroup->getDataTypes().size() - 2,
        INVALID_COLUMN_ID);
    for (auto columnID = 0u; columnID < positionOfColumn.size(); columnID++) {
        if (const auto position = positionOfColumn[columnID]; position != INVALID_IDX) {
            columnIDs[position] = columnID;
        }
    }
    return columnIDs;
}

bool LocalRelTable::scan(const Transaction* transaction, TableScanState& state) const {
    auto& relScanState = state.cast<RelTableScanState>();
    KU_ASSERT(relScanState.localTableScanState);
    auto& localScanState = *relScanState.localTableScanState;
    while (true) {
        if (relScanState.currBoundNodeIdx >= relScanState.cachedBoundNodeSelVector.getSelSize()) {
            return false;
        }
        const auto boundNodePos =
            relScanState.cachedBoundNodeSelVector[relScanState.currBoundNodeIdx];
        const auto boundNodeOffset = relScanState.nodeIDVector->readNodeOffset(boundNodePos);
        auto& localCSRIndex =
            directedIndices[RelDirectionUtils::relDirectionToKeyIdx(relScanState.direction)].index;
        if (localScanState.rowIndices.empty() && localCSRIndex.contains(boundNodeOffset)) {
            localScanState.rowIndices = localCSRIndex.at(boundNodeOffset);
            localScanState.nextRowToScan = 0;
            KU_ASSERT(
                std::is_sorted(localScanState.rowIndices.begin(), localScanState.rowIndices.end()));
        }
        KU_ASSERT(localScanState.rowIndices.size() >= localScanState.nextRowToScan);
        const auto numToScan =
            std::min(localScanState.rowIndices.size() - localScanState.nextRowToScan,
                DEFAULT_VECTOR_CAPACITY);
        if (numToScan == 0) {
            relScanState.currBoundNodeIdx++;
            localScanState.nextRowToScan = 0;
            localScanState.rowIndices.clear();
            continue;
        }
        for (auto i = 0u; i < numToScan; i++) {
            localScanState.rowIdxVector->setValue<row_idx_t>(i,
                localScanState.rowIndices[localScanState.nextRowToScan + i]);
        }
        // Les positions 0 à numToScan - 1, dites explicitement. Le vecteur de sélection est
        // celui de la sortie, partagé avec le balayage des relations validées : celui-ci
        // peut l'avoir laissé filtré (des relations validées supprimées par cette même
        // transaction), et n'en changer que la taille ferait écrire chaque relation locale à
        // une position périmée — le lecteur recevait alors le même voisin répété.
        localScanState.rowIdxVector->state->getSelVectorUnsafe().setToUnfiltered(numToScan);
        [[maybe_unused]] auto lookupRes =
            localNodeGroup->lookupMultiple(transaction, localScanState);
        localScanState.nextRowToScan += numToScan;
        relScanState.setNodeIDVectorToFlat(
            relScanState.cachedBoundNodeSelVector[relScanState.currBoundNodeIdx]);
        return true;
    }
}

static std::unique_ptr<RelTableScanState> setupLocalTableScanState(DataChunk& scanChunk,
    std::span<row_idx_t> intersectRows) {
    const std::vector columnIDs{LOCAL_REL_ID_COLUMN_ID};
    auto scanState = std::make_unique<RelTableScanState>(nullptr,
        std::vector{&scanChunk.getValueVectorMutable(0)}, scanChunk.state);
    scanState->columnIDs = columnIDs;
    scanState->nodeGroupScanState->chunkStates.resize(columnIDs.size());
    scanChunk.state->getSelVectorUnsafe().setSelSize(intersectRows.size());
    for (uint64_t i = 0; i < intersectRows.size(); i++) {
        scanState->rowIdxVector->setValue<row_idx_t>(i, intersectRows[i]);
    }
    return scanState;
}

row_idx_t LocalRelTable::findMatchingRow(const Transaction* transaction,
    const std::vector<row_idx_vec_t*>& rowIndicesToCheck, offset_t relOffset) const {
    for (auto* rowIndex : rowIndicesToCheck) {
        std::sort(rowIndex->begin(), rowIndex->end());
    }
    std::vector<row_idx_t> intersectRows =
        std::accumulate(rowIndicesToCheck.begin(), rowIndicesToCheck.end(), *rowIndicesToCheck[0],
            [](row_idx_vec_t curIntersection, row_idx_vec_t* rowIndex) -> row_idx_vec_t {
                row_idx_vec_t ret;
                std::set_intersection(curIntersection.begin(), curIntersection.end(),
                    rowIndex->begin(), rowIndex->end(), std::back_inserter(ret));
                return ret;
            });
    // Loop over relID column chunks to find the relID.
    const auto numVectorsToScan =
        ceilDiv(static_cast<uint64_t>(intersectRows.size()), DEFAULT_VECTOR_CAPACITY);
    for (uint64_t vectorIdx = 0; vectorIdx < numVectorsToScan; ++vectorIdx) {
        DataChunk scanChunk(1);
        scanChunk.insert(0, std::make_shared<ValueVector>(LogicalType::INTERNAL_ID()));

        const uint64_t startRowToScan = vectorIdx * DEFAULT_VECTOR_CAPACITY;
        const auto endRowToScan = std::min(startRowToScan + DEFAULT_VECTOR_CAPACITY,
            static_cast<uint64_t>(intersectRows.size()));
        std::span currentRowsToCheck{intersectRows.begin() + startRowToScan,
            intersectRows.begin() + endRowToScan};
        const auto scanState = setupLocalTableScanState(scanChunk, currentRowsToCheck);

        [[maybe_unused]] auto lookupRes = localNodeGroup->lookupMultiple(transaction, *scanState);
        const auto scannedRelIDVector = scanState->outputVectors[0];
        KU_ASSERT(
            scannedRelIDVector->state->getSelVector().getSelSize() == currentRowsToCheck.size());
        for (auto i = 0u; i < currentRowsToCheck.size(); i++) {
            if (scannedRelIDVector->getValue<internalID_t>(i).offset == relOffset) {
                return currentRowsToCheck[i];
            }
        }
    }
    return INVALID_ROW_IDX;
}

} // namespace storage
} // namespace rag3db
