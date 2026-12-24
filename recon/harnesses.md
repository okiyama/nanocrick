# Recon: the existing attack harnesses, and how gym/card-year gets under them

Read at `main` = `58b6b62` in `~/projects/nanocrick-main` (paths below are relative to it). Nothing in the worktree was changed.
Marks: **[ran]** = I executed it; **[read]** = from source only.

What I executed, all in scratch outside the repository:
- `nc-conformance crash` twice, with the binaries already in `target/` (built 5 Dec; the last commit touching cli/core/runner is of the same day; I did not rebuild).
- A throwaway crate (Appendix) with path dependencies on the published crates: a 4-operator chain on layout `0x80` / profile `0x8000`, under `SimStorage` and under real self-inflicted SIGKILLs.
- One experiment on whether a digest comparison notices a lost savepoint (section 6, W1).

Bottom line: everything asked for in (a) to (d) works from `gym/` through public API. No engine or conformance code has to change. The `crash` and `matrix` subcommands themselves are NOT reusable: they are hard-wired to the fraud/tally chains and fixtures.

---

## 1. SimStorage

### Seam
- Trait `nc_core::savepoint::Storage`, `crates/nanocrick-core/src/savepoint.rs:690`:

```rust
pub trait Storage {
    type File;
    fn open(&mut self, path: &Path, mode: OpenMode) -> std::io::Result<Self::File>; // OpenMode::{Read, ReadWrite, CreateTruncate}
    fn exists(&mut self, path: &Path) -> std::io::Result<bool>;
    fn len(&mut self, f: &mut Self::File) -> std::io::Result<u64>;
    fn set_len(&mut self, f: &mut Self::File, len: u64) -> std::io::Result<()>;
    fn write_at(&mut self, f: &mut Self::File, offset: u64, buf: &[u8]) -> std::io::Result<()>;
    fn read_at(&mut self, f: &mut Self::File, offset: u64, buf: &mut [u8]) -> std::io::Result<()>;
    fn sync_data(&mut self, f: &mut Self::File) -> std::io::Result<()>;
    fn start_writeback(&mut self, f: &mut Self::File) -> std::io::Result<()> { .. } // default: no-op
    fn rename(&mut self, from: &Path, to: &Path) -> std::io::Result<()>;
    fn sync_dir(&mut self, dir: &Path) -> std::io::Result<()>;
    fn remove(&mut self, path: &Path) -> std::io::Result<()>;
}
```

- Injected at `PipelineBuilder::storage<S: Storage + Send + 'static>(self, s: S) -> Self`, `crates/nanocrick-core/src/pipeline/mod.rs:616`. Default `FsStorage` (`savepoint.rs:724`, public, `Copy + Default`, so it can be wrapped).
- It covers savepoint files ONLY. Source, egress and DLQ go through the `Source` (`pipeline/mod.rs:376`) and `Sink` (`:403`) traits, which are separate seams.
- `SimStorage::new(&SimWorld)` `crates/nanocrick-dst/src/storage.rs:26`; `SimSource::new(&SimWorld, Arc<[WireRecord]>)` `io.rs:17`; `SimSink::new(&SimWorld, SinkKind)` `io.rs:58`.

### Fault kinds, and how each is scheduled

| Fault | Where | Scheduling |
|---|---|---|
| `Fault::Crash`: apply the op, then every storage/sink call fails | `world.rs:126` | `Trigger::Op(n)` (n-th storage op of the current run) or `Trigger::Point(Point, epoch)`; `world.rs:115` |
| `Fault::TornWrite { at_byte }`: first `at_byte` bytes of a `write_at` land, then crash | `world.rs:128` | as above; only on a `write_at` longer than `at_byte` |
| Bit flip, between runs | `case::flip_bit(&SimWorld, newer: bool, Region, pick: u64, slot_count: u64) -> Option<FlipExpect>` `case.rs:222` | caller; six `Region`s, `case.rs:24` |
| Slow sink | `SlowSink { sink, at_push, ticks }` `world.rs:146`; stall loop `io.rs:74` | n-th push of the run; ends after `ticks` source records, exhaustion, or 10,000 idle polls |
| Garbage tail on both sinks | `case::append_garbage(&SimWorld, &mut SplitMix64)` `case.rs:190` | caller, before each restart; whole records only |

Every fault fires at most once per plan. Plans: `FaultPlan::new(impl IntoIterator<Item = (Trigger, Fault)>)`, `.with_stalls(..)` (`world.rs:164`), assigned with `world.lock().plan = ..`.
Points (`world.rs:81`): `TmpWritten, TmpSynced, Renamed, DirSynced` (epochs 1 and 2, creation commits), `PayloadPartial(j), HeaderWritten, Synced` (later epochs, in place).

**Not modelled:** short reads or writes that return, EIO/ENOSPC as a returned error, loss of unsynced data, write reordering, a torn (partial-record) sink write, crash during sink truncation, sidecar faults. (Errors returned at each storage op of a commit are covered separately in `crates/nanocrick-core/tests/storage.rs:301`, for `ErrorKind::Other`.)

### Seeding and the property suite
- `NC_SIM_SEED` (default 42, decimal or `0x`), `NC_SIM_CASES` (default 64): `seeds.rs`. Case 0 uses the seed itself, case i the i-th SplitMix64 output, so `NC_SIM_SEED=<case seed> NC_SIM_CASES=1` reproduces one case.
- "Virtual clock" = source position in records (`world.clock()`), not time.
- `case::run_case` (`case.rs:282`) asserts: baseline runs; operation log identical under another partition/batch/ring; after 0-3 faults with restarts under new settings, egress, DLQ and export equal the baseline; a flipped image is rejected or avoided; fsync order from the log (`scenario::order_violations` `scenario.rs:269`); drain and stall bounds (`run_violations` `:325`); equality with the 30-line HashMap oracle (`oracle.rs:25`).
- Sweeps in `crates/nanocrick-dst/tests/sim.rs`: torn header at 132 byte offsets for epochs 3 and 4 (`:854`), all 131,072 single-bit flips of a small image (`:870`), restore flips (`:896`), slow sinks (`:918`).
- Logged long run (`RESULTS.md`): 1000 cases, 866 crashes, 450 torn, 152/152 flips detected.

### Can a custom pipeline be driven? YES, but not through `run_once`/`run_case` [ran]
`scenario::pipeline` (`scenario.rs:136`) hard-codes `.profile(ACCOUNT).layout(FRAUD_AUTH)`, `Partition` (`:29`) is an enum of three splits of three operators, and `run_case` generates the fraud stream and calls the fraud oracle. Write a ~15-line equivalent of `run_once`:

```rust
let (start, epoch) = scenario::export(&world).map_or((0, 0), |(_, h)| (h.ingress_record_offset, h.epoch_id));
let epochs = stream::predicted_epochs(&recs, slots, start, epoch, None);
world.begin_run(epochs.clone(), slots);        // needed: restarts op indices, enables Trigger::Point
let r = Pipeline::builder()
    .source(SimSource::new(&world, recs.clone()))
    .sink(SimSink::new(&world, SinkKind::Egress)).dlq(SimSink::new(&world, SinkKind::Dlq))
    .savepoint(scenario::BASE)                 // must be BASE ("/sim/sp"): export() and flip_bit() look there
    .storage(SimStorage::new(&world))
    .operators(ops()).partition(p).profile(PROFILE).layout(LAYOUT)
    .slot_count(slots).batch_size(b).ring_capacity(ring).build()?.run();
let crashed = world.crashed(); let obs = world.take_run();
// restart: world.clear_crash(); case::append_garbage(&world, &mut rng); run again on the same world
```

Reusable unchanged on an application layout: `scenario::{export, outputs, differing, order_violations, log_shape}`, `case::{flip_bit, append_garbage, valid_images, place_faults}`, `stream::{predicted_epochs, barrier_offsets}`, `CommitTracker::points_of`, `seeds::*`.
`stream::*` validate with `FRAUD_AUTH`, which is harmless here: control records are checked without reference to the pipeline's layout (`validate.rs:71-78`), and only control records matter to those functions.
`run_violations` needs a `RunCfg`, whose `Partition` cannot say "4 stages"; call `order_violations` directly and re-state the two drain checks (`scenario.rs:327-346`) with the real stage count.
There is no hang guard unless you add one (`run_once` uses a thread and `recv_timeout`, 120 s).

Result: over 58 storage operations, every op crashed and every `write_at` also torn at half length = 80 faults, 80 fired, all recovered to baseline bytes, and `last_seek` equalled the surviving savepoint's offset each time. Splits `4`, `2,2`, `1,3`, `2,1,1`, `1,1,1,1` gave identical bytes and op logs.

---

## 2. Crash harness

Code: `conformance/runner/src/crash.rs`; CLI `nc-conformance crash [--out DIR] [--nc-rust BIN] [--nc-rust-fault BIN] [--random-iterations N]` (default 50). A smaller twin lives in `crates/nanocrick-cli/tests/crash.rs` (`cargo test -p nc-cli --features fault-inject`).

**Two kill mechanisms**
1. Named points. `fault(point, epoch)` in `savepoint.rs:28`, compiled under `nanocrick-core`'s `fault-inject` feature, selected by env `NC_FAULT_POINT` + `NC_FAULT_EPOCH`; the process runs `kill -9 <self>`. Sites: `tmp_written:954`, `tmp_synced:957`, `renamed:960`, `dir_synced:963`, `payload_partial:993/1007`, `header_written:1039`, `synced:1041`. Harness runs 7 points x epochs {1, 2, 3, 10} = 28 pairs, partition `3` only. The feature belongs to the core crate, so ANY binary that turns on `nanocrick-core/fault-inject` has the points. (`cli_panic`, `cli.rs:308`, is a separate panic trigger, not a kill.)
2. External. Spawn in its own process group, sleep a seeded number of microseconds, `kill -s KILL -- -<pgid>` (`crash.rs:88`).

**Recovery and comparison** (`crash.rs:60`): append 424 bytes of `0xAB` to egress and DLQ, restart once without fault variables, require exit 0, run `savepoint export`, compare three SHA-256 digests with an uninterrupted baseline.

**Tied to the reference chain?** Yes. `crash::run` always generates `K1` and passes `FRAUD_CHAIN` with 3000 slots (`crash.rs:54,112`); `recover` and `random_kill` are private. `--nc-rust BIN` replaces the binary, not the workload. `nc-rust` cannot host foreign operators either (fixed `operator_by_name` registry).

**Reusable pieces** (public library `nc_conformance::cell`, already used by `gym/fraud-velocity`): `spawn_in_group(&mut Command)`, `kill_group(u32)`, `run_limited(&mut Command, Option<Duration>) -> Result<Finished, String>`, `sha256_file(&Path)`, `Digests { egress, dlq, export }` with `differing`, `append_garbage(&Path)`, `time_limit()`, `Tally`, `RunDir`, `RunSpec`, `Chain`, `Exe`.

**CLI contract if you use `RunDir::run` and `RunDir::digests`** (`cell.rs:252,297`):
- `BIN run --in F --out D/egress.bin --dlq D/dlq.bin --savepoint D/sp --profile P --layout L --slots N --operators OPS --partition a,b [exe flags] [--batch B] [--ring R] [--verify-ownership]`
- `BIN savepoint export D/sp --out D/export.bin`
- Exit 0 on success; last non-empty stderr line is the JSON stop line. Codes (`nanocrick-core/src/lib.rs:36`): 64 usage, 65 invalid data or savepoint, 66 input missing, 70 invariant/operator, 74 I/O, 78 configuration.
- `RunSpec.chain` is `&'static Chain` with public fields, so a card-year chain can be declared in `gym/`.

---

## 3. Matrix runner

Code `conformance/runner/src/matrix.rs`; CLI `nc-conformance matrix [--out DIR] [--golden DIR] [--nc-rust BIN] [--fixture G] [--runtime R] [--partition P] [--batch B] [--ring R] [--verify on|off]`, filters repeatable.
- Axes: fixtures g1, g2, g3, a1; runtime `nc-rust-native` / `nc-rust-c-ffi`; partitions `3`, `2,1`, `1,1,1` (a1: `2`, `1,1`); batch 1, 7, 4096; ring 2, 1024; ownership check on/off. 216 + 48 = 264 cells.
- Goldens: `conformance/fixtures/<g>/{egress,dlq,export}.sha256`, lowercase hex, committed; outputs are not. One fresh directory per cell, deleted on success. Rows go to `matrix.tsv`. Exit 0 pass, 1 fail, 2 incomplete, 64 usage (including a filter that selects nothing).
- Reuse for another workload: **no**. Axes are `const`, `fixture_cells` and `write_fixture` are closed matches. Copy the shape (about 40 lines) on `nc_conformance::cell`.
- Engine limits for our own axes: ring capacity a power of two in 1..=2^20, batch 1..=2^20, at most 16 operators, partition entries >= 1 summing to the operator count.

---

## 4. Process-level details

- **Kill instants:** SplitMix64 seed `0x43524153485F4B31`, `delay = next() % (2 x W)` microseconds, W = one measured uninterrupted run (`crash.rs:217`).
- **The delays are seeded, the landings are not [ran].** Two back-to-back runs, same seed, near-idle machine: windows 189,668 and 191,738 us; 29 kills before exit (28 after the first commit) in one, 38 (34) in the other. W is re-measured each time and scheduling does the rest. This cannot serve as "a seeded kill schedule" that someone else replays.
- **Flakiness:** the window scales with W; a kill that arrives after exit is accepted; there are no retries. AGENTS.md says to run gates one after another and to rerun a lone failure.
- **Timeouts:** 900 s per invocation, or `NC_CONFORMANCE_TIMEOUT_S`; on expiry the whole process group is killed.
- **Binaries:** `NC_RUST_BIN` / `NC_RUST_FAULT_BIN`, else built into `conformance/runner/target/nc-rust[-fault]/`. Separate target directories matter: a `fault-inject` build in the shared `target/` overwrites the plain binary.
- **Scratch:** tests use `CARGO_TARGET_TMPDIR` (`target/tmp`); the CLI defaults to `conformance/runner/target/conformance/<sub>`. Directories are kept on failure.
- **Cost [ran]:** full `crash` (78 checks) 11.8 s, for 10,001 records. My sweep: 174 process launches on a 6,001-record stream in 11.2 s.

---

## 5. Recommendation

### (a) kill -9 at seeded points and at every barrier: wrap the public seams, do not use `fault-inject`
In the card-year binary, run over `KillStorage` (a `Storage` over `FsStorage`), plus `KillSource` and `KillSink` over `FileSource` and `FileSink`. Each counts its calls; at the chosen index it performs the call (optionally only a prefix of a write) and sends itself SIGKILL. It is the real binary, real files and a real kill.
- **Replayable:** the storage op sequence depends only on the stream, slot count, profile, tick setting and files present, not on partition, batch or ring (`NC-CORE-STATE-066`; sim-design 4.2). Storage index k is the same instant on any machine. Source indices are exact as ingress positions, but in a multi-stage split the downstream progress at that moment varies. Sink push counts vary between runs in multi-stage splits, so key those on *records pushed*, not on calls.
- **Every barrier:** run once in the simulator, take the op log, map ops to (point, epoch) with `CommitTracker::points_of(&log, restore_ops, epochs, slots)`, and kill at each. This also reaches ops that have no named point (`set_len`, the trailer write, the data fsync before the header).
- **Seeded schedule:** `(seed, life) -> (seam, index, tear)` from SplitMix64; the parent relaunches itself (`current_exe`) until a life finishes. Change partition, batch and ring per life. Include kills during restore: the first ~8 storage ops of a restarted life.
- **Proven [ran]:** 58 ops, each killed (writes cut at 100 bytes), then killed AGAIN during the restart, then recovered under a different split: 116/116 SIGKILLs, all three artifacts identical every time.
- Keep a small external random-kill loop (`spawn_in_group` + `kill_group`) for instants between seam calls, and label it non-replayable.
- Sizing: exhaustive per-op kills on a small year (few accounts, all barriers); a seeded sample on the full year.

### (b) Torn writes and bit rot
Use the `run_once` equivalent of section 1 with our operators, our stream and an independent card oracle. Sweep: crash at every op; tear every `write_at` at several lengths, and header writes at every byte 0..128; flip a seeded bit in each `Region` of the older, the newer and the only image; stalls on both sinks.
Expected outcomes: one valid image left and flipped gives `NC-E-SAVEPOINT-INVALID`, not recovery. A torn header at epoch N followed by a flip in the surviving image is therefore unrecoverable by design (confirmed [ran]), so bit rot must not be mixed into the "same digest" command unless two images are valid.

### (c) Topology matrix
Own loop: all compositions of the operator count (2^(n-1)) x batch {1, 7, 4096} x ring {1, 2, 1024} x ownership check on/off, small year; spot cells on the full year. In-process over `SimWorld` for breadth, a few cells through the binary. Compare with a committed golden AND with the oracle.

### (d) One command
`card-year run --seed S` prints the digest; `card-year run --seed S --kill-seed K` prints the same digest plus the kill list; `card-year attack` runs (a), (b), (c). The digest should hash egress, DLQ and `savepoint::export(&Path, &Path)` (`savepoint.rs:544`; public, no CLI needed).
Dependencies: `nanocrick`/`nanocrick-core`, `nanocrick-abi`, `nanocrick-datagen`, `nanocrick-dst` (brings `proptest` into a normal dependency if `attack` lives in the binary), and `nc-conformance` for the process helpers.

### Edits outside gym/
Unavoidable, but not in `crates/` or `conformance/`: the root `Cargo.toml` `members` entry (and `Cargo.lock`), the `docs/intent/gym/` nodes, and the AGENTS.md gate line.

**Cross-segment requests: none required.** Optional:
1. `nanocrick-dst`: let `scenario::{pipeline, run_once}` take layout, profile and arbitrary stage sizes. Saves ~40 lines per workload.
2. `conformance/runner`: count kills in the verdict and check that recovery resumed (W1, W2). This is a weakness in the existing gate, worth reporting whatever card-year does.
3. `nanocrick-dst`: a "lose unsynced writes" fault (W3).

Documentation conflict to know about: AGENTS.md:9 and the HLD say `gym/` depends on `crates/` alone; `docs/intent/gym/hld-gym.md:12` says `crates/` and `conformance/`, and `fraud-velocity` does use `nc-conformance`. If AGENTS.md is taken literally, write the ~60 lines of process helpers in the gym.

---

## 6. Where a green result can mean nothing

- **W1. Final-digest equality does not show that recovery used the savepoint [ran].** I killed `K1` at `synced@7`, DELETED both savepoint files, and restarted: exit 0, all three digests equal the baseline, because the engine replays from record 0 deterministically. The crash harness would report "recovered, match". The only visible difference is the stop line: `records_in` 10001 and `epochs_committed` 10, against 3001 and 3 for a true resume. `run_case` has the same gap after a crash (it checks `last_seek` only for flips; the torn-header sweep does check it). **Card-year must assert the resume point after every kill**: `records_in == total - surviving ingress_record_offset`.
- **W2. The random loop passes with zero effective kills.** `Landed::Exited` counts as passed, and the test only looks for the words "killed before exit" (`tests/crash.rs:67`), which "0 killed before exit" satisfies. 21 of 50 and 12 of 50 iterations were such no-ops in my two runs. Fail when the number of delivered kills is below the plan.
- **W3. No harness tests durability across power loss.** `kill -9` leaves the page cache intact and `SimStorage` treats every write as durable at once. A missing fsync is caught only by the order checks (op log, `strace` for creation commits, sink-sync order in `nanocrick-core/tests/runtime.rs:559`). Claim "survives kill -9", not "survives power loss", unless we add a wrapper that drops unsynced writes; the `Storage` and `Sink` seams allow that from `gym/`.
- **W4. One crash per run, one restart.** The crash harness never kills a recovery. The simulator can, but only by chance.
- **W5. Named points are partition `3` only, at epochs 1, 2, 3 and 10.** All are inside the savepoint commit; none is in sink push/sync, restore, sink truncation or between barriers.
- **W6. Empty or thin outputs.** Digests of empty files match. `K1` has 54 egress and 10 DLQ records out of 10,001. Assert non-zero counts per message type and per DLQ reason.
- **W7. Baseline from the same build.** Crash and sim compare the engine with itself; a deterministic wrong answer passes. Only goldens and the oracle catch that, and the sim oracle reuses the engine's `validate` and `merkle_root`.
- **W8. The tail after the last CHECKPOINT is not in the export.** EOF never commits. End the year with a CHECKPOINT, then END_OF_STREAM.
- **W9. Faults that never fire.** The property suite asserts only that at least one storage fault fired in total. Print and assert fired counts per kind.
- **W10. Garbage tail shape.** The crash harness always appends the same 424 bytes; the simulator appends whole records only. Vary it, including partial records.

## Not verified
- The full existing gates (`cargo test`) were not run; I did not check `baseline-gate.log`.
- `KillSource` and `KillSink` are a design, not executed. Only the storage wrapper was.
- Tick handlers under faults: read, not run with an application chain. (A handled TICK marks the whole table dirty, `exec.rs:539`, so the next commit writes every slot page; relevant to daily or monthly ticks on a large table.)
- `SlowSink` and the sidecar path (`Source::sidecar_offset`) with a custom chain: not run.

---

## Appendix: the prototype that was run

Dependencies: `nanocrick-abi`, `nanocrick-core`, `nanocrick-dst`, `nanocrick-datagen` by path. Built `--release --offline` in 5 s.

```rust
use nc_abi::{layout, profile, status, bytemuck::Zeroable, OpCtx, WireRecord, NC_ABI_VERSION};
use nc_core::pipeline::*;
use nc_core::savepoint::{self, FsStorage, OpenMode, Storage};
use nc_core::NcError;
use nc_dst::{scenario::{self, Outcome, RunCfg, RunResult}, case, stream, Fault, FaultPlan, Point, SimSink, SimSource, SimStorage, SimWorld, SinkKind, Trigger};
use std::path::Path;
use std::sync::Arc;
use std::os::unix::process::ExitStatusExt;
const LAY: u8 = layout::APP_FIRST; const PROF: u16 = profile::APP_FIRST; const SLOTS: u64 = 3000;
struct Op(usize);
impl Operator for Op {
    fn info(&self) -> OpInfo { OpInfo { name: "p", abi_version: NC_ABI_VERSION, layout_id: LAY, profile_id: PROF, owned_slot_bytes: 0xFFFFu64 << (16 * self.0), owned_scratch_bytes: 0, algebra: Algebra::default() } }
    fn apply(&mut self, c: &OpCtx, r: &mut WireRecord, s: SlotRef<'_>) -> Verdict {
        if self.0 == 0 && r.primary_value == 0 { return REJECT; }
        let o = 16 * self.0; s.set_u64(o, s.get_u64(o).wrapping_mul(31).wrapping_add(r.primary_value as u64)); s.set_u64(o + 8, r.sequence_id);
        if c.op_index + 1 == c.op_count && r.sequence_id % 3 == 0 { EMIT } else { PASS }
    }
}
fn ops() -> Vec<Box<dyn Operator>> { (0..4).map(|i| Box::new(Op(i)) as Box<dyn Operator>).collect() }
fn recs() -> Vec<WireRecord> {
    let mut g = nc_datagen::SplitMix64::new(7); let mut v = vec![];
    for i in 0..6000u64 { let mut r = WireRecord::zeroed();
        if i % 1000 == 999 { r.status_flag = status::CHECKPOINT; r.sequence_id = i / 1000 + 1; } else { r.status_flag = status::NORMAL; r.layout_id = LAY; r.sequence_id = i + 1; r.domain_id = (g.next() % SLOTS) as u32; r.primary_value = (g.next() % 100) as i64; }
        r.timestamp_ns = i + 1; v.push(r); }
    let mut e = WireRecord::zeroed(); e.status_flag = status::END_OF_STREAM; v.push(e); v
}
fn base(b: PipelineBuilder) -> PipelineBuilder { b.operators(ops()).profile(PROF).layout(LAY).slot_count(SLOTS) }
// ---- (a) self-killing storage over the real file system
extern "C" { fn kill(pid: i32, sig: i32) -> i32; }
fn die() -> ! { unsafe { kill(std::process::id() as i32, 9); } loop { std::thread::sleep(std::time::Duration::from_secs(1)) } }
struct Kill { n: u64, at: u64, tear: Option<usize> }
impl Kill { fn after<T>(&mut self, r: std::io::Result<T>) -> std::io::Result<T> { let k = self.n; self.n += 1; if k == self.at { die() } r } }
impl Storage for Kill { type File = std::fs::File;
    fn open(&mut self, p: &Path, m: OpenMode) -> std::io::Result<Self::File> { let r = FsStorage.open(p, m); self.after(r) }
    fn exists(&mut self, p: &Path) -> std::io::Result<bool> { let r = FsStorage.exists(p); self.after(r) }
    fn len(&mut self, f: &mut Self::File) -> std::io::Result<u64> { let r = FsStorage.len(f); self.after(r) }
    fn set_len(&mut self, f: &mut Self::File, l: u64) -> std::io::Result<()> { let r = FsStorage.set_len(f, l); self.after(r) }
    fn write_at(&mut self, f: &mut Self::File, o: u64, b: &[u8]) -> std::io::Result<()> { let n = if self.n == self.at { self.tear.unwrap_or(b.len()).min(b.len()) } else { b.len() }; let r = FsStorage.write_at(f, o, &b[..n]); self.after(r) }
    fn read_at(&mut self, f: &mut Self::File, o: u64, b: &mut [u8]) -> std::io::Result<()> { let r = FsStorage.read_at(f, o, b); self.after(r) }
    fn sync_data(&mut self, f: &mut Self::File) -> std::io::Result<()> { let r = FsStorage.sync_data(f); self.after(r) }
    fn start_writeback(&mut self, f: &mut Self::File) -> std::io::Result<()> { let r = FsStorage.start_writeback(f); self.after(r) }
    fn rename(&mut self, a: &Path, b: &Path) -> std::io::Result<()> { let r = FsStorage.rename(a, b); self.after(r) }
    fn sync_dir(&mut self, d: &Path) -> std::io::Result<()> { let r = FsStorage.sync_dir(d); self.after(r) }
    fn remove(&mut self, p: &Path) -> std::io::Result<()> { let r = FsStorage.remove(p); self.after(r) }
}
fn child(d: &Path, at: u64, tear: Option<usize>, part: &[usize]) -> Result<RunReport, NcError> {
    base(Pipeline::builder()).source(FileSource::open(&d.join("in.bin"))?).sink(FileSink::open(&d.join("e"))?).dlq(FileSink::open(&d.join("q"))?).savepoint(d.join("sp")).storage(Kill { n: 0, at, tear }).partition(part).batch_size(64).ring_capacity(4).build()?.run()
}
fn arts(d: &Path) -> [Vec<u8>; 3] { savepoint::export(&d.join("sp"), &d.join("x")).unwrap(); ["e", "q", "x"].map(|f| std::fs::read(d.join(f)).unwrap()) }
// ---- (b) SimStorage over an application chain
fn sim(w: &SimWorld, s: &Arc<[WireRecord]>, part: &[usize], batch: usize, ring: usize) -> RunResult {
    let (st, ep) = scenario::export(w).map_or((0, 0), |(_, h)| (h.ingress_record_offset, h.epoch_id));
    let epochs = stream::predicted_epochs(s, SLOTS, st, ep, None);
    w.begin_run(epochs.clone(), SLOTS);
    let p = base(Pipeline::builder()).source(SimSource::new(w, s.clone())).sink(SimSink::new(w, SinkKind::Egress)).dlq(SimSink::new(w, SinkKind::Dlq)).savepoint(scenario::BASE).storage(SimStorage::new(w)).partition(part).batch_size(batch).ring_capacity(ring).build().unwrap();
    let outcome = Outcome::Returned(p.run()); let crashed = w.crashed();
    RunResult { outcome, crashed, obs: w.take_run(), cfg: RunCfg { batch, ring, ..scenario::BASELINE }, epochs }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let parts: [&[usize]; 5] = [&[4], &[2, 2], &[1, 3], &[2, 1, 1], &[1, 1, 1, 1]];
    if a.len() > 1 { let t = a[3].parse().ok(); let r = child(Path::new(&a[1]), a[2].parse().unwrap(), t, parts[a[4].parse::<usize>().unwrap()]); println!("{r:?}"); std::process::exit(r.is_err() as i32) }
    let s: Arc<[WireRecord]> = recs().into();
    let bw = SimWorld::new(); let b = sim(&bw, &s, &[4], 4096, 1024); println!("sim base {:?} ops {} epochs {:?} order {:?}", b.outcome, b.obs.log.len(), b.epochs, scenario::order_violations(&b.obs.log));
    let want = scenario::outputs(&bw); println!("sizes {} {} {}", want.egress.len(), want.dlq.len(), want.export.len());
    for p in parts { let w = SimWorld::new(); let r = sim(&w, &s, p, 7, 2); assert_eq!(scenario::log_shape(&r.obs.log), scenario::log_shape(&b.obs.log)); assert_eq!(scenario::outputs(&w), want); }
    let (mut crashed, mut n) = (0, 0);
    for op in 0..b.obs.log.len() as u64 { for torn in [false, true] { let l = &b.obs.log[op as usize]; if torn && (l.method != nc_dst::world::Method::WriteAt) { continue }
        let w = SimWorld::new(); w.lock().plan = FaultPlan::new([(Trigger::Op(op), if torn { Fault::TornWrite { at_byte: l.length as usize / 2 } } else { Fault::Crash })]);
        let r = sim(&w, &s, parts[n % 5], 64, 4); n += 1; if r.crashed { crashed += 1; w.clear_crash(); case::append_garbage(&w, &mut nc_datagen::SplitMix64::new(op)); let e = scenario::export(&w).map(|(_, h)| h.ingress_record_offset).unwrap_or(0); let r2 = sim(&w, &s, parts[(n + 1) % 5], 7, 2); assert!(matches!(r2.outcome, Outcome::Returned(Ok(_)))); assert_eq!(r2.obs.last_seek, Some(e)); }
        assert_eq!(scenario::outputs(&w), want, "op {op}"); } }
    println!("sim sweep: {n} faults, {crashed} crashed, all match");
    let w = SimWorld::new(); w.lock().plan = FaultPlan::new([(Trigger::Point(Point::HeaderWritten, 4), Fault::TornWrite { at_byte: 57 })]); let r = sim(&w, &s, &[4], 64, 4); println!("named point torn: crashed {}", r.crashed);
    w.clear_crash(); println!("flip {:?}", case::flip_bit(&w, true, case::Region::Slots, 12345, SLOTS)); let r = sim(&w, &s, &[4], 64, 4); println!("after torn epoch 4 + flip of newest valid: {:?} seek {:?}", r.outcome, r.obs.last_seek);
    // real kills
    let exe = std::env::current_exe().unwrap(); let root = exe.parent().unwrap().join("kills");
    let t0 = std::time::Instant::now(); let fresh = |n: &str| { let d = root.join(n); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); nc_datagen::write_file(&d.join("in.bin"), &s).unwrap(); d };
    let spawn = |d: &Path, at: u64, tear: Option<usize>, p: usize| std::process::Command::new(&exe).arg(d).arg(at.to_string()).arg(tear.map_or("-".into(), |t| t.to_string())).arg(p.to_string()).stdout(std::process::Stdio::null()).status().unwrap();
    let d = fresh("base"); assert!(spawn(&d, u64::MAX, None, 0).success()); let real = arts(&d); assert!(real[0] == want.egress && real[1] == want.dlq && real[2] == want.export); println!("file run == sim run");
    let mut killed = 0; let mut total = 0;
    for op in 0..b.obs.log.len() as u64 { let d = fresh("k"); let st = spawn(&d, op, Some(100), op as usize % 5); if st.signal() == Some(9) { killed += 1 } total += 1;
        let st2 = spawn(&d, 3, None, 0); if st2.signal() == Some(9) { killed += 1 } total += 1; // second crash, during restore
        assert!(spawn(&d, u64::MAX, None, (op as usize + 1) % 5).success()); assert!(arts(&d) == real, "op {op}"); }
    println!("real kill sweep: {killed}/{total} SIGKILL, all recovered and match, {:?}", t0.elapsed());
}
```
