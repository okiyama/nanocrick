#!/usr/bin/env bash
# Regenerates gym/fraud-velocity/RESULTS.md in one command (fraud-velocity-design.md §1.1–§1.3):
# builds nc-rust (crates/nanocrick-cli) and fraud-bench in release mode, then runs the end-to-end
# matrix of nc-rust native and c-ffi, the phase breakdown, the in-memory hot path and the
# topological upgrade benchmark. Each timed run holds an exclusive flock on $NC_BENCH_LOCK
# (default ~/.bench.lock) and starts only while the 1-minute load average is below
# $NC_BENCH_MAX_LOAD (default 4), so it can be started on a shared machine and left to wait for
# quiet. Extra arguments go to fraud-bench (for example --runs 5 or --upgrade-epoch 10).
#
# Needs a C compiler (nc-rust links the C reference operators), about 3 GB free on the disk of
# target/ for the fixtures, and an hour or more once the machine is quiet.
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/../.." && pwd)
lock=${NC_BENCH_LOCK:-$HOME/.bench.lock}
max_load=${NC_BENCH_MAX_LOAD:-4}
target=${CARGO_TARGET_DIR:-$root/target}

(cd "$root" && cargo build --release -p nc-cli -p nc-gym-fraud)

cd "$here"
exec "$target/release/fraud-bench" \
    --nc-rust "$target/release/nc-rust" --lock "$lock" --max-load "$max_load" \
    --phases --hotpath --upgrade --results "$here/RESULTS.md" "$@"
