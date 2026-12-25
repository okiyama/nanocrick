# prop-first-commit: report

Branch `claude/prop-first-commit`, head `c2087f2`. An engine proposal: nothing merges it, Julian rules on it. One page to read: `docs/intent/core/state/decisions/first-commit-after-restore.md`. For the inspector: `FOR-INSPECTOR.md`.

## What it does

A commit whose target file the store does not know (the first after a restore, the first to each file after a migrating restore, the one after a failed commit) writes a whole new image to `target.tmp`, syncs it, renames it over the target and syncs the directory. Before, it cut the older image and rewrote it in place, which could destroy the only image on the device. No byte of the format changes.

Cost: room for three images on disk while such a commit runs. `CommitStats::truncated` is gone, a change of the public API (changelog).

## B-072, before and after

The repro of the run notes, copied to `scratch/prop-first-commit/repro-{before,after}` with only the path to the engine changed. `evidence/repro-before.log`: killed after the header write of commit 5, power cut after operations 7 and 8 of commit 6: `NC-E-SAVEPOINT-INVALID`. `evidence/repro-after.log`: every one of the 20 lines restores epoch 4, 5 or 6.

## Test runs

Binaries built once with `nc-cargo test … --no-run`, then run from the package directory. The machine's load was 25 to 35.

| Target | Result |
|---|---|
| `nanocrick-core`, all targets (engine as in `27c2523`; `power_cut` again with `b6c916b`) | pass, but `wasm_build`: the target `wasm32-unknown-unknown` is not installed here, so the check is unavailable |
| `nanocrick-dst` | 41 passed |
| `nc-cli --features fault-inject`; `nc-conformance`, `nc-layout`; quickstart | pass |
| `nc-gym-fraud`, `nc-petri` | pass |
| `nc-ants` | pass but the 3 tests of `window`: no graphics adapter here, `nc-ants` exits before it commits anything (`run.stderr`). A headless run and its resume exit 0 |
| `nc-gym-card --lib` | 774 passed |
| `proof-schedule` 46, `sync-calls` 1, `proof-kill` 12, `proof-attacks` 90, `proof-barriers` 5, `proof-core` 148, `proof-evidence` 109, `run-assemble` 25, `run-start` 89 | all passed |
| `proof-sim` | see *The findings of the inspection* |

## The findings of the inspection (`INSPECT.md`)

**0a, the count.** `fbdc04a`. 32 follows from the calls (`proof-design.md` §5.3): the restore of one image makes 6 storage calls and that of two makes 8. The first commit after it makes 9, as a creation (from epoch 1) or as a replacement (from the middle epoch): `exists`, `open`, `set_len`, three `write_at`, `sync_data`, `rename`, `sync_dir`. That is 15 + 17 = 32. The rewrite in place made 11, hence 34 before. The test states the sum. No requirement line and no document states the number: `NC-GYM-CARD-PROOF-283` asks for a crash after each operation, and a search of `docs/` and `gym/card-year` for 34, 32 and the sum in words and digits found the number nowhere else.

**0b, the old log.** `b2429ab`, `c2087f2`. The test of `NC-GYM-CARD-PROOF-486` no longer has a hand-written log. It takes the logs of two real restarts, one from epoch 1 (first commit a creation) and one from epoch 5 (a replacement), and holds the predictor to them:

- after every operation of the run, the survivor is the starting epoch plus the commits that the log shows installed;
- a tear of any write of the first commit leaves the starting epoch;
- a torn header of each later commit in place is judged against the header two epochs back.

Defects planted in the predictor, in a scratch copy (`evidence/finish/predictor-plants.patch`, `predictor-plants.log`):

| Defect | The test |
|---|---|
| none | passes |
| `header-installs`: the header write of a replacement installs the epoch | fails |
| `rename-late`: the `rename` does not install it | fails |
| `no-replacement`: the first commit after a restart is taken for one in place | fails |
| `from-zero`: the starting epoch is ignored | fails |
| `old-header`: a torn header is judged against the header one epoch back | fails. The first version of the test passed with it; `c2087f2` closes that |

**`proof-sim` to its end.** No single run at the new head had ended at 15:39 UTC. What there is:

- The inspector's run at `a16f3ca` ended after `INSPECT.md` was written, at 15:01 UTC: 118 passed, 2 failed (0a and 0b), 2 ignored, 4,130 s (`evidence/finish/inspector-full-run.log`). All three sweeps of `power` passed. The commits since change `tests/proof-sim.rs` alone.
- The full run here, on `b2429ab`: 81 passed, 0 failed, 2 ignored when this was written, after 46 minutes, with two sweeps running and the rest queued behind them (`evidence/finish/proof-sim.log`, a copy of that moment; the live log is `scratch/prop-first-commit/finish-proof-sim.log`).
- The two sweeps it had not finished, each run on its own: both passed (`evidence/finish/sweep-*.log`).
- 36 queued tests, run apart: 34 passed, the corrected two among them. `short_survives_a_crash_after_every_operation_every_tear_and_every_flip_of_the_fast_scale` and `the_report_of_attack_sim_passes_and_prints_how_each_stall_ended` were still running (`evidence/finish/rest.log`; live: `finish-rest.log`).
- `the_report_of_attack_power_passes_and_prints_the_cuts_of_its_controls_apart` was not reached at the new head. It passed in the inspector's run.

The separate runs used a scratch copy with the test file of `c2087f2` and the plants above compiled in and switched off. The lane's own binary was not rebuilt at `c2087f2`: the build was still waiting for a slot.

**How long the sweeps take, and why.** It is the load (18 to 23 on two cores, a process getting about a quarter of the machine) and not the proposal.

| Sweep, run alone in its process | Elapsed | CPU |
|---|---|---|
| `short_survives_a_power_cut_after_every_call_…`, proposal | 824 s | 197 s |
| the same, engine before the proposal (`96926b4`) | 850 s | 208 s |
| `attack_power_finds_nothing_at_scale_fast_…`, proposal | 1,952 s | 539 s |
| `the_report_of_attack_power_…` | no sweep of its own: it waits for the report of the one above | |

`attack_power_finds_…` was not timed before the proposal. As a second comparison, the whole of `proof-sim` took 4,177 s on `fix-life`, a branch without the proposal, in the same hour, against 4,130 s for the inspector's run with it.

## Found on the way

- The first agent's snapshot left two expectations of the old commit in the card year's tests (`proof-sim.rs`: 15 + 19 calls; `proof-sim/power.rs`: 11). Both corrected in `a16f3ca`.
- No new break in the engine. `breaks.md` is not written for that reason.

## Decisions

| Decision | Turned down |
|---|---|
| The snapshot commit `27c2523` stays as it is, engine and card year in one commit | Splitting it: it is pushed, and history is not rewritten |
| A failed sync is tested twice, with nothing written and with every second page written | Nothing written only: the loss model says "the pages it did not write" |
| The simulator's check judges a commit in place from its first write, completed or not | Only completed commits: a run that ends inside the wrong commit would pass |

## For Julian

Merge or drop. Dropping leaves B-072 open and a duty on every host, `nc-rust` included. To take the proposal he must accept two things, here in the inspector's words (`INSPECT.md`):

1. **A restart needs room for three images.** "A host with room for only two images can no longer resume a run (shown on a real file system below). Before the repair it could."
   - "A restart restores epoch 4 and its first commit fails: `NC-E-IO …/sp.a: No space left on device (os error 28)`. `sp.a` and `sp.b` keep their SHA-256."
   - "A second restart ends the same way. It will for ever, until there is room."
   - "Nothing is lost in this state; the run cannot go on."
   - If this is not acceptable, option D of the decision needs one page and two syncs, but writes to the newest image.
2. **A later directory sync is relied on to cover a failed one.** "The repair rests on one assumption about directory syncs. It holds on journaling file systems and not on others."
   - "**Sound** where metadata goes through an ordered journal or log: ext4 with its journal, XFS, btrfs, F2FS."
   - "**Not guaranteed** without a journal (ext2, ext4 made without one, FAT and exFAT) and on FUSE, 9p and network file systems."
   - "This is from knowledge of the kernel and the file systems. Nothing here measured it."
   - "Closing it costs a second whole image per restart."

Two smaller things: the public field `CommitStats::truncated` of an unreleased crate goes, and the names of the egress and DLQ files after a power cut are not covered.

The current card-year line does not merge cleanly into the proposal: one conflict, in `proof-design.md`, where both sides add rows to one table and both stay (finding 1). It is left for the merge, since a proposal merges nothing.

## Not done

- `nc-gym-card` targets not run: `ops`, `proof-check`, `proof-compare`, `proof-matrix`, `proof-measure`, `settle`, `wire`, `world-check`, `world-gen`, `world-mutate`, `world-params`; and `nc-gym-card-oracle`.
- The suites at the scales `release` and `long`; January and the year; `cargo publish --dry-run`; miri.
- No power was cut on a real device. The evidence is a model.
