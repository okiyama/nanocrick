# nc-elixir

The Elixir host runtime of nanocrick (`docs/intent/libraries/runtime/runtime-design.md` §6.3, §7):
the `Nanocrick` Mix project, built as the escript `nc-elixir`. It uses OTP and the Elixir standard
library only, so it builds and tests offline.

## Build

```sh
export PATH=$HOME/micromamba/envs/nc-tools/bin:$PATH   # elixir, mix, escript (OTP)
export MIX_HOME=$PWD/../../../.mix HEX_HOME=$PWD/../../../.hex
mix escript.build                    # ./nc-elixir
MIX_ENV=fault mix escript.build      # ./nc-elixir-fault (honours NC_FAULT_POINT / NC_FAULT_EPOCH)
NC_RUST_BIN=/path/to/nc-rust MIX_ENV=test mix test
```

`mix test` needs, and fails without:
- `./nc-elixir` (built first), which the escript tests and the syscall-trace tests run;
- `strace` on `PATH` (it is in the `nc-tools` environment), for the syscall-order tests of the
  savepoint commit, the egress/DLQ sync before a commit, and `savepoint export`;
- the `nc-rust` release binary, named by `NC_RUST_BIN` or found at
  `../nc-rust/target/release/nc-rust`, as the reference for the TICK stream test.

The escript starts with `#!/usr/bin/env escript`, so `escript` must be on `PATH`.

## Run

```sh
./nc-elixir run --in in.bin --out egress.bin --dlq dlq.bin --savepoint sp \
  --profile account --layout fraud_auth --slots 3000 \
  --operators fraud.spend,fraud.velocity,fraud.geo --partition 2,1 \
  [--batch 4096] [--ring 1024] [--stop-at-epoch E] [--verify-ownership]
./nc-elixir savepoint verify sp.a
./nc-elixir savepoint inspect sp.b
./nc-elixir savepoint export sp --out export.bin
```

Every command writes one JSON stop line to stderr and exits with the sysexits code of §7.
`--operator-impl` is an `nc-rust` flag; `nc-elixir` rejects it with exit 64.

## Conformance

```sh
cd ../../conformance/runner
NC_ELIXIR_BIN=$PWD/../../runtimes/nc-elixir/nc-elixir cargo run --release -- matrix --runtime nc-elixir
NC_ELIXIR_FAULT_BIN=$PWD/../../runtimes/nc-elixir/nc-elixir-fault cargo run --release -- crash
NC_ELIXIR_BIN=$PWD/../../runtimes/nc-elixir/nc-elixir cargo run --release -- rss
```

The layout dumper `libraries/conformance/layout/dumpers/elixir.sh` loads `lib/nanocrick/wire.ex` and
`lib/nanocrick/abi.ex` and prints `Nanocrick.ABI.layout_rows/0` in `fields.txt` order.
