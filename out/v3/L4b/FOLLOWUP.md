# L4b follow-up: findings 1 to 5 of INSPECT.md

Branch `cc/v3-compare`, from `cf200291`. Not pushed. Head `63055cc5`.

| Commit | What |
|---|---|
| `c38665d6` | text: T13 and T14 in rules §10.4; the counts in the proof leaf (17 streams) |
| `ddd1acc7` | findings 1, 2, 3 in `stated.rs`, `payments.rs` and the tests |
| `63055cc5` | findings 4, 5: PROOF-1083 `[x]`, README line 179 |

No file of `crates/`, `conformance/`, `src/ops`, `src/settle`, `src/wire`, `src/world`, `oracle/src` and no fixture is changed.

## 1. New examples in §10.4

Parameters and purchase (600,000) are those of the neighbours. All payments are on 10 January.

**T13**: 9, then 2 (seven behind), then 0 (nine behind). **T14**: 3, then 0 (three behind).

| Case | Time | Number | Amount | Outcome | window | owed | next |
|---|---|---|---|---|---|---|---|
| T13 | 12:10 | 9 | 1,000 | taken | 1,000 | 31 (8, 7, 6, 5, 4) | 10 |
| | 12:20 | 2 | 2,000 | lost | 1,000 | 31 | 10 |
| | 12:30 | 0 | 4,000 | lost | 1,000 | 31 | 10 |
| T14 | 12:10 | 3 | 1,000 | taken | 1,000 | 7 (2, 1, 0) | 4 |
| | 12:20 | 0 | 6,000 | taken out of turn | 7,000 | 3 (2, 1) | 4 |

| Case, TICK 13:00 | cycle_payments | posted_balance | owed | past_due | fee |
|---|---|---|---|---|---|
| T13 | 1,000 | 599,000 | 31 | 0 | 0 |
| T14 | 7,000 | 593,000 | 3 | 0 | 0 |

| Case | S1 payments | late_fee | new_balance | minimum | flags | end: owed | next | past_due | fee | posted |
|---|---|---|---|---|---|---|---|---|---|---|
| T13 | 1,000 | 3,000 | 602,000 | 9,020 | 1 | 31 | 10 | 1 | 4,100 | 606,100 |
| T14 | 7,000 | 0 | 593,000 | 5,930 | 0 | 3 | 4 | 1 | 3,000 | 596,000 |

By hand, before any program ran: the owed bit `k` is number `next - 2 - k`. T13: 1,000 < 6,000, so 3,000 on 25 January; 600,000 - 1,000 + 3,000 = 602,000; minimum 1 % of it, 6,020, and the fee, 9,020; the repeat fee 4,100 gives 606,100. T14: 7,000 >= 6,000, no fee; 593,000; minimum 5,930; first fee 3,000 gives 596,000. The amounts of T13 are chosen so that the two lost payments would meet the minimum (7,000), and each of them alone would show.

**Checked against the independent model** (`L2-inspect/model/stated.py`, which reads the three tables from the text; model unchanged; log `followup/model.log`): text before 2,956 of 2,956; with the new examples 3,022 of 3,023. All 61 new table values agree (first table 25, second 12, third 24). The invariants V1 to V25 hold.

The one line that disagrees is in the script, not in the model's rules. `stated.py` line 165, exactly as found:

    eq(G, 'only T3b and T6b have a fee on S1', [n for n in cases if t4(n).m.statement(0, 1).late_fee], ['T3b', 'T6b'])

The list at its end is written in. The model finds `['T3b', 'T6b', 'T13']`, which is what the closing sentence of §10.4 now says. The model was not changed, so its script exits 1 on this text until its owner adds T13.

**Existing text touched**, no meaning or marker changed: the closing sentence of §10.4 now names T13 too; "15 streams" is "17 streams" and "T1 to T12" is "T1 to T14" in proof §9.4 (twice), in the row R8 and in PROOF-1180; the list of the cases at the head of §7 of `proof-specs.md`.

**No RULES-AUTH line for T13 and T14**, unlike T1 to T12 (accepted by the coordinator). The general lines cover them: `rules-specs.md` line 262 (AUTH-056, one to five behind is credited), line 263 (AUTH-057, its bit goes to 0) and line 265 (AUTH-074, more than five behind changes nothing). So `oracle/tests/overtaken.rs` and `tests/settle/overtaken.rs`, which follow the RULES lines, have no T13 and T14 either.

## 2. The module held complete

`the_module_holds_the_values_of_the_second_list_and_no_other` (`tests/worked.rs`, PROOF-1070, 1181). The second list (the tables read from the text, the sentences entered a second time, the general sentences) now records each place it finds: example, barrier, slot, field. That set must equal the set of all places of the module. The relations are compared as sets in `every_worked_case_holds_the_general_sentences_at_every_barrier`, for account 1 too.

A statement value is now required at every barrier from the cut on, before only at the last one. To make the sets equal the second list gained what it lacked: the fee of 25 January of F2 and F3; every due test of F20 and S2 to S7 there; the days by the calendar; S0 of every case; both lines of F22; and single values of F4, F5, F7, F12, F18 and T4. No value of `stated.rs` was wrong or missing; only T13 and T14 were added.

Limit: a new row of a table turns the row counts red, but a new sentence of the text that nobody enters in either list is not noticed.

## 3. The fourth statement of the calendar

`one_cent_more_for_a_late_account_or_for_one_that_pays_in_time_fails_the_calendar_with_fees` now also changes the fee on statement 3 of account 2.

## 4. PROOF-1083 is `[x]`

- Every scale: `every_scale_compares_every_barrier_of_the_two_streams_with_late_fees` (`src/proof/compare/tests.rs`) requires both fixtures with all barriers at `fast`, `release` and `long`.
- The run: `the_oracle_agrees_with_the_engine_at_every_barrier_of_the_streams_with_late_fees` (`tests/proof-compare.rs`) runs both at `fast` and requires as many compared epochs as the oracle accepts CHECKPOINTs.

The suite itself was not run at `release` or `long`; the first test looks at the list of cases there.

## 5. README line 179

The inspector's text, word for word. Held against `proof/cli.rs`: `--rules-version` takes 1 and 2 alone, `--world` has `slice`, `year` and `payments`, and `--fixture` excludes both.

## Red and green

One binary per plant, built from `63055cc5`, run under the lock. Log: `followup/tests-and-plants.log`; plants: `followup/plants.py`; messages: `followup/seven-credited-*.log`, `three-lost-both.log`.

**Without a plant:** `proof::compare` 192 passed, 0 failed, 2 ignored. The 17 cases in the program a user runs, and the two fee streams: 18 passed.

| Plant | Red tests |
|---|---|
| `seven-credited`, pipeline alone | T13; the fee streams |
| `seven-credited`, oracle alone | T13; the fee streams; the stated values of the oracle |
| `seven-credited`, both | T13; the stated values of the oracle. Before T13 nothing |
| three behind lost, pipeline alone | T14; the fee streams |
| three behind lost, oracle alone | T14; the fee streams; the stated values of the oracle |
| three behind lost, both | T14; the stated values of the oracle |
| removed: fee of 25 January, F2 and F3 | the sentences; the new test |
| removed: `past_due` of F20, February to August | the sentences; the new test |
| removed: `open_to_buy` of account 1 | the general sentences; the new test |
| removed: `flags` of every S0 (mine) | the general sentences; the sentences; the new test |
| added: a value the second list lacks (mine) | the new test alone |
| `(0..4)` made `(0..3)` in `fee_failures` | the calendar test |
| PROOF-1083: `hostile-fees` not in the list | `every_scale_…_late_fees`, `every_scale_…_payments` |
| PROOF-1083: only the last barrier above `fast` | `every_scale_…_late_fees` |

`seven-credited` is the inspector's plant: his edits of `network.rs` and `legs.rs`. In "both", T13 fails in "the pipeline gives the values stated" and in "the oracle gives the values stated".

The "of N" in the plant log is too high where `proof-compare` ran: the script also counts numbers in the printed suite reports. For the first six plants 19 tests ran.

A first run before the commits found three tests of mine still at the old counts (43 examples, 86 cases passed). Corrected, and everything above was run again. The first log is `followup/tests-and-plants-before-the-counts.log`.

## The leg

`cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast` at `63055cc5`, clean tree, under the lock, 15:33:54 to 15:49:14, no suspend in the kernel log: exit 0, **2,809 passed, 0 failed, 17 ignored** (`leg-63055cc5.log`). By name against `leg-cf200291.log` (2,806/0/17):

- new: `overtaken_case_t13_…`, `overtaken_case_t14_…`, `the_module_holds_the_values_of_the_second_list_and_no_other`
- renamed: `the_module_of_the_stated_values_has_43_examples` to `…_45_examples`
- no other name gone, no result changed

## Not verified

- Nothing ran above the scale `fast`.
- V22 of the checker against T13: PROOF-1183 stays open.
- The other lanes' files that may count the cases of §10.4 were not looked at after `cf200291`.
