# Inspection of the tests of lane `attacks-v2` (`cc/m-attacks-v2`, documents `ac8df80`, tests `54cdedb`)

Counts: **2 BLOCKING, 6 NON-BLOCKING, 2 FORKS.** No test was found that asserts something its line does not say. Both blocking findings are missing cases, each a few lines. No compile error.
The seven blocking findings of the first inspection: 7 of 7 closed in the documents.
`P-nnn` is `NC-GYM-CARD-PROOF-nnn`. "Judge" is the code in `cases.rs` that is still to be written.

## BLOCKING

**B1. P-1129 and P-1130, "fewer than 3 resume points": no test can fail when this clause is left out.**
Over a stream of more than 10 epochs the clause is hidden: a counted first epoch needs a compared resume point, so 3 first epochs imply 3 resume points. It matters only over `dense`, and no test drives a `dense` run that is short of resume points alone. `first_epochs_are_waited_for...` uses `Commits(0)`, which restores, so its `dense` half has 9 resume points.
Wrong implementation that passes: a loop that waits for headers and first epochs only. A `dense` run whose kills all come before the restore then ends with one resume point (the finishing life), passes, and leaves its shortage to the floor of P-919, by chance.
Fix: `run(&[Commits(1), BeforeRestore x 9], Fault::None)`: 10 headers, 0 resume points before the finishing life, so 3 waiting kills. The same steps with `NeverCommits` do not help P-1130 here, because those lives restore; it needs a fault whose waiting kills end before the `life` line, and must name `RESUME_POINT`.

**B2. P-920, P-921, P-922, P-923, P-1133: the clauses on the DLQ, and for P-921 also egress, have no test that can fail.**
`a_bare_run_on_payments_that_is_wrong_in_one_fact...` changes egress in four cases and the DLQ in none; for `n13-repeat` it changes neither sink. The lines say "both sinks", "the egress, DLQ and slots", "exactly the records in egress and in the DLQ". The DLQ of these streams is empty (design §9.3: "None has a dead letter"), so a judge that never opens it passes every test.
Wrong implementation that passes: P-921 judged by the first record and the slots alone; the other four by egress and the slots.
Fix: a change that appends one record to `dlq.bin`, for all five cases, and `egress_less` for `n13-repeat`. The table of §14.1 then needs those rows too.

## Would the engine tamper tests catch a defect, or could a stub pass?

By reading, a stub cannot pass. `holds(...)` requires each assertion to hold on the untouched run, and `fails(...)` requires the same assertion to fail on the same run with one fact changed. So "always fails", "always holds" and "a fixed difference" each break one of the two. No tamper has run yet: all stop at `todo!()` in `cases.rs:123`.

- For `n1-payment` a judge that compares whole tables is caught too. The stream identity includes the label of the edit, the run tag comes from the identity, and the tamper's label is `undisturbed`. That protection is an accident: see N1.
- Limit: `fails` asks only for `!holds` and a detail that is not empty. It does not ask that the detail names the changed fact, so a tamper that trips another part of the same assertion would count as caught.
- All rows of §14.1 have a test. The rows for the guard, the oracle and `n2-payment` are in the widened loops over `HALVES`, `REFUSALS` and N2.

## The changed existing tests: is what they held at version 1 kept?

| Change | Kept? |
|---|---|
| `HALVES` 25 to 31, `REFUSALS` 11 to 16, assertions 49 to 54, cases 32 to 38 | Yes. Rows are added, none altered; counts of shared assertions rise by the new cases |
| `the_attacks_start_from_short...` skips `ON_PAYMENTS` | Yes. All old ids are still looped over; the new ones have the fixture check in `both_halves_of_every_attack_on_payments...` |
| `both_halves_of_every_attack_find_the_directory...` skips `ON_PAYMENTS` | Yes, for the same reason; the new test has an arm for each of the six and panics on an unknown id |
| Run list of 4 to `ALL` (15) | Yes. The first four ids, their order and distinct seeds are still asserted. Stream and run number are now held through the id only |
| Passed and failed cases 3/1 to 14/1, 0/4 to 0/15; kills (40, 40) to (100, 100) | Yes. 10 runs with 10 planned kills; the kills of restore runs and waiting kills must stay out of this count |
| `a_run_whose_kills_all_landed_before_the_first_commit_fails`: `Fault::None` to `NeverCommits` | Yes. With `None` a waiting kill would now commit. It still requires exactly `PAST_FIRST_COMMIT` to fail (F1) |
| `IDS` 6 to 12 epochs, `FEW` = 6 | Yes. The old tests still run over 6 |

## The seven blocking findings of the first inspection

- **B1** (nothing shown able to fail): closed. P-1134, the table of §14.1, and a test for each row.
- **B2** (916 against 362): closed. 362 and 366 are limited to runs "with 10 planned kills"; 367 speaks of "the last kill"; tested.
- **B3** (922 against 497): closed. 497 now says "amounts of authorizations and clearings" and "egress or a DLQ".
- **B4** (halving without a line): closed. P-1131, with an exact test of the sequence 0, 0, 0, 1, 2, 0, 0, 3, 4.
- **B5** (which checks count): closed. 919, 1127 and 1128 say "with 10 planned kills"; the test puts 1,000 checks into the restore runs and still requires failure.
- **B6** (floor depends on speed): closed in the design by waiting kills (P-1129, P-1130); the test gap is B1 above.
- **B7** (stream and image not named): closed. 920 to 923 and 1133 name case, stream and epoch; 924 lists the cases.

## NON-BLOCKING

- **N1. P-922, ledgers and statements.** Add a tamper that keeps the run's own WORLD slot and takes only ledgers and statements from the second stream. That holds the judge to the slots the line names, whatever the label is. The neighbouring test of P-497 already warns of this ("The run tag alone makes the state differ").
- **N2. P-1132 is half tested.** The test checks `Derivation::Edited` and the count of payments. It does not check that the base is the empty stream (`base_ingress_sha256` of no bytes), nor any other count. A manifest with every other count at 0 passes this test.
- **N3. P-1125 and P-1126: a mirror passes.** If `due` is raised at the same place as the check, `due` always equals `evaluated`. For resume points `LateWithoutLifeLine` catches that; for headers and first epochs nothing does. The scripted lives cannot show it, so this is for the review of the code: `due` must come from the endings, the images and `epochs.tsv` (design §5.7, "apart from the checks it made").
- **N4. P-919, 1127, 1128, 1134 "names".** The test reads the count under `of_version(...)` and that the report did not pass. It does not require the name in the failure text. Add `below.render().contains(&name)`.
- **N5. P-1129 over real processes.** The scripted life writes an epoch line of its own and no `life` line. An implementation that waits for the new `life` line first would never kill it, and the test would fail after 60 s. Let the script write the `life` line, as the program does.
- **N6. Amount of the further payment of `n8-payment`.** The test pins 2,500; the design gives only its number and window. Put the amount into the row.

## FORKS

- **F1. A run with no commit after 100 draws.** P-366 and P-1130 both apply. (a) Only `PAST_FIRST_COMMIT` fails, which the changed test requires and "ends at its first failed check" supports; (b) both fail, and the run is named under `OFTEN_ENOUGH` as well.
- **F2. P-1131, "drawn below the duration ..., halved".** (a) The bound is halved and the draw is taken modulo the smaller bound, which the test requires; (b) the draw is taken over the whole bound and the delay halved. Both satisfy the line; the delays differ.

## How the tests fail now

- `proof-attacks`, full target: cut off by my limit of 100 s, so there is **no complete result**. 17 tests had failed by then. Filter `payment`: 2 passed, 12 failed, all 12 on `todo!()`.
- The two that pass are `the_payment_of_p1_stands_before_the_tick...` (a fact about the finished `payment_cases`) and `the_suite_has_38_cases...` (the constant table of cases, which is already complete).
- `proof-evidence external`: 28 passed, 24 failed, 1 ignored (`the_suite_passes_over_real_processes`, "run by hand"). The failures are on `todo!()` or on an assertion of the new behaviour.
- `a_run_whose_kills_all_landed_before_the_first_commit_fails` passes now, because no waiting kill exists yet. It is an old behaviour with a new script, so that is right.
- My first run wrote to a log name that another agent also used. I discarded it and ran again into a file of my own.

## Recomputed and found right

- Floors: 3 x 4 = 12, 3 x 6 = 18, 5 x 4 = 20, 5 x 6 = 30, 3 x 2 = 6, 3 x 6 = 18; sums 30, 50, 24.
- By hand through the script: the halving sequence; 10 + 5 draws for ten early kills; 5 waits, 4 landed and 1 clearing after a finished life; 10 + 90 draws with `NeverCommits`; 100 draws in both forms of the restore run that never succeeds.
- `n1-payment`: the second stream alone credits 1,000 + 500 = 1,500, as the test says.
- `n4-payment`: the trimmed ingress has no payment, and its manifest is written again as in N4(b), so the count of 0 is consistent with P-1132.

## Where I looked hardest, and what I did not check

Hardest: the tamper table, `prepared_on_payments`, and the scripted runs of `external`, against `drive` as it is now.
Not checked: the slot numbers 3, 4 and 6 only against the constants and comments of the payment cases; whether `hostile-payments` has a dead-lettered PAYMENT in the committed part of its DLQ; how long the new real-process test (`calendar-1`, `payments-restore`) takes; the end of the full `proof-attacks` target.
