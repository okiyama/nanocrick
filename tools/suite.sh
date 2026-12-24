#!/usr/bin/env bash
# Runs all test targets of nc-gym-card in a worktree, each in a machine-wide slot, and prints one verdict line per target.
# usage: suite.sh WORKTREE [TARGET-REGEX]      logs: WORKTREE/target/suite-logs/
cd "$1" || exit 1; re=${2:-.}; T=~/projects/card-year-run/tools; L=target/suite-logs; mkdir -p $L; rm -f $L/*; rm -rf target/*/.fingerprint/nc-gym-card-*
export CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=8 CARGO_PROFILE_DEV_DEBUG=0 RUST_TEST_THREADS=4
$T/slot.sh cargo test -p nc-gym-card --no-run >$L/build.txt 2>&1 || { echo BUILD FAILED; grep -E '^error' -A6 $L/build.txt | head -40; exit 1; }
cargo test -p nc-gym-card --no-run 2>&1 | sed -nE 's/.*\((target[^)]*)\).*/\1/p' | grep -E "$re" > $L/list
export CARGO_MANIFEST_DIR=$PWD/gym/card-year T L
xargs -P4 -I{} bash -c 'n=$(basename {}); cd gym/card-year && timeout 1700 $T/slot.sh ../../{} >../../$L/$n.txt 2>&1; echo "rc $? $n $(grep -h "^test result" ../../$L/$n.txt | cut -c14-75)"; grep -h "^test .*FAILED" ../../$L/$n.txt' < $L/list
