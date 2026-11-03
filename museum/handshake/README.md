# museum/handshake — cross-runtime handshake (`NC-MUSEUM-HS`)

`verify_handshake.sh` stops a pipeline in one runtime and topology, resumes it in another, and requires every
intermediate and final artifact to be byte-identical to an uninterrupted `nc-rust` reference run. For each golden
fixture G1, G2, G3 it runs:

1. reference runs of `nc-rust` with the C operators, partition `3`, stopped at epoch 1, stopped at epoch 2 and run to
   END_OF_STREAM, each exported with `nc-rust savepoint export`;
2. a golden check of the full run against `libraries/conformance/fixtures/<g>/{export,egress,dlq}.sha256`;
3. the relay `nc-elixir` (partition `3`, stop at epoch 1) → `nc-go` (`2,1`, stop at epoch 2) → `nc-rust` + C (`1,1,1`,
   to END_OF_STREAM) over one savepoint base, with the stop line, `records_in` and SHA-256 of the export, egress and DLQ
   checked after every leg.

Design: `docs/intent/museum/museum-design.md` (Handshake). Requirements: `docs/intent/museum/museum-specs.md`
(`NC-MUSEUM-HS-001` … `-073`).

## Run

```
museum/handshake/verify_handshake.sh
```

The script takes no arguments (`--help` prints its usage line). It needs bash 4+, GNU coreutils (`sha256sum`, `timeout`, `mktemp`, `od`), `cmp` and
`sed`; to build `nc-rust` and `nc-datagen` it needs a Rust toolchain and a C compiler.

| Variable | Meaning |
|---|---|
| `NC_RUST_BIN`, `NC_DATAGEN_BIN`, `NC_GO_BIN`, `NC_ELIXIR_BIN` | A prebuilt `nc-rust`, `nc-datagen`, `nc-go` or `nc-elixir` executable. When unset, the script builds it from `libraries/runtimes/nc-rust`, `libraries/conformance/datagen`, `libraries/runtimes/nc-go` (`go build ./cmd/nc-go`) or `libraries/runtimes/nc-elixir` (`mix escript.build` in a copy) into the build directory. |
| `NC_BUILD_DIR` | The build directory. Never deleted; refused inside this repository. Default: a new `mktemp -d` directory under `$TMPDIR`, deleted on success. Point it at an existing cargo target directory to reuse its build. |
| `NC_HANDSHAKE_TIMEOUT_S` | Per-run timeout in seconds for every run, leg and export (default `300`). |
| `TMPDIR` | Where scratch directories are created (default `/tmp`). |
| `CARGO` | The cargo used to build `nc-rust` and `nc-datagen` (default `cargo`). |

`nc-elixir` and `nc-go` are resolved after the first fixture's reference runs and golden check. When either is
unavailable the script ends there with exit 2 and one line, for example
`handshake: FAIL build: runtime missing: nc-elixir (set NC_ELIXIR_BIN to its executable); runtime missing: nc-go (set NC_GO_BIN to its executable)`.

| Exit | Meaning |
|---|---|
| 0 | Every comparison matched for G1, G2 and G3 |
| 1 | Mismatch: a digest, a golden digest, a stop-line value, `records_in`, or a missing `B.a`/`B.b` before a resume |
| 2 | Build failure: a build failed, a runtime is unavailable, a fixture stream cannot be written, or the configuration is invalid |
| 3 | A reference run or leg exited non-zero |
| 4 | `savepoint export` failed |
| 5 | A reference run or leg exceeded the timeout |

Progress goes to stdout and diagnostics to stderr, each line prefixed `handshake:`. A failure prints the fixture, the run
or leg and the artifact (`MISMATCH fixture=G1 run=leg2 artifact=egress`, both SHA-256 digests, and the first differing
128-byte record, or the first differing export region with its 64 KiB chunk and slot index). On failure the script keeps
its scratch directories (`nc-handshake.<fixture>.<run>.XXXXXX` under `$TMPDIR`, holding each run's stderr, base, egress,
DLQ and exports) and prints each path as `handshake: scratch directory kept: <path>`; on success it deletes them.

## Tests

```
cd museum/handshake && cargo test
```

The tests run the script inside a copy of the repository layout against stub runtimes (`tests/stubs/`), so every exit
code, check and diagnostic is exercised without the real runtimes. `tests/hs_real.rs` builds and runs the real `nc-rust`
and `nc-datagen` (set `NC_BUILD_DIR` to reuse a build; it reports itself skipped when `nc-rust` does not build): the
reference half over G1, and the whole handshake with `nc-rust` standing in for `nc-go` and `nc-elixir`.
