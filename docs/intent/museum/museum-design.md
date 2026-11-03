---
parent: high-level-design
prefix: NC-MUSEUM
---

# museum — Cross-Runtime Exhibits, Cold Path & Deterministic IaC

## Context and Design Philosophy

`museum/` holds the exhibits that prove `libraries/` claims from the outside. Every part is an observer: it consumes `libraries/` artifacts (CLIs, savepoint exports, egress and DLQ files, conformance fixtures and reference operators) and never changes `libraries/` behavior. `museum/` code depends only on `libraries/`; it never imports from `gym/` or `zoo/`.

| Part | Path | Spec facet | Status | Proves |
|---|---|---|---|---|
| Handshake | `museum/handshake/` | `NC-MUSEUM-HS` | active (M1–M4) | State and output survive runtime and topology changes bit-exact |
| Cold path | `museum/cold-path/` | `NC-MUSEUM-COLD` | design-only `[D]` | Analytics read committed state without touching the hot path |
| Infra | `museum/infra/` | `NC-MUSEUM-INFRA` | design-only `[D]` | Capacity is a deterministic function of measured throughput and geometry |

## Handshake (`museum/handshake/`)

The handshake is the acceptance test for `NC-LIB` state portability. A pipeline stopped in one runtime and topology resumes in another, and every intermediate and final artifact is byte-identical to a reference run.

### Inputs

- **Fixtures.** The `NC-LIB-CONF` golden fixtures G1 (uniform), G2 (Zipf) and G3 (G1 plus bad records covering DLQ reasons 1..11 and the multi-fault precedence cases).
  - Each has 10,000 positions with a CHECKPOINT every 2,500, so epochs 1–4, followed by END_OF_STREAM: 10,001 records.
  - CHECKPOINT `sequence_id`s are `1, 2, 3, 4`.
  - G3 places at least one dead-lettered record in every epoch, so a non-empty DLQ crosses every restore.
  - Each fixture's expected SHA-256 digests of the egress, DLQ and export files are committed beside it in `libraries/conformance/fixtures/` (`egress.sha256`, `dlq.sha256`, `export.sha256`).
  - `museum/` defines no fixture of its own.
  - The harness writes each fixture's ingress stream with `nc-datagen emit <g1|g2|g3> --out FILE`, the `nc-datagen` binary of `libraries/conformance/datagen/`. It writes the records of the generator's `g1()`, `g2()` or `g3()` (`NC-LIB-CONF` §5) back to back, 128 bytes each: the bytes the conformance matrix feeds every runtime. The first record whose `status_flag` (byte 22) is `0xFE` is END_OF_STREAM; a stream without one is refused.
- **Operator chain.** The `NC-LIB-CONF` reference chain `fraud.spend, fraud.velocity, fraud.geo` (layout `FRAUD_AUTH`, profile `ACCOUNT`).
- **Implementations.** Each runtime runs its own implementation of the reference chain:

| Runtime | Operators |
|---|---|
| `nc-elixir` | native Elixir operators |
| `nc-go` | native Go operators (`ApplyBatch`) |
| `nc-rust` | the C reference operators, run through the Tier-1 C ABI with `nc-rust --operator-impl c-ffi` (the default, `native`, is never used by the handshake) |

Because the legs use different operator implementations, a passing handshake proves both runtime portability (state, cursors and output handling) and arithmetic portability (the integer semantics of the rules).

- **Runtime executables.** Each executable is named by an environment variable, or built into the build directory when the variable is unset and the runtime's source directory exists:

| Variable | Executable | Built from |
|---|---|---|
| `NC_RUST_BIN` | `nc-rust` | `cargo build --release -p nc-cli` over `libraries/runtimes/nc-rust`, with the build directory as cargo's target directory (`release/nc-rust`) |
| `NC_DATAGEN_BIN` | `nc-datagen` | `cargo build --release` over `libraries/conformance/datagen`, with the same target directory (`release/nc-datagen`) |
| `NC_GO_BIN` | `nc-go` | `go build -o nc-go ./cmd/nc-go` in `libraries/runtimes/nc-go` (`nc-go` in the build directory) |
| `NC_ELIXIR_BIN` | `nc-elixir` | `mix escript.build` in a copy of `libraries/runtimes/nc-elixir` made inside the build directory, because an escript is written relative to its project directory (`nc-elixir-src/nc-elixir`) |

`NC_RUST_BIN`, `NC_GO_BIN` and `NC_ELIXIR_BIN` are the names the conformance runner uses. A runtime is *unavailable* when its variable names a file that is not executable; when the variable is unset and the source directory is absent (`runtime missing: nc-go (set NC_GO_BIN to its executable)`); or when the variable is unset, the source directory exists and the toolchain does not run (`toolchain missing: go`, checked with `go version`; `toolchain missing: elixir`, checked with `elixir --version`; the wording of the conformance runner).

- **Common flags.** Every run, reference and relay alike, uses `--slots 3000 --profile account --layout fraud_auth --operators fraud.spend,fraud.velocity,fraud.geo --verify-ownership`, plus the runtime's default batch and ring sizes.

### Reference runs

All reference runs use `nc-rust` with the C operators and partition `3`. Each starts from its own fresh scratch directory: savepoint base, egress file and DLQ file.

| Run | Stop | Expected stop line | Produces |
|---|---|---|---|
| `ref-e1` | `--stop-at-epoch 1` | `code = NC-OK`, `stop = "stop_at_epoch"`, `last_epoch = 1` | epoch-1 export, egress, DLQ |
| `ref-e2` | `--stop-at-epoch 2` | `code = NC-OK`, `stop = "stop_at_epoch"`, `last_epoch = 2` | epoch-2 export, egress, DLQ |
| `ref-full` | END_OF_STREAM | `code = NC-OK`, `stop = "end_of_stream"`, `last_epoch = 4` | final export, egress, DLQ |

When a reference run exits, the harness checks, in this order, its exit status and timeout, its stop line (`code`, `stop` and `last_epoch` as in the table), and then exports its savepoint base. A reference run whose stop line fails ends the handshake with exit 1 before any relay leg starts, so a reference regression is named as such instead of surfacing as a relay mismatch. `records_in` is resume evidence and a reference run never resumes, so it is not checked for reference runs.

Before the relay starts, the `ref-full` export, egress and DLQ hashes are checked against the expected digests committed with the golden fixture. A reference regression therefore fails the handshake instead of being copied into the relay's expectations.

### Relay

The relay runs in its own fresh scratch directory, with one savepoint base `B`, one egress path and one DLQ path, passed unchanged to every leg:

| Leg | Runtime | Partition | Stop | Expected stop line |
|---|---|---|---|---|
| 1 | `nc-elixir` | `3` | `--stop-at-epoch 1` | `code = NC-OK`, `stop = "stop_at_epoch"`, `last_epoch = 1` |
| 2 | `nc-go` | `2,1` | `--stop-at-epoch 2` | `code = NC-OK`, `stop = "stop_at_epoch"`, `last_epoch = 2` |
| 3 | `nc-rust` + C | `1,1,1` | END_OF_STREAM | `code = NC-OK`, `stop = "end_of_stream"`, `last_epoch = 4` |

**Proving each resume was real.**
- Before legs 2 and 3, the harness asserts that `B.a` or `B.b` exists. A wrong base would otherwise mean a silent fresh start.
- Each leg's `records_in` must equal `stop cursor − restore cursor`:
  - the restore cursor is the `ingress_record_offset` the leg resumed from (0 for leg 1);
  - the stop cursor is the reference run's committed `ingress_record_offset` at that leg's stop epoch;
  - for leg 3, the stop cursor is the index just past the END_OF_STREAM record.
  `records_in` excludes the barrier re-read during restore.

A deterministic pipeline that silently started fresh would produce the same final bytes, so these counters, not the hashes, are what distinguish a resume from a restart.

Legs 2 and 3 resume through the `NC-LIB-STATE` restore protocol: A/B selection, full validation, load into live state, ingress seek, and egress and DLQ truncation. The harness never restores, seeks or truncates anything itself.

Immediately after each leg exits, and before the next leg starts, the harness:
- runs `nc-rust savepoint export B --out legN.export` into the scratch directory (`NC-LIB-STATE` §7: the export is the latest valid savepoint file of the pair, fully validated, and written by temporary file and atomic rename);
- copies the egress and DLQ files as `legN.egress` and `legN.dlq`.

**Reading cursors and stop lines.**
- Cursors come from export headers (`NCSVPT.cpy`), read as little-endian `u64`: `ingress_record_offset` at byte 40 and `slot_count` at byte 24. The restore cursor of leg 2 is read from `leg1.export` and that of leg 3 from `leg2.export`; the stop cursors of legs 1 and 2 are read from the `ref-e1` and `ref-e2` exports. The stop cursor of leg 3 is the index just past the first END_OF_STREAM record of the fixture stream, which is not in any export header because END_OF_STREAM commits nothing.
- A run's stop line is the last line of its stderr that, with trailing whitespace and carriage returns removed, is a JSON object with a `code` key. The harness has no JSON parser: it recognises the line by shape (it begins with `{`, ends with `}` and contains `"code"` followed by `:`) and reads `code`, `stop`, `last_epoch` and `records_in` from it by key. A reference run or leg whose stderr has no such line fails the stop-line check.

### Comparison

State is compared through the canonical export (`NC-LIB-STATE` §7), never through `B.a` or `B.b`. Which file holds which epoch depends on restore history; export content does not.

| After leg | Artifacts | Compared against |
|---|---|---|
| 1 | export, egress, DLQ | `ref-e1` |
| 2 | export, egress, DLQ | `ref-e2` |
| 3 | export, egress, DLQ | `ref-full` |

Each comparison is SHA-256 equality of the whole file. Comparing egress and DLQ after legs 1 and 2 catches a leg that wrote the wrong records before its cursor, which the next leg's truncation would otherwise hide.

The export of a base is the output of `nc-rust savepoint export BASE --out FILE`: the valid file with the greatest epoch, which after a run that stopped at epoch E is the epoch-E file, whichever of `.a` and `.b` holds it. Every export in the handshake is made by `nc-rust`, including the exports of bases that `nc-elixir` and `nc-go` wrote.

After a leg exits, the harness checks in this order: exit status and timeout; the stop line (`code`, `stop`, `last_epoch`); `records_in`; the export and the egress and DLQ copies; and the three digest comparisons, in the order export, egress, DLQ. A comparison step reports every artifact that differs before it ends the run, and an artifact file that a run left absent is a difference.

### Verdict, exit codes and diagnostics

`museum/handshake/verify_handshake.sh`:
- resolves its executables (*Runtime executables*) into an out-of-tree build directory, so source trees stay unchanged (building `nc-rust` includes compiling and statically linking the C reference operators, which needs a C compiler on the build host). The build directory is `NC_BUILD_DIR` when set and otherwise a new `mktemp -d` directory under `$TMPDIR` (default `/tmp`); a directory inside the repository is refused. `NC_BUILD_DIR` is resolved fully before that check, with `realpath -m` (symlinks and `..` components are resolved even through directories that do not exist yet; the script's own resolution of the existing part of the path is the fallback where `realpath -m` fails), so a path such as `/tmp/x/../../<repository>/y` is refused. A default build directory is checked before it is created: when `$TMPDIR` resolves to a directory inside the repository the run is refused and nothing is created there. `nc-rust` and `nc-datagen` are resolved before the first run. `nc-elixir` and `nc-go` are resolved once, after the first fixture's reference runs and golden check and before its first relay leg, so that a host without them still checks the reference against its goldens. Every unavailable relay runtime is then reported on one line, in relay order, and the script ends before any leg starts;
- takes, before its first write to a build directory named by `NC_BUILD_DIR`, an exclusive `flock` on `nc-handshake.lock` in that directory, and holds it until the script and every process it started have exited. A second run that needs to write to the same directory while the lock is held ends with exit 2 and `handshake: FAIL build: build directory <dir> is in use by another handshake run (lock <dir>/nc-handshake.lock)`, before it writes there. So at most one run at a time builds into a named build directory or runs executables built there. A default build directory is new for every run and takes no lock, and a run whose executables are all named by `NC_*_BIN` never writes to the build directory and takes no lock;
- runs, for each fixture in order (G1, G2, G3), the reference runs and then the relay;
- runs each leg, reference run and `savepoint export` under a per-run timeout with GNU `timeout` (default 300 s, overridable by `NC_HANDSHAKE_TIMEOUT_S`, a positive whole number of seconds). `timeout` sends TERM at the timeout and KILL 5 s later to a run that is still alive. A run timed out when `timeout` says so: it exited with status 124, or its `--verbose` report, which the script keeps in the scratch directory beside the run's stderr as a `.timeout` file when `timeout` wrote one, names a signal it sent (it exits with status 137 when it had to KILL the run). Any other non-zero status, including 137 from a KILL sent by another process, is a run that exited non-zero;
- stops at the first failure.

| Exit | Meaning |
|---|---|
| 0 | Every comparison matched for every fixture |
| 1 | Mismatch: a hash comparison, a golden check, a stop-line value (including a missing stop line), a `records_in` count, or a missing `B.a`/`B.b` before a resume |
| 2 | Build failure: a build fails, a runtime is unavailable, a fixture stream cannot be materialised, or the configuration is invalid (a timeout that is not a positive whole number, a build directory inside the repository, a named build directory in use by another run) |
| 3 | A leg or reference run exited non-zero |
| 4 | `savepoint export` failed, including by timeout |
| 5 | A leg or reference run exceeded its timeout (`timeout` exited with 124 or reported a signal it sent) |

On any failure the script prints the fixture, the run or leg, and the artifact, and it keeps the scratch directories as evidence. On success it deletes them.

**Scratch and build directories.** Each reference run, each relay and each fixture's ingress stream gets a directory of its own, made by `mktemp -d` under `$TMPDIR` (default `/tmp`) as `nc-handshake.<fixture>.<run>.XXXXXX`. On failure the script prints `handshake: scratch directory kept: <path>` for every directory it created, a default build directory included. On success it deletes them. A build directory named by `NC_BUILD_DIR` is never deleted.

**Mismatch diagnostics:**
- both SHA-256 digests;
- **egress and DLQ:** the zero-based index of the first differing 128-byte record. When one file is a strict prefix of the other, this is the shorter file's record count.
- **exports:**
  - the first differing region: header page (bytes 0..4095), slot region, or Merkle trailer, with offsets derived from `slot_count` per `NC-LIB-STATE` §4;
  - for the slot region, the first differing 64 KiB chunk and the first differing slot index (= `domain_id`).

A digest comparison failure prints, to stderr:

```
handshake: MISMATCH fixture=G1 run=leg2 artifact=egress
handshake:   expected sha256=<digest> (ref-e2 egress)
handshake:   actual   sha256=<digest> (leg2.egress)
handshake:   first differing record index: 1234
```

For an export the last line is replaced by `first differing region: <header page|slot region|Merkle trailer>` and, in the slot region, `first differing 64 KiB chunk: <n>` and `first differing slot index (domain_id): <n>`. A golden check names the committed digest file in the first parenthesis and prints no position, because only the digest is committed.

The first differing byte offset `d` is the first byte at which `cmp -l` reports a difference, or the shorter length when one file is a strict prefix of the other. For egress and DLQ the record index is `d / 128`, integer division. For exports, `T = 4096 + align4096(slot_count × 64)` with `slot_count` read from the header of the reference export: `d < 4096` is the header page; `4096 <= d < T` is the slot region, chunk `(d - 4096) / 65536`, slot `(d - 4096) / 64`; `d >= T` is the Merkle trailer. A difference in the zero padding after the last slot reports a slot index `>= slot_count`.

### Verification of the harness

`museum/handshake/` holds a Cargo crate, `nc-handshake-tests`, whose integration tests run `verify_handshake.sh` inside a copy of the repository layout (the script and the committed digests, no sources) against **stub runtimes**: shell scripts standing in for `nc-rust`, `nc-go`, `nc-elixir` and `nc-datagen`. A stub validates its flags as the runtime it stands for would (it rejects `--batch`, `--ring`, and `--operator-impl` for `nc-go` and `nc-elixir`), records each invocation, and writes prepared egress, DLQ and export bytes and a prepared stop line. Every exit code, check and diagnostic is therefore exercised without the real runtimes.

Two tests run the real `nc-rust` and `nc-datagen` and report themselves skipped when `nc-rust` does not build:
- the reference half over G1: the golden check passes and the relay runtimes are reported unavailable;
- the whole handshake over G1–G3 with `nc-rust` standing in, with native operators, for `nc-go` and `nc-elixir`. This checks the relay logic (cursors, stop lines, exports, comparisons) against real savepoint files and stop lines.

## Cold Path (`museum/cold-path/`) — `[D]`

A read-only Python package (`numpy`, DuckDB, `pyarrow`) for analytics over committed artifacts.

- **Inputs.** Only verified savepoint exports, plus the egress/DLQ prefixes those exports commit: the first `egress_record_offset` and `dlq_record_offset` records. Records beyond a committed cursor may be truncated by a later restore, so the cold path never reads them. It never opens `B.a`/`B.b`.
- **Reading exports.**
  - `numpy.memmap(path, mode='r')` with little-endian structured dtypes;
  - the header page sits at offset 0, the slot region at 4096, and the Merkle trailer at `4096 + align4096(slot_count × 64)`;
  - dtype field offsets and sizes are checked against `libraries/conformance/layout/fields.txt` at import time.
- **Verification.** Before querying, the reader applies the full savepoint validation of `NC-LIB-STATE` (`NC-LIB-STATE-031`), in its order, using `hashlib`/`zlib`: header structure (including magic), header CRC, exact file size and zero padding, then every Merkle leaf and the root.
- **SQL.** DuckDB queries an Arrow view over the verified slot array. Floating-point aggregates are allowed here, because nothing is written back.
- **Compaction.** The compactor converts committed egress and DLQ prefixes to Parquet (Zstd):
  - one row per record, one column per `WireRecord` envelope field;
  - `payload` stored as 64-byte fixed binary;
  - each Parquet file records its source export's `epoch_id` and the committed record count.

  It writes to a separate directory and never deletes its input.

## Infra (`museum/infra/`) — `[D]`

An OpenTofu module that computes capacity in HCL `locals` and exposes it as `outputs`. It provisions nothing and uses no data sources, provider lookups, clock or random functions.

- **Inputs:** `target_msgs_per_sec`, `record_size_bytes`, `ring_buffer_slots`.
- **Constants:** per-node throughput and memory figures for each target (`firecracker`, `unikraft`). They come from a committed, machine-readable constants file, a sibling of `RESULTS.md` in `gym/fraud-velocity/`, which that harness owns and writes from its measured results. The module reads that file as data; it imports no `gym/` code. When the file is absent, the module fails at plan time.
- **Outputs:** `required_nodes` and `vm_memory_mb` per target, with every division rounded up.

## GPU Parity (`museum/gpu-parity/`) — `[D]`

An exhibit showing that operators declaring `ASSOCIATIVE | COMMUTATIVE` reach the same state bytes when folded on a GPU in arbitrary order as when applied in ingress order on the CPU. It is a showcase for that algebra.

- **Operators in scope:** `fraud.spend` and `fraud.velocity` from the reference chain, the operators that declare `ASSOCIATIVE | COMMUTATIVE`. `fraud.geo` declares only `STICKY_ONLY` (its update is order-dependent) and is excluded.
- **Input:**
  - a verified export at epoch `E−1`;
  - the ingress records of epoch `E`;
  - the CPU DLQ for that epoch, so dead-lettered records (including `fraud.spend` REJECTs) are excluded identically.
- **GPU fold:** a `wgpu` compute pass reduces the epoch's live records per `domain_id`.
  - `total_spend_cents` uses a wrapping 64-bit sum, emulated with `u32` low/high pairs and carry (WGSL has no 64-bit integers).
  - `tx_count` uses a wrapping 64-bit count.
  - `fraud.spend`'s sticky flag (`risk_flags[0]`) is the prior flag OR'd with `primary_value > 500_000` over the records.
  - `fraud.velocity`'s sticky flag (`risk_flags[1]`) is the prior flag OR'd with `tx_count > 25` evaluated on the folded `tx_count`.
  - No floating point is involved.
- **Comparison:** for every slot, the owned bytes of the in-scope operators after the GPU fold must equal the same bytes in the CPU export at epoch `E`. The exhibit reports the first differing `domain_id`.
- The CPU export is the reference. Nothing the GPU computes is written to any savepoint, egress or DLQ file.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| `museum/` node shape | One leaf with `HS`, `COLD`, `INFRA`, `GPU` facets | Sub-HLD with a child leaf per part | The parts share one intent (outside-in verification of `libraries/`), and only the handshake is active; promote when a deferred part gains its own design decisions. |
| State comparison artifact | Canonical export per `NC-LIB-STATE` §7 | Hash `B.a`/`B.b`; hash live state | A/B file assignment depends on restore history, so raw files differ across equivalent runs. |
| Operator implementations | Native operators per runtime; C via `nc-rust` FFI | One C operator called from every runtime | Per-language implementations prove the integer semantics are portable, not only the host plumbing. |
| Reference | `nc-rust` + C, partition `3`, a fresh run per stop point, gated on committed goldens | Each runtime as its own baseline; one reference resumed between stop points | The C operator is the reference semantics. Fresh per-stop runs keep the reference free of restore behavior. The goldens catch reference regressions. |
| Intermediate checks | Export, egress and DLQ after every leg | Final artifacts only | Truncation on restore hides a leg's bad output; per-leg comparison localizes a divergence to a leg. |
| Resume evidence | `records_in` count and a savepoint-file existence check per leg | Hashes alone | A deterministic fresh start produces the same bytes as a resume, so hashes cannot tell them apart. |
| Fixtures and operators | `NC-LIB-CONF` goldens and reference chain | Museum-specific fixtures or operators | One source for conformance and handshake; keeps `museum/` dependent only on `libraries/`. |
| Restore mechanics | Delegated entirely to `NC-LIB-STATE` restore | Harness-side truncation and seeking | The handshake tests the library's restore; doing it in the harness would mask restore bugs. |
| Fixture streams | `nc-datagen emit <g1\|g2\|g3> --out FILE` | Run the conformance matrix with filters and keep its `fixtures/` directory; a new `nc-conformance` subcommand; commit the streams | The generator crate owns G1–G3, and one invocation needs no runtime and defines no fixture of the museum's. The matrix route needs an available runtime and runs a cell; a runner subcommand would name the fixtures a second time; committed streams (1,280,128 bytes each) could drift from the generator, and the conformance runner never commits generated fixtures. |
| Cursor source | Export headers, read with `od` at the `NCSVPT.cpy` offsets | `nc-rust savepoint inspect` JSON; reading `B.a` or `B.b` | The copybook offsets are the canonical layout and hold for an export from any runtime. `inspect` output would tie the harness to one CLI's output format, and the savepoint files are never the comparison artifact. |
| Relay runtime resolution | Executables named by `NC_*_BIN` or built; `nc-elixir` and `nc-go` resolved after the first fixture's reference half | All three built before the first run; lookup on `PATH` | A reference regression or golden mismatch is a different finding from a missing relay runtime, and a host without Go or Elixir can still produce the first. A `PATH` lookup could pick an installed runtime that is not the one under test. |
| Harness verification | Stub runtimes for every failure class, plus real-`nc-rust` tests for the reference half and the relay logic | Real runtimes only; fault injection inside the script | A leg that restarts from scratch, hangs, or reports a wrong stop line can only be produced on demand by a stub. The real tests pin what a stub cannot: that the real `nc-rust` accepts the flags and matches the goldens. |
| Leg-3 stop cursor | The index just past the first END_OF_STREAM record of the fixture stream, found by scanning the stream for the first record with status `0xFE` | The final export's committed `ingress_record_offset` | END_OF_STREAM commits nothing, so the final export's offset stops at the last CHECKPOINT (10,000 for the golden fixtures) and would make leg 3's `records_in` 5,000. The runtimes count END_OF_STREAM as consumed and report `records_in` 5,001 for leg 3 of G1, so the cursor has to come from the stream. |
| Timed-out `savepoint export` | A failed export, exit 4 | Exit 5 | Exit 5 is the class of a reference run or relay leg that exceeds its timeout (`NC-MUSEUM-HS-055`); an export is neither. Exit 4 tells CI that the export step failed, by exit status or by timeout. |
| Stop line location | The last stderr line that, with trailing whitespace and carriage returns removed, is a JSON object with a `code` key | The last non-empty stderr line, which the conformance runner takes; the last line that begins with `{` and ends with `}` | A runtime may print diagnostics after the stop line, and the last non-empty line would then be one of them. Braces alone do not make a stop line: an Erlang or Elixir term such as `{:ok, …}` also begins with `{` and ends with `}`, and trailing spaces or a CRLF line ending would hide the real stop line from an exact match. `code` is the field every stop line carries (`NC-LIB-RT` §7), so requiring it separates the stop line from other brace-delimited output. A stderr with no such line fails the stop-line check. |
| Reference stop lines | Checked like a leg's: `code`, `stop` and `last_epoch`, before the run is exported | Rely on the golden check alone | The goldens cover only `ref-full`. A `ref-e1` or `ref-e2` that stopped at the wrong epoch or reported an error would otherwise surface as a leg-1 or leg-2 mismatch, blamed on a relay runtime. |
| Timeout classification | `timeout`'s own account: exit status 124, or its `--verbose` report of a signal it sent | Elapsed time since the run started; the exit status alone | Status 137 means KILL, sent either by `timeout` to a run that ignored TERM or by another process (an operator, the OOM killer), and only `timeout` knows which. The exit status alone would call a run that ignored TERM a failed run, or an outside kill a timeout; elapsed time, measured in whole seconds, misclassifies a kill that lands near the timeout. |
| Concurrent runs sharing `NC_BUILD_DIR` | An exclusive `flock` on `nc-handshake.lock` in the build directory, taken before the first write; a second run exits 2 | A per-run subdirectory for the Elixir copy and the other build products; a `mkdir` lock directory | The Elixir build deletes and recopies `nc-elixir-src`, `go build` overwrites `nc-go`, and the runs execute these files, so two runs writing one directory interfere. A per-run subdirectory would give up the reuse that is the reason to name a build directory. The kernel releases a `flock` when its holders exit, so a killed run leaves no stale lock; a `mkdir` lock outlives a killed run. |
| Check order inside a leg | Exit status and timeout, stop line (`code`, `stop`, `last_epoch`), `records_in`, export, copies, comparisons | Export and copy first, then check | The stop line is the runtime's own account of the run, so a restart or an error is named as that, not as the hash mismatch or failed export the same defect causes later, and a failed export (exit 4) cannot mask a stop-line failure (exit 1). A leg whose stop line fails is not exported, so its kept scratch directory holds its stderr, base, egress and DLQ but no `legN.export`. |
| Default build directory | A new `mktemp -d` directory, removed on success and kept on failure; `NC_BUILD_DIR` names a directory to reuse and is never deleted | A fixed cache path under `$TMPDIR` or the home directory; a `target/` inside the repository | Builds must stay outside the source tree, and the script treats every directory it created alike: evidence on failure, nothing left behind on success. A fixed path would outlive a run and could serve a stale runtime to the next one. Reuse is an explicit choice through `NC_BUILD_DIR`. |
| Invalid configuration | Exit 2, with the build failures | A separate usage exit code | The exit table is the contract CI reads. A timeout that is not a positive whole number, a build directory inside the repository and a fixture stream that cannot be written all end the run before any run starts, as a failed build does. |
| Several differing artifacts in one comparison | Report every differing artifact of the step (export, egress, DLQ), then end the run | End at the first differing artifact | A state divergence and an output divergence point at different bugs, and seeing both costs nothing: the files are already on disk. |
| Failure handling | Fail fast; distinct exit codes per failure class; keep scratch on failure | Run everything and summarize | The first divergence is the useful one; the exit class tells CI what kind of failure occurred. |
| Cold-path input | Verified exports and their committed output prefixes | Live savepoint files; whole output files | Uncommitted records may be truncated by a later restore. |
| Infra constants | Measured `gym` results, read as a data file | Hard-coded estimates | Unmeasured capacity figures are hypotheses, not inputs. |
| GPU exhibit | GPU-vs-CPU parity for associative operators | A visual savepoint viewer | Parity tests a stated property (the operator algebra) instead of only displaying state. |

## Dependencies on `NC-LIB`

1. `NC-LIB-CONF` owns the fraud reference chain, its C implementation, fixtures G1–G3 and their committed digests. G3 has a dead-lettered record in every epoch and covers DLQ reasons 1..11; reasons 12 and 13 are reserved for the deferred Tier-2 sandbox and appear in no fixture.
2. `nc-rust run --operator-impl c-ffi` selects the C reference operators, which `nc-rust`'s build script compiles and links statically. `nc-go` and `nc-elixir` reject `--operator-impl` with exit 64, so the handshake passes it only to `nc-rust`.
3. The stderr stop line has the same field names and `stop` strings (`end_of_input`, `end_of_stream`, `stop_at_epoch`) in all three runtimes. `records_in` counts the ingress records the process consumed from its restore cursor onward, and excludes the barrier re-read during restore (`NC-LIB-RT-041`, `NC-LIB-STATE-036`). Every consumed record counts, including END_OF_STREAM; records after END_OF_STREAM are never read.
4. `NC-LIB-CONF` golden fixtures are 10,001 records on disk: 10,000 positions followed by END_OF_STREAM. Relay leg 3 of G1 therefore expects `records_in = 10,001 − 5,000 = 5,001`.
5. `nc-datagen emit <g1|g2|g3> --out FILE` writes a golden fixture's ingress stream: the same bytes as the generator's `g1()`, `g2()` and `g3()`, without running a runtime.

## Open Questions & Future Decisions

### Deferred
1. Whether the relay also runs in other leg orders (for example Rust → Go → Elixir).
2. Infra formulas, and the schema of the measured-constants file.
3. Cold-path query catalog.
4. GPU parity input sizes, how the exhibit matches dead-lettered records to the CPU DLQ, and whether it also runs over G2's Zipf distribution.

## References

- `docs/high-level-design.md` § Approach 5 (namespace dependency boundary), § System Design, § Success Metrics (Cross-Runtime Handshake)
- `docs/intent/libraries/state/state-design.md` §§ 4–7 (file format, commit, restore, canonical export) and `state-specs.md` (`NC-LIB-STATE-031`, `-038`, `-047`)
- `docs/intent/libraries/runtime/runtime-design.md` §§ 4, 7 (barriers and stop-at-epoch; CLI, stop line and exit codes)
- `docs/intent/libraries/conformance/conformance-design.md` (datagen, goldens, reference operators)
