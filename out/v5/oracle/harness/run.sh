#!/usr/bin/env bash
# Byte equality of two oracles on pseudo-random streams at rules versions 1 to 4, and at 4 beside 5.
#   run.sh WORKTREE WORKDIR [STREAMS [SEED]]
# WORKTREE  a worktree of nanocrick; its working files are the new oracle.
# WORKDIR   an existing directory of your own; the build goes there.
# BASE      environment: the commit of the base oracle, 7c39fd22 unless given.
# NEW       environment: another tree to take the new oracle from.
# BUILD_ONLY environment: 1 builds and does not run.
# Builds without the machine lock and runs the comparison under it.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
worktree=$1 work=$2 streams=${3:-20000} seed=${4:-1}
base=${BASE:-7c39fd22}
[ -d "$work" ] && [ -O "$work" ] || { echo "no directory of yours: $work" >&2; exit 2; }
d=$work/oracle-bytes-build
rm -rf "$d/base" "$d/new" "$d/bytes/src"
mkdir -p "$d/base" "$d/new" "$d/bytes"
git -C "$worktree" archive "$base" gym/card-year/oracle | tar -x -C "$d/base" --strip-components=3
cp -r "${NEW:-$worktree}"/gym/card-year/oracle/. "$d/new/"
for side in base new; do
    sed -i -e "s/^name = \"nc-gym-card-oracle\"/name = \"nc-gym-card-oracle-$side\"/" \
        -e 's/^edition.workspace = true/edition = "2021"/' \
        -e 's/^version.workspace = true/version = "0.0.0"/' \
        -e '/^license.workspace/d' -e "s/^name = \"nc_gym_card_oracle\"/name = \"oracle_$side\"/" \
        "$d/$side/Cargo.toml"
done
cp "$here/Cargo.toml.in" "$d/bytes/Cargo.toml"
cp -r "$here/src" "$d/bytes/src"
cargo build --release --manifest-path "$d/bytes/Cargo.toml" --target-dir "$d/target"
[ -n "${BUILD_ONLY:-}" ] && exit 0
flock /home/julian/Projects/machine.lock "$d/target/release/oracle-bytes" "$streams" "$seed"
