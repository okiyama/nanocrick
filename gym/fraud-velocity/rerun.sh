#!/usr/bin/env bash
# Regenerates gym/fraud-velocity/RESULTS.md in one command (fraud-velocity-design.md §1.1, §1.2):
# builds nc-rust, nc-go, nc-elixir and fraud-bench, then runs the end-to-end matrix of all three
# runtimes, the phase breakdown and the in-memory hot path. Each timed run holds an exclusive
# flock on $NC_BENCH_LOCK (default ~/.bench.lock) and starts only while the 1-minute load average
# is below $NC_BENCH_MAX_LOAD (default 4), so it can be started on a shared machine and left to
# wait for quiet. Extra arguments go to fraud-bench (for example --runs 5).
#
# Needs the nc-tools micromamba environment (Go and Elixir; AGENTS.md, Environment), about 3 GB
# free on the ext4 disk for the fixtures, and an hour or more once the machine is quiet.
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/../.." && pwd)
export PATH="${NC_TOOLS_ENV:-$HOME/micromamba/envs/nc-tools}/bin:$PATH"
lock=${NC_BENCH_LOCK:-$HOME/.bench.lock}
max_load=${NC_BENCH_MAX_LOAD:-4}
rust=$root/libraries/runtimes/nc-rust
go=$root/libraries/runtimes/nc-go
elixir=$root/libraries/runtimes/nc-elixir

(cd "$rust" && cargo build --release)
(cd "$go" && . ./env.sh && go build -o bin/nc-go ./cmd/nc-go)
(cd "$elixir" && MIX_HOME="$root/.mix" HEX_HOME="$root/.hex" mix escript.build)
(cd "$here" && cargo build --release)

cd "$here"
NC_GO_BIN="$go/bin/nc-go" NC_ELIXIR_BIN="$elixir/nc-elixir" exec ./target/release/fraud-bench \
    --nc-rust "$rust/target/release/nc-rust" --lock "$lock" --max-load "$max_load" \
    --phases --hotpath --results "$here/RESULTS.md" "$@"
