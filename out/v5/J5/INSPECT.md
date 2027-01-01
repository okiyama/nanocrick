# Inspection of lane J5: `cc/v5-j5`, head `2ea50b25`

**Verdict: MERGE.** No blocking finding. Two lines marked `[x]` (PROOF-685, PROOF-686) have a part that no test holds. The program does the right thing in both; I recommend adding the two tests before the next lane builds on them.

## Findings, by weight (none is blocking)

1. **PROOF-686: no test holds the slot values.** The line says the failure tells whether the oracle gives "the slot values and the numbers of records", "and what it does not give". The test `a_limit_case_whose_run_ends_wrong_...` (`src/proof/compare/payments/tests/limit.rs`) damages only the number of egress records of K1.
   - My plant that looks at the record counts alone stays green (137 tests of `proof::compare::payments`). With that defect, an oracle with a wrong slot value would be called right, and the run wrong.
   - My plant that names only the first miss stays green too.
   - The code is right by reading (`src/proof/compare/payments.rs:1145` and `:1191`). It prints at most 8 misses and then "…", which the line does not say.
   - Smallest change: a third call in that test, with one slot value of the oracle changed and two misses expected.
2. **PROOF-685: the case "names no life that committed the image" is tested only with files that hold no life at all.** My plant that falls back in silence when the file does hold lives stays green in all of `proof-check` and in the lib tests of the checker, `epochs` and `probe`.
   - This case is easy to reach. Run `limits` at version 4 to epoch 200, remove `epochs.tsv`, run the second part, then `check --epoch 200`. The file then holds a life that restored epoch 200 and none that committed it.
   - I ran exactly this at the head, and the line `version` is printed. So the program is right and the guard is missing.
   - Smallest change: add this file to the list in the test.
3. **`run --check-invariants` still does in silence what B-111 describes for `check`.** In the same directory, the second part judges the restored epoch 200 by the version of the manifest and prints nothing about it (`src/proof/probe.rs:687`, `unwrap_or`). It was so before this lane, and PROOF-685 speaks of `check` only. The harm is small. `proof-design.md` §8 says such an image is judged by "the version that committed it", without this exception. Say it there, or print the line.
4. **`INV-029` is not read as a violation, and only the author's page says so.** Nothing is hidden: the case fails, and the text of the run, with the name of the invariant, is in the failure. In a limit case only `INV-029` can come up this way; `recon_breaks`, `ticks_ignored` and the approval flags are evaluated only for well-formed streams, and these are of kind `edited`. But `proof-design.md` §9.6 and PROOF-686 speak of "a failure other than a violated invariant", and `INV-029` is an invariant. Also, the comment above `violation()` in `payments.rs` still says a violation is "`V`, its number and the place", although it now reads `VL` too. One sentence in each place is enough.
5. **The list of conflicts for the merge with `cc/v4` is incomplete.** See "Trial merge" below.
6. **`which_is_wrong` says "so the run is wrong" for every error of the run**, also for a full disk or a time limit. The cause follows in the same message, so nobody is misled for long.
7. **`8f434dc3` is not strictly tests only.** It adds the constant `LIMIT_INVARIANTS` to `payments.rs`, which the tests need to compile. It changes no behaviour. `9ec1e1b8` also edits one test in `tests/proof-check.rs`, and makes it stricter.

## What was asked

**1. The merge.** Nothing lost, nothing doubled.
- Of 668 files, every file that only one side changed is that side's file byte for byte. Both sides changed three: the two conflicted ones and `proof-design.md`, which joined by itself and is the exact union of both changes.
- `proof-specs.md`: 1,111 lines with an id, none twice. Each has the text and the mark of the side that changed it. PROOF-583, 584, 1052, 1053 and 1055 were closed by both sides and stand once. At the head there are 1,112; PROOF-686 is the new one.
- README: two paragraphs were written anew from both sides, and I found nothing missing.
- No change under `crates/` or `conformance/` against either parent.

**2. Order of work.** I built `8f434dc3` and ran the tests. 11 are red, for the stated reasons: no such case, no such assertion, no line `version`, no side named. PROOF-1279 and PROOF-1296 are green there, as the page says. The plants do prove these two:
- PROOF-1296: each of the seven rows is red when its own invariant is silent (VL1 to VL5, V13 at version 5 and at version 4).
- PROOF-1279: the author's plants cover an invariant that speaks and a comparison that is silent. They do not show that each of the six programs is really wrong. I put the right operator back, one row at a time, and the test was red six times out of six. I also read the six replacements against the table and the examples; they do what the rows say.

**3. Plants.** All 39 of the author's are red in my clone. Of my own 21, 17 are red and 4 green; see the table.

**4. The six lines.**

| Line | Judgement |
|---|---|
| PROOF-1266 | held; `long` by its list only |
| PROOF-1283 | held, for all 42 streams |
| PROOF-1279, PROOF-1296 | held |
| PROOF-685 | wording now right, and the program does all four cases; the test is narrower than the line (finding 2) |
| PROOF-686 | the program does it; the test is narrower than the line (finding 1) |

B-111 is true. I ran its steps with the program of `8f434dc3`, in which `check` is still that of `a7dafdbc`: the file absent, its first line alone, and empty each give no line `version`; the head prints it each time. The seed in the entry is the one in the manifest. `BREAKS.md` runs from 1 to 111 without a gap.

**5. The departures.** The floors of V26 to V30 are word for word those of `8c05b6cb`. Besides them, `judge_images` differs from that commit only in the floors of VL1 to VL5 and in the renamed notes. To take them early was right: the suite fails on an assertion without a floor. `violation()`: finding 4. Naming the side for limit cases only is stated in PROOF-686 and §9.6, and is acceptable.

**7. Trial merge of `8c05b6cb`, not committed.** Six files conflict:

| File | On the author's list |
|---|---|
| `src/proof/check.rs` (`cases()` only, two places) | yes |
| `src/proof/check/tests.rs` | yes |
| `tests/proof-check.rs` | yes |
| `README.md` | **no** |
| `src/proof/cli.rs` (usage text) | **no** |
| `src/proof/probe/tests.rs` (two new tests at one place; keep both) | **no** |

`judge_images`, which the page expects to conflict, joins by itself with one copy of the floors. `BREAKS.md` joins without a double number.

## What I ran

18 suspends before and after every run. All under the lock.

| Run | Result |
|---|---|
| Whole leg at the head | 3,631 passed, 0 failed, 18 ignored |
| Release `settle` | 208 passed |
| `attack invariants`, `fast` / `release` | 9 / 62 cases, 0 failed |
| `attack oracle`, `fast` | 181 cases, 0 failed |
| `8f434dc3`: 6 named lib tests, all of `proof-check`, one of `proof-compare` | 6 red; 5 red and 116 green; 1 green |
| The author's `plants.py` | 39 of 39 red; 17 controls green before and after |
| Controls of my plants | 250 lib, 121 `proof-check`, 300 `proof-core`, all green |
| `limits`, whole and changed at 200 with the record lost | digest `a06ff7ac...` both times |
| Digests and hashes in `gym` and `docs`, against both parents | none gone |

| My plant | Result |
|---|---|
| The side is judged by the record counts alone | **green**: hole in PROOF-686 |
| Only the first miss of the oracle is named | **green**: hole in PROOF-686 |
| Silent fallback when the file holds lives | **green**: hole in PROOF-685 |
| Plain `check` also falls back when the file is refused | **green** in `proof-check` and `proof-core`: untested path; I did not find out whether it can be reached |
| The side is judged by the slot values alone | red |
| No invariants asked of the cases with digests (Y1, Y16) | red |
| The fallback takes version 4 | red |
| `run` takes version 4 for a restored image without a record | red |
| `limits` and `hostile-limits` left out from `release` on | red |
| VL3 does not read the approval slots | red |
| VL5 does not judge `request_limit`; does not judge `limit_next` | red, red |
| VL2 does not bound `limit_next` | red |
| Floor of V30 at 1; floor of VL4 one too low | red, red |
| Each of the six wrong programs made right again | red, 6 of 6 |

## Not verified

- `attack oracle` at `release` (read from the author's log), and both suites at `long`.
- The commits `69904417` and `9ec1e1b8` built alone.
- The tree joined with `cc/v4`: I listed the conflicts and did not settle, build or test it.
- B-111 with a binary built from `a7dafdbc` itself.
- PROOF-686 with a real defective program: I read the code and used plants.
- The author's comparison of test names with the earlier logs.
- My four green plants against suites other than those named.

My scripts and logs are in `/tmp/claude-1000/s/932045526554/scratchpad/j5-inspect/` (`merge.py`, `mine.py`, `myplants.py`, `red.sh`, `extra.sh`, `logs/`). The `target/` directories are deleted.
