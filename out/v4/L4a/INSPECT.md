# Inspection of L4a (checker, reports, command line), `7e39528e..feaac24e`

**Verdict: MERGE.** No blocking finding, no defect in the code, no break (B-108 stays free), no line to reopen. Two gaps in the tests of V26 should be closed at the latest in step 2; the tests for them are below.

Done in clones in `/tmp/claude-1000/s/932045526554/scratchpad/inspL4a/`, 31 December, 16:15 to 16:32. Three turns under the machine lock, 18 suspend lines before and after each, load 10 to 20. No test failed without a plant, so nothing had to be run again.

## Blocking

None.

## Read: the whole difference of `src/`

- **V26 to V28** are what LIFE-029 to 031 and `approval-life-design.md` §6 say: `p` is `last_settle_ns` or `START_NS` when that is 0, floored to the day, on wide integers, strictly "more than". V27 is an equivalence. V28 names the first wrong field and reports once. They are judged at clean, unclean and unknown barriers, in and out of a run directory.
- **V29 and V30** are judged wherever V18 is, `--previous` and the latest image alike, and named as skipped without an earlier image.
- **V11 and V18** take the wider form from version 4 on only. `PENDING` to `EXPIRED` is allowed, as LIFE-028 says.
- **Versions 1 to 3:** `check_image` and `transitions` are unchanged there; none of V26 to V30 is evaluated or named; `states` and `flags` have the old entries. Three changes reach the lower versions: the usage text, the message "none of 1, 2, 3 and 4", and the assertion `image judged` of the suite `invariants`. All three are intended. One more shows only in a damaged image: a slot with bit 2 of `flags` set. No line names it below version 4, as before.
- `crates/` and `conformance/` are untouched. 69 markers changed from open to closed, and no text of a line changed. 37 lines are open, all in `proof-specs.md`.

## Not blocking

1. **V26 beside an earlier image, and in a well-formed stream, is held by no test.** Plants `V26-WITH-PREV` (what V26 finds is dropped when there is an earlier image) and `WF-MUTE` (V26, V28 and V29 are dropped in a well-formed stream) leave every test I ran green. Each test in which V26 reports has no earlier image and `well_formed: false`. In `run --check-invariants` every epoch but the first has an earlier image, and `expiry` is well formed, so this is the case V26 exists for. The code is right: my test 1 passes on it and turns red with either plant.
2. **V26 may take the day from the header of the image instead of `WORLD.last_settle_ns`** (`V26-HEADER`) and every test stays green; so does the run of `hostile-expiry` (70 of 70, 0 violations), so the fixtures of step 2 will not close this. The two differ at a barrier whose day no step closed. My test 2 is red with the plant. It concerns LIFE-029, closed before this lane.
3. **V11 and V18 in the old form at version 2** (`V11-AT-2`, `V18-AT-2`): no test. Versions 1 and 3 are held for V18, version 3 for V11. Change: `for version in [3, 4]` in `v18_allows_a_hold_to_end_by_time_at_version_4_only` becomes `[2, 3, 4]`, and the V11 test loops over 2 and 3. The payments of the case are fine at version 2.
4. **PROOF-585 at version 4 is tested on a run without dead letters**, so leaving `dlq.bin` out of the digest (`DIGEST-DLQ`) stays green. The digest of `hostile-expiry`, 26 dead letters, is right, but only compared by hand. A pin in the closing step, as decided for `expiry`, should take `hostile-expiry` too.
5. **The assertion `image judged` has neither a design sentence nor a line.** The plan asks for it and a test holds it, but `proof-design.md` §8 does not say that an image which no invariant judged fails the suite. One sentence there, and one in PROOF-197 or a line of its own.
6. **The output at a version the checker does not follow is no longer tested as a whole.** The two tests that did so went with version 4's refusal; `not_followed(5)` holds the text alone. It works today: with the plant `REFUSE-4`, `check` prints `evaluated  none`, names each invariant as skipped and exits 2, and `run --check-invariants` prints `checked    0 of 71 epochs incomplete, exit 2`. Version 5 needs these two tests again.
7. The usage text says that the two hold settings "need version 4"; the lines beside it say "or higher". Harmless until version 5.

Tests for 1 and 2, for `tests/proof-check/expiry.rs`; green at the head, red with the plants:

```rust
#[test]
fn v26_is_judged_beside_an_earlier_image_and_in_a_well_formed_stream() {
    let run = l1().run();
    let (at, a, l) = (run.at(2028, 1, 9), run.constants.auth(0), run.constants.ledger(0));
    let open = [(7, appr::STATE, 1), (7, appr::HOLD, 30_000), (7, appr::SETTLED, 122_400), (l, L_HOLDS, 30_000), (a, OTB, 20_000)];
    let image = run.with(at, &open);
    let expected = one(26, 7, "settled_s", "more than 172800", 122_400);
    assert_eq!(broken(&run.judge(&image, Some(&run.images[at - 1]))), expected);
    let report = check_image(&CheckInput { constants: &run.constants, well_formed: true, header: &image.header, slots: &image.slots, clean: None, egress: None, previous: None, payments: None });
    assert_eq!(broken(&report), expected);
}
#[test]
fn v26_reads_the_last_step_and_not_the_barrier() {
    let run = l1().run();
    let at = run.at(2028, 1, 8);
    let image = run.with(at, &[(0, F(8, 8), run.get(&run.images[at], 0, F(8, 8)) - 86_400_000_000_000), (7, appr::SETTLED, 86_400)]);
    assert_eq!(of(&run.alone(&image), 26), []);
}
```

## My plants

49 rows, one build with the plant chosen by a variable, the program `card-year` rebuilt with it: 42 red, 7 survive. Without a plant 213 and 64 tests were green, before and after. The author's plants mostly drop one invariant, or move one constant, at version 4. Mine make an invariant depend on what else is known (earlier image, well formed, alone), take the value from another place (header, `clearing_amount`, whole days, signed second), err at one lower version alone, name another slot or a second invariant, or take a whole step or a whole line of output away. Four come near the author's: `V18-AT-3`, `ABS-DUES`, `ABS-FEES`, `ABS-FEES-LINE`.

Run per checker plant: the unit tests of `check`, `check_cmd` and `probe`, and `expiry`, `version_4`, `overtaken` and `late_fees::v…` of `proof-check`; for eight of them all of `proof-check`, and for three also three tests of `proof-kill`. Per plant on the command line or the output: `expiry`, `versions` and `fees` of `proof-core`. "Green" is the same tests without the plant.

| Line | Plant | What it does | First red test | Red | Green |
|---|---|---|---|---|---|
| PROOF-1197, LIFE-029 | V26-WITH-PREV | V26 silent when there is an earlier image | none | **no** | yes |
| PROOF-1197, -1198 | WF-MUTE | V26, V28, V29 silent in a well-formed stream | none | **no** | yes |
| LIFE-029 | V26-HEADER | the day of the header, not of the last step | none | **no** | yes |
| LIFE-031 | V28-WITH-PREV | V28 silent when there is an earlier image | `v26_to_v28_are_evaluated_at_an_unclean_barrier_too` | yes | yes |
| LIFE-029 | V26-I32 | `settled_s` read as signed | `v26_measures_from_the_end_of_the_last_closed_day…` | yes | yes |
| PROOF-1201 | V26-SLOT | names the LEDGER slot | `each_planted_expiry_breaks_its_own_invariant…` | yes | yes |
| PROOF-1201 | V30-FIELD | names `hold` | `each_planted_expiry…` and 3 | yes | yes |
| PROOF-1202 | SECOND-27 | V28 reported beside V27 | `each_planted_expiry…` and 3 | yes | yes |
| LIFE-030 | V27-CLEARING | asks for `clearing_amount`, not `posted` | `v27_requires_the_mark_exactly…` and 1 | yes | yes |
| LIFE-032 | V29-DAYS | compares whole days | `v29_and_v30_compare_the_second…` and 2 | yes | yes |
| PROOF-1199, LIFE-035 | NAMED-AT-1 | V29 named as skipped at version 1 alone | `below_version_4_none_of_v26_to_v30…` and 1 | yes | yes |
| INV-018 | V18-AT-3 | `OPEN` to `EXPIRED` allowed at version 3 | `v18_allows_a_hold_to_end_by_time_at_version_4_only` | yes | yes |
| INV-018 | V18-AT-2 | the same at version 2 | none | **no** | yes |
| INV-018 | V18-AT-1 | the same at version 1 | `v18_allows_the_transitions_of_the_rules…` | yes | yes |
| INV-011 | V11-AT-2 | `EXPIRED` allowed by V11 at version 2 | none | **no** | yes |
| INV-021, LIFE-034 | ALONE-MUTE | V1 to V10, V12, V13, V19, V20 silent for a table alone | `v19_requires_a_minimum…`, `v20_judges…` and 3 | yes | yes |
| INV-021 | ALONE-V19 | V19 silent for a table alone | `v19_requires_a_minimum_that_contains_the_late_fee…` | yes | yes |
| INV-021 | ALONE-LIST | V20 skipped for a table alone | `the_invariants_of_version_4_are_evaluated_wherever…` and 1 | yes | yes |
| PROOF-1198, -185 | LATEST-NO-30 | no V30 against the latest image beside `--previous` | `check_compares_a_run_of_version_4…` | yes | yes |
| PROOF-1198 | PROBE-STALE | `run` keeps the first image as the earlier one | `the_first_commit_of_a_life…` (`proof-kill`) and 1 | yes | yes |
| PROOF-1200 | SKIP-LINE | the line `skipped` leaves out V29 and V30 | `check_and_run_judge_a_run_of_version_4` | yes | yes |
| PROOF-197 | JUDGED-NO-FLOOR | no floor for `image judged` | `the_suite_invariants_holds_at_every_barrier…` | yes | yes |
| PROOF-174 | REFUSE-4 | version 4 refused in `check_image` | 36 tests | yes | yes |
| PROOF-190 | STALE-SLOTS | the slots of the image checked before | `a_kill_run_counts_the_epochs…` and 13 | yes | yes |
| PROOF-190 | LIVE | the table in memory after the last TICK | `the_suite_invariants_holds…` and 3 | yes | yes |
| PROOF-190 | DISK-FLIP | one byte of the committed file turned before the check | `check_and_run_judge_a_run_of_version_4` and 1 | yes | yes |
| PROOF-190 | DISK-FLIP and LIVE | both | none | **no** | yes |
| PROOF-575 | LOWER-KEEP | `--world expiry --rules-version 3` stays at 4 | `generate_and_run_make_a_stream…` and 1 | yes | yes |
| PROOF-1191 | RESET | `--rules-version 4` resets the settings of `expiry` | `the_set_and_the_flags_give_version_4…` | yes | yes |
| PROOF-1191 | PERMILLE-999 | 1,000 refused | the same | yes | yes |
| PROOF-1191 | SWAP | the share sets the term | the same and 1 | yes | yes |
| PROOF-004 | NAME-WORLD | the set `expiry` is named `slice` | the same | yes | yes |
| PROOF-004 | NAME-NO-HOLD | the name does not hash `hold_days` | `the_default_directory_name_of_version_4…` and 1 | yes | yes |
| PROOF-646 | SHARE-UNSEEN | another share is the same stream | `run_with_another_rules_version…` | yes | yes |
| PROOF-1194 | FLAG-FIRST | only the first flag of an approval counts | `the_counts_of_version_4_end_with…` and 1 | yes | yes |
| PROOF-1194 | EXPIRED-UNPOSTED | expired and cleared late is not counted | `a_run_of_version_4_prints_the_figures…` | yes | yes |
| `proof-design.md` §2 | DECISIONS-FLAG | `report decisions` without `AFTER_END` | the same | yes | yes |
| PROOF-1055 | CHARGED-ST | charged without the ledgers | the same and 5 | yes | yes |
| PROOF-1170, STMT-103 | UP-TO-REPEAT | the repeat amount alone | `a_statement_of_version_4_has_the_line_of_version_3` | yes | yes |
| PROOF-585 | DIGEST-DLQ | dead letters not hashed | none | **no** | yes |
| INV-030, -031 | ABS-DUES | V19 and V20 not computed | `a_fault_with_its_sums_moved_along…` and 2 | yes | yes |
| INV-036, -037 | ABS-FEES | V24 and V25 not computed | the same and 4 | yes | yes |
| INV-013 | ABS-V13 | V13 not computed | the same and 1 | yes | yes |
| PROOF-545 | ABS-ORDER | INV-029 not computed | `v17_v18_v23_and_inv_029…` | yes | yes |
| PROOF-1055 | ABS-FEES-LINE | no line `fees` | `a_run_of_version_4_prints_the_figures…` and 7 | yes | yes |
| PROOF-583 | ABS-PAY-LINE | no line `payments` | the same and 8 | yes | yes |
| PROOF-584 | ABS-MIN-LINE | no line `minimums` | the same and 7 | yes | yes |
| PROOF-1052, STMT-063 | ABS-FEE-TEXT | no `late fee` on a statement | the same and 3 | yes | yes |
| PROOF-1053, STMT-064 | ABS-YEAR-TEXT | no `fees this year` | the same and 4 | yes | yes |

## Lines without a red run before the code

Eleven were tried with the behaviour taken away whole (the rows `ABS-…`): PROOF-583, 584, 1052, 1053, 1055, 545 and INV-013, 030, 031, 036, 037. Each turns a test red. These markers rest on more than the author's plant.

## The three weak spots

- **PROOF-190: honestly `[x]`.** The checker has no way to the live table: `RunRecords::check` gets a path and reads it. With one byte of the committed file turned (`DISK-FLIP`) `run --check-invariants` stops with `NC-E-IO`, so the file is read. A program that judges its memory (`LIVE`, the nearest that can be built) is red in the suites over hostile streams, though perhaps only because my copy dates from the last TICK. Over the version 4 streams of the tests both faults together pass, so a test that damages the file under the probe would be worth having.
- **INV-021: honestly `[x]`.** The missing plants exist and are red: `ALONE-LIST`, `ALONE-V19`, `ALONE-MUTE`.
- **The refusal of version 5: PROOF-188 is honestly `[x]`** for versions 1 to 4. No accepted manifest reaches the branch, so no plant at version 5 can exist. `REFUSE-4` shows that the branch does what §8 says (finding 6).

## The correct runs

Release build of `feaac24e`, once each.

| | `expiry` | `hostile-expiry` |
|---|---|---|
| `run --check-invariants` | 71 of 71 epochs, exit 0 | 70 of 70 epochs, exit 0 |
| `check` | V1 to V30 and the four others evaluated, 0 violations, exit 0 | V1 to V30 and INV-029 evaluated, 0 violations, exit 0 |
| `EXPIRED` / `AFTER_END` | 174 / 0 | 223 / 1 |
| dead letters / egress | 0 / 1,044 | 26 / 961 |
| late fees charged | 44,910 cents | 44,996 cents |
| digest | `1ee4b27c60f50b1c…` | `a83e48a471598377…` |

Every figure that the plan's table gives and the output shows is the same. The output has no count of late fees (15 and 16), only their sum, which is the author's.

**The leg log**, read by script against step 0b's: 3,140 names against 3,101. Six are gone: four renamed, and the two that required version 4 to be refused. No other result changed, none failed, 18 are ignored as before. Every one of the 2,988 test functions in the source at the head is in the log.

## Tests before code

- `92da240e` alone: 3 failed, 2 passed (`no_invariant_is_broken…`, `v11_allows…`, `v18_allows…`), for the stated reason.
- `77b4dd99` alone: `the_suite_invariants_evaluates_v1_to_v25…` fails with 0 for `image judged`; the other 17 pass.
- None of the six tests-only commits touches code outside `src/proof/check/tests`.

## Edge audit, 20 lines

| Lines | Does a test pin the one reading? |
|---|---|
| PROOF-575, 577, 1191, 1192, 1193, 646, 004; LIFE-003; WIRE-143 | yes; both commands, either order of the flags, each default given and not given |
| PROOF-1194, 1196, 1170, 1053 | yes; a count of 0, the order, either amount the greater, the turn of the year |
| PROOF-1198, 1199, 1200, 1201, 1202 | yes; 1201 and 1202 compare whole reports |
| PROOF-1197 | not wholly: "evaluates an image" also covers one with an earlier image and one of a well-formed stream (finding 1). The line is true, and its named conditions, barrier and directory, are pinned, so I leave it `[x]` |
| PROOF-585 | the bytes are pinned, but at version 4 only for a run without dead letters (finding 4) |

## Lines to reopen

None. PROOF-1197 is the nearest; it needs the first test above.

## Not verified

- The whole leg and the release settlement test; I read the author's logs and did not run them again.
- `proof-compare`, `proof-matrix`, `proof-evidence`, `proof-sim` and `alloc` with my plants. A survivor above survives the tests I ran, not every test there is.
- The attack suites as commands, `attack mutants`, the ignored tests, the other legs of the gate.
- The order of commits for `47c06157` and `0bbe4e62`; I read their logs only. For the commits before `47c06157` the red run is in the author's log alone.
- `compare` over both runs, and the figures worked out by hand (not worked out again by me).
- The author's 109 plants; I read the script and did not run it.
