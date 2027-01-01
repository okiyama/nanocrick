# Inspection of step 3 of version 4 (the attack suites), `8c05b6cb..21c5b716`

**Verdict: MERGE.** No blocking finding, no surviving mutant, no break of the program (B-108 stays free), no line to reopen.

1 January 2027, 01:37 to 02:45, in clones of my own under `/tmp/claude-1000/s/932045526554/scratchpad/insp3.DvPK` (scripts and logs stay there). Every test run and every run of `card-year` was under the machine lock, in eight turns (`turns.txt`), the longest 10 min 56 s. 18 suspend lines before and after each turn.

## Blocking

None.

## Not blocking

1. **"No test could see" a flush of standard error in `end_holds` is wrong, and so is "no line forbids it".**
   - ENGINE-TICK-009 says: "`Settlement` shall perform no file, network or terminal I/O." Its test `the_source_of_the_handler_names_no_clock_and_no_io` (`tests/settle.rs:1362`) reads the handler's source for the word `io`.
   - With `let _ = std::io::Write::flush(&mut std::io::stderr());` as the first line of `end_holds`, that test is red: "the source names `io`". The rest of `settle`, `alloc`, `sync-calls` and `run-start` stays green.
   - True in the claim: the flush has no effect outside the process. `strace` over a run of `expiry` shows 676 traced calls with it and without it, none of them a write to descriptor 2.
   - What I would do: nothing in the repository. `end_holds` has no flush, a line forbids one and a test holds the line, so leaving it is no defect. Strike the item in `out/v4/TODO.md` and the sentence in `FOR-INSPECTOR.md`.
2. **The floors of `kills` do not notice a missing class of cases.** They are half of what is counted, so the suite still passes without L26, without `expiry`, and without any other one stream I took out (table in section 5).
   - The lane has not made this worse: the floors were half of the counts before it too. The list of cases is held by unit tests (`at_every_scale_l26_...`, `from_the_scale_release_on_expiry_...`, `a_larger_scale_runs_...`) and at `fast` by the exact case count in `proof-kill`. My plants that drop a case at one scale turn the unit tests red.
   - If the suite is to notice by itself, it needs a floor on the number of cases per stream, as `cell-count` does in `matrix`. That is a design change for a later step.
3. **No test of L26 asks for the oracle's verdict on a changed last barrier.** `a_killed_run_of_l26_...` changes the table twelve times and throws the second result away (`let (ends, _, failed)`). With the comparison after an aimed run deaf to differences in slots, all of the repository's tests in `proof::kills` stay green.
   - I do not reopen PROOF-1235. The function it calls, `equals_oracle`, has a test of its own that a changed slot of the last barrier is found, and the egress row here shows that L26 goes through it. My own test shows the behaviour is there: the oracle fails each of 26 changed values.
   - Smallest change: bind the second result and require `vec![(1, 1)]` in that loop.
4. **Two tests were corrected in the commits that turn them green, not before.** `0957760f` changes 13 lines to 6 + 13; `382b487f` removes an assertion about T8 from the L26 test. At `870a6cfb` that L26 test was therefore red for a reason that has nothing to do with the line. The author says both. PROOF-1232 has another test that was red for the right reason.
5. **A comment.** In `tests/proof-evidence/mutants.rs` the sentence "The rows of the three tables." now stands over `HOLD_MUTANTS` and not over `rows()`, and there are four tables.

## 1. The commits

| Commit | Seen |
|---|---|
| `b7f08fff` tests | red: 9. Six in `--lib proof::kills`, three in `proof-kill`. No case `L26-aimed` or `expiry-survivor-0`, 14 cases for 16, no line for version 4. The reason stated |
| `0957760f` code | 30 and 18 passed, 0 failed |
| `ad915425` tests | red: 3 in `proof-matrix` (the two lists of streams, "matrix has no case expiry:..."). The two tests of PROOF-1230 are green at once, as the author says |
| `2ac4fee5` code | 7 and 15 passed, 0 failed |
| `870a6cfb` tests | red: 3. Two for the missing entries, one for the wrong reason (finding 4). `the_rows_of_the_expiry_mutants_...` is green at once, since the design's table was there |
| `382b487f` code | 51 and 2 passed, 0 failed |

15 red in all, the author's number. The test commits hold tests only, by their file lists and by the diff of `matrix.rs`.

`21c5b716` changes `tests/proof-matrix/payments.rs` and nothing else (two lines for one), so the suites at `46977d28` stand for it. I ran them at `21c5b716` all the same. **The filter is right:** it takes away the names of versions 2, 3 and 4, and the three lists required of version 1 are as before. A new stream of version 1, or a missing one, still fails it.

## 2. L26 by hand

Seconds count from 31 December 2027, so the `n`-th of January at 00:00 is `n` × 86,400. The term is 7 × 86,400 = 604,800.

| | Slot 7 (10,000) | Slot 8 (20,000) |
|---|---|---|
| request | 1 Jan 09:30 | 5 Jan 09:30 |
| confirmed by the step of | 1 Jan 10:00 = 86,400 + 36,000 = 122,400 | 5 Jan 10:00 = 432,000 + 36,000 = 468,000 |
| the term is over at | 727,200 | 1,072,800 |
| midnight before | 8 Jan = 691,200: too early | 12 Jan = 1,036,800: too early |
| first step that closes a day at or after it | 9 Jan = **777,600** | 13 Jan = **1,123,200** |

`confirmed_holds`: 10,000, then 30,000, then 20,000 on 9 January, then **0** on 13 January. All of it is what the examples page states.

Epoch `n` is the CHECKPOINT after the TICK of the `n`-th at 00:00. The four kills (after commit 5, at the TICK of 9 January, after commit 9, at the TICK of 13 January) leave survivors 5, 8, 9 and 12, as in the table of design §9.5. Each does what the table says:

- 5 lies between the first approval and its end, and before the second request.
- 8 makes the end of slot 7 happen again.
- 9 would show a second release.
- 12 makes the end of slot 8 come from the table alone.

The test reads places and survivors from `kills.txt`.

**PROOF-1226, my own values** (a test added in my clone; each change alone, then put back):

| Changed | To | Check of the values | Oracle |
|---|---|---|---|
| `state` of slots 7 and 8 | 0, 1, 2, 3, 5 | fails, all 10 | fails, all 10 |
| `settled_s` of slots 7 and 8 | a day and a second too low and too high | fails, all 8 | fails, all 8 |
| `confirmed_holds` | -20,000, -1, 1, 10,000, 19,999, 20,000, 20,001 | fails, all 7 | fails, all 7 |
| `hold` of slot 8, no stated value | 20,000 | passes | fails |
| egress, first byte; last byte | | passes | fails, both |

And the three defects as defects of the checks, each alone: `OPEN` taken in slot 7, 20,000 taken in `confirmed_holds`, an egress difference ignored. The author's test is red for each.

## 3. The mutants

I built **all 24** with a parser of my own, not only 8: one debug `card-year` for each. Each then met all 33 worked examples, L26 without a stop and the test of `L26-aimed`. The first and last run without a defect passed everything. I read each entry against its row and against `settlement.rs`: **all 24 are the defect of their row**, and **each fails in its named case**.

"Fails" counts the 33 worked examples that fail.

| Row (design §11.2) | Mutant `M-HOLD-` | Named case | Fails | Remark |
|---|---|---|---|---|
| Nothing expires | NEVER-ENDS | L1, killed | 26 | |
| A hold expires at `R = 3` | AT-VERSION-3 | L21, killed | 1 | only L21 |
| After equality and not at it | END-EXCLUSIVE | L2, killed | 4 | |
| Counted from the request | FROM-REQUEST | L23, killed | 1 | only L23 |
| At any step | AT-ANY-STEP | L25, killed | 22 | |
| A constant of 7 days | TERM-OF-7 | L20, killed | 3 | |
| Expiry before posting | BEFORE-POSTING | L4, killed | 3 | drops the guard `is_due` too. Needed: with the guard the order changes nothing |
| End of the last closed day | END-OF-CLOSED-DAY | L31, killed | 1 | only L31 |
| One hold per step | ONE-PER-STEP | L31, killed | 1 | only L31 |
| Stops at the first hold within its term | FIRST-WITHIN-TERM | L32, killed | 1 | only L32 |
| Writes the midnight | MIDNIGHT-WRITTEN | L10, killed | 2 | |
| Late clearing leaves `settled_s` | LATE-KEEPS-SECOND | L5, killed | 8 | |
| Late clearing not counted | LATE-NOT-COUNTED | L5, killed | 8 | |
| Looks only at named approvals | ONLY-NAMED | L1, killed | 13 | by the stopped run alone; L26 without a stop passes. As the author says |
| Expiry leaves `settled_s` | SECOND-KEPT | L1, killed | 26 | |
| Expiry leaves `confirmed_holds` | NOT-RELEASED | L1, killed | 26 | |
| `open_to_buy` before the expiry | AFTER-OPEN-TO-BUY | L11, killed | 25 | no comparison is reached, the run ends first; the release build fails the same cases |
| Late clearing not posted | LATE-NOT-POSTED | L5, killed | 8 | debug build: no comparison is reached. **The release build, which the author did not try, runs to the comparison and fails L5 there** |
| Posted up to the open-to-buy | LATE-CAPPED | L27, killed | 2 | |
| Becomes `CLEARED` | LATE-CLEARS | L5, killed | 8 | |
| No `AFTER_END` | LATE-UNMARKED | L5, killed | 8 | |
| `AFTER_END` alone | LATE-OVER-UNMARKED | L7, killed | 2 | |
| Releases again | LATE-RELEASES-AGAIN | L12, killed | 8 | |
| Remembers | MEMORY | `L26-aimed`, killed | 21 | **L26 without a stop passes on it** (PROOF-1232), both seen |

The official runner was not repeated. The author's log of it lists 24 killed and the silence shown, and his record of that turn names `21c5b716`, a clean tree and no suspend. The list has 114 entries.

## 4. `matrix` and `determinism` over `expiry`

- **A wrong `settled_s` fails each suite itself.** I built a program that adds its process id, modulo 1,000, to `settled_s` at an expiry. `attack determinism --case runs-agree:expiry` fails ("the digests differ"). `attack matrix --case expiry:process/2,1` fails in export, digest and the epoch lines. `runs-agree:fees` still passes on it, so the case named `expiry` ran a stream with expiries.
- **Which stream ran is now checked.** With `determinism` given `fees` under the name `expiry`, the new test is red. It asks for the digest beginning `1ee4b27c` and 71 epochs in the directory of each of the two processes.

## 5. Floors

Counted at `21c5b716`: 16 cases at `fast`, 106 at `release`. I added up `long` again from the parts in the comment and get the floors written there.

| Assertion | `fast` counted / floor | `release` counted / floor |
|---|---|---|
| ingress offset; header | 169 / 84 | 2226 / 1113 |
| no image for survivor 0 | 27 / 13 | 128 / 64 |
| resumed at the survivor's offset | 163 / 81 | 1929 / 964 |
| first epoch after the survivor | 73 / 36 | 1093 / 546 |
| resumed above record 0 | 10 / 5 | 96 / 48 |

Suites with a class of cases taken out (finding 2):

| Scale | Without | Cases | Ingress offset | Suite |
|---|---|---|---|---|
| `fast` | L26 | 14 | 165 | passes |
| `fast` | `hostile-payments` | 14 | 144 | passes |
| `fast` | `short` | 12 | 97 | passes |
| `release` | `expiry` | 102 | 2153 | passes |
| `release` | `payments` | 100 | 2105 | passes |
| `release` | `golden` | 85 | 1736 | passes |
| `release` | `hostile-short` | 85 | 1760 | passes |

In `matrix`, half of the cells over `expiry` taken out fails the suite by `cell-count`. Its three processes taken out passes the suite (501 cases); the new test in `proof-matrix` is red then.

## 6. The 11 lines and my plants

Each plant alone. Without one, 38, 2, 21 and 51 tests passed in the four groups (`--lib`, `proof-kill`, `proof-matrix`, `proof-evidence`). "Red" means a test of the repository, not my own.

| Line | Plant | Result |
|---|---|---|
| 1223 | the kill at the TICK one hour earlier; `L26-aimed` left out at `long` only | red; red |
| 1224 | `settled_s` compared by the day; a negative `confirmed_holds` taken | red; red |
| 1235 | `killed/` removed before the comparison | red, in both tests |
| 1235 | the comparison deaf to slots | **green**, finding 3 |
| 1225 | L26 counted for version 3 as well as 4 | red, in both tests |
| 1226 | the three under section 2 | red, each |
| 1227 | `expiry` left out at `long`; one seed three times | red; red |
| 1228 | only half of the cells; no processes | red; red |
| 1229 | `fees` run under the name; left out at `long` | red; red |
| 1229 | the verdict of every `runs-agree` case dropped | red: `a_run_of_three_stages_that_differs_from_process_to_process_...` |
| 1230 | `matrix` deaf over `expiry`; the last epoch line not compared | red; red |
| 1231 | row L31 of the design says L30; the entry of L23 names L3; a term of 8 for 7; the second release of 0 | red, each |
| 1232 | the silent test's failure ignored by the runner; the stopped case named as the silent one | red; red |

Two more plants stayed green and are no findings. One drops the verdict of `determinism` for `expiry` by its name alone; dropped for every stream it is red, as above. The other compares one byte of the digest, and the digests in the test differ in that byte.

## 7. Runs at `21c5b716`

One turn, 1 January 02:00:13 to 02:02:15, load 10 to 15, release build.

| Suite | `fast` | `release` |
|---|---|---|
| `kills` | 16 passed, 1.1 s | 106 passed, 25.4 s |
| `matrix` | 96, 2.0 s | 504, 16.0 s |
| `determinism` | 7, 0.4 s | 10, 7.3 s |
| `oracle` | 135, 5.4 s | 189, 37.2 s |
| `invariants` | 9, 1.5 s | 56, 22.1 s |

None failed. The case counts are the author's; most of my times at `release` are longer, under more load.

- **Fixture digests**, each generated and run by hand: `expiry` `1ee4b27c...`, `hostile-expiry` `a83e48a4...`, `hostile-expiry-clearing_after_expiry` `4f4c0a5d...`, as pinned.
- **The leg** was not repeated. The author's record names `21c5b716`, a clean tree and 18 suspends at start and end. The binaries of the two packages at the head list 3,240 tests, which is 3,221 + 19. By source there are 13 more test functions than at `8c05b6cb`, one of them ignored.

## 8. Outside the lane

Nothing changed under `crates/` or `conformance/` (18 files, all under `gym/card-year` and its design). PROOF-680 to 683 are used nowhere under `docs` or `gym`. No id stands twice in any of the 15 specs files, by script.

## Not verified

- The whole leg, the release settlement and the ignored tests: the author's logs only.
- The official runner over the 24, and the other 90 mutants.
- `kills`, `matrix` and `determinism` at `long`. The floors of `long` are checked as sums, not by a run.
- The counts of `long` at version 1, which the comment in `scale.rs` takes from an older engine.
- The plants against the whole leg: they met the named groups of tests. Only the dropped `runs-agree` verdict met the whole of `--lib`, `proof-matrix` and `proof-attacks`.
- The other attack suites and the rest of the gate.
