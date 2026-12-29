MERGE

# Closure check of `cc/v3-compare`, `cf200291..63055cc5`

All five findings are closed. I found nothing that blocks and nothing else in the three commits. Own clones, every run under the machine lock, no suspend in the kernel log. Plants and logs: `/tmp/claude-1000/s/932045526554/scratchpad/L4b-insp-qAHh` (`plants2.py`, `run2.txt`, `runs2/`, `model2.txt`).

## Without a plant, at `63055cc5`

- `attack oracle --scale fast`: 98 of 98, 21 s.
- `proof::compare` in the library (the worked tests among them): 192 passed, 2 ignored.
- `--test proof-compare`: 126 passed, 3 ignored.

## 1. T13 and T14: closed

**By hand**, both cases whole, from the rules (highest minus number at most 5 is credited; bit `k` is number `next - 2 - k`; minimum = 1 % plus the fee; first fee 3,000, repeat 4,100):

- T13: after 9, next is 10 and 8 to 4 are owed, 31. 2 is seven below and 0 nine below: both lost. The step credits 1,000, balance 599,000. 1,000 < 6,000, so fee 3,000 and balance 602,000; minimum 6,020 + 3,000 = 9,020; flags 1. Nobody pays S1 and S1 has a fee: 4,100, balance 606,100, past due.
- T14: after 3, next is 4 and 2, 1, 0 are owed, 7. 0 is three below: taken, window 7,000, 2 and 1 stay, 3. Balance 593,000. 7,000 >= 6,000, no fee; minimum 5,930; flags 0. S1 unpaid: first fee 3,000, balance 596,000, past due.

Every cell of the three tables and both sentences agree, and so does `stated.rs`.

**Model:** 3,022 of 3,023, exit 1. The one disagreement is the written-in list at `stated.py` line 165. With `T13` added to that list in a copy, and nothing else changed: 3,023 of 3,023, exit 0. So that is the whole reason.

**Existing text:** no row of an older example is changed. The closing sentence of §10.4 names T13 as well, and is right. The other edits are counts and lists (15 to 17 streams, T12 to T14). One marker changed, 1083.

**Plants**, whole suite at `fast`:

| Plant | Pipeline | Oracle | Both |
|---|---|---|---|
| seven or more behind credited | T13, `hostile-fees` | T13, `hostile-fees` | T13 |
| exactly three behind not credited | T14, `hostile-fees` | T14, `hostile-fees` | T14 |

In each run T13 or T14 fails the assertion on the stated values of the planted program. In "both", the two assertions on stated values fail and the comparison of the programs does not.

## 2. The module held complete: closed

| Removed from the module | Red |
|---|---|
| fee of 25 January in F2 and F3 | the sentences; the new test |
| `past_due` of F20, February to August | the sentences; the new test |
| `open_to_buy` of account 1 | the general sentences; the new test |
| `credits` of T14 (new plant) | the three tables; the new test |

Still unnoticed: a sentence added to the text that nobody enters in either list (the author says so), and a value taken out of the module and the second list together. A new table row changes a row count that the tests check; I read this and did not plant it. PROOF-1070 is defended as worded for the text as it stands: in the first inspection I found all 975 values of that text in the module, T13 and T14 are complete too, and no value can now leave the module alone. It is no guard for future sentences.

The assertions taken out of `worked.rs` (single months of F20, three steps of T4) are covered by the wider loops that replace them.

## 3. The fourth statement: closed

`(0..3)` in `fee_failures` turns `one_cent_more_for_a_late_account_or_for_one_that_pays_in_time_fails_the_calendar_with_fees` red.

## 4. PROOF-1083 `[x]`: right

The line names every scale and no rules version. Three plants:

| Plant | `every_scale_…_late_fees` | the run at `fast` |
|---|---|---|
| `hostile-fees` missing at `long` | red | passes |
| `fees` at its last barrier only, at `release` | red | passes |
| both at the last barrier only, at `fast` | red | red |

So the first test defends the selection at `fast`, `release` and `long`, and the second that the selected barriers are really compared, at `fast`. The same code compares at the other scales; no test runs it there for these streams.

## 5. README line 179: true

`cli.rs`: `--rules-version` takes 1 and 2 only; `--world` has `slice`, `year` and `payments`; `--fixture` excludes both. In the first inspection the program refused `--world fees` and `--rules-version 3` and ran `--fixture hostile-fees`; `cli.rs` has not changed since. Outside the fixture list only `compare.rs` names the two fixtures, so of the suites only `oracle` runs them (by reading).

## 6. The rest of the diff

Read whole: nine files, none under `crates`, `conformance`, `fixtures`, `oracle`, `src/ops`, `src/settle`, `src/wire` or `src/world`. No pin moved. No test of versions 1 and 2 changed but for the total case count (96 to 98).
The author's leg log adds up to 2,809/0/17. By name against the log of `cf200291`: three new tests, one renamed (43 to 45 examples), none gone.

## Not verified

- The whole leg was not rerun. Nothing ran above `fast`.
- V22 of the checker against T13 (PROOF-1183 is open).
