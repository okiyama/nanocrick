# Inspection of lane P5a (the checker at rules version 5), `262e81e3..a7dafdbc`

**Verdict: MERGE.** No blocking finding.

Scratch: `/tmp/claude-1000/s/932045526554/scratchpad/inspP5a/` (own clone; `target/` and the run directories deleted at the end; the plant scripts `plants.py`, `plants2.py`, `runp.py`, the test `insp.rs`, and all logs are kept). Nothing was committed or changed in any existing worktree.

## Blocking findings

None.

## Non-blocking findings

1. **`check --epoch` with an absent or empty `epochs.tsv` judges by the manifest's version without saying so.** PROOF-685 asks for the line `version` when "`epochs.tsv` cannot be read". That holds for the two cases its test uses (a directory in its place: 74; a `changed` line). If the file is absent, or has no line, it is read as "no lives" and the manifest's version is taken silently (`check_cmd.rs`, `version_that_committed` returns `Ok`).
   Seen: `limits` changed at 214, `check DIR --epoch 214`. With the file: judged as 4, no VL named. File a directory: judged as 5, with the line `version`. File absent, or empty: judged as 5, VL1, VL2, VL3, VL5 named, **no** line `version`. All gave 0 violations.
   The harm is small: a table that version 4 committed correctly has zeros in bytes 40 to 45, and the lives are unknown anyway. Plain `check` refuses the directory (65, `CARD-E-NOT-LAST`).
   Smallest change: at manifest version 5, print the line also when the file holds no line for the epoch and no life; add that case to the test. Otherwise narrow the wording of PROOF-685.
2. **Two sentences of `docs/intent/gym/card-year/proof/proof-design.md` are no longer true.** Line 195 (`--epoch`: "`epochs.tsv` is not read then") and line 348 ("with `--epoch` they do not read the file"). At version 5 `check --epoch` reads it (PROOF-685, PROOF-1277, line 988). Add the exception to both.
3. **Gaps in the tests: 20 of my 108 plants stay green in the lane's tests.** The code is right in each case; only the guard is missing. In order of weight:
   - `LAST-BY-MANIFEST`: plain `check` without `--epoch` on a first part that stopped at version 4, judged by the manifest's 5. My own run judges it correctly as 4. No test would notice. The tests cover PROOF-1277 through `--epoch`, the later life and `run`. Add one plain `check` of a first part.
   - `VL2-ACC0`, `VL4-ACC0`: VL2, or VL4, judged for account 0 only. The lane tests the second account for VL1, VL3 and VL5 only. My test `vl2_and_vl4_judge_every_account` is red with both.
   - `VL4-WF`, `VL5-WF`: VL4, or VL5, skipped in a well-formed stream. `VL4-RUNDIR`: VL4 skipped in a run directory. They are evaluated there, but no test plants a violation there.
   - `VL3-ST2`: a code 5 on an account of status 2 accepted (only status 0 is tested). `VL3-MIN`: the lowest in place of the highest request with code 5.
   - Single clauses at version 5: `V1-ACC0`, `V5-RES`, `V5-NEXT-ONLY`, `V7-LIMIT`, `V7-ONEWAY`, `V8-RESP`, `V9-CLEARED`, `V10-RESP`, `V14-LIMITED`, `V16-WAIT`. For each of these invariants another plant of mine is red at version 5, so the lines are not wrongly closed. The code is one path for all versions.
   - `FIRST-LINE` (first in place of last line with the same header) and `TAKE-ISSUER` may not be reachable with the streams of the tests; I did not find out.
4. **`BREAKS.md`, B-109**: "Fix" credits `6dfbb442` also with "evaluates nothing at a version it does not follow", which existed before. The entry gives no seed of its own (it is the set `limits` with its default).
5. **Attack suites at version 5** are not covered, as the author says; the README says it too. Keep it on the list of the next lane.
6. **Joining `cc/v5-compare` (`ca8662e7`)**: text conflicts in `proof-specs.md` and `README.md`; `proof-design.md` joins by itself. By reading, its code uses none of the renamed names (`CheckInput.payments`, the helpers of `tests/version-4`). It uses `not_followed`, which is still there. Not built together.

## The author against itself

- **Three tests corrected with the code: the first expectations were wrong by the design, not fitted to the program.**
  1. Count 1 without a limit breaks VL2 as well as VL1: VL2 says `cycle_requests <= request_limit`, and 1 <= 0 is false.
  2. An image restored in an epoch that already has a line is not checked again: `proof-design.md` §5.2 says the check is done "when `epochs.tsv` has no line for that epoch".
  3. Arbitrary bytes may satisfy VL2 by chance; the assertion now asks for VL5 only. My own differential test confirms it.
  A fourth change, in `ba40c78b` (the lines of epoch 38 only), is right too.
- **Merge inspector's finding 2 (version not followed): no path is left.** I set the manifest to version 6 with a correct identity: `check DIR`, `check DIR --epoch`, `check IMAGE --manifest`, `run --check-invariants` (also with `--kill-seed`), `compare`, `report` all exit 65 with `CARD-E-MANIFEST: ... rules_version is 6, this program follows 1 to 5`. Version 0 the same. `--rules-version 6` exits 64. To refuse is better than to judge a version whose layout is unknown.
- **Attack suites**: finding 5.

## Commits, red and green as seen

| Commit | Seen |
|---|---|
| `b0c5f820` | Refactoring by reading: field `payments` becomes `notes`, tests adapted. Not built alone. |
| `cf7c849f` tests only | B-110's test red: the reason was "the checker follows rules versions 1 to 4 alone", expected "the run was told to stop at epoch 10". `proof-check`: 55 red, 9 green of my filter; `proof::check`/`proof::probe`: 2 red. Reasons: nothing evaluated at version 5 (`left: []`). |
| `b27f5c16`, `6dfbb442` | Not built alone. At `ba40c78b`, which adds only a test to them, all of these are green (61; 65 of 66; 126). |
| `ba40c78b` test only | Red: `check_of_an_epoch_falls_back_to_the_version_of_the_manifest...` and no other. |
| `e02b58b3` | Green at the head. |
| head | Controls without a plant: 61, 66, 18 and 126 passed, 0 failed, before and after each round. |

## VL1 to VL5 by hand

On K2 (no limit) and Y1 (limit 2, count 2, next 5, window_next 5 at epoch 40; request 5 has code 5 at epoch 41):

| | Smallest violation, reported | Just not a violation |
|---|---|---|
| VL1 | limit 0, next 1: `VL1 limit_next` | limit 1, next 1 |
| VL2 | limit 1 or next 1 under count 2: `cycle_requests`; next 6 over window_next 5: `limit_next` | next 2, count 2 |
| VL3 | request 5 has code 5 and next 5: `limit_next` | next 6 |
| VL4 | limit 2 to 3: `request_limit`; count falls without a close: `cycle_requests` | limit 0 to 3; count falls over a close |
| VL5 | count 1 where the records give 2: `cycle_requests` | count 2 |
| V13 | version 4, byte 44 not 0: V13 alone | version 5: V13 silent |

All as the rules text says. I also wrote my own evaluator of VL1 to VL5 and ran it against the checker on 60 random streams: 42,108 images, correct and altered (13,493 / 14,162 / 12,822 / 13,480 / 34,315 violations of VL1 to VL5), with no difference. Against `tests/request-limit/invariants.rs`, compared by reading: the same relations, no difference.

## Version of each image across the change

Each image is judged by the right version, except for the silent fallback of finding 1. The plants "every image by the manifest" (`MANIFEST`), "by the latest life" (`LATEST-LIFE`), "by the first life", "by the writer of a `restored` line", "no `applied` line means the manifest" and "`run` judges the restored image by its own version" are all red.

## Runs (release binary of the head)

| Run | Result |
|---|---|
| `limits`, plain | 367 of 367 checked, 0 violations, `a06ff7ac...` |
| changed at 1, 183, 214 | first part 1 / 183 / 214 checked, exit 2 with the stop as the reason; second part 366 / 184 / 153; every barrier judged; 0 violations; `a06ff7ac...` |
| `check` at E | no VL named; at E+1 and at the end all VL evaluated |
| change at 215 | refused, 64 (`CARD-E-VERSION`, record 6479) |
| B-110 reproduction (stop at 200) | "the run was told to stop at epoch 200", exit 2; second call at the stop exits 0 |
| kill run after the change at 200, seed 3 | 25 kills, 367 of 367 checked, `a06ff7ac...` |
| real `kill -9` after the change, resumed from 304 | 63 checked, 0 violations, `a06ff7ac...` |
| `fees` / `expiry` / `hostile-expiry` | `07d6462a...` / `1ee4b27c...` / `a83e48a4...`; 0 violations; no VL named |
| `slice` / `payments` | `fd486ba3...` / `9d2750f6...`; 0 violations; no VL named |

## My plants

108, each my own. Unless marked, a plant acts at version 5 only or in code that only version 5 reaches. 88 red, 20 green (finding 3); controls green.

| Line | Red plants |
|---|---|
| PROOF-1270, 1273, LIMIT-048, 051 | VL1-ACC0, VL1-OPEN, VL2-I16, VL2-LEDGER, VL2-LIMITED, VL3-APPR, VL3-LOG15, VL3-N0, VL3-NOBASE, NAME-VL2 |
| PROOF-1271 | VL4-CLOSE-NEXT, VL4-RAISE |
| PROOF-1272 | VL5-CLEAN, VL5-COUNT-TRUST, VL5-EARLY (3 records), VL5-FIRST-STMT, VL5-LAST-TICK, VL5-OPEN, VL5-PREV, VL5-UNLIMITED, TAKE-32767 |
| PROOF-1274, LIMIT-049 | NAME-AT-1 (version 1) |
| PROOF-1275, INV-013 | V13-3-47 (version 3), V13-4-42 (version 4), V13-46, V13-63, V13-APPR, V13-LEDG, V13-WORLD |
| PROOF-1277, LIMIT-050 | MANIFEST, LATEST-LIFE, FIRST-LIFE, WRITER, NOLINE-MANIFEST, RUN-MANIFEST |
| PROOF-1278 | WHY-VL5 |
| PROOF-685 | 685-AS-4, 685-NOT-CHANGED, 685-NOT-DIR |
| PROOF-684 | B110-EARLIER, B110-OLD |
| PROOF-175, INV-014, 015, 016 | CLEAN-NOT, V14-LESS, V15-WINDOW, V16-POSTED |
| PROOF-183, 185 | 183-LATEST, 185-ONE |
| PROOF-184, 559, INV-017 | RUN-NO-EGRESS, V17-AUTH, V17-LOG, V17-SET |
| PROOF-186 | FLAG-2, RECON, TICKSIGN |
| PROOF-187 | the V17, VL3 and V13 plants |
| PROOF-189, 1013 | 189-VL, 1013-DLQ |
| PROOF-190, 191 | DISK-STALE, RUN-DROP |
| PROOF-192, 193 | 192-END (the run dies at the first violation) |
| PROOF-702 | 702-VL4 |
| PROOF-545, INV-029 | NO-INV029, INV029-CLEAN |
| INV-001, 005 to 010, 012 | V1-GE, V5-STATUS, V6-21, V6-DOM, V7-ABOVE, V8-LEGS, V9-AMOUNT, V10-LEGS, V12-GE |

Sample of the rest (27 lines). Chosen not at random: those whose code I could break alone after reading `check.rs`, `digest.rs` and `report_cmd.rs`, spread over versions 2, 3 and 4.

| Line | Red plants |
|---|---|
| INV-002 | V2-NOFEE |
| PROOF-586, INV-030, 031 | V19-NOFEE, ALONE-V20 |
| PROOF-587, 1174, INV-032 | V21-ACC0 |
| PROOF-588, INV-019, 020 | CLEAN-NOT, CLEAN-UNKNOWN |
| PROOF-589, 1171, INV-033 | V22-SUM, OWED-FOUR |
| PROOF-644, INV-034 | V23-ACC |
| PROOF-1056, INV-036 | V24-FIRST, V24-NOCAP |
| PROOF-1197 | V27-STATE |
| PROOF-1198 | V29-GT, V30-LATER |
| PROOF-1242 | MIN-FEE |
| PROOF-1052, STMT-103 | UPTO-MIN (red at version 5) |
| PROOF-1053, STMT-064 | YEAR-CUT |
| PROOF-583 | WAIT48 |

**Planted table of proof design §9.6, first six rows**: `each_planted_limit_breaks_its_own_invariant_and_no_other` compares the whole list of violations for each row, and is green at the head; my table by hand agrees.

## Lines wrongly closed

None found. PROOF-685 is worded wider than what is done (finding 1). The weakest guard is that of PROOF-1277 (finding 3, first item).

## Counts and documents

- 91 lines are closed against `262e81e3`. The commit that closes them ticks 93, two of which (INV-022, INV-023) the lane had itself reopened; PROOF-1060 was reopened and closed as well. No id twice, none lost. New ids: PROOF-684 and 685 only.
- PROOF-684 and 685 are in EARS form, one behaviour each.
- B-1 to B-110: no gap, no double. Next free: B-111. I found no new break of the program.
- No change in `crates/`, `conformance/` or the comparison lane's files.
- Renamed tests (6): same assertions, now over versions 4 and 5, or with the new bound.
- The author's leg: names `a7dafdbc` with a clean tree; my own sum is 3,532 passed, 0 failed, 18 ignored; 18 suspends before and after, still 18 now. All 3,283 distinct names of test functions in the tree at the head appear in the logs. I had no reason to run the leg again.

## Not verified

- The whole leg and the settle suite (read from the logs, not run).
- `b0c5f820`, `b27f5c16`, `6dfbb442`, `e02b58b3` each built alone.
- The joined tree with `cc/v5-compare` (read only).
- Attack suites at version 5.
- The closed lines named in neither plant table: their tests were read or listed, not broken. Among them PROOF-174, 188, 579, 580, 584, 590, 591, 1055, 1170, 1172, 1173, 1196, 1200, 1201, 1276, LIFE-034, LIFE-036, WIRE-013, STMT-063, INV-003, 004, 021, 037.
- Whether the plants `FIRST-LINE` and `TAKE-ISSUER` can be reached at all.
- The load average was not recorded during each run; no control failed, so no failure rests on load.
