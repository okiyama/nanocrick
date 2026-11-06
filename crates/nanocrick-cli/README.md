# nc-cli (`nc-rust`)

The command-line host of nanocrick: `nc-rust run` executes the reference fraud operator chain
(`fraud.spend`, `fraud.velocity`, `fraud.geo`) or the application chain (`tally.count`,
`tally.limit`) natively or through the Tier-1 C reference operators (`--operator-impl c-ffi`), and
`nc-rust savepoint verify|export|inspect` checks, exports and prints savepoint files (`inspect`
prints the header, `slab_write_offset` included). Its flags, exit codes and JSON stop line are the
CLI contract of `docs/intent/core/runtime/runtime-design.md` §7; with `NC_PHASE_TIMERS` set, a run
whose restore succeeded also writes a `phases_ns` line of fourteen phases, `restore` last, just
before the stop line.

The build script compiles `conformance/operators/fraud_ops.c` and `tally_ops.c` against
`crates/nanocrick-abi/include/nanocrick_abi.h` with a C11 compiler, so the package is built from the repository and
not published:

```sh
cargo install --git https://github.com/okiyama/nanocrick nc-cli   # installs nc-rust
```

License: MIT OR Apache-2.0.
