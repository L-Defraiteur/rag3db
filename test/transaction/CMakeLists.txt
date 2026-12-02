add_rag3db_test(current_time_test current_time_test.cpp)

# Also tested for coverage in connection_test.cpp
# but full testing requires some private APIs
add_rag3db_test(transaction_test transaction_test.cpp checkpoint_test.cpp wal_test.cpp key_mask_join_test.cpp
        read_only_open_test.cpp failed_transaction_test.cpp power_cut_test.cpp half_applied_commit_test.cpp statement_failure_test.cpp local_offset_remap_test.cpp
        readers_during_delete_test.cpp vector_search_during_insert_test.cpp
        vector_index_wal_replay_test.cpp vector_index_crash_reopen_test.cpp uncommitted_rels_scan_test.cpp
        vector_index_after_failed_copy_test.cpp checkpoint_after_failed_copy_test.cpp
        rolled_back_copies_test.cpp double_open_test.cpp lock_manager_test.cpp
        insert_lock_test.cpp
        vector_index_diagnostics_test.cpp
        quarantine_open_transactions_test.cpp
        vector_index_cached_column_test.cpp
        journaled_copy_test.cpp
        vector_update_in_one_transaction_test.cpp rel_checkpoint_untouched_regions_test.cpp
        hnsw_commit_scan_state_test.cpp
        rel_string_property_checkpoint_test.cpp vector_index_rollback_test.cpp
        table_analyze_test.cpp ignore_errors_duplicate_key_test.cpp extension_build_id_test.cpp
        blob_checkpoint_test.cpp duplicate_key_journal_test.cpp wal_reader_test.cpp second_writer_process_test.cpp
        threads_by_cardinality_test.cpp csr_dead_rows_test.cpp file_lock_registry_test.cpp
        add_column_rollback_test.cpp refused_begin_test.cpp rollback_under_readers_test.cpp
        copy_after_drop_vector_index_test.cpp copy_rollback_persistent_rels_test.cpp
        copy_null_strings_test.cpp macro_special_names_test.cpp apostrophe_names_test.cpp eviction_queue_resident_test.cpp pk_index_resident_test.cpp
        storage_format_version_test.cpp stable_column_ids_test.cpp
        checkpoint_new_segment_test.cpp checkpoint_under_readers_test.cpp checkpoint_open_reader_test.cpp projected_graph_read_only_test.cpp
        refused_copy_same_session_test.cpp data_file_extent_test.cpp rolled_back_insert_reopen_test.cpp commit_local_tables_test.cpp pk_lookup_under_checkpoint_test.cpp alter_waits_for_writers_test.cpp refused_commit_rel_directions_test.cpp read_during_open_batch_test.cpp refused_commit_rollback_test.cpp add_column_refused_midway_test.cpp update_memory_test.cpp dropped_column_under_open_reader_test.cpp drop_waits_for_readers_test.cpp lock_tables_test.cpp copy_first_line_wins_test.cpp backtick_name_round_trip_test.cpp)

add_subdirectory(concurrence)

add_rag3db_test(dictionary_append_exception_test dictionary_append_exception_test.cpp)
add_dependencies(dictionary_append_exception_test rag3db_build_id)
target_include_directories(dictionary_append_exception_test PRIVATE ${PROJECT_BINARY_DIR}/src/include)
add_rag3db_test(rel_commit_row_lookup_test rel_commit_row_lookup_test.cpp)
