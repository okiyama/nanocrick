Lines PROOF-780 to 787: 8 as written, 0 differ, 0 not found. BLOCKING 1, NON-BLOCKING 4, FORK 1 (sound). Shown: B1, N1, N2, N4. From reading only: N3.

# Inspection of `barriers2`, commit `f0bd9c4` (base `b31911d`)

Copy: `~/projects/card-year-run/scratch/code-barriers2`. Plants are switched by the variable `PLANT` in one debug build (`plants.py`, `plants2.py` of
the first inspector unchanged but for the path, `plants3.py` mine); the unplanted runs used the one release build. With no plant the debug binary
passes 415 cases, like the release binary. The sources in the copy still hold the plants (off by default); `target/` is deleted, the outputs are in `runs/`. Machine load was 64 to 112, so I give no times.

## BLOCKING

**B1. A `FileSink::sync` that syncs nothing passes, the DLQ included. Shown.** Original plants `sink-no-sync` and `fs-no-sync` (the second also disables the
image syncs of `FsStorage`): `attack barriers --scale fast` passes, 415 of 415 cases, no failure. With `sink-no-sync`, every test of `nanocrick-core` passes too.
- Why: the calls held against §5.3 come from the evidence files, which the probe (`probe.rs`, wrappers `ProbeSink`, `ProbeStorage`) writes. The probe wraps the
  real `FileSink` and `FsStorage`, forwards each call and notes that the *method was called*. It is not the code that makes the write or the sync. So a call
  that the engine omits, adds or reorders is seen; what the real adapter does inside the call is not.
  For writes, the file is read back (PROOF-784), so there the adapter is checked. For syncs nothing is.
- No kill can show it, since the page cache survives, so this suite cannot close it. But nothing says so: design §5.6 says a left-out `sync` "shows as a call
  that is missing", and §13.2 has no row for the adapters. The first inspection named this as N4, which my dispatch does not list among this round's findings.
- It is BLOCKING by the dispatch's rule (a plant about the dead-letter sink that passed and still passes). It is not a defect this round introduced.
- Smallest fix: one row in §13.2, and "the engine" in §5.6 narrowed to "the engine's commit, not the file adapters". Better, also a test of `FileSink::sync`
  by `strace`, as `crates/nanocrick-core/tests/storage.rs` has for `FsStorage`; that touches `crates/`.

## NON-BLOCKING

**N1. Three restore plants of the first inspector still pass. Shown.** `invalid-is-fresh` (two damaged images taken for a fresh start), `scan-no-merkle`, `no-leaves`: 415 of
415 cases each. By the letter of the dispatch they would block too. I do not count them so, from reading: one kill never leaves two damaged images, and a torn
in-place commit leaves an older or empty header, so the other image wins with or without the Merkle check. The first report shows `sim` catching the first two,
and `sim` catching the missing leaf comparison (4 cases); I did not run `sim`. Fix, if any: a sentence in §5.6 that these belong to `sim`.

**N2. A shorter list of cuts passes the suite. Shown.** My plant `few-cuts` in `cuts()` (`barriers.rs:178`) keeps cut 1 and the multiples of 16: 297 cases instead of
415, exit 0. `commit_calls_missed` works out the tears that were due with the same `cuts()`, so the plan is compared with itself, and the floors are half.
Eleven unit tests catch it, so the repository is guarded and the suite alone is not. The comment at `scale.rs:81`, "a lost epoch, call or tear fails the suite by exact
counts", is true for a tear lost from the results and false for one lost from the plan. With only cut 1 left the suite does fail (169 cases, by floors).
Fix: a second statement of PROOF-154 to 156 in the judge, as `demanded` is for the epochs; or correct the comment.

**N3. The epoch of `hostile-short` is chosen and checked by the same function.** `attacks` and `demanded` both call `with_dead_letters`, so an error there is not seen by
PROOF-781. Two tests cover it (`at_every_scale_one_epoch…`, and `hostile-short: epochs 4` in `tests/proof-barriers.rs`). From reading; no fix needed.

**N4. A suite-level failure reads oddly.** With a missing sync the report says "FAILED", "405 passed, 0 failed", and stderr "required to pass, found 0 failed cases".
The exit code is 1 and the cause is printed below, so the verdict is right.

## FORK

`write_left` (`barriers.rs:1043`): the reading is the lines'. PROOF-154 to 156 demand the cuts at 128 bytes, half and one byte short, whatever the bytes are, and
PROOF-784 asks only that the range holds new bytes up to the cut and old ones after it. The other reading would strike cuts the lines demand.
It cannot hide a writer that never tears: a cut counts without showing only where old and new bytes are equal behind it, and elsewhere a whole write is "not
landed". Plant "every torn write writes everything": 205 of 415 cases fail. I listed all 284 tears: the 69 that do not show are 30 header cuts at 128, 2048 and
4095, 20 cuts of the zero-padded trailer page at 2048 and 4095, and 19 slot writes that end in zeros. All 17 header cuts below 128 show in each of the 10 attacks.

## 1. The first inspector's plants, `attack barriers --scale fast`

| Plant | Before | Now |
|---|---|---|
| restart does not cut the DLQ | passed | fails, 72 cases |
| no DLQ sync / none in the first commit after a restart | passed | fails / fails, by the table of §5.3 only, 0 failed cases |
| epoch 6 / epoch 9 dropped | passed | fails / fails, "the scale asks for this attack" |
| several epochs dropped (`fewer-epochs`) | failed at `fast`, passed at `release` | fails at `fast`; not run at `release` |
| torn body write writes all / torn header write writes all | passed / failed | fails, 45 cases / fails, 160 cases |
| no image sync before the header / before the rename | passed | fails / fails, by the table |
| restart does not cut egress; one record late (seek; drop) | failed | fails, 323; 14; 59 cases |
| sink syncs nothing (`sink-no-sync`, `fs-no-sync`) | `fs-no-sync` passed | **passes**, B1 |
| two damaged images are a fresh start; no Merkle check; no leaf check | passed | **passes**, N1 |

## 2. My plants

| Plant | Result |
|---|---|
| restart cuts the DLQ to the right length, one wrong byte inside | fails, 84 cases, `digest equals the reference` |
| DLQ synced after the image; DLQ synced before egress | fails by the table, 0 failed cases |
| both sinks synced after the image | the reference run already ends with an error, exit 1 |
| first commit of a fresh run is skipped | the reference run ends with an error, exit 1 |
| first life of a chain never commits | fails, 426 cases |
| first life of a chain writes no `life` line (the `check_next_life` gap) | fails, 415 of 415 cases: closed over real processes too, not only over the model |
| `hostile-short` dropped; every attack from `g-2` dropped | fails; fails |

## 4. Lines 780 to 787

Removing the behaviour makes the test fail for each one I tried: 781, 782, 783, 785, 786, 787 (one unit test each, 38 others pass), 784 (`a_torn_write_is_judged_by_the_bytes…`),
and for 780 the plant `drop-hostile` (17 unit tests, and the suite). 787 is exercised over the model only, since `long` has not run; §13.2 says so.

## 5. Nothing loosened, floors

- No test deleted or ignored: `tests.rs` 33 to 39 tests, `tests/proof-barriers.rs` 4 to 5 (by count of `#[test]` and `#[ignore]` together). No case list shortened.
- The floors fell in number because the unit changed from evaluations to cases, as PROOF-140 and 458 ask. My `fast` run against the table:
  379/189, 379/189, 36/18, 415/207, 403/201: half, rounded down. Each check's own floor is the exact number of cases that owed it.
- One assertion is weaker: `the_report_of_a_run_with_any_failure…` asked `evaluated + 1 == floor` and now `evaluated <= floor`. The per-case unit makes this
  necessary, and the next line still demands one failed case.
- `release`, run once, unplanted: 2,749 cases passed, 5,495 of 5,495 kills landed. Counts against the table: 2602/1301 twice, 147/73, 2749/1374, 2737/1368, as reported.

## 7. Goldens

`gym/card-year/fixtures/` and `crates/` do not appear in the diff.

## Where I looked hardest, what I did not check

Hardest: `write_left`, `misshapen`, `commit_calls_missed`, `attacks_missed`, and the probe as the source of the calls. Not checked: `--scale long`; planted defects at
`release`; `sim` and `power`; the other tests of the package; the house-rule scan.
