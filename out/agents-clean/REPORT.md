# AGENTS.md "Target directory": does the advised removal rebuild nc-cli's C?

Worktree nanocrick-agents-clean, base 17ac6a31. Claim holds.

Per toolchain (cargo 1.101.0: T=target/t101, no toolchain flag; cargo 1.99.1: T=target/t199, `+1.99.1`),
with CARGO_TARGET_DIR=$T CARGO_BUILD_JOBS=6:

    cargo build --release -p nc-cli -v
    rm -rf $T/release/build/nc-cli-*        # the advised command, on this target directory
    cargo build --release -p nc-cli -v
    cargo clean --release -p nc-cli -v
    cargo build --release -p nc-cli -v

Nothing was executed, only built.

## cargo 1.101.0
- C output at `release/build/nc-cli/<hash>/out/libnc_fraud_ops.a`; the glob `nc-cli-*` matches nothing.
- After rm: `Fresh nc-cli v0.1.0 (...)`, `Finished ... in 0.03s`; the .a keeps its mtime (21:27:20.80 before and after).
- clean: `Removing .../release/build/nc-cli`, `Removed 35 files`.
- Rebuild: `Compiling nc-cli`, `Running .../build/nc-cli/aeb048ad9304577c/out/build_script_build`; new .a mtime 21:27:37.63.

## cargo 1.99.1
- C output at `release/build/nc-cli-<hash>/out/libnc_fraud_ops.a`; the glob matches two directories.
- After rm: `Dirty nc-cli ... couldn't read metadata for file .../build_script_build-272d71a529e4461e`,
  `Running .../build/nc-cli-272d71a529e4461e/build-script-build`; new .a mtime 21:27:39.31.
- clean: removes both `release/build/nc-cli-*` directories, `Removed 33 files`.
- Rebuild: `Compiling nc-cli`, build script runs again; new .a mtime 21:27:40.75.

Full `-v` logs: $T/1-first.log, 2-after-rm.log, 3-after-clean.log in the worktree.

## Change
AGENTS.md: the command is now `cargo clean --release -p nc-cli`.
