# Inspection of the whole of rules version 4

Object: `/home/julian/Projects/nanocrick`, `cc/v3..cc/v4-close` = `068c789d..0aee7e50`. 1 January 2027. I had written none of it.

## Verdict: MERGE after two named corrections

Both corrections are to text. I found no fault in the rule, the pipeline, the oracle, the checker or the world.

1. `gym/card-year/README.md` line 292 says `expiry` runs "over the 71 days from 1 January to 10 March 2028". It is **70 days**. 71 is the number of savepoints.
2. `gym/card-year/third-model/approval-life/` is named by no document of the repository. Say in the design what it is and how to run it, or leave it out of the merge.

**What this verdict covers.** All eight items, with one large gap: **of my 28 plants only one ran**. The machine lock was not free again before the hand-back. So I have hardly tested how well the tests catch defects of my own, and for that the verdict leans on my reading of the tests and on the earlier inspections.

## Findings, by weight

### 1. A wrong number in the README. Correct before the merge; one word
`gym/card-year/README.md:292`. January 31, February 29 and March 10 days make 70. `world-design.md:102` says "ten weeks", and the test `the_set_expiry_is_the_small_world_of_ten_weeks_that_the_design_describes` asserts `days() == 70`. The run prints 71 epochs, because both end midnights have a savepoint. No test holds this sentence.

### 2. A third model that nothing mentions. Correct before the merge
`gym/card-year/third-model/approval-life/`: five Python files and `vectors.json` with 4,159,537 bytes, from `1b6ad50c` and `929f68be`. `git grep` finds it in no design page, README, test or gate. AGENTS.md asks for intent before code; this has none. A reader cannot tell it from scratch.
It is sound. I ran `check.py examples` (34 of 34 examples, 1,342 values, both models) and `check.py vectors` (240 vectors, 0 differences).
It lies in `cc/v4-close` already, so a merge carries it unless somebody decides otherwise.

### 3. One project page is no longer quite true. Not blocking; for the owner
`docs/intent/core/runtime/runtime-design.md:370` says the card year's settlement "does work in proportion to a window's records and not to the table". At version 4, a step that closes a day reads every approval of the table (`end_holds`, `settlement.rs:285`). The proposed project pages looked at this line and left it, with the reason that version 4 adds no memory. That is true, but it is the other half of the sentence. I suggest adding it to the owner's list.

## The items

### 1. Nothing outside the card year: holds
`git diff --name-only 068c789d 0aee7e50` outside `gym/card-year/` and `docs/intent/gym/card-year/` gives **one file, `AGENTS.md`, one line**: the card-year gate also runs `cargo test --release -p nc-gym-card --test settle`. Nothing under `crates/` or `conformance/`.

### 2. The rule by my own hand: pipeline, oracle and my reading agree
I wrote down the values from the rules text before I read `settlement.rs` or the oracle. Then I made the streams (`scripts/mycases.py`) and ran them through the release binary, with `check` and `compare --epochs all`.
**All 30 groups of hand values were met. 158 savepoints compared equal. No invariant was violated.**
On the first try my script printed 30 differences, all zeros. It read the table from the wrong place in the export file, which is padded to whole pages. I corrected the reading and no hand value.
An approval is (state, response, flags, hold, posted, settled second). States: 2 cleared, 3 declined, 4 expired. Flags: 2 above the request, 4 after the end.

| Case | What happens | Approval after the run |
|---|---|---|
| a2: term 2 days, limit 60,000 | 25,000 asked on 2 Jan 05:15, confirmed at 194,400, ends 5 Jan 00:00; cleared 03:20 for 26,000 | (4, 1, 6, 0, 26000, 446400) |
| | 40,000 on 4 Jan: declined, the hold still stands | (3, 2, 0, 0, 0, 392400) |
| | 60,000 on 5 Jan 00:10: approved with the credit just released, then ends | (4, 1, 0, 0, 0, 691200) |
| a4 and a3660: same records, term 4 and 3,660 | the clearing is in time; the third request is declined | (2, 1, 2, 0, 26000, 446400), (3, 2, 0, 0, 0, 435600) |
| b: over New Year 2029, term 7 | cleared in the window that ends at 1 Jan 00:00 | (2, 1, 0, 0, 10000, 1123200) |
| | ends exactly at 1 Jan 00:00, cleared 00:20 for more | (4, 1, 6, 0, 11500, 1126800) |
| | ends 2 Jan, never cleared | (4, 1, 0, 0, 0, 1209600) |
| c: term 1, no TICK over a midnight, cycle day 10 | ends at the late step off midnight, cleared after it | (4, 1, 4, 0, 5000, 1000800) |
| | cleared on the day it would have ended, same late step: not expired | (2, 1, 2, 0, 7000, 999000) |
| | ends 13 Jan | (4, 1, 0, 0, 0, 1123200) |

Ledger and statement agreed too. a2, a4, a3660: statement 26,000, minimum 2,500, late fee 2,500, balance 27,500, 32,500 left to spend. b: balance 21,500, 28,500 left, statement of 28 December all zero. c: statement 7,000, then a balance of 12,000, 38,000 left.

**Written apart?** Yes. The pipeline makes a second pass over the account after all posting, and skips an approval on which a rule is still due. The oracle ends each hold right after it has settled that one approval, on raw offsets. The late clearing is a guarded `match` arm on one side and a returned pair (state, flags) on the other. Both use the same comparison, `now − settled_s >= term` in 64 bits. That is the rule itself, and the one place where both could be wrong together. The stated examples hold it on both sides.

### 3. Design, lines, tests, code: no line I would reopen
251 lines were added or changed. By script, each has at least one citing test, and no line of the card year is `[ ]`. I read more than 40 against test, design and code: LIFE-001 to 037 in most part, ENGINE TICK-031 to 034, SETTLE-087 and 088, RUN-144, 200 to 207, OPS-055, WORLD-369 to 394 in most part, PROOF-642, 757, 1191 to 1236.
- **Seams.** The term goes from the manifest through `RunConstants` to settlement, oracle, checker and world check. Tests use terms other than 7 at each. V26 to V30 say what the rule says.
- **A suspicion that fell.** About twelve lines changed from "`R` is 3" to "3 or higher" cite tests that set up version 3 only (TICK-020 and 021, 027 to 030, SETTLE-080 to 083). They do hold version 4: `tick_at_3_and_4` in `tests/settle.rs` runs every such step at version 4 too and demands the same table. For intake, OPS-055 does this over any record.

### 4. Plants
I wrote 28 plants, and all 28 build. **One ran, and it was red. 27 did not run.** The brief asked for 15, three of them in both programs, so this item is not done.

**B1-CALENDAR-DAYS, planted alike in pipeline and oracle**: the term is counted in calendar days and not in seconds, so a hold confirmed at 01:00 ends up to a day early.

| What looked | Result |
|---|---|
| `compare` of `expiry`, last savepoint | **green**: both programs are wrong alike |
| `attack oracle`, "engine and oracle agree", 135 cases | **green**, for the same reason |
| stated values of the expiry cases, each program by itself | red, 17 of 33 for the pipeline and 17 of 33 for the oracle |
| invariants in the expiry cases, and `run --check-invariants` over `expiry` | red, 21 of 33 cases; V29 over `expiry` |
| `tests/settle.rs` | red, 29 tests |
| oracle: unit tests, `approval_life`, `approval_life_streams` | red, 6, 17 and 3 tests |

This is the result one wants. A shared error passes the comparison, and two things that do not depend on it catch it: the worked examples and the checker.

The other 27 are in `scripts/plants.py`, ready to run: four more in both programs, nine in the pipeline, two in the oracle, four in the checker, three in the comparison, three in the world, two at the command line.

### 5. The closing step
- **Tests first, seen.** I built and ran the two test-only commits. `15eafdd5`: `the_rules_version_is_a_line_of_its_own_from_version_2_on_...` fails with 0 lines where 1 is asked. `4ff2debc`: the README test fails with "README.md does not show the digest of expiry". Both fail for the stated reason.
- **B-107 reproduced** at `e15b8f15` from its own text: exit 65 from both commands; `compare` had removed `compare.tmp/`, and `--fresh` the seven files the entry names.
- **PROOF-642**: the change is `== 2` to `>= 2` in `src/proof/measure/section.rs`, the only change to the program in this step.
- **The L26 test** now requires the oracle's verdict, `compared == [(1, 1)]`, for each of twelve changed values. Read, not planted again.
- **The timing test** is ignored, says why, judges only the number of steps, and can be run by the command in `RESULTS.md`.
- **BREAKS.md**: B-001 to B-107, no gap, none twice. Every entry has its nine fields. Every file and test its guards name exists. Every revision it names is reachable but `a216e19dc894`, which is quoted from a test's output and is older than version 4.
- **README and RESULTS**: all digests and counts for version 4 came out as written (table below). Only the "71 days" is false. §13.2 says plainly which suites run no stream of version 4, and the README repeats it.
- `git diff 2381b558f7d5 0aee7e50 -- crates conformance` and the same from `78397d16a144` are empty, as the README's table of revisions says.

### 6. The cost: honestly stated
366 closing steps at 28.5 ms make the 10.4 s in the table, and 28 ms over 2,048,000 approvals make 14 ns. The load (3.0 to 6.0), the laptop and "not comparable with the measurements above" stand beside it. The harness times both versions in turn and sets the first step apart. `engine-design.md:746` says why the look was chosen and what was given up. I found no place that claims it is cheaper. **I did not repeat the timing.**

### 7. What the merge would carry
Only finding 2. No log, no run output, no path of this machine, no e-mail address in the added lines. No specs file names a card network in an added line; `decisions/approval-life.md` names one manual, by title and rule number, and quotes none of it. I saw no long extract and no real-looking personal data.

### 8. The proposed project pages: true at this head
The two rows and the README sentence are true, and the lines they quote stand where they say (HLD 48, hld-gym 20, README 109). "Attacked" means kills, matrix, determinism, oracle and invariants. It does not mean storage faults, which §13.2 says. See finding 3 for the line they left out.

## What I ran

Clone of `0aee7e50`, under the machine lock, release build for the commands. Suspends: 18 before and after.

| Run | Result |
|---|---|
| my five cases: `run`, `check`, `compare --epochs all` | exit 0, 0 violations, all equal |
| `run --world expiry`, and with `--kill-seed 7` | `1ee4b27c...` twice, 174 expired, as the README |
| `generate` and `run` of `hostile-expiry-clearing_after_expiry` | identity `bd96e0ed...`, digest `4f4c0a5d...`, 177 expired, 3 `AFTER_END`, as the README |
| `report decisions`, both lines of the README | as printed there |
| `--hold-days` at version 1, `--uncleared-permille` at version 3 | exit 64, both |
| January at version 4, with `compare` | `677b638f...`, 32 savepoints equal |
| the year at version 4, with `compare` and `check` | `56155d4a...`, 2,276 expired, 367 savepoints equal, 0 violations |
| the year at versions 2 and 3 | `4f32e07e...`, `2e485bd6...`, as RESULTS |
| third model, `examples` and `vectors` | clean |
| `15eafdd5`, `4ff2debc`, the named test of each (debug build) | red, 1 of 1 each, for the stated reason |
| B-107 at `e15b8f15` (debug build) | as the entry says |
| plant B1 in both programs (debug build) | red, see item 4 |

Logs are in `logs/`, scripts in `scripts/`. The scripts have the paths of this laptop's `/tmp` at the top; change `W` to use them elsewhere.

## Not verified
- **Item 4: 27 of 28 plants.** To finish: clone `0aee7e50`, set `W` and `LOG` in `scripts/plants.py`, `python3 plants.py build` (about 8 GB, no lock), then `flock <lock> python3 plants.py run` until it prints nothing. One call takes as many plants as fit into 14 minutes and skips those with a `.done` file in `logs/plants`; B1 has one. It begins with B2 to B5. A plant counts as red when any of its rows is red; in the row `agree`, read `RUN` and `COMPARE`. Some may be equivalent, so look at a green one before calling it a hole.
- Item 5: of the 107 entries of `BREAKS.md`, only B-107 was reproduced. The others I checked for form only.
- Item 6: the timing itself.
- Item 3: of the 251 lines I read a sample. The rest have only the script's check that a test cites them.
- The suites of `RESULTS.md` at `release`, and the 24 mutants: read, not run.
- The gate is the coordinator's. I did not run the card-year leg.

## After the inspection (added by the coordinator, 1 January 2027, 08:16)

Both corrections are made in one commit on `cc/v4-close`, `791b015f`: the README says 70 days, and `approval-life-design.md` §8 names `gym/card-year/third-model/approval-life/`, what it is and how to run it (its `check.py examples` and `check.py vectors` were run again on that commit: 34 of 34 examples with 1,342 values on both models; 240 vectors, 0 differences). The commit changes those two text files only. Legs 7 to 9 of the gate are run again on it (`gate-791b015f/` beside this page); legs 1 to 6 stand from `0aee7e50` (`../step4/gate-0aee7e50/`), since nothing they read has changed. Finding 3 (`runtime-design.md:370`) is added to the owner's list in `HANDOVER.md`. The 27 plants that never ran are in `out/handoff/AT-THE-CUT.md` as work owed.
