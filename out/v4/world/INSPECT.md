MERGE

Object: branch `cc/v4-world`, worktree `/home/julian/Projects/nanocrick-v4-world`, commits `4f817f79..d6bbc4a0`. I edited nothing there. I worked in clones under `/tmp/claude-1000/s/932045526554/scratchpad/inspect-v4w.YFtI8o`, called `D` below: `wt` is the untouched head, `wt2` carried the plants, `wt3` a trial merge with `cc/v4-pipe`. Every run below was made under `/home/julian/Projects/machine.lock`.

No finding blocks this branch by itself. Finding 1 must be acted on in the merge that brings this branch and `cc/v4-pipe` together.

## Findings

1. **Not blocking for this lane; blocking for the merge with `cc/v4-pipe` (e15b8f15).** The author's NOTES say `Rules::wire_version()` gives 4 "without an edit" once `wire` follows version 4. The number does change by itself, but the world then stops working.
   - `cc/v4-pipe` gives `RunParams` a field `hold_days`, refuses a version 4 set whose term is outside 1 to 3,660, and fills the field with `0` in the world's three callers. Git merges those files without a conflict; only `gym/card-year/README.md` conflicts, in the item "Rules that do not exist yet".
   - In my trial merge the five world test targets went red: 137 failures (33 in `--lib world::`, 11 in `world-gen`, 84 in `world-check`, 5 in `world-mutate`, 4 in `world-params`). The message is "HOLD_DAYS must lie in 1 ..= 3660, got 0". No generator, `check-stream` or `mutate` works at version 4 in that state.
   - Whoever merges second must pass `params.rules.holds().map_or(0, |h| h.hold_days)` in `src/world/check.rs:148`, `src/world/generate.rs:106` and `src/world/mutate/targets.rs:88` (lines of the merged tree). With those three edits my trial merge passed `--lib` (822), `world-gen` (46), `world-mutate` (15) and `world-params` (136); `world-check` had 89 passed and 2 failed.
   - The two remaining failures are tests in `tests/world-check/holds.rs` that hand `check` terms no accepted manifest can have: `a_term_that_ends_with_the_range_is_judged_and_one_that_ends_after_it_is_not` (`u32::MAX`) and `w19_is_not_reported_for_a_clearing_that_names_no_earlier_request_or_one_that_no_tick_follows` (0). Either take those two values out, or let `check` give `wire` a fixed accepted term, since `check` takes the term from its own parameters.
   - `src/run/constants.rs` needs two edits, not one: the term, and the late fee amounts, which it reads from `Rules::V3` alone. If only the term is filled in, a version 4 run settles with both late fees 0 and nothing refuses it.
2. **Not blocking; text.** Two lines marked `[x]` are false as written at version 4. The code follows the design (section 11) and the newer lines; the old sentences were left behind.
   - `world-specs.md` WORLD-304 says `Rules::of` returns an `Unknown` for any number but 1, 2 and 3. It returns `V4` for 4.
   - WORLD-244 says a payment setting is refused at any version other than 2 and 3. Version 4 accepts it, as it must.
   - Under the header's marker rule neither may stand as `[x]` until its sentence is corrected. The author reported both in NOTES. Lines 216, 339 and 368 do not mention version 4; they are incomplete, not false.
3. **Not blocking; test gaps.** Three of my plants survived and are real gaps (17, 23 and 28 below).
4. **Not blocking; names.** Three test names in `gym/card-year/tests/world-check/payments.rs` still say that payments belong to versions 2 and 3 only, which is no longer so: lines 255, 592 and 606.

## What I ran and saw

**The whole leg**, `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast` in `D/wt` at `d6bbc4a0`, Dec 29 15:12:15 to 15:27:53: exit 0, 2,831 passed, 0 failed, 17 ignored. The kernel log held 10 lines `PM: suspend` before and after; the last is from Dec 28 19:41. The clone was clean afterwards. Log: `D/logs/leg.log`.

**Scope.** The diff touches nothing under `crates`, `conformance`, `oracle`, `src/wire`, `src/ops`, `src/settle`, `src/run`, `src/proof` or `fixtures`. Outside the world leaf it changes `gym/card-year/README.md` and one field of a literal in `tests/proof-core/support.rs`. No older pin line was removed or changed. The set `fees` still gives ingress `0782b094...` and identity `46e13971...` in my runs. I read the diff of every changed test: the assertions for versions 1 to 3 are kept and extended to 4, and the number standing for an unknown version moved from 4 to 5.

**Pins.** A debug and a release build gave the same bytes for seven generated or mutated streams (`cmp` of all SHA-256 sums). Ingress `c7bbd2d9...`, identity `4b403aa9...` and `hostile-expiry` `b4f41615...` are as pinned.

**Floors.** I recounted them with my own Python model of the rules, written from the design text, reading `ingress.bin` and `ingress.manifest` alone (`D/py/model.py`, `floors.py`). All agree with the author: 6,924 records; 397: 144; 398: 30; 399: 33; 400: 361; 401: 17; 402: 8; 403: 0 flags at 71 checkpoints; 404: exactly 1 after one application of kind 46.

**Approvals never cleared.** A second script retells every purchase and every draw from the seed (`D/py/uncleared.py`). For `expiry`: 1,044 approved, 842 clearings written, 22 beyond the range, 180 never cleared, 0 mismatches. Two other version 4 sets also agree (2,112/10/28 and 1,181/24/16). By reading, the count is raised only after the oracle has approved the request. Plant 7, which counts declined requests too, turned three tests red.

**Term against lags.** A term one day below the number of lag weights is refused with 64 by `generate`, and with 65 by the reader. In the three well-formed version 4 streams no clearing stands behind the end of its term (842, 2,112 and 1,181 clearings judged from the bytes), and my model sets no `AFTER_END`.

**Manifest by hand**, with the built `card-year` and the `identity` line recomputed (`D/manual.py`, `D/logs/manual.log`): 5 accepted controls and 29 damaged manifests. The damage: each version 4 line missing, out of range, malformed, repeated or out of order; each version 4 line in a version 3 manifest; version 4 text that claims 1, 2, 3 or 5; version 3 text that claims 4. `check-stream`, `run`, `compare`, `check`, `report summary` and `mutate` each exited 65 with `CARD-E-MANIFEST` and left the manifest as it was. An intact version 4 stream gives `check-stream` 0; `run`, `compare`, `check` and `report` refuse it with 65, as the README says for `run`.

**Kind 46.** With counts 1 and 3 over `expiry`, the mutated stream holds the same records as the base. Exactly 1 and 3 clearings moved, unchanged, to between the 00:00 TICK that ends their term and its CHECKPOINT; all others keep their order. The oracle side shows 1 and 3 approvals that are EXPIRED, posted and flagged. `check-stream` reports W19 at the moved clearing, with W4, W5 and W6 as the design's table says, and also W10 where the clearing left a gap in the message numbers. The table does not list W10, and WORLD-151 asks only that the listed ones are reported. Over a version 3 base it exits 64. `hostile-expiry` has 6,969 records, 46 `applied` lines, 26 dead letters covering reasons 1 to 11, and one late clearing.

**Markers.** The lane changed 36 markers, 369 to 404, `[ ]` to `[x]`, with the text untouched, and no other marker. Each of the 36 is named by at least one test.

**Places that name version 3 to `wire` for 4:** `src/world/check.rs:145`, `src/world/edited.rs:65`, `src/world/generate.rs:103`, `src/world/mutate/targets.rs:85`. Untested because of it: `wire`'s own handling of 4 and every engine run over a version 4 stream. No `[x]` world line rests on either, because record kinds, ids and times are the same at 3 and 4.

**The author's forks**, each read against the text, are right: `mutate` refusing unknown versions itself (section 8.1), a leg behind a TICK as its own request (7.1), the README sentence, the citation of step 5 (8.1), and the four corrected tests.

## Plants

39 of my own, each built and run against `--lib world::`, `world-gen`, `world-check`, `world-mutate` and `world-params`; the unchanged source passed 504 of 504. 35 were caught, 4 survived. Full list with failing tests: `D/outcomes.txt`; sources: `D/plants.py`.

Survivors:
- **15, reader reads an out-of-range `approvals_never_cleared` as 0.** Not a gap: the reader's comparison with the canonical text still refuses the file with 65.
- **17, the rule "term not below the lag count" skipped when `uncleared_permille` is 1,000** (WORLD-376). The test tries a share of 10 only.
- **23, `mutate` accepts a finished target whose manifest differs in `hold_days` alone** (WORLD-131). No test has such a target.
- **28, W19 not reported when the late clearing also has a wrong amount** (WORLD-388). No test combines the two.

Caught, but by no test that cites the line I aimed at: 11 (fee amounts exchanged at version 4, WORLD-349), 16 and 18 (order of refusals; the test cites 235, which is the better line), 33 (kind 46 also touches the request, WORLD-391; the test that catches it cites 390) and 36 (kind 46 draws under another number, WORLD-138).

## Not verified

- The 17 ignored tests (long, release-only or hand-run) were not run.
- The test suite was not run in a release build; only the streams were compared.
- Nothing runs the pipeline over a version 4 stream on this branch, and I did not try it in the trial merge. The warning about late fees of 0 in `src/run/constants.rs` comes from reading.
- In the trial merge I ran only the library and the four world test targets.
