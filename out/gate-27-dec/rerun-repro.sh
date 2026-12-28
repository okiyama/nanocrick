#!/usr/bin/env bash
# B-051 again, over a throwaway crate: what rerun.sh removes before its release build, then the build, after a
# source was broken and dated ten hours back. `rerun-repro.sh TOOLCHAIN [DIR]`; a build that exits 0 is stale.
set -u
export PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=${1:?toolchain} CARGO_BUILD_JOBS=1
dir=${2:-/home/julian/Projects/scratch-mutants/rerun}
unset CARGO_TARGET_DIR CARGO_BUILD_BUILD_DIR
rm -rf "$dir"; mkdir -p "$dir/src"; cd "$dir" || exit 1
printf '[package]\nname = "stale"\nversion = "0.0.0"\nedition = "2021"\n[workspace]\n' > Cargo.toml
echo 'pub fn f() {}' > src/lib.rs
cargo build -q --release || exit 1
echo 'compile_error!("THE SOURCE CHANGED");' >> src/lib.rs
touch -d '-10 hours' src/lib.rs
rm -rf target/release/.fingerprint    # the line of rerun.sh
cargo build -q --release > out 2>&1; end=$?
echo "$(cargo -V): the build after rerun.sh's removal exits $end$( [ $end = 0 ] && echo ' (stale: the change was not compiled)' )"
