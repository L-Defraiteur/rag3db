# Raw record: regression.sh

Original SHA256: `3977730e880698299c98131604affcfa3a32edc09fc026f75a4d97046d383854`. Original length: 440 bytes.

Copied verbatim from the archived file.

```text
#!/bin/bash
set -euo pipefail
cd "$HOME/git_workspaces/lucivy-session/02-12-2026-lazy-writer-resume"
export CARGO_TARGET_DIR="$HOME/.cache/rag3weaver-build/target-lucivy-session" CARGO_BUILD_JOBS=4
unset LUCIVY_WRITER_THREADS LUCIVY_WRITER_HEAP LUCIVY_CORPUS_ABSENT_OK
git rev-parse HEAD
cargo test --locked -p lucivy-core --lib --test test_tagged_generations --test test_tagged_floors --test test_writer_keeps_its_lock -- --test-threads=1
```
