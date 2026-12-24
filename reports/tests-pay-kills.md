# Test inspection: kill suites of rules version 2 (lane `proof-suites`, kills)

**What was inspected.** Worktree `~/projects/nanocrick-pay-proof-kills`. The tests were uncommitted when I began; while I read,
they were committed as `334443c` and `cc/card-year-pay` was merged (`061317a`). Everything below is judged on `334443c`/`061317a`.
The commit already applies the ruling on `year` (no fixed-plan case, no reference run) and un-ignores the three tests
that waited for the fixtures. The state the author reported (10 fail, 3 ignored) is therefore out of date.

## Counts
- Lines in scope 7 (620, 621, 622, 623, 664, 665, 701): all have a citing test. 378 is not in this lane's files.
- New tests 13: 9 in `kills/tests.rs` (one is the version-1 pin), 2 in `parent/tests.rs`, 2 in `tests/proof-kill.rs`.
  Existing tests changed: 4.
- My runs: `--lib -- proof::kills proof::parent`: 47 passed, 11 failed, 0 ignored. `--test proof-kill`: 9 passed, 2 failed, 0 ignored.
  Of the 11: 7 on `todo!()`, 4 on assertions. No compile error.
- **BLOCKING 1. Non-blocking 9. Open forks 0** (the two raised are ruled).
- No test starts a run of `year`, or generates it. `year` is a case at `long` only; the only suite runs in the targets are
  `fast`, or `release` with one `--case`. The other uses of `WorldParams::year()` here are parameter comparisons.

## BLOCKING

**B1. PROOF-664, `a_case_over_year_runs_when_every_other_has_ended_and_beside_none_...`.** "When `card-year attack kills` runs the
schedule over ... `year`, it shall run no other case at the same time."
The test hands `run_in_turn` its *own* predicate, `|c| c.stream == "year"`. So it proves that the helper honours a predicate, and
nothing says which cases the suite calls "alone".
- Wrong implementation that passes every test: `run_in_turn(cases, |_| false, ...)` in `kills()`, or `kills()` still on `run_cases`.
- It is also silent in the real long run: the year runs beside up to 418 other cases and the report shows nothing.
- Smallest fix: drop the parameter `alone`; `run_in_turn(cases, run)` decides by the case itself. The test's list already
  holds real `year` cases, so with that change alone it pins the choice. (Or: `alone: bool` in `Demands`, pinned over
  `cases(scale)` by the existing demands test.) The remaining gap is the one call in `kills()`; the code inspector should check it.

## NON-BLOCKING (most important first)

**N1. PROOF-623, last barrier: the test does not show that the *oracle* found the difference.** In
`a_run_of_rules_version_2_equals_the_oracle_until_...`, `change_the_last_barrier` re-seals the image, so its `state_root` no longer
equals the run's own line in `epochs.tsv`. An `equals_oracle` that compares the sinks with the oracle, but for the image only checks
root against epoch line, passes. Fix: assert what the failure says, not only `is_some()`. By `Difference::summary` that is
`slot 1,` for the image; `egress, record 0` and `dead letters, record 0` for the sinks.

**N2. PROOF-623, "whole length".** For egress only byte 0 is changed. Comparing a prefix passes. Add for each sink: the last byte
changed, one record appended, one record removed. The dead-letter case only appends when `dlq.bin` is empty, which is what
a well-formed `payments` should give; I did not look at the file. A *changed* dead letter needs `hostile-payments`.

**N3. PROOF-623, never on a directory that was killed.** `equals_oracle` is tried on a plain run only. A killed directory has epoch
lines of many lives. The first time the comparison meets one is after the year's 100 kills. A cheap rehearsal: a kill run over
`payments` with `keep_killed`, then `equals_oracle`.

**N4. Wiring of `Demands` into `CardYear`.** `CardYear::with` is asserted for `life_limit` only. Add
`with(.., keep_killed: true).keeps_killed()`, the default `false`, and the same for `oracle`. Forgetting `keep_killed` is loud, but only
after the year has run (nothing left to compare); forgetting `oracle` is caught at `fast` by the floor of "reference equals the oracle".

**N5. The full suite's floor for the new check.** `a_finished_schedule_over_year_that_was_not_compared_...` runs with
`single_case: true` only. `floors_reached` fails an assertion that has neither a row in `FLOORS` nor a floor of its own, so a `tally`
that enters "killed run equals the oracle" without a floor makes every full `long` run red after hours. Repeat the four
lines with `single_case: false`.

**N6. The year's seed is pinned nowhere.** The tests pin 516 (`payments`) and 616 (`hostile-payments`) through case ids, and 100 kills for
`year`, but not 716. The planned command names `year-seed-716`. Assert the whole id.

**N7. No version-2 floor on where kills land (gap in the attack; no line asks for one).** `judge` sums over all streams, and the
version-1 streams reach every sum alone (my `fast` run: all reached with 8 cases). So nothing requires, over a version-2 stream:
a kill inside a commit; a `dlq` kill above a committed dead-letter offset; or a kill after a PAYMENT was accepted and before it was
credited. The version-2 tests require only that all planned kills land (25, 2). Design §13.2 admits a neighbouring gap ("A kill
right after the commit of an image that holds an uncredited payment"), but not this one. Smallest remedy: a note line in
the report counting `source`/`egress`/`tick` kills between a payment and the next settlement step, or a sentence in §13.2.

**N8. `a_seeded_kill_run_over_the_set_payments_ends_with_the_digest_of_a_plain_run` passes already.** Right for what it is (the
harness is stream-agnostic and the version-2 pipeline is merged), but it is no evidence for any line of this lane. It cites
094, 108, 110, 111 only, which is honest.

**N9. Documents behind the ruling.** Still to be reworded to except `year`: `proof-specs.md` PROOF-459 and PROOF-700, and
`proof-design.md` §5.5, "For one run over each stream" and "one run of explicit plans over each of its streams".

## The ruling on `year`: what changed with it (all done in `334443c`)
| Test | Literal before | Now |
|---|---|---|
| `every_stream_of_every_scale_gets_one_run_of_explicit_plans_...` | 1 for each stream | 1, and 0 for `year` |
| `a_larger_scale_runs_every_case_...` | long `4*101 + 2 + 2*6 + 2` = 420 | `... + 1` = 419 |
| `the_schedule_over_year_alone_keeps_...` (renamed) | `keep_killed: year && !fixed` | `keep_killed: year`; the list of `year` demands is exactly one, `oracle: false` |
| `a_case_over_year_runs_...` | third year case `Survivor0` | a seeded one, 41 |
| `a_finished_schedule_over_year_...` | `find` skipped `Survivor0` | plain `find` |

No `year-survivor-0` is left in a test.

## Version 1 (checks 9 and 10)
- `the_cases_over_streams_of_rules_version_1_keep_...` holds typed first seeds 15, 116, 216, 316, 416, the counts 3/20/100, the
  fixed-plan case of each stream, and the order. It **passes today against the unchanged `cases()`**, so its literals are version 1's
  own. Dropping, re-seeding or reordering a version-1 case fails it. Kills: 25 and 300 in `each_scale_runs_...`.
- The filter `VERSION_2` hides three names from two tests; nothing is lost. `each_scale_adds_...` states the full table of
  those three at each scale (empty ones included), a fourth name still fails "and no other stream", and the totals 10/96/419 close it.
- `the_suite_kills_passes_at_scale_fast_...`: 8 + 2 cases and 154 + 27 kills. Smallest change. Its version-1 half still passes
  (8 cases, 154 landed in my run).
- All four changes to existing tests are the smallest that keep what was tested. The dispatch or the ruling covers each.

## PROOF-623, wrong implementations tried on paper
| Wrong implementation | Caught by |
|---|---|
| Compares after the removal | `the_kept_run_...`: the closure reads `egress.bin` in the directory it is given |
| Removes although it differs, failed or errored | same test, three cases |
| Skips when the run failed another check | same test, `compared-failed` |
| Skips altogether | `a_finished_schedule_...`: a year without the check does not pass, as a single case |
| Lengths only | first byte of egress flipped |
| The run's own `digest.txt` | the test's directory has none (`run_directory` writes no such file) |
| A version-1 oracle | the first equality, over `payments` |
| Oracle against itself | the sink changes |
| Root of the image against the run's own epoch line | **not caught, N1** |
| Prefix of a sink | **not caught, N2** |

## PROOF-665 and 701
- 665: the demands test pins 3,600 s for `year` and `None` for every other case at each scale; `a_life_limit_...` pins that the demand
  replaces the scale's limit, and that without one the old limit stays. Both can fail. The call that joins them is not tested,
  but it also carries `keep_killed`, whose loss is loud.
- 701: the test walks every seeded case of every scale without a filter. `payments` on seed 15 (or any of 15..=114, 116..=215,
  216..=315, 316..=415, 416) fails at `long`; the smaller scales are subsets by PROOF-457. It passes today since nothing new is there.

## Recomputed and found right
Case totals 10, 96, 419; suite totals 10 cases and 181 kills; 26 lines `--kill-at` for 25 kills and a finish; ranges 516..=520,
616..=620, 716 disjoint from version 1; 39 other cases in the pool test; slot 1 is byte 64.

## House rules
No floats, hash maps or brand names. The pool test sleeps 5 ms a case and needs two cases to overlap once among 39: safe in practice.
Scratch is under `target/`, under fixed names, so two runs of one target in one worktree at once would collide.

## Not checked
The generated `payments` stream itself; whether the new seeds reach anything in particular; the mutants and engine attacks of the
lane; any run at `release` or `long`. The wrong implementations were reasoned from the code, not built.
