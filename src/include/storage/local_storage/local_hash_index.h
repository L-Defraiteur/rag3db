#pragma once

#include <memory>
#include "common/string_utils.h"
#include "common/type_utils.h"
#include "storage/index/in_mem_hash_index.h"

namespace rag3db {
namespace storage {

// NOTE: This is a dummy base class to hide the templation from LocalHashIndex, while allows casting
// to templated HashIndexLocalStorage. Same for OnDiskHashIndex.
class BaseHashIndexLocalStorage {
public:
    virtual ~BaseHashIndexLocalStorage() = default;
};

enum class HashIndexLocalLookupState : uint8_t { KEY_FOUND, KEY_DELETED, KEY_NOT_EXIST };

// Local storage consists of two in memory indexes. One (localInsertionIndex) is to keep track of
// all newly inserted entries, and the other (localDeletionIndex) is to keep track of newly deleted
// entries (not available in localInsertionIndex). We assume that in a transaction, the insertions
// and deletions are very small, thus they can be kept in memory.
template<typename T>
class HashIndexLocalStorage final : public BaseHashIndexLocalStorage {
public:
    using OwnedType = InMemHashIndex<T>::OwnedType;
    using KeyType = InMemHashIndex<T>::KeyType;

    explicit HashIndexLocalStorage(MemoryManager& memoryManager, OverflowFileHandle* handle)
        : memoryManager{memoryManager}, handle{handle}, localDeletions{} {}
    HashIndexLocalLookupState lookup(KeyType key, common::offset_t& result,
        visible_func isVisible) {
        std::shared_lock sLock{mtx};
        return lookupNoLock(key, result, isVisible);
    }

    // Under the lock the caller already holds (adoptLock): the mutex is not recursive.
    HashIndexLocalLookupState lookupNoLock(KeyType key, common::offset_t& result,
        visible_func isVisible) {
        if (localDeletions.contains(key)) {
            return HashIndexLocalLookupState::KEY_DELETED;
        }
        if (localInsertions && localInsertions->lookup(key, result, isVisible)) {
            return HashIndexLocalLookupState::KEY_FOUND;
        }
        return HashIndexLocalLookupState::KEY_NOT_EXIST;
    }

    void deleteKey(KeyType key) {
        std::unique_lock xLock{mtx};
        if (!localInsertions || !localInsertions->deleteKey(key)) {
            localDeletions.insert(static_cast<OwnedType>(key));
        }
    }

    bool discard(KeyType key) {
        std::unique_lock xLock{mtx};
        return discardNoLock(key);
    }

    // Under the lock the caller already holds (adoptLock).
    bool discardNoLock(KeyType key) { return localInsertions && localInsertions->deleteKey(key); }

    void discardRange(common::offset_t first, common::offset_t count) {
        std::unique_lock xLock{mtx};
        if (localInsertions) {
            localInsertions->discardRange(first, count);
        }
    }

    bool insert(OwnedType&& key, common::offset_t value, visible_func isVisible) {
        std::unique_lock xLock{mtx};
        auto iter = localDeletions.find(key);
        if (iter != localDeletions.end()) {
            localDeletions.erase(iter);
        }
        return insertions().append(std::move(key), value, isVisible);
    }

    void reserveSpaceForAppend(uint32_t numNewEntries) {
        std::unique_lock xLock{mtx};
        reserveSpaceForAppendNoLock(numNewEntries);
    }

    void reserveSpaceForAppendNoLock(uint32_t numNewEntries) {
        insertions().reserveSpaceForAppend(numNewEntries);
    }

    bool append(OwnedType&& key, common::offset_t value, visible_func isVisible) {
        std::unique_lock xLock{mtx};
        return appendNoLock(std::move(key), value, isVisible);
    }

    bool appendNoLock(OwnedType&& key, common::offset_t value, visible_func isVisible) {
        return insertions().append(std::move(key), value, isVisible);
    }

    size_t append(IndexBuffer<OwnedType>& buffer, uint64_t bufferOffset, visible_func isVisible) {
        std::unique_lock xLock{mtx};
        return appendNoLock(buffer, bufferOffset, isVisible);
    }

    size_t appendNoLock(IndexBuffer<OwnedType>& buffer, uint64_t bufferOffset,
        visible_func isVisible) {
        return insertions().append(buffer, bufferOffset, isVisible);
    }

    bool hasUpdates() {
        std::shared_lock sLock{mtx};
        return !((!localInsertions || localInsertions->empty()) && localDeletions.empty());
    }

    int64_t getNetInserts() {
        std::shared_lock sLock{mtx};
        return static_cast<int64_t>(localInsertions ? localInsertions->size() : 0) -
               localDeletions.size();
    }

    void clear() {
        std::unique_lock xLock{mtx};
        // Released, not emptied: an index with no insertion holds no page.
        localInsertions.reset();
        localDeletions.clear();
    }

    void applyLocalChanges(const std::function<void(KeyType)>& deleteOp,
        const std::function<void(const InMemHashIndex<T>&)>& insertOp) {
        std::shared_lock sLock{mtx};
        for (auto& key : localDeletions) {
            deleteOp(key);
        }
        if (localInsertions) {
            insertOp(*localInsertions);
        }
    }

    void reserveInserts(uint64_t newEntries) {
        std::unique_lock xLock{mtx};
        insertions().reserve(newEntries);
    }

    bool tryLock() { return mtx.try_lock(); }
    std::unique_lock<std::shared_mutex> adoptLock() {
        return std::unique_lock{mtx, std::adopt_lock};
    }

private:
    // When the storage type is string, allow the key type to be string_view with a custom hash
    // function
    using hash_function = std::conditional_t<std::is_same_v<OwnedType, std::string>,
        common::StringUtils::string_hash, std::hash<T>>;
    std::shared_mutex mtx;
    // The insertions of this transaction, created on the first one, under the exclusive lock. Each
    // of the 256 sub-indexes of a primary key index allocated a page of slots at construction: 1 MiB
    // per empty node table (ticket 2026-12-02-les-index-de-cle-primaire-reservent-plusieurs-mio-par-
    // table-vide). The read paths, under the shared lock, read no index as an empty one.
    InMemHashIndex<T>& insertions() {
        if (!localInsertions) {
            localInsertions = std::make_unique<InMemHashIndex<T>>(memoryManager, handle);
        }
        return *localInsertions;
    }

    MemoryManager& memoryManager;
    OverflowFileHandle* handle;
    std::unordered_set<OwnedType, hash_function, std::equal_to<>> localDeletions;
    std::unique_ptr<InMemHashIndex<T>> localInsertions;
};

class LocalHashIndex {
public:
    explicit LocalHashIndex(MemoryManager& memoryManager, common::PhysicalTypeID keyDataTypeID,
        OverflowFileHandle* overflowFileHandle)
        : keyDataTypeID{keyDataTypeID} {
        common::TypeUtils::visit(
            keyDataTypeID,
            [&](common::ku_string_t) {
                localIndex = std::make_unique<HashIndexLocalStorage<common::ku_string_t>>(
                    memoryManager, overflowFileHandle);
            },
            [&]<common::HashablePrimitive T>(T) {
                localIndex = std::make_unique<HashIndexLocalStorage<T>>(memoryManager, nullptr);
            },
            [&](auto) { KU_UNREACHABLE; });
    }

    common::offset_t lookup(const common::ValueVector& keyVector, common::sel_t pos,
        visible_func isVisible) {
        common::offset_t result = common::INVALID_OFFSET;
        common::TypeUtils::visit(
            keyDataTypeID,
            [&]<common::IndexHashable T>(
                T) { result = lookup(keyVector.getValue<T>(pos), isVisible); },
            [](auto) { KU_UNREACHABLE; });
        return result;
    }

    common::offset_t lookup(const common::ValueVector& keyVector, visible_func isVisible) {
        KU_ASSERT(keyVector.state->getSelVector().getSelSize() == 1);
        auto pos = keyVector.state->getSelVector().getSelectedPositions()[0];
        return lookup(keyVector, pos, isVisible);
    }

    common::offset_t lookup(const common::ku_string_t key, visible_func isVisible) {
        return lookup(key.getAsStringView(), isVisible);
    }
    template<common::IndexHashable T>
    common::offset_t lookup(T key, visible_func isVisible) {
        common::offset_t result = common::INVALID_OFFSET;
        common::ku_dynamic_cast<HashIndexLocalStorage<HashIndexType<T>>*>(localIndex.get())
            ->lookup(key, result, isVisible);
        return result;
    }

    bool insert(const common::ValueVector& keyVector, common::offset_t startNodeOffset,
        visible_func isVisible) {
        common::length_t numInserted = 0;
        common::TypeUtils::visit(
            keyDataTypeID,
            [&]<common::IndexHashable T>(T) {
                for (auto i = 0u; i < keyVector.state->getSelVector().getSelSize(); i++) {
                    const auto pos = keyVector.state->getSelVector().getSelectedPositions()[i];
                    numInserted +=
                        insert(keyVector.getValue<T>(pos), startNodeOffset + i, isVisible);
                }
            },
            [](auto) { KU_UNREACHABLE; });
        return numInserted == keyVector.state->getSelVector().getSelSize();
    }

    bool insert(const common::ku_string_t key, common::offset_t value, visible_func isVisible) {
        return insert(key.getAsString(), value, isVisible);
    }
    template<common::IndexHashable T>
    bool insert(T key, common::offset_t value, visible_func isVisible) {
        KU_ASSERT(keyDataTypeID == common::TypeUtils::getPhysicalTypeIDForType<T>());
        return common::ku_dynamic_cast<HashIndexLocalStorage<HashIndexType<T>>*>(localIndex.get())
            ->insert(std::move(key), value, isVisible);
    }

    void delete_(const common::ValueVector& keyVector) {
        common::TypeUtils::visit(
            keyDataTypeID,
            [&]<common::IndexHashable T>(T) {
                for (auto i = 0u; i < keyVector.state->getSelVector().getSelSize(); i++) {
                    const auto pos = keyVector.state->getSelVector().getSelectedPositions()[i];
                    delete_(keyVector.getValue<T>(pos));
                }
            },
            [](auto) { KU_UNREACHABLE; });
    }

    void delete_(const common::ku_string_t key) { delete_(key.getAsStringView()); }
    template<common::IndexHashable T>
    void delete_(T key) {
        KU_ASSERT(keyDataTypeID == common::TypeUtils::getPhysicalTypeIDForType<T>());
        common::ku_dynamic_cast<HashIndexLocalStorage<HashIndexType<T>>*>(localIndex.get())
            ->deleteKey(key);
    }

private:
    common::PhysicalTypeID keyDataTypeID;
    std::unique_ptr<BaseHashIndexLocalStorage> localIndex;
};

} // namespace storage
} // namespace rag3db
