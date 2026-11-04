# nc-cli (`nc-rust`)

The command-line host of the Rust runtime: `nc-rust run` executes the reference fraud operator chain
(`fraud.spend`, `fraud.velocity`, `fraud.geo`) natively or through the Tier-1 C reference operators
(`--operator-impl c-ffi`), and `nc-rust savepoint verify|export|inspect` checks and exports
savepoint files. Its flags, exit codes and JSON stop line are the CLI contract shared with `nc-go`
and `nc-elixir` (`docs/intent/libraries/runtime/runtime-design.md` §7).

The build script compiles `libraries/conformance/operators/fraud_ops.c` against
`libraries/abi/nanocrick_abi.h` with a C11 compiler, so the package is built from the repository and
not published:

```sh
cargo install --git https://github.com/okiyama/nanocrick nc-cli   # installs nc-rust
```

License: MIT OR Apache-2.0.
