# Break hunt: working state

Started 2027-01-01 about 22:20 (clock.log: `back 0` in the last five minutes before the start).

- Clone: `~/projects/cy-scratch/hunt.nYWK/repo`, detached at `791b015f` (`main`). Scratch for runs: `~/projects/cy-scratch/hunt.nYWK/w/`.
- Built there: `target/release/{card-year,nc-rust,nc-datagen}`, `target/fault/debug/nc-rust` (`--features fault-inject`), debug test programs of `nanocrick-core` and `nanocrick-dst`, release `sim` test program of `nanocrick-dst`.
- `BREAKS.md` read: B-001 to B-107 on `main` (title, class, status, root cause of each; B-108 to B-111 exist on `cc/v5` only, titles read).

## Read so far (whole files)

`crates/nanocrick-core/src/`: `savepoint.rs`, `state.rs`, `restore.rs`, `validate.rs`, `pipeline/exec.rs`, `pipeline/io.rs`, `pipeline/mod.rs`, `pipeline/ring.rs` (to the tests). `crates/nanocrick-cli/src/cli.rs`. `crates/nanocrick-ingress/src/`: `engine.rs`, `eval.rs`, `ticket.rs`, `mapping.rs` to line 330. `docs/intent/core/state/state-specs.md`. `gym/card-year/README.md` to "Rules version 2".

## Running

- DST property suite at seeds 20270101, 990001, 0xC0FFEE11, 31337, 8675309, 3000 cases each (`target/dst-seeds.sh`, log `target/dst-seeds.log`).
- Two readers of my own: the judge `check` (scratch `w/sub-check/`) and the judge `compare` plus small worlds at edge parameters (scratch `w/sub-compare/`).

## Suspicions, not yet run

1. `nc-rust savepoint export B --out F` with `F.tmp` a symbolic link to `B.a`: `write_synced` opens `F.tmp` with create and truncate and follows the link, so the older image is overwritten with the newer one's bytes (NC-CORE-STATE-045 says export never writes `B.a`); both files then hold one epoch and the next run ends with `NC-E-INVARIANT`.
2. `nc-rust run --in` on a pipe or FIFO: `FileSource::open` takes the length from `metadata`, which is 0, so the run reads nothing and exits 0.
3. `nc-rust run` with `--in`, `--out`, `--dlq` or the savepoint naming one file: nothing compares them; a fresh start truncates the sinks.
4. Ingress sidecars (`slab.bin`, interner, rejects) are created by `restore_sidecar` with no directory sync (B-010's shape for the slab).

## Confirmed by running (22:30 to 22:35), to be written up in HUNT.md

Tiny `nc-rust` / `nc-ingest` / `nc-datagen` probes were run directly under `nice -n 19 timeout`, not through a queue: they
are no test and no `card-year` program, each is one thread for under two seconds. Everything of `card-year` and every test
program went through `slot.sh`.

- **H-1** `nc-ingest transcode`: one JSONL line with 20,000 nested `[` (40 KB) → `thread 'main' has overflowed its stack`,
  SIGABRT, exit 134, no stop line, `out.bin.tmp` and `rej.jsonl.tmp` left. 3 of 3. Depth 9,000 passes; memory grows with
  the square of the depth (31 MB at 5,000, 388 MB at 20,000). Cause: `from_raw` in `crates/nanocrick-ingress/src/json.rs`
  recurses per level and re-parses the rest of the text at each. Script `h1/repro.sh`.
- **H-2** `nc-ingest transcode` that fails at publish (`--slab` names a directory; or two outputs name one file) exits 74 but
  has already replaced `--out` and leaves a `.tmp` (NC-INGRESS-CLI-004). `w/ingest` T1 to T4.
- **H-3** `nc-rust run --in` on a pipe or FIFO: exit 0, `records_in 0`, nothing read (length from `metadata`). `w/e3`.
- **H-4** `nc-rust savepoint export sp --out F` with `F.tmp` a symbolic link to `sp.a`: exit 0, `sp.a` overwritten with the
  bytes of `sp.b`, `F` becomes the link; next run `NC-E-INVARIANT ... both hold epoch 4` (NC-CORE-STATE-045). `w/e1`.
- **H-5** (small) `nc-rust run` with one path for two files: `--out X --dlq X` exit 0 and a resume cuts the shared file to
  the DLQ offset; `--in X --out X` empties the input; `--out sp.a` exit 0 with the egress gone. `w/e2`.
- `nc-rust` under `ulimit -n 6..8`: clean `NC-E-IO` exit 74 or success. Nothing.
- DST property suite, 3,000 cases each: seeds 20270101 and 990001: mismatches 0.

## Update 22:58 (after the first context compaction)

- `HUNT.md` now exists with H-1 to H-5 as proposed entries; each reproduced 3 of 3 with its script (`h1/` … `h5/repro.sh REPO`). H-4 also with a hard link (`h4/repro.sh REPO hard`).
- New tools beside this page:
  - `fz/fz.py NC_RUST WORKDIR FIRST_SEED CASES`: differential runs of `nc-rust` over hostile streams (reference run, 4 variants of partition, batch, ring, operator implementation and ownership check, 3 chains of `--stop-at-epoch` restarts; with `FZ_FAULT_BIN=target/fault/release/nc-rust` also kills at the named fault points; with `FZ_BIG=1` tables of 131,072 to 262,145 slots). Case = seed.
    Running: seeds 52000000.. (plain, log `w/fz/fz-52000000.log`, 100 cases and 1,203 runs without a failure at 22:57), then 53000000.. (kills, `w/fzk/`), then 54000000.. (big, `w/fzb/`), all in the light queue.
  - `hdr/hdr.py NC_RUST NC_DATAGEN WORKDIR`: savepoint headers with a valid CRC and hostile fields, given to `savepoint verify|inspect|export` and `run`. Running, log `w/hdr.log`.
  - `h7/hunt_slabdir.rs`: model test of a power cut for the ingress sidecars (copied into the clone as `crates/nanocrick-ingress/tests/hunt_slabdir.rs`, untracked). Queued in a slot, log `w/h6-run1.log`. Expectation from reading: the sidecars are created in `restore_sidecar` and their directory is never synced; beside the savepoint they are covered by the savepoint's own directory sync, elsewhere not.
  - `h8/hunt_pq.rs`: writes a 100-row Parquet file for damage probes (in the clone as `tests/hunt_pq.rs`, untracked). Queued. Idea from reading `parquet.rs` `load` and `leaf`: a row group whose `num_rows` is larger than a required column's values: `v[i]` panics for unsigned, boolean, float and double columns, and signed and string columns invent null rows.
- Tried and held: `tried-reserved-key/repro.sh` (a top-level key `nanocrick` beside a value nested 128, 200 and 5,000 deep is still unclaimed as `reserved_key`; `serde_json`'s `IgnoredAny` does not recurse).
- `w/limits/r1.out` read: `card-year run|check|compare|export --fixture short` under `ulimit -n` 3 to 20: clean `NC-E-IO` exit 74 below the need, right digest from 14 up, and a rerun after every failure gives the reference digest. No break.
- `w/kills/run.sh`: my script's `check` step names the wrong directory (a killed run keeps only `kill-<seed>-<lives>/`), so its `check exit 66` lines mean nothing. The kill runs themselves: payments 9100017 and 9100018 exit 0 with one digest `9d2750f6…`.
- Small, seen by accident: `nc-ingest transcode --out` naming its own `--in`, or `--rejects` naming the mapping, replaces that file with exit 0 (same family as H-5).
- Subagents `sub-check` and `sub-compare` still running; nothing returned yet.

## Update 23:10

- **H-6 confirmed** (3 of 3, `h6/repro.sh`): `nc-rust` aborts with SIGABRT and no stop line when memory is refused, for `--slots 4294967296` and for a sparse 1 TiB file at `B.a` (`run`, `savepoint export`), also beside a valid newer `B.b`; `savepoint verify` refuses cleanly. In `HUNT.md`. Directory numbers moved: `h7/` is now the power-cut model of the sidecars, `h8/` the Parquet damage probe (`hunt_pq.rs`, `damage.py`), both still waiting for a slot.
- Tried and held (no break):
  - `hdr/hdr.py`: 2,436 commands over headers with a valid CRC and one hostile field (verify, inspect, export, run; image alone, newer, older): no panic, no signal, no timeout; log `w/hdr.log`. Only oddity: an image forged to `epoch_id` 0 skips the barrier check in `check_ingress` (`if h.epoch_id > 0`); no commit writes such an image.
  - `w/u/len.py`: 46 image files of odd lengths and slot counts (0 to full+64 KiB; slots 1 to 4,096 with matching and non-matching length): no panic.
  - `full/full.sh`: sinks and savepoint on a tmpfs of 180 to 660 kB in a private mount namespace (`unshare -rm`), partitions `3` and `1,1,1`: every failure is `NC-E-IO` exit 74 (image at creation, or `o.bin`), and the next run on a grown file system gives the reference egress, dead letters and export. 17 sizes.
  - `nc-rust` usage edges (`w/u`): `--slots`, `--batch`, `--ring`, `--partition`, `--stop-at-epoch` at 0, maxima and beyond: named refusals. Repeated flags are accepted and the last wins (`--slots 3000 --slots 10` runs with 10).
  - `nc-rust --out /dev/full`, `/dev/null`: refused with `NC-E-IO` (truncate gives EINVAL).
  - `nc-ingest` with a FIFO, `<(…)`, `/dev/null` as `--in`: reads them correctly (unlike `nc-rust`, H-3); a directory and a non-Parquet file are named refusals.
  - `w/ts`: 30 RFC 3339 strings and 36 number spellings through `timestamp: rfc3339`, `epoch_s`, `as: i64`, `as: u16`: every result as `NC-INGRESS-MAP-003` to `-009` say (second 60 is `bad_timestamp` by the requirement's own range).
  - `fz/fz.py` so far: seeds 52000000.. 200 cases, 2,380 runs, 0 failed; kill mode seeds 53000000.. 75 cases, 903 runs, 0 failed.
- New tool: `ichain/hunt_ingest_chain.rs` (in the clone as `crates/nanocrick-ingress/tests/hunt_ingest_chain.rs`, untracked): seeded chains of stopped runs of a pipeline fed by `JsonlSource` with coat check, interner and rejects, bytes appended to sidecars and sinks between lives; queued with `HUNT_SEED=71000000 HUNT_CASES=150`, log `w/ichain-71000000.log`.

## Update 23:30

- `HUNT.md` is complete as of now: H-1 to H-8 with proposed entries, suspicions, what held, what was read, seeds. H-7 (sidecars' directory never synced; model test `h7/hunt_slabdir.rs`: other directory → lost and `NC-E-INPUT-MISMATCH`, same directory → fine) and H-8 (one bit in a Parquet footer → panic, exit 70; `h8/repro.sh`, 3 of 3) are new since the last update.
- The machine is held by an exclusive run (`timeout 3000 cargo test … proof-core proof-errors`), and a second one (`timeout 2h`) waits behind it: nothing in a slot will start for a long time. Waiting in the slot queue, all mine, each writes its own log under `w/`:
  1. `hunt_pq` writer (→ `w/pq/k100.parquet`), then run by hand `h8/k.sh REPO w/pq/k100.parquet` (second part of H-8);
  2. `hunt_ingest_chain`, seeds 71000000.., 150 cases → `w/ichain-71000000.log`;
  3. two repeats of `hunt_slabdir` → `w/h7-run2.log`, `w/h7-run3.log` (then change "1 of 1" in the H-7 row of `HUNT.md`);
  4. `w/deep.sh` (H-1 inside a pipeline) → `w/deep-run1.log`;
  5. `w/kills/run.sh` (ten more kill runs) → `w/kills/run.log`.
- In the light queue: `fz.py` plain (52000000.., 450 cases clean), kills (53000000.., 325 cases clean), then big tables (54000000..).
- DST property suite: all five seeds passed (numbers in `HUNT.md` §3).
- To do at the end: fill the counts in `HUNT.md` §3 again, fold in the subagents' results as §5, delete build output in the clone (`cargo clean` in `repo/`, keep `w/` logs), hand back.

## Update 23:40: the slot queue (coordinator's message, RULES-main-pc.md line 42)

- Rule: at most two runs of one lane wait or run in `slot.sh`. My lane had 19 waiting (mine and the two subagents'). I stopped 17 waiting ones by process id (none had started) and the drivers that would have resubmitted them; the two oldest stayed: sub-compare's `drive.sh queue2.txt` and my `hunt_ingest_chain`.
- From now on everything of this lane enters through `w/lane.sh CMD…` (two places, `w/lane/place{1,2}.lock`; two holder processes keep the places for the two runs that were already in the queue). Both subagents were told (SendMessage) to use `lane.sh`, one run at a time each, Python through `light.sh`.
- My remaining runs are fed one at a time by `w/drive-hunt.sh` (log `w/drive-hunt.log`): kill runs fees 9100017, expiry 9100017, payments 9100019 (the other kill seeds of the first plan are dropped); `deep.sh`; two repeats of `hunt_slabdir`; the `hunt_pq` writer. The old `w/kills/run.sh` is stopped.
- In the light queue: `race/race.py` (does `savepoint export` beside a committing run ever say "no valid savepoint"?), log `w/race-run1.log`.

## Update 23:54

- The `compare` subagent returned: two findings, written into `HUNT.md` as H-9 (foreign image at the last epoch's name passes the lost-final-state check) and H-10 (relative link at `ingress.bin`), with `h9/repro.sh REPO` and `h10/repro.sh REPO`. I read both places in the code; my own run of the two scripts, three times each, is first in `w/drive-hunt.sh` (`w/verify-compare.sh` → `w/verify-compare.log`). Placeholders in `HUNT.md` to replace when it has run: `HUNTER_H9`, `HUNTER_H10`, `HUNTER_RERUN`; and `CHECK_SUBAGENT` in §5 when the `check` subagent returns.
- Trap: a waiting `slot.sh` that is killed leaves its child `flock 6` alive, and that child keeps the file descriptors it inherited, among them a place of `lane.sh`. After stopping a waiting run, look for `flock` processes whose parent is `init` and whose working directory is under `hunt.nYWK`, and stop them too.
- Lane now: in `slot.sh` my `hunt_ingest_chain` (has a slot, waits at the turnstile behind exclusive runs of 2 h and 3 h) and the check subagent's `run1.sh`; at the lane gate my `verify-compare.sh`.

## Update 00:48 (2 January)

- H-9 and H-10 confirmed by my own runs, 3 of 3 each (`w/verify-compare.log`). `hunt_ingest_chain` passed (150 cases). H-8 has a silent form now (`h8/drop.sh`, 3 of 3): one bit in the footer, 96 of 100 rows, exit 0.
- Running in the light queue: `h8/sweep.py` (every one-bit flip of `rows100.parquet`, log `w/pq-sweep-run1.log`), `race/race.py` (second try; the first had control records with a category, which are dead-lettered, so nothing committed), `fz.py` big tables (54000000..).
- `w/drive-hunt.sh` is at its kill runs (fees 9100017 first), then `deep.sh`, the H-7 repeats, the `hunt_pq` writer.
- Still to replace in `HUNT.md`: `CHECK_SUBAGENT` (§5).

## Update 01:12

- New: H-15 (`savepoint export` beside a committing run: `no valid savepoint`, 3 of 3 runs, `race/race.py`, logs `w/race-run{2,3,4}.log`). H-8 has the footer sweep (`h8/sweep.py`, `w/pq-sweep-run1.log`).
- The `check` subagent returned four findings, in `HUNT.md` as H-11 to H-14, scripts copied to `check/`. My own three runs of each wait in the slot queue (`w/verify-check.sh` → `w/verify-check.log`); placeholders `HUNTER_CHECK` (four table rows) and `HUNTER_CHECK_RERUN` (§5) are to be replaced when it has run.
- Both subagents have ended; nothing of theirs runs. In `slot.sh` for this lane: the kill run fees 9100017 (from `w/drive-hunt.sh`) and `verify-check.sh`.

## End, 03:00 (2 January)

- `HUNT.md` is complete: 15 confirmed breaks (H-1 to H-15), each run by the hunter three times or as its row says; no placeholder is left. H-9 to H-14 came from the two subagents and were run again by the hunter (`w/verify-compare.log`, `w/verify-check.log`).
- Since the last update: H-7 is 3 of 3 (`w/h7-run{1,2,3}.log`); H-1 inside a pipeline is confirmed from 5,000 nested brackets on (`w/deep-run1.log`, `w/deep-run23.log`); the one-column Parquet file gave invented rows as false rejects (`w/pq/k-on-k100.log`); kill runs fees 9100017, expiry 9100017, payments 9100019 exit 0.
- Nothing of this lane runs or waits: both drivers have ended, the light queue holds nothing of mine.
- Deleted in the scratch: `repo/target` (all builds), `w/race`, `w/sub-check/base` (six base run directories of the check subagent; its scripts make them again), the Parquet work directories. Kept: every script and log under `w/`, the two Parquet files `w/pq/{rows100,k100}.parquet`. The clone is at `791b015f` with four untracked copies of test files (`crates/nanocrick-ingress/tests/hunt_*.rs`); to run anything again, build first (`CARGO_BUILD_JOBS=4 nice -n 10 cargo build --release -p nc-cli -p nanocrick-ingress -p nc-gym-card`, and `cargo test --no-run` for the `hunt_*` tests).
- Where a successor could go on: the other direction of H-11 (a sealed wrong `sp.b`); the callers of `link_stream` other than `compare` and the kill run (H-10); the scripts the subagents left unrun (`w/sub-compare/drive-rest.sh`, `w/sub-check/batch9.sh`, `batch_fuzz4.sh`); `cc/v5`, which was not hunted; a one-bit sweep of the data pages of a Parquet file to its end (`h8/sweep.py … all` was cut at byte 1,288).
- `/mnt/c` had 44 GB free at 02:58 (77 GB at 23:00); none of the fall is this lane's scratch (192 MB at the end).
