# Raw record: regression.log

Original SHA256: `f43ab55b537ade6ba6b7692deb6732ce9ddfa0054ea9b2e850ed3a94dbf79922`. Original length: 10843 bytes.

Copied verbatim from the archived file.

```text
593928a97c66de45436036741c676784daf6ef7c
warning: profiles for the non root package will be ignored, specify profiles at the workspace root:
package:   /home/lucied/git_workspaces/lucivy-session/02-12-2026-lazy-writer-resume/lucivy-fst/Cargo.toml
workspace: /home/lucied/git_workspaces/lucivy-session/02-12-2026-lazy-writer-resume/Cargo.toml
warning: profiles for the non root package will be ignored, specify profiles at the workspace root:
package:   /home/lucied/git_workspaces/lucivy-session/02-12-2026-lazy-writer-resume/lucivy_fts/rust/Cargo.toml
workspace: /home/lucied/git_workspaces/lucivy-session/02-12-2026-lazy-writer-resume/Cargo.toml
   Compiling lucivy-core v4.6.0 (/home/lucied/git_workspaces/lucivy-session/02-12-2026-lazy-writer-resume/lucivy_core)
warning: unused variable: `field_name`
    --> lucivy_core/src/handle.rs:1629:22
     |
1629 |                 for (field_name, offsets) in &by_field {
     |                      ^^^^^^^^^^ help: if this is intentional, prefix it with an underscore: `_field_name`
     |
     = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default

warning: unused variable: `index`
    --> lucivy_core/src/query.rs:1410:22
     |
1410 |         let (schema, index) = make_filter_index();
     |                      ^^^^^ help: if this is intentional, prefix it with an underscore: `_index`

warning: unused variable: `index`
    --> lucivy_core/src/query.rs:1415:22
     |
1415 |         let (schema, index) = make_filter_index();
     |                      ^^^^^ help: if this is intentional, prefix it with an underscore: `_index`

warning: unused variable: `index`
    --> lucivy_core/src/query.rs:1491:22
     |
1491 |         let (schema, index) = make_filter_index();
     |                      ^^^^^ help: if this is intentional, prefix it with an underscore: `_index`

warning: unused variable: `index`
    --> lucivy_core/src/query.rs:1504:22
     |
1504 |         let (schema, index) = make_filter_index();
     |                      ^^^^^ help: if this is intentional, prefix it with an underscore: `_index`

warning: struct `SchemaField` is never constructed
   --> lucivy_core/src/handle.rs:798:12
    |
798 |     struct SchemaField {
    |            ^^^^^^^^^^^
    |
    = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: struct `TestSchemaConfig` is never constructed
   --> lucivy_core/src/handle.rs:811:12
    |
811 |     struct TestSchemaConfig {
    |            ^^^^^^^^^^^^^^^^

warning: `lucivy-core` (lib test) generated 7 warnings (run `cargo fix --lib -p lucivy-core --tests` to apply 5 suggestions)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 4.35s
     Running unittests src/lib.rs (/home/lucied/.cache/rag3weaver-build/target-lucivy-session/debug/deps/lucivy_core-63a5ebbb7cbdd0a6)

running 99 tests
test blob_directory::tests::store_outage_leaves_no_lock_file_and_no_half_written_file ... ok
test blob_directory::tests::test_blob_directory_create_and_search ... ok
test blob_directory::tests::test_blob_directory_create_close_reopen ... ok
test blob_directory::tests::test_blob_directory_multiple_commits ... ok
test blob_directory::tests::test_blob_directory_multiple_indexes_isolated ... ok
test blob_directory::tests::test_blob_directory_search_after_reopen ... ok
test blob_directory::tests::test_blob_directory_survives_cache_cleanup ... ok
test blob_directory::tests::test_blob_directory_worm_semantics ... ok
test bm25_global::tests::test_aggregated_stats_single_shard ... ok
test bm25_global::tests::test_aggregated_stats_two_shards ... ok
test handle::tests::test_all_query_types_v2 ... ok
test handle::tests::test_close_releases_lock ... ok
test handle::tests::test_contains_camel_case_highlight_offsets ... ok
test handle::tests::test_contains_flexible_positions ... ok
test handle::tests::test_contains_neural_networks ... ok
test handle::tests::test_diag_highlight_rag3weaver ... ok
test handle::tests::test_diag_luce_cross_token ... ok
test handle::tests::test_fuzzy_contains ... ok
test handle::tests::test_handle_close_reopen_lock ... ok
test handle::tests::test_handle_close_reopen_with_merges ... ok
test handle::tests::test_handle_reopen_cycles ... ok
test handle::tests::test_starts_with_multi_token_highlights ... ok
test handle::tests::test_stored_fields_retrieval ... ok
test handle::tests::test_string_filter_field_eq ... ok
test query::tests::test_filter_clause_between ... ok
test query::tests::test_filter_clause_between_bad_arity ... ok
test query::tests::test_filter_clause_composite_empty_clauses ... ok
test query::tests::test_filter_clause_composite_missing_clauses ... ok
test query::tests::test_filter_clause_contains ... ok
test query::tests::test_filter_clause_contains_with_fuzzy ... ok
test query::tests::test_filter_clause_eq ... ok
test query::tests::test_filter_clause_f64 ... ok
test query::tests::test_filter_clause_in ... ok
test query::tests::test_filter_clause_in_empty ... ok
test query::tests::test_filter_clause_must_composite ... ok
test query::tests::test_filter_clause_must_not_composite ... ok
test query::tests::test_filter_clause_ne ... ok
test query::tests::test_filter_clause_not_in ... ok
test query::tests::test_filter_clause_not_in_empty ... ok
test query::tests::test_filter_clause_range_ops ... ok
test query::tests::test_filter_clause_should_composite ... ok
test query::tests::test_filter_clause_starts_with ... ok
test query::tests::test_filter_clause_string_eq ... ok
test query::tests::test_filter_clause_unknown_field ... ok
test query::tests::test_filter_clause_unknown_op ... ok
test query::tests::test_json_to_term_f64 ... ok
test query::tests::test_json_to_term_i64 ... ok
test query::tests::test_json_to_term_i64_from_positive ... ok
test query::tests::test_json_to_term_str ... ok
test query::tests::test_json_to_term_type_mismatch ... ok
test query::tests::test_json_to_term_u64 ... ok
test query::tests::test_query_config_boolean ... ok
test query::tests::test_query_config_contains ... ok
test query::tests::test_query_config_contains_hybrid ... ok
test query::tests::test_query_config_contains_regex ... ok
test query::tests::test_query_config_fuzzy ... ok
test query::tests::test_query_config_phrase ... ok
test query::tests::test_query_config_with_filters ... ok
test query::tests::test_regex_escape_all_special ... ok
test query::tests::test_regex_escape_empty ... ok
test query::tests::test_regex_escape_plain ... ok
test query::tests::test_regex_escape_special_chars ... ok
test sharded_handle::tests::a_failed_close_still_stops_its_pools ... ok
test sharded_handle::tests::failed_close_releases_router_and_shards_at_return ... ok
test sharded_handle::tests::successful_close_releases_router_and_shards_at_return ... ok
test sharded_handle::tests::test_blob_shard_storage ... ok
test sharded_handle::tests::test_close_and_reopen ... ok
test sharded_handle::tests::test_commit_under_concurrent_searches_does_not_freeze ... ok
test sharded_handle::tests::test_create_and_search_multi_shard ... ok
test sharded_handle::tests::test_create_and_search_single_shard ... ok
test sharded_handle::tests::test_delete_by_node_id ... ok
test sharded_handle::tests::test_diag_rr_contains_search ... ok
test sharded_handle::tests::test_drop_commits_the_writes_still_queued ... ok
test sharded_handle::tests::test_fuzzy_contains_small_dataset ... ok
test sharded_handle::tests::test_multifield_string_query_bm25 ... ok
test sharded_handle::tests::test_ram_shard_storage ... ok
test sharded_handle::tests::test_search_filtered_prefilter ... ok
test sharded_handle::tests::test_updates_during_commits_keep_their_order ... ok
test sharded_handle::tests::test_writes_to_a_shard_without_writer_are_reported_by_commit ... ok
test snapshot::tests::test_bad_magic ... ok
test snapshot::tests::test_bad_version ... ok
test snapshot::tests::test_empty_files ... ok
test snapshot::tests::test_read_schema_config_from_files ... ok
test snapshot::tests::test_read_schema_config_missing ... ok
test snapshot::tests::test_roundtrip_empty ... ok
test snapshot::tests::test_roundtrip_multi_index ... ok
test snapshot::tests::test_roundtrip_single_index ... ok
test snapshot::tests::test_truncated_after_magic ... ok
test snapshot::tests::test_truncated_header ... ok
test sync::tests::test_export_apply_delta_e2e ... ok
test sync::tests::test_sharded_delta_e2e ... ok
test sync::tests::test_sync_server_with_handle ... ok
test warnings::tests::boolean_recurses_and_dedups ... ok
test warnings::tests::clean_queries_are_silent ... ok
test warnings::tests::fuzzy_half_rewrite ... ok
test warnings::tests::index_legacy_segments ... ok
test warnings::tests::regex_full_scan_and_unbounded ... ok
test warnings::tests::relaxed_separators_are_reported ... ok
test warnings::tests::strict_separators_only_is_a_cost_warning ... ok

test result: ok. 99 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 39.92s

     Running tests/test_tagged_floors.rs (/home/lucied/.cache/rag3weaver-build/target-lucivy-session/debug/deps/test_tagged_floors-70d14ce0c074735b)

running 6 tests
test a_change_committed_outside_a_tagged_commit_belongs_to_the_next_generation ... ok
test a_one_document_tagged_commit_writes_nothing_in_the_other_shards ... ok
test discard_uncommitted_drops_what_was_not_committed ... ok
test every_kept_generation_comes_back_bit_for_bit ... ok
test release_below_keeps_the_floor_of_a_shard_that_did_not_move ... ok
test the_tagged_generations_of_a_directory_are_read_without_opening_it ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.45s

     Running tests/test_tagged_generations.rs (/home/lucied/.cache/rag3weaver-build/target-lucivy-session/debug/deps/test_tagged_generations-9393700498ff16c3)

running 10 tests
test a_commit_keeping_the_generation_changes_the_documents_not_the_generation ... ok
test a_crash_in_the_middle_of_a_revert_is_said ... ok
test a_merge_finished_after_a_tagged_commit_keeps_its_generation ... ok
test an_untagged_index_opens_and_its_first_commit_tagged_tags_it ... ok
test close_keeps_the_generation ... ok
test open_read_only_at_serves_g_without_writing ... ok
test revert_to_brings_back_the_answers_of_g ... ok
test the_bypassing_commits_are_refused_on_a_tagged_index ... ok
test the_dictionary_after_a_revert ... ok
test the_garbage_collector_keeps_every_kept_generation ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 95.82s

     Running tests/test_writer_keeps_its_lock.rs (/home/lucied/.cache/rag3weaver-build/target-lucivy-session/debug/deps/test_writer_keeps_its_lock-a37f270f5765e236)

running 1 test
test a_revert_keeps_the_writer_lock_a_forked_child_still_holds ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.23s

```
