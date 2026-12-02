#pragma once

#include <shared_mutex>
#include <unordered_map>

#include "common/types/types.h"
#include "storage/index/hash_index.h"
#include "storage/table/node_group_collection.h"
#include "storage/table/table.h"

namespace rag3db {
namespace evaluator {
class ExpressionEvaluator;
} // namespace evaluator

namespace catalog {
class NodeTableCatalogEntry;
} // namespace catalog

namespace transaction {
class Transaction;
} // namespace transaction

namespace storage {

class LocalNodeTable;

struct RAG3DB_API NodeTableScanState : TableScanState {
    NodeTableScanState(common::ValueVector* nodeIDVector,
        std::vector<common::ValueVector*> outputVectors,
        std::shared_ptr<common::DataChunkState> outChunkState)
        : TableScanState{nodeIDVector, std::move(outputVectors), std::move(outChunkState)} {
        nodeGroupScanState = std::make_unique<NodeGroupScanState>(this->columnIDs.size());
    }

    void setToTable(const transaction::Transaction* transaction, Table* table_,
        std::vector<common::column_id_t> columnIDs_,
        std::vector<ColumnPredicateSet> columnPredicateSets_ = {},
        common::RelDataDirection direction = common::RelDataDirection::INVALID) override;

    bool scanNext(transaction::Transaction* transaction) override;

    NodeGroupScanResult scanNext(transaction::Transaction* transaction,
        common::offset_t startOffset, common::offset_t numNodes);

    // Les numéros de colonnes du balayage, pour le stockage validé. columnIDs les reprend, ou
    // leurs positions dans les groupes locaux quand la source est UNCOMMITTED
    // (NodeTable::initScanState, LocalNodeTable::getLocalColumnIDs).
    std::vector<common::column_id_t> committedColumnIDs;

    // Le balayage par décalages sous un petit masque (page coeur-cpp/12 §10) : la tranche de
    // décalages masqués à relire (ScanNodeTableSharedState::nextMorsel), lue par
    // NodeTable::lookupOffsets. `byOffsets` dit que ce balayage est en ce mode.
    bool byOffsets = false;
    std::vector<common::offset_t> maskedOffsets;
};

// L'état d'écriture d'un index pour une instruction, avec l'identifiant de son exemplaire
// (IndexHolder::getHolderID) et l'index en propriété partagée. La liste des index d'une table peut
// gagner ou perdre une entrée pendant une instruction (le CREATE d'une autre connexion, son
// annulation) : une position n'y désigne plus le même index. L'écrivain lit donc la liste une
// fois, sous son verrou, et ne parcourt ensuite que ses propres états (ticket du CREATE
// concurrent, défaut lié).
template<typename STATE>
struct IndexWriteState {
    uint64_t holderID;
    std::shared_ptr<Index> index;
    std::unique_ptr<STATE> state;
};

// Pour chaque exemplaire d'index (holderID), les positions de ses colonnes parmi les propriétés.
using IndexPropertyPositions = std::unordered_map<uint64_t, std::vector<common::idx_t>>;

// There is a vtable bug related to the Apple clang v15.0.0+. Adding the `FINAL` specifier to
// derived class causes casting failures in Apple platform.
struct RAG3DB_API NodeTableInsertState : TableInsertState {
    common::ValueVector& nodeIDVector;
    const common::ValueVector& pkVector;
    // Les index qui reçoivent la ligne, seulement eux (initInsertState).
    std::vector<IndexWriteState<Index::InsertState>> indexInsertStates;
    // Pour chaque index, les positions de ses colonnes parmi les propriétés : propertyVectors
    // est rangé par position, les index par numéro de colonne (initInsertState).
    IndexPropertyPositions indexPropertyPositions;

    NodeTableInsertState(common::ValueVector& nodeIDVector, const common::ValueVector& pkVector,
        std::vector<common::ValueVector*> propertyVectors)
        : TableInsertState{std::move(propertyVectors)}, nodeIDVector{nodeIDVector},
          pkVector{pkVector} {}

    NodeTableInsertState(const NodeTableInsertState&) = delete;
};

struct RAG3DB_API NodeTableUpdateState : TableUpdateState {
    common::ValueVector& nodeIDVector;
    // Les index à mettre à jour pour cette colonne, seulement eux (initUpdateState).
    std::vector<IndexWriteState<Index::UpdateState>> indexUpdateState;

    NodeTableUpdateState(common::column_id_t columnID, common::ValueVector& nodeIDVector,
        common::ValueVector& propertyVector)
        : TableUpdateState{columnID, propertyVector}, nodeIDVector{nodeIDVector} {}

    NodeTableUpdateState(const NodeTableUpdateState&) = delete;
};

struct RAG3DB_API NodeTableDeleteState : TableDeleteState {
    common::ValueVector& nodeIDVector;
    common::ValueVector& pkVector;
    // Pre-created index delete states, reused across multiple delete_() calls : seulement les
    // index qui reçoivent la suppression (initDeleteStates).
    std::vector<IndexWriteState<Index::DeleteState>> indexDeleteStates;
    bool indexDeleteStatesInitialized = false;

    explicit NodeTableDeleteState(common::ValueVector& nodeIDVector, common::ValueVector& pkVector)
        : nodeIDVector{nodeIDVector}, pkVector{pkVector} {}

    // Comme l'état de mise à jour : clang-cl refuse d'instancier la copie implicite d'un vecteur
    // d'unique_ptr, même jamais appelée.
    NodeTableDeleteState(const NodeTableDeleteState&) = delete;
};

class NodeTable;
struct IndexScanHelper {
    explicit IndexScanHelper(NodeTable* table, Index* index) : table{table}, index(index) {}
    virtual ~IndexScanHelper() = default;

    virtual std::unique_ptr<NodeTableScanState> initScanState(
        const transaction::Transaction* transaction, common::DataChunk& dataChunk);
    virtual bool processScanOutput(main::ClientContext* context, NodeGroupScanResult scanResult,
        const std::vector<common::ValueVector*>& scannedVectors) = 0;

    NodeTable* table;
    Index* index;
};

class NodeTableVersionRecordHandler final : public VersionRecordHandler {
public:
    explicit NodeTableVersionRecordHandler(NodeTable* table);

    void applyFuncToChunkedGroups(version_record_handler_op_t func,
        common::node_group_idx_t nodeGroupIdx, common::row_idx_t startRow,
        common::row_idx_t numRows, common::transaction_t commitTS) const override;
    void rollbackInsert(main::ClientContext* context, common::node_group_idx_t nodeGroupIdx,
        common::row_idx_t startRow, common::row_idx_t numRows) const override;

private:
    NodeTable* table;
};

class StorageManager;

class RAG3DB_API NodeTable final : public Table {
public:
    NodeTable(const StorageManager* storageManager,
        const catalog::NodeTableCatalogEntry* nodeTableEntry, MemoryManager* mm);

    common::row_idx_t getNumTotalRows(const transaction::Transaction* transaction) override;

    // Écrit au journal de la transaction, sous la forme d'une insertion, les lignes de la table
    // dont le décalage est dans [startOffset, endOffset), dans l'ordre de leurs décalages. Pour
    // un chargement en masse, dont les lignes sont écrites hors du journal. Lève si une ligne de
    // la plage n'est pas visible : le rejeu ne retrouverait pas les mêmes décalages.
    void logInsertedRowsToWAL(main::ClientContext* context, common::offset_t startOffset,
        common::offset_t endOffset);

    void initScanState(transaction::Transaction* transaction, TableScanState& scanState,
        bool resetCachedBoundNodeIDs = true) const override;
    void initScanState(transaction::Transaction* transaction, TableScanState& scanState,
        common::table_id_t tableID, common::offset_t startOffset) const;

    bool scanInternal(transaction::Transaction* transaction, TableScanState& scanState) override;
    template<bool lock = true>
    bool lookup(const transaction::Transaction* transaction, const TableScanState& scanState) const;
    // TODO(Guodong): This should be merged together with `lookup`.
    template<bool lock = true>
    bool lookupMultiple(transaction::Transaction* transaction, TableScanState& scanState) const;
    // Relit les lignes de `scanState.maskedOffsets` (un balayage sous un petit masque) dans les
    // vecteurs de sortie, positions 0..n-1 ; la sélection de sortie ne garde que les lignes
    // visibles de la transaction.
    void lookupOffsets(transaction::Transaction* transaction, NodeTableScanState& scanState) const;

    // Return the max node offset during insertions.
    common::offset_t validateUniquenessConstraint(const transaction::Transaction* transaction,
        const common::ValueVector& pkVector) const;
    // Pour chaque index, les positions de ses colonnes parmi les propriétés de tableEntry
    // (NodeTableInsertState::indexPropertyPositions). À poser une fois par instruction.
    IndexPropertyPositions getIndexPropertyPositions(
        const catalog::TableCatalogEntry& tableEntry) const;

    void initInsertState(main::ClientContext* context, TableInsertState& insertState) override;
    void insert(transaction::Transaction* transaction, TableInsertState& insertState) override;
    void initUpdateState(main::ClientContext* context, TableUpdateState& updateState) const;
    void update(transaction::Transaction* transaction, TableUpdateState& updateState) override;
    void initDeleteStates(const transaction::Transaction* transaction,
        TableDeleteState& deleteState);
    bool delete_(transaction::Transaction* transaction, TableDeleteState& deleteState) override;
    void finalizeDelete(transaction::Transaction* transaction, TableDeleteState& deleteState);

    void addColumn(transaction::Transaction* transaction, TableAddColumnState& addColumnState,
        PageAllocator& pageAllocator) override;
    void rollbackAddColumn(main::ClientContext* context) override;
    bool isVisible(const transaction::Transaction* transaction, common::offset_t offset) const;
    bool isVisible(common::transaction_t startTS, common::transaction_t transactionID,
        common::offset_t offset) const;
    // Une mise à jour validée après startTS de cette colonne, à cette ligne : avec deux isVisible,
    // de quoi dire ce qui a changé dans une table entre deux instantanés (le rattrapage d'un index
    // bâti à un instantané, OnDiskHNSWIndex::catchUpCommittedAfter).
    bool wasColumnUpdatedByCommitAfter(common::column_id_t columnID, common::transaction_t startTS,
        common::offset_t offset) const;
    // L'insertion de la ligne est vue de la transaction (validée à son instantané, ou à elle),
    // supprimée ou non.
    bool isInserted(const transaction::Transaction* transaction, common::offset_t offset) const;
    // La ligne vue depuis le dernier état validé : toute ligne validée, quel que soit
    // l'instantané de la transaction, plus les siennes. C'est ce que regarde le contrôle
    // d'unicité d'une clé primaire sous les verrous (marche A3′).
    bool isVisibleToLatestCommit(const transaction::Transaction* transaction,
        common::offset_t offset) const;
    bool isVisibleNoLock(const transaction::Transaction* transaction,
        common::offset_t offset) const;
    // La clé d'une ligne sous la forme que le gestionnaire de verrous reçoit (marches A3′, A4′).
    static std::string lockKeyOf(const common::ValueVector& pkVector, common::sel_t pos);
    // La même, relue dans la colonne de clé pour une ligne validée désignée par son décalage.
    std::string lockKeyOfRow(transaction::Transaction* transaction,
        common::offset_t nodeOffset) const;
    // Marche A4′ : avant de mettre à jour ou de supprimer une ligne validée, sous le mode
    // multi-écrivains, la prendre en exclusif (la clé), en attendant s'il le faut ; puis, si
    // une autre transaction a validé entre-temps une écriture de cette ligne (mise à jour d'une
    // colonne ou suppression, après l'instantané), l'erreur nommée de sérialisation — option A :
    // la transaction reste dans son instantané, l'appelant annule et rejoue.
    void lockRowForWrite(transaction::Transaction* transaction, common::offset_t nodeOffset,
        const std::string& key) const;
    // Marche I1 (le genre « index ») : la table porte un index secondaire chargé (vectoriel).
    // Comptés : les index visibles à la transaction (un index qu'elle a retiré ne compte plus).
    bool hasLoadedSecondaryIndex(const transaction::Transaction* transaction) const;
    // Sous le mode multi-écrivains, tout écrivain d'une table indexée tient l'index de la table
    // en EXCLUSIF de sa première écriture à sa validation : l'index réécrit, pendant la
    // transaction comme au commit, des arêtes validées de ses voisins et des points d'entrée en
    // mémoire sans verrou ni annulation ; un écrivain à la fois. Après l'attente, si la
    // transaction n'a encore rien écrit, son instantané est repris (comme l'annonce de V2) : le
    // second recoud sur le graphe que le premier a validé, et non sur un graphe périmé.
    void lockIndexForWrite(transaction::Transaction* transaction) const;
    // Le CREATE et le DROP d'un index de la table : l'index en EXCLUSIF (les écritures le tiennent
    // en partagé ou en exclusif), puis, si la transaction n'a encore rien écrit, son instantané
    // repris après l'attente. Hors du mode multi-écrivains, rien.
    void lockIndexForDDL(transaction::Transaction* transaction) const;
    // L'extrémité d'une relation que l'on crée : la clé en partagé ; si le nœud a été supprimé
    // par une validation postérieure à l'instantané, l'erreur de sérialisation.
    void throwIfWrittenByAnotherCommitAfterSnapshot(const transaction::Transaction* transaction,
        common::offset_t nodeOffset, const std::string& key) const;
    void throwIfDeletedByAnotherCommitAfterSnapshot(const transaction::Transaction* transaction,
        common::offset_t nodeOffset, const std::string& key) const;

    bool lookupPK(const transaction::Transaction* transaction, common::ValueVector* keyVector,
        uint64_t vectorPos, common::offset_t& result) const;

    // Sous une transaction (hors reprise), le CREATE et le DROP sont versionnés comme une ligne :
    // l'index créé n'est visible que de sa transaction jusqu'à la validation ; l'index retiré
    // reste visible des transactions d'avant jusqu'au point de reprise qui l'efface
    // (reclaimDroppedIndexes) ; une annulation défait l'un et l'autre (enregistrement
    // INDEX_CHANGE du tampon d'annulation). Sans transaction (le rejeu du journal), l'effet est
    // immédiat, comme avant.
    void addIndex(std::unique_ptr<Index> index, transaction::Transaction* transaction = nullptr);
    // Le CREATE concurrent ((A), page 07 de coeur-cpp-tickets). T_A pose un holder NOTED : visible
    // comme tout index créé, refusé aux recherches, jamais écrit ; il n'est en construction que
    // tant que vit le jeton de la requête qui le construit (sinon INCOMPLETE).
    void addNotedIndex(std::unique_ptr<Index> emptyIndex, transaction::Transaction* transaction,
        std::weak_ptr<void> builderToken);
    // T_B : l'index bâti prend la place de l'index vide du holder NOTED, et le holder passe à
    // READY par une transition versionnée (vue de T_B seule jusqu'à sa validation). Lève si le
    // holder n'est pas NOTED pour T_B.
    Index* completeNotedIndex(const std::string& name, std::unique_ptr<Index> built,
        transaction::Transaction* transaction);
    // Au rejeu du journal (INDEX_STATE_RECORD) : l'état posé sans version, si le holder est là.
    void setIndexBuildStateForRecovery(const std::string& name, IndexBuildState state);
    // L'état de construction de l'exemplaire de ce nom visible à la transaction (SHOW_INDEXES).
    std::optional<IndexBuildState> getIndexBuildState(const std::string& name,
        const transaction::Transaction* transaction) const;
    // The rows a search of the index of that name scans outside its graph (SHOW_INDEXES), or
    // nothing for an index not loaded, detached, or without a graph.
    std::optional<uint64_t> getIndexRowsOutsideGraphAtMost(const std::string& name,
        const transaction::Transaction* transaction) const;
    // Les noms des refus d'une recherche sur un index en construction ou à refaire.
    static constexpr const char* INDEX_UNDER_CONSTRUCTION = "is under construction";
    static constexpr const char* INDEX_INCOMPLETE = "is incomplete";
    void dropIndex(const std::string& name, transaction::Transaction* transaction = nullptr);
    void commitIndexChange(uint64_t holderID, IndexChangeKind kind, common::transaction_t commitTS);
    void rollbackIndexChange(uint64_t holderID, IndexChangeKind kind);
    // Au point de reprise (aucun écrivain ouvert ; un lecteur entré pendant l'écriture voit le
    // dernier état validé, sans l'index retiré) : efface les index retirés et validés.
    void reclaimDroppedIndexes();
    // Le nom du refus d'écrire dans une table dont un index n'est pas chargé.
    static constexpr const char* INDEX_NOT_LOADED_FOR_WRITE =
        "is not loaded: load its extension before writing to table";

    common::column_id_t getPKColumnID() const { return pkColumnID; }
    PrimaryKeyIndex* getPKIndex() const {
        // La clé primaire n'est jamais retirée ni recréée : visible de toute transaction.
        const auto index = getIndex(PrimaryKeyIndex::DEFAULT_NAME, nullptr /*transaction*/);
        KU_ASSERT(index.has_value());
        return &index.value()->cast<PrimaryKeyIndex>();
    }
    // Un exemplaire non détaché de ce nom, visible à la transaction, est là, chargé ou non.
    bool hasIndexHolder(const std::string& name, const transaction::Transaction* transaction) const;
    // Charge l'exemplaire non détaché de ce nom s'il ne l'est pas, sous le verrou de la liste.
    // Rend faux s'il n'y en a pas (détaché par le rejeu, ou retiré).
    bool loadIndex(const std::string& name, main::ClientContext* context,
        StorageManager* storageManager);
    // L'exemplaire de ce nom visible à la transaction (isIndexVisible ; sans transaction, tout
    // exemplaire non retiré), pour un appelant qui ne garde pas l'index au-delà de l'appel. Une
    // recherche qui le garde le capture (captureVisibleIndexes).
    std::optional<Index*> getIndex(const std::string& name,
        const transaction::Transaction* transaction) const;
    // La capture d'une recherche, pour tout genre d'index : les exemplaires de ce nom visibles à
    // la transaction, en propriété partagée (ils restent vivants tant que la recherche les tient,
    // même retirés de la table par un DROP concurrent). Deux peuvent coexister jusqu'au point de
    // reprise, l'ancien retiré et le neuf : le genre d'index choisit celui que l'instantané de son
    // catalogue désigne (OnDiskHNSWIndex::captureForQuery). Un exemplaire visible mais pas encore
    // chargé (son extension se charge) se refuse par « is not loaded yet », un refus passager, et
    // non par l'absence de l'index (ticket 2026-10-19-un-chargement-d-extension-a-la-reouverture-
    // se-fait-passer-pour-un-retrait-de-l-index).
    std::vector<std::shared_ptr<Index>> captureVisibleIndexes(const std::string& name,
        const transaction::Transaction* transaction) const;
    std::vector<IndexHolder>& getIndexes() { return indexes; }
    // Visible à la transaction ; sans transaction, tout index non retiré. Publique : la
    // finalisation d'un COPY (NodeBatchInsert) parcourt getIndexes() avec ce même filtre.
    static bool isIndexVisible(const IndexHolder& holder,
        const transaction::Transaction* transaction);

    // Le nombre de numéros de colonnes, trous compris ; hasColumn dit si le numéro est vivant.
    // Le vecteur des colonnes grandit sous un ADD COLUMN pendant que des lecteurs, qui ne prennent
    // pas le verrou de schéma de la table, le lisent : sa structure se lit sous columnsMtx partagé
    // et ne change que sous columnsMtx exclusif. Une Column ne bouge pas quand le vecteur se
    // réalloue, et la référence rendue reste bonne après le verrou rendu (ticket de l'ADD COLUMN
    // qui réalloue les colonnes d'une table sous un lecteur, 18 novembre 2026).
    common::column_id_t getNumColumns() const {
        std::shared_lock lck{columnsMtx};
        return columns.size();
    }
    bool hasColumn(common::column_id_t columnID) const {
        std::shared_lock lck{columnsMtx};
        return columnID < columns.size() && columns[columnID] != nullptr;
    }
    static std::vector<common::LogicalType> getColumnTypesBySlot(
        const catalog::TableCatalogEntry& entry);
    Column& getColumn(common::column_id_t columnID) {
        std::shared_lock lck{columnsMtx};
        KU_ASSERT(columnID < columns.size());
        return *columns[columnID];
    }
    const Column& getColumn(common::column_id_t columnID) const {
        std::shared_lock lck{columnsMtx};
        KU_ASSERT(columnID < columns.size());
        return *columns[columnID];
    }

    std::pair<common::offset_t, common::offset_t> appendToLastNodeGroup(
        transaction::Transaction* transaction, const std::vector<common::column_id_t>& columnIDs,
        InMemChunkedNodeGroup& chunkedGroup, PageAllocator& pageAllocator,
        std::optional<common::offset_t> partialFlushFrom = std::nullopt);

    void commit(main::ClientContext* context, catalog::TableCatalogEntry* tableEntry,
        LocalTable* localTable) override;
    bool checkpoint(main::ClientContext* context, catalog::TableCatalogEntry* tableEntry,
        PageAllocator& pageAllocator) override;
    void rollbackCheckpoint() override;
    void reclaimStorage(PageAllocator& pageAllocator) const override;
    void retireGenerationsBefore(common::transaction_t oldestReaderTS) override;

    void rollbackPKIndexInsert(main::ClientContext* context, common::row_idx_t startRow,
        common::row_idx_t numRows_, common::node_group_idx_t nodeGroupIdx_);
    void rollbackGroupCollectionInsert(common::row_idx_t numRows_);
    // Prévient chaque index chargé que les lignes à partir de ce décalage sont retirées.
    void rollbackIndexInsert(common::offset_t firstRolledBackOffset,
        const transaction::Transaction* transaction);

    common::node_group_idx_t getNumCommittedNodeGroups() const {
        return nodeGroups->getNumNodeGroups();
    }

    common::node_group_idx_t getNumNodeGroups() const { return nodeGroups->getNumNodeGroups(); }
    common::offset_t getNumTuplesInNodeGroup(common::node_group_idx_t nodeGroupIdx) const {
        return nodeGroups->getNodeGroup(nodeGroupIdx)->getNumRows();
    }
    NodeGroup* getNodeGroup(common::node_group_idx_t nodeGroupIdx) const {
        return nodeGroups->getNodeGroup(nodeGroupIdx);
    }
    // The node group a scan from `source` reads at `nodeGroupIdx`: a committed group, or a group of
    // the transaction's local table. Null when there is none. For a reader outside the engine (the
    // vector extension) that keeps scan states per group and checks the group did not change.
    NodeGroup* getScanNodeGroup(const transaction::Transaction* transaction, TableScanSource source,
        common::node_group_idx_t nodeGroupIdx) const;
    NodeGroup* getNodeGroupNoLock(common::node_group_idx_t nodeGroupIdx) const {
        return nodeGroups->getNodeGroupNoLock(nodeGroupIdx);
    }

    TableStats getStats(const transaction::Transaction* transaction) const;
    // NOLINTNEXTLINE(readability-make-member-function-const): Semantically non-const.
    void mergeStats(const std::vector<common::column_id_t>& columnIDs, const TableStats& stats) {
        nodeGroups->mergeStats(columnIDs, stats);
    }
    // CALL analyze : les statistiques rebâties depuis les lignes vivantes remplacent celles de
    // la table, et le point de reprise suivant les écrit.
    void replaceStats(TableStats stats) {
        nodeGroups->replaceStats(std::move(stats));
        setHasChanges();
    }

    void serialize(common::Serializer& serializer) const override;
    void deserialize(main::ClientContext* context, StorageManager* storageManager,
        common::Deserializer& deSer) override;

    // Le numéro de colonne de la clé et ceux des index ne sont pas une vérité gardée : ils se
    // recalculent ici depuis le catalogue (par le nom de la clé, par les propriétés de l'entrée
    // de chaque index), à la renumérotation du point de reprise (vacuumColumnIDs) et à la
    // lecture de la table. Une base écrite avant ce correctif, après un DROP, gardait sur
    // disque des numéros d'index périmés : elle se répare à l'ouverture.
    // Le catalogue est celui de la base de cette table : à la lecture d'une base attachée, ce
    // n'est pas celui du contexte (StorageManager::deserialize le passe).
    void renumberColumns(const catalog::Catalog& catalog,
        const catalog::NodeTableCatalogEntry& tableEntry);

private:
    // Un index dans lequel une écriture peut passer. Un index non chargé ne l'est pas :
    // pendant le rejeu du journal il est détaché (la table reçoit la ligne, l'index sera à
    // rebâtir) ; hors rejeu, l'écriture est refusée par INDEX_NOT_LOADED_FOR_WRITE.
    bool isWritableIndex(IndexHolder& indexHolder, const transaction::Transaction* transaction);
    void addIndexInState(std::unique_ptr<Index> index, transaction::Transaction* transaction,
        IndexBuildState state, std::weak_ptr<void> builderToken);
    void logIndexBuildState(transaction::Transaction* transaction, const std::string& name,
        IndexBuildState state) const;

private:
    void validatePkNotExists(const transaction::Transaction* transaction,
        common::ValueVector* pkVector) const;

    visible_func getVisibleFunc(const transaction::Transaction* transaction) const;
    // La visibilité du contrôle d'unicité de la clé primaire (marche A3′) : sous les verrous,
    // le dernier état validé ; sinon l'instantané. La même à l'insertion et à la validation.
    visible_func getUniquenessVisibleFunc(const transaction::Transaction* transaction) const;
    common::DataChunk constructDataChunkForColumns(
        const std::vector<common::column_id_t>& columnIDs) const;
    void scanIndexColumns(main::ClientContext* context, IndexScanHelper& scanHelper,
        const NodeGroupCollection& nodeGroups_, const LocalNodeTable* localTable = nullptr) const;

private:
    std::vector<std::unique_ptr<Column>> columns;
    mutable std::shared_mutex columnsMtx;
    std::unique_ptr<NodeGroupCollection> nodeGroups;
    common::column_id_t pkColumnID;
    std::vector<IndexHolder> indexes;
    // Garde la liste des index contre un DROP ou un CREATE d'index concurrent (ticket
    // 2026-10-12-une-recherche-vectorielle-pendant-drop-create…) : les recherches la lisent par
    // nom pendant qu'une autre connexion en retire ou en ajoute un. Les écritures, qui la
    // parcourent par getIndexes(), se sérialisent avec le DDL par le verrou INDEX (à venir).
    mutable std::shared_mutex indexesMtx;
    std::optional<Index*> getIndexNoLock(const std::string& name,
        const transaction::Transaction* transaction) const;
    uint64_t nextHolderID = 1;
    NodeTableVersionRecordHandler versionRecordHandler;
};

} // namespace storage
} // namespace rag3db
