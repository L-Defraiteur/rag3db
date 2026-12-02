#!/bin/bash
set -euo pipefail
cd "$HOME/git_workspaces/lucivy-session/02-12-2026-lazy-writer-resume"
export CARGO_TARGET_DIR="$HOME/.cache/rag3weaver-build/target-lucivy-session" CARGO_BUILD_JOBS=4
unset LUCIVY_WRITER_THREADS LUCIVY_WRITER_HEAP
git rev-parse HEAD
cargo test --locked -p lucivy-core --test test_lazy_writer -- --test-threads=1 --nocapture
