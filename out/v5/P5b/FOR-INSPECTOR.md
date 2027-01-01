# P5b: the comparison at rules version 5

Branch `cc/v5-compare`, worktree `/home/julian/Projects/nanocrick-v5`, from `262e81e3`, not pushed. `crates/` and `conformance/` are untouched, and so are P5a's files. **No break was found.** No new requirement line (PROOF-690 to -695 are free).

| Commit | What |
|---|---|
| `29bfe531` | `proof-design.md` §3 and §9.6: rows inside a window, the fields of K29, the pins of version 5 |
| `35018c7b` | the failing tests, with stubs |
| `a6182a03` | the code, `limits.rs`, one item of the README |
| `ca8662e7` | 26 markers in `proof-specs.md` |

## How the stated values were made

**`limits.rs` is generated, not typed by hand.** `gen_limits.py` (head: `gen_limits.head.rs`) reads `rules/mid-year-rule-examples.md` and neither program. This must be known, because one mistake in the script would be a mistake in every example.

What holds the script:

1. `count_page.py` reads the page a second time, with other code: 42 examples, 995 cells, each equal in `limits.rs`. 237 of them are replaced by a later row before the same barrier, 9 are gone at the barrier, and 3,362 values are asked for in all, since a statement's value counts at every later barrier.
2. `tests/limit.rs` reads the page again when it runs, with a third reader: the streams, the stated values and the digests equal the page, and the number per example is a typed constant that came from `count_page.py`.
3. The oracle gives all of them.

All three readers are mine, so a passage that I misread, I misread three times. Against that stands only item 3.

**Decided by hand**, in `CHANGED` and `SENTENCES` of the generator. Four rows stand inside a window, with no later row before the barrier:

| Row | What counts at the barrier |
|---|---|
| K18, 15 Jan 12:05 | all |
| K19, 12 Jan 09:30 | `request_limit` alone; requests 0 to 2 follow |
| K33, 11:00, slot 264 | all |
| Y12, 3 Feb 12:05 | `payments_owed`, `payment_next`; the TICK of 13:00 credits the payment |

K24's sentence "Both statements have `cut_day` 21,226" is entered for the slots 5 and 6.

The text's inspector counted 1,579 values another way; I did not reconcile the two counts.

## Red, then green

- **The code was written before the red commit.** For `35018c7b` it was taken out again: empty lists, no names, the old catch-all in `write`, failure functions that find nothing. These stubs exist so that the tests compile. `35018c7b` does not show the order in which the work was done; it shows that the tests fail without the code.
- `logs/red.log`: 87 failed of 166. `logs/green-lane.log`: the same 166, all passed.
- **Most of the 87 are red for one reason, the missing case or fixture** ("no case K1", "no fixture is named hostile-limits"), not for a wrong value. The evidence that each assertion bites is the plants.
- Red by value: the manifest at version 5 and PROOF-1068, -1234, -1052 and -1053 (the manifest had the default amounts and the default term).
- The first look at the finished code (not kept as a log) had ten failures, all in my tests: two figures worked out wrongly by hand (the low byte of 997,000 and 998,000; four counts that took a response twice that stands in two tables), the issuer of K20's clearing, the status of a data record, the padding of the live table, two pins still empty. **The expected text in the test of PROOF-1290 was corrected after the run**; the new figures are worked out in a comment (997,000 is 0xF3688).
- Green at once: PROOF-1067, both tests of PROOF-1177, the test of PROOF-1234 in `predict/tests.rs`, and `no_other_name_is_a_fixture_over_the_set_limits`.

## The lines

26 lines closed, each with a plant that errs at version 5 alone. `plants.py`, `logs/plants.log`, `logs/plants-again.log`: one build of a clone, the plant chosen by a variable that the started `card-year` inherits; 41 tests green before and after.

| Line | Plants seen red |
|---|---|
| PROOF-1259 | PARAMS |
| PROOF-1260 | KIND-MISSING, SEED-2 |
| PROOF-1261 | COUNT-2, SEED-2, OTHER-KIND |
| PROOF-1262 | NO-CHANGED, NO-BEFORE-OPENING, NO-REFUSED |
| PROOF-1263 | ORACLE-OLD-NUMBERS, OTHER-KIND |
| PROOF-1264 | CASE-MISSING, CASE-LAST, PIPE-ONE-MORE, ORACLE-ONE-MORE |
| PROOF-1265 | KIND-CASE-MISSING |
| PROOF-1281 | STREAM-GONE, COUNT-NOT-ASKED, K1-TERM, K33-TWO-TICKS-A-DAY, WRITE-HOLDS |
| PROOF-1282 | AGREE-MUTE, PIPE-REPEATS |
| PROOF-1284 | PIPE-MUTE, RESPONSES-GONE, EARLIER-ROW, CUT-ONLY, PIPE-ONE-MORE, COUNTS-MUTE |
| PROOF-1285 | ORACLE-MUTE, ORACLE-ONE-MORE, COUNTS-MUTE |
| PROOF-1286 | DIGESTS-PIPE-MUTE, DIGESTS-ORACLE-MUTE, TAG-76 |
| PROOF-1287 | PIPE-OTHER-BYTE |
| PROOF-1288 | STEP-BLIND, a plant in the test itself |
| PROOF-1289 | PIPE- and ORACLE-COUNTS-WITHOUT-LIMIT, SHORT-TERM, EQUAL-PIPE, EQUAL-ORACLE |
| PROOF-1290 | EQUAL-PIPE, EQUAL-ORACLE |
| PROOF-1294 | LIMIT-FREE, NO-REQUIRED |
| PROOF-1067 | NO-FEE |
| PROOF-1068 | FIRST-DEFAULT, REPEAT-DEFAULT |
| PROOF-1177 | FIELDS-OF-2, OWED-FIRST |
| PROOF-1234 | TERM-DEFAULT |
| PROOF-583 | CREDITED-LEDGERS-ONLY, CREDITED-STATEMENTS-ONLY, WAITING-WITH-OWED |
| PROOF-584 | DUE-WITHOUT-FEE, MISSED-LEDGERS-ONLY, MISSED-STATEMENTS-ONLY |
| PROOF-1055 | FEES-LEDGERS-ONLY, FEES-STATEMENTS-ONLY |
| PROOF-1052, -1053 | LATE-FEE-0; YEAR-OF-ONE |
| the arm of `EdgeStream` | WRITE-FEES, WRITE-HOLDS |

**Two rows did not count at first.** PIPE-REPEATS was asked of K5, which has no repeated request: green. It is asked of K7 now. PIPE-OTHER-BYTE was red by the engine's own check of the mask and not by the test; now the plant widens the mask too. Both are red by the test's own assertion or by the suite (`logs/plants-again.log`).

**Counts of a run.** They are worked out by hand from the tables of Y1, and from a stream of 38 days that the test builds, which ends with a payment that waits, an owed number, a missed minimum and a fee that no statement has. The code is in `digest.rs` and `report_cmd.rs`, files of P5a; only tests were added here, all in `tests/proof-compare.rs`.

## Runs

All under the lock; 18 suspends before and after each.

| Run | Head | Result |
|---|---|---|
| `--lib`, `proof-compare`, `proof-matrix`, oracle `late_fee`, whole (`logs/whole.log`) | `a6182a03` | 947, 223, 118 and 32 passed, 0 failed, 5 ignored |
| `attack oracle --scale fast` (`logs/first-run.log`) | `a6182a03` | 181 cases passed |
| `attack oracle --scale release` | `a6182a03` | 242 cases passed |

Names against `out/v5/merge4/leg.log`, in the four programs that ran: 87 new, all passed; none gone, no other result changed. A count by file name shows more as gone: those are the oracle crate's own unit tests, which have the same path `src/lib.rs` and did not run.

**Digests.** Unchanged: `slice`, `payments`, `fees` and `limits` (held with the README), `hostile-fees` `8128fbe9…`, `expiry` `1ee4b27c…`, `hostile-expiry` `a83e48a4…`, its third `4f4c0a5d…`. New, each run also compared at every barrier without a difference:

| Fixture | Digest | Held by a test |
|---|---|---|
| `hostile-limits` | `8fe064c7aaa5876a…` | yes, and the hash of its ingress |
| `-limit_repeated` | `53f2bfbff6ae11bc…` | the seven ingress hashes as one, `9b63964a…` |
| `-limit_changed` | `267d52b7ffcafa30…` | same |
| `-limit_out_of_range` | `74bd0d00e8267dc5…` | same |
| `-limit_bad_timestamp` | `54a913b447406fbd…` | same |
| `-limit_payload_nonzero` | `e17d78036515beb6…` | same |
| `-limit_before_opening` | `249977a2b81c1f08…` | same |
| `-request_repeated_after_limit` | `c732e48d369d1c24…` | same |

The pins were taken from the program's output and then written down. They show a change, not that the first value is right; that is what the comparison with the oracle is for. Both floors hold under seed 1 and the counts of the plan, so question G did not arise.

## Decided by me

- `value_failures` reads a field that the run's version does not have at the place version 5 gives it. K29 needs this: it states zeros there at version 4.
- `with_hold_days` raises a lower version to 4 and leaves 5. It used to set 4 always.
- The cases are made once in a process and not at each call.
- The test of every barrier runs `limits`, `hostile-limits` and one of the seven; the other six ran only in `attack oracle --scale release`.
- Question H: an account with a limit of 40,000 and request numbers above 32,767 is a test for both programs, no case of the suite.

## For the joining

- **The limit streams run without `--check-invariants`**, because `check::not_followed(5)` says so. When P5a's version is merged they are checked without an edit here, and a violation fails the case. PROOF-1283 still needs an assertion of its own with a floor. Until the merge the suite says nowhere that the invariants of these cases were not judged.
- PROOF-1266 is open; the fixtures it needs are here.
- `a_case_of_version_5_runs_the_commands_a_user_runs_…` asks the program whether the checker follows version 5 and expects 61 judged barriers when it does. That branch has not run yet.
- The README says that `check` does not follow version 5; that sentence changes with P5a.

## Not verified

- No whole leg, as the brief says: the oracle crate's other tests, `proof-check`, `proof-core`, the world, engine and settlement programs did not run on this branch.
- `attack oracle --scale long` did not run.
- No invariant was judged at version 5.
- After `a6182a03` only markers changed; nothing was run again for them.

## Inspected (00:27, 1 January, by the coordinator)

The zero-context inspection (`INSPECT.md` beside this page) says MERGE at `ca8662e7`: no blocking finding, no break; its own reader of the page found 0 differences (42 examples, 995 cells, 250 records, 13 digests; 3,362 and 1,579 both reconciled); the five hand decisions and the text of `PROOF-1290` right; 26 defects in each program and in both: none turned the other side red, all 26 shared ones caught; a plant of its own red for each of the 26 lines; the order of work judged: the evidence stands although the code came first.

The branch is not merged yet: the plan's joining (J5) merges the checker lane first, then this one, and the checker lane is under inspection. For the joining, from the report: 8 of the 26 one-program defects only stop the run on a wrong record count, so no side is named (say which side where the count is wrong); extra plants stayed green on `PROOF-1052`, `-583`, `-584`, `-1055` (test gaps older than the lane); no pinned values for `slice`, `payments`, `fees` (they agree with the oracle only); kill runs at version 5 not run.
