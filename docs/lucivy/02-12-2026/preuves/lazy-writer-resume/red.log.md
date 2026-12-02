# Raw record: red.log

Original SHA256: `f71a741e615444509e86f1a212cb069ecf9b954941da79905bfdf532959741a8`. Original length: 3441 bytes.

Copied verbatim from the archived file; the fence is documentation only.

```text
d03a99694b777edc139d479ebb11549b481fb4d0
warning: profiles for the non root package will be ignored, specify profiles at the workspace root:
package:   /home/lucied/git_workspaces/lucivy-session/02-12-2026-lazy-writer-resume/lucivy-fst/Cargo.toml
workspace: /home/lucied/git_workspaces/lucivy-session/02-12-2026-lazy-writer-resume/Cargo.toml
warning: profiles for the non root package will be ignored, specify profiles at the workspace root:
package:   /home/lucied/git_workspaces/lucivy-session/02-12-2026-lazy-writer-resume/lucivy_fts/rust/Cargo.toml
workspace: /home/lucied/git_workspaces/lucivy-session/02-12-2026-lazy-writer-resume/Cargo.toml
   Compiling ld-ownedbytes v0.27.0 (/home/lucied/git_workspaces/lucivy-session/02-12-2026-lazy-writer-resume/ownedbytes)
   Compiling ld-lucivy-bitpacker v0.27.0 (/home/lucied/git_workspaces/lucivy-session/02-12-2026-lazy-writer-resume/bitpacker)
   Compiling lucivy-fst v0.1.1 (/home/lucied/git_workspaces/lucivy-session/02-12-2026-lazy-writer-resume/lucivy-fst)
   Compiling ld-lucivy-query-grammar v0.27.0 (/home/lucied/git_workspaces/lucivy-session/02-12-2026-lazy-writer-resume/query-grammar)
   Compiling ld-lucivy-common v0.27.0 (/home/lucied/git_workspaces/lucivy-session/02-12-2026-lazy-writer-resume/common)
   Compiling luciole v4.6.0 (/home/lucied/git_workspaces/lucivy-session/02-12-2026-lazy-writer-resume/luciole)
   Compiling ld-lucivy-stacker v0.27.0 (/home/lucied/git_workspaces/lucivy-session/02-12-2026-lazy-writer-resume/stacker)
   Compiling ld-lucivy-sstable v0.27.0 (/home/lucied/git_workspaces/lucivy-session/02-12-2026-lazy-writer-resume/sstable)
   Compiling ld-lucivy-tokenizer-api v0.27.0 (/home/lucied/git_workspaces/lucivy-session/02-12-2026-lazy-writer-resume/tokenizer-api)
   Compiling lucistore v4.6.0 (/home/lucied/git_workspaces/lucivy-session/02-12-2026-lazy-writer-resume/lucistore)
   Compiling ld-lucivy-columnar v0.27.0 (/home/lucied/git_workspaces/lucivy-session/02-12-2026-lazy-writer-resume/columnar)
   Compiling ld-lucivy v4.6.0 (/home/lucied/git_workspaces/lucivy-session/02-12-2026-lazy-writer-resume)
   Compiling lucivy-core v4.6.0 (/home/lucied/git_workspaces/lucivy-session/02-12-2026-lazy-writer-resume/lucivy_core)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 13.59s
     Running tests/test_lazy_writer.rs (/home/lucied/.cache/rag3weaver-build/target-lucivy-session/debug/deps/test_lazy_writer-3d5863e6fc2812ef)

running 3 tests
test a_lazy_writer_is_born_at_the_first_write ... [scheduler] starting with 5 threads (available_parallelism)

thread 'a_lazy_writer_is_born_at_the_first_write' (3353975) panicked at lucivy_core/tests/test_lazy_writer.rs:50:5:
reopened: still lazy, no lock
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
FAILED
test a_writer_budget_declared_per_index_is_used ... ok
test stored_config_preserves_lazy_writer_and_its_budget ... 
thread 'stored_config_preserves_lazy_writer_and_its_budget' (3354162) panicked at lucivy_core/tests/test_lazy_writer.rs:91:5:
assertion `left == right` failed: stored lazy_writer was discarded
  left: None
 right: Some(true)
FAILED

failures:

failures:
    a_lazy_writer_is_born_at_the_first_write
    stored_config_preserves_lazy_writer_and_its_budget

test result: FAILED. 1 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.15s

error: test failed, to rerun pass `-p lucivy-core --test test_lazy_writer`
```
