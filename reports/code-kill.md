124 lines in scope: 123 as written, 1 differs (PROOF-119), 0 not found. BLOCKING 1, NON-BLOCKING 7, FORK 2. Shown 8, suspected 2.

Commit `d6fd380`, part `kill`. My test: `~/projects/card-year-run/scratch/code-kill/gym/card-year/tests/inspect-kill.rs`
(`cargo test --release -p nc-gym-card --test inspect-kill`: 1 passes, 2 fail, and the 2 failures are findings B1 and F1).
Many lines (the draws, the mapping, the call tables) I judged by reading the code against the text, not by a test of my own.

**Answer to the question.** No, these sentences cannot be true of a harness that proves nothing. Kills are real, a kill that
did not happen fails the run, and every resume defect I planted that changes a result was caught. What the sentences do not
say: at `fast` and `release` no kill lands on the `rename` that installs a creation commit, at `fast` no header is torn, and
"equals the reference" says nothing about a defect both runs share.

## Runs on the unmodified code (release build)

| Run | Result |
|---|---|
| `attack kills --scale fast`, twice | exit 0, 8 cases, 154 planned, 154 landed. All `kills.txt`, `digest.txt` and `life-*.tsv` byte-identical between the two |
| `--scale release` | exit 0, 84 cases, 2,008 landed |
| `--scale long` | exit 0, 406 cases, 10,310 landed |
| `run --kill-seed 7` | exit 0, digest `fd486ba3…193c` as required |
| its 25 kills and `finish` replayed with `--kill-at` | exit 0, all 25 evidence files byte-identical, same list but for `given`, same digest |

## BLOCKING

**B1. A tail length the grammar allows ends the command in a panic. Shown.** `plan.rs:176` (`tail`), `schedule.rs:285`
(`tail_bytes`); PROOF-119, design §5.4 (`N` is at most 2^64 - 1).
`run --kill-at 'finish@3/b1/r1/v0+18446744073709551615,0,0x0000000000000000'` gives `capacity overflow`, exit 101, after the
reference run; the kill directory stays without `kills.txt`. The DLQ field does the same. From reading: a smaller but still
huge value would try to allocate that many bytes. Test: `a_tail_the_grammar_allows_is_no_panic`.
Smallest fix: give both lengths a bound in the grammar (a drawn one is below 512) and refuse the rest with 64. Only an
explicit plan reaches this; no seeded run does.

## NON-BLOCKING

**N1. The suite passes without ever killing at the `rename` or tearing a header. Shown.** `kills.rs:150` (`judge`), design §5.5.
Kills that landed on `rename`: 0 at `fast`, 0 at `release`, 30 at `long`. Torn writes: 2 at `fast` (no header), 73 at
`release`, 427 at `long` (145 headers). Nothing demands any of them. I made the prediction wrong for `rename`: `release`
still passed. Wrong for `rename` and for every torn header in place: `fast` still passed. The suite `barriers`, which is to
hit every call, is `todo!()` at this commit. Fix: sums in `judge` for `rename`, a torn header and a torn other write, with
seeds that reach them, or say in §5.5 that only `barriers` covers these calls.

**N2. A corrupted sink file passes the attack suites I could run. Shown; mostly outside this part.** With one byte of every egress
record flipped in `FileSink::push`, `attack kills`, `attack oracle` and `attack determinism` pass at `fast`, and
`run --kill-seed 7` exits 0 with another digest. `attack oracle` runs over sinks in memory (`compare.rs:677`), so it never
sees the file path. `card-year compare DIR` does catch it (exit 1, byte 40), and `tests/proof-compare.rs:307` asserts that
command's exit 0 on a file run. `attack matrix`, which holds the committed goldens, ends with 66: `fixtures/golden/` is not in this commit.
Fix: compare `reference/` of one kill run per stream with the oracle, or commit the goldens.

**N3. The streams of a scale share their seeds. Shown.** `kills.rs:68`. Every stream uses seeds 15, 16, …, so the draws repeat:
`commit:1:7:55` is life 0 on four streams at `release`. 80 schedules are 20 sets of draws. Fix: a seed range per stream.

**N4. Check 4 is skipped without a word when a life leaves no `life` line and commits nothing. Suspected.** `parent.rs:309`; PROOF-134.
A kill that landed outside the phase `restore` proves that the restore ended, so the line must exist. I dropped the line in
all killed lives: the run failed, but only because some of them had committed. I built no case that slips through.
Fix: demand the line when the evidence has a phase other than `restore`.

**N5. PROOF-547 and PROOF-548 are cited nowhere**, in code or tests (grep). The behaviour is there (`plan.rs:153`, `schedule.rs:210`).

**N6. `scale.rs`.** The comment at line 70 ("every floor is the least there can be until a full run…") contradicts the floors
under it, and `at_least_once` is dead code (the build warns).

**N7. Cost and scratch. Suspected, from reading.** With `--check-invariants` the probe reads all of `egress.bin` at every commit
(`probe.rs:628`), which is quadratic in the length of the stream. And `attack` empties `target/tmp/attack-kills` without a
lock (`attack_cmd.rs`, `one_suite`), so two suites started in one directory remove each other's files; I expect failures from that, not false passes.

## FORK

**F1. A kill run with no kill. Shown.** `--kill-at finish@…` alone exits 0 with a list of one `finish` line and a digest.
Reading 1: PROOF-103 wants at least one kill, so it is 64 like `--kills 0`. Reading 2: PROOF-103 is about `--kills` only, and
PROOF-119 accepts every plan. The code took reading 2 (`parent.rs:450`). Test: `a_kill_run_without_a_kill_is_refused`.

**F2. `finish` before the last plan. Shown.** Refused with 64 (`parent.rs:445`). PROOF-119 says every plan of the grammar is accepted; no
line says where `finish` may stand. The code took "each plan is fine, the list is not".

## The questions (a) to (h)

- **(a) Real? Yes.** The child sends itself `SIGKILL` through `kill(2)`; the parent sees signal 9 and no exit code. My test finds the
  55 planned bytes of a torn header in `sp.a.tmp`, zeros after them, no `sp.a`, and a torn egress record of exactly 5 bytes.
  No sink buffers in the process, so nothing waits to be flushed. Differences from a `kill -9` from outside:
  1. it lands only when a seam call has ended, never inside a system call, an operator, hashing, `create_sinks` or the start checks;
  2. a life with a kill holds one lock through every seam call, so two seam calls never overlap, as they can in a plain run;
  3. the pull before a planned position is shortened;
  4. a torn write is a clean prefix, and a torn sink record goes through a second append handle;
  5. the evidence file is synced between the call and the death, while threads outside a seam run on;
  6. `epochs.tsv` is never torn.
  As with any `kill -9`, the page cache survives, so a missing sync cannot show (design §14, X3, says so). Suite `external` is meant for 1 and 2.
- **(b) Landed without happening? Not found.** `planned` is `M` or the number of plans before `finish`. A kill counts as landed only
  with signal 9, a whole evidence file and phase, epoch, ordinal and bytes as planned. Exit 0, exit 137, another epoch and a refused
  topology all gave "did not land" and exit 1. Kills never started are entered as planned and not landed. The one run with fewer kills than one might think is F1.
- **(c) Independent? Mostly.** The prediction uses the plan, the reference's `epochs.tsv` and the call name the child wrote; no image. A
  false call name fails against the disk (plant `before-effect`). Missing or partial evidence is "did not land". Two things are shared: the parent
  finds the newest valid image with the engine's own `savepoint::verify`, and the resume offset and first epoch come from the child's own
  `epochs.tsv`. A child that lied about the offset was still caught by the first epoch it committed.
- **(d) Reference independent? No.** Same binary, same kind of directory. Wrong counts in both are caught, because each run checks its sink counts against
  the manifest or the oracle. Wrong content in both is not caught here (N2).
- **(e) Replay: exact** for lives, topology, tails, kill points and evidence, in the one schedule I replayed. Not replayable: how far other stages had got, and
  by design which call an `after` kill meets (it was the same each time I looked).
- **(f) Evidence** is written and synced after the call and before the signal, under the lock. An outside kill before it is complete gives
  "did not land". An outside kill after it is taken for the planned one, which is harmless: the call had taken effect.
- **(g) `unsafe`:** two blocks, `kill` and `clock_gettime`. Both sound; the declarations fit 64-bit Linux. `kill` is needed, since the
  standard library cannot signal its own process. The clock is needed for `CLOCK_MONOTONIC_RAW`, which only the measurements use.
- **(h) Floors:** every conditional check has a row of at least 1, a check with neither row nor floor fails the suite, and a missing check counts as 0. With `--case`
  no floor applies and the output says so; a conditional check can then be made 0 times and the case pass, as PROOF-524 has it. Planned = landed and the
  five unconditional checks still hold there.

## Planted defects (`attack kills --scale fast`)

| Defect | Fate |
|---|---|
| Restart does not cut egress | caught, 8 of 8 cases (record counts of the finishing life) |
| Restart does not cut the DLQ | caught, 8 of 8 |
| Restart takes the older of two valid images | caught (resume offset, first epoch) |
| Restart ignores the savepoint | caught (resume offset, first epoch) |
| The same two, and the probe reports the right offset | caught (first epoch) |
| One flipped bit in a restored slot, 19 places | caught in 13; the 6 others are fields of AUTH and WORLD, see below |
| `open_to_buy` and decision log of all accounts zeroed at restart | caught (header differs from the reference) |
| `tick` kills skipped | caught (did not land) |
| Orderly `exit(137)` in place of the signal | caught, 8 of 8 (did not land) |
| Planned write not performed, evidence says it was | caught (survivor) |
| No `life` line in killed lives | caught (resume offset) |
| Prediction wrong for `rename` (also at `release`) and torn headers in place | **passed**, N1 |
| Every egress record corrupted, reference too | **passed**, N2 |
| No `fdatasync` on sinks and images | **passed**, as the design says; `power` is to attack it and is `todo!()` here |
| Validation skips the Merkle check | **passed**: after a kill the older header never wins, so no kill needs the check. Suite `sim` is to attack it and is `todo!()` here |

The 6 flips that passed: `open_to_buy` (four variants), entry 0 of the decision log, byte 0 of WORLD. Every root and digest still agreed, so I take it
that the next settlement step rewrites them before anything reads them; I did not trace that. The code was restored after the plants; before the last one
I compared the whole copy with the commit and rebuilt a byte-identical binary, and after it I compared the one changed file.

## Where I looked hardest, and what I did not check

Hardest: `check_landed`, `predicted_survivor`, the count from `drive` through `tally` to `passed_with`, and `die` in the probe.
Not checked: a debug build (every run was a release build); `--check-invariants` in a kill run; the time limit and the kill of the process group in action; a full disk
while evidence is written; `external.rs`; the inside of `oracle/`; whether the committed tests of this part would catch these plants.
