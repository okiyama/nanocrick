# Inspection of lane kills-v2 (B): failing tests

**Counts:** 21 requirement lines (`700`, `900` to `914`, `1100` to `1104`). 3 BLOCKING, 9 NON-BLOCKING, 3 FORKS. No compile error.
Unit tests `proof::kills`: 44 run, 21 fail (15 on `todo!()`, 6 on an assertion of the missing behaviour), 23 pass, 0 ignored.
`the_suite_kills_passes…` fails on 12 cases instead of 18, which is right.

**The branch moved while I read.** The dispatch names tests `77f6431`; commit `85d4774` landed on top (ruling 1, in design, specs and one
test). Everything below is judged at `85d4774`. I ran the unit tests at both states, with the same 21 failures; the `proof-kill` test ran once,
around the time of that commit, which does not touch what it exercises.

## BLOCKING

**T1. The failure of "every aimed kill landed" may be dropped.** (`906`, `1100`, `914`, row 2 of the table)
`an_aimed_run_without_one_of_its_kills_…` calls `all_landed` and looks at its return value. The only other use of `ALL_LANDED` is the sound
run in `a_finished_aimed_run_…`, which wants evaluated 1, failed 0. *Wrong implementation that passes:* `hold` calls `all_landed`, pushes
`(ALL_LANDED, 1, 0)` and ignores `failure`. The lines say "shall fail the case and name the epoch and what is missing"; `914` says "require
that the suite fails and that a failure names the check of the row".
*Smallest fix:* in `a_finished_aimed_run_…`, call `judged_run` with a clone whose `lives` lack one commit call, and with one whose restore
`after` has `calls: Some(18)`. Require not passed, the directory kept, and a failure that contains `ALL_LANDED`.

**T2. Nothing shows that the suite counts, judges and prints the floors, or names the references.** (`900`, `903`, `912`, `914` row 1)
`floors::judge`, `Landings::add` and `note_references` are called only by their own unit tests. `the_suite_kills_passes…` checks `passed()`, the
cases, the kills landed and the table `FLOORS`. *Wrong implementation that passes:* `kills()` calls none of the three. A version-2 run with
every kill in `commit` then passes the real suite, the very defect of row 1.
*Smallest fix:* in `the_suite_kills_passes…`, require in `report.notes` the twelve lines `rules version V, phase P: N landed, floor F`, the
line `reference compared with the oracle over: …` with its seven streams, and in `report.assertions` the twelve names of `floors::name`.

**T3. Any positive number passes as "measured".** (`901`; this is B2 of report A, open again in the tests)
`a_floor_is_half_of_the_measured_number_…` requires `MEASURED > 0`, growth with the scale, and `floor = max(1, MEASURED / 2)`. *Wrong
implementation that passes:* 1 in all 36 cells. Every floor is then 1, and a phase can lose all kills but one.
*Smallest fix:* with the lines of T2, require at `fast` `F == max(1, N / 2)` for each of the twelve pairs. `N` is a function of the constant seeds, so
this is exact. For `release` and `long` no test at `fast` can do it; the same assertion belongs wherever those scales are run.

## The four blocking findings of report A

- **B1** (no defective subjects): closed in the documents by `914` and the table. In the tests rows 3 to 8 are real, row 2 is not (T1), row 1 only for the helper (T2).
- **B2** (value of a floor): closed in the documents (`901`), not in the tests (T3).
- **B3** (`909` compares and does not fail): closed. The line says "shall fail the case", and the damaged egress and slot must fail by name.
- **B4** (call numbers): closed. §5.3 now excepts the plans aimed at a payment, and the Decisions row agrees.

## The table of defective subjects, row by row

| Row | Would the planted subject be caught by the named check? |
|---|---|
| Floor | By `floors::judge`, yes: five failures, each with version and phase. By the suite, not shown (T2) |
| Every aimed kill landed | By `all_landed`, yes, for each of the 62 or 61 kills left out. By the case, not shown (T1) |
| Payment values | Yes, end to end through `kills()`. The life that installs `g + 1` finds 2,500 in `payments_window` of `g` and makes it 5,000 or 0; `cycle_payments` is then 5,000 or 0, not 2,500, in the image it leaves. In the commit of `g` it finds 0 and changes nothing, so the check fails exactly once, as the test asks. The root check fails beside it, so this also holds the "also when another check has failed" of `907` |
| Statement at the end | Yes, through `hold` and `tally`: `payments` 5,000 and 0 |
| Killed run equals the oracle | Yes: one egress byte, one field of slot 6 in a sealed image. The DLQ is not tried (N3) |
| Every barrier | Yes: root, three offsets, no line, wrong second line, all at epoch 40 of 61. The second line follows a right one, so a reader of first lines only is caught |
| Reference over `year` | Yes, by the kill run under the demands of `year`; no life is started |
| Reference was compared | By `hold`, yes, for three cases. That `one` calls `hold` for a case that keeps no `killed/` is not shown (N1) |

**Could a check that never looks at a payment field pass the whole set?** Not for the values or the statement. Each of the five LEDGER fields is
changed alone in both aimed epochs of all three cases and must be named, as must `payments`, `new_balance` and `flags`; a comparison of roots,
headers or whole slots without names fails. The end-to-end test shows that the values check is wired to the run. The gaps are the other
rows: T1 and T2.

## The two rulings

**1. "Reached END_OF_STREAM" = exit code 0 and an `epoch` line for the last barrier. The tests hold it.** `85d4774` tests all sides: both signs
with another check failed (compared); another exit code with the line there; exit 0 without the line (neither compared, both fail by the names of the checks not made).
`KillRun` has no exit code; `summary` stands for it, and `finish` fills that only after exit 0. See fork F1.

**2. The constants of `long` computed from the plans. The tests can hold it, since they cannot tell; the premise is only partly true.**
- The draws are deterministic, but the plans are not a function of the draws alone. `predicted_survivor` takes the evidence: whether a drawn index of a commit falls
  before or after the header write, or past the end, depends on the number of slot writes, so on which pages were dirty (§5.3: "a call's number does not tell its name").
  The survivor then sets the target epoch of every later kill. A computation needs a model of the dirty runs of each commit, or it is an estimate for all six phases, not
  only for `commit`.
- `901` says "the number of kills … that landed there at that scale when the suite was measured", and §5.5 "half of the kills that landed there when the suite
  was measured". A computed number contradicts both. Reword them, and mark the computed cells in the module, or measure `long`.

## NON-BLOCKING

- **N1.** `913`: `one` calls `compare_and_remove` today only under `if demands.keep_killed`. If `hold` takes that place, a `survivor-0` case never has its owed reference
  comparison judged; in a full run the floor of `reference equals the oracle` catches it, under `--case` nothing does. Put the check in `tally`, or test that path.
- **N2.** `all_landed` gets no stream, and the sound lives of the test use positions 606 and 608 for all three cases (P1 has 607, P21 has 235). So it cannot notice a TICK or pull kill at a wrong
  position. Check 1 of §5.5 does, against the plan, and the plans test fixes the plan.
- **N3.** `909` "a sink": only egress is damaged. P2 has no dead letter; one appended DLQ record would do.
- **N4.** `911`: the test reads `roots.rs` for crate names. A call through a wrapper in another module (`super::super::image::…`) passes. The literal of `1102` limits the harm:
  a wrong hash fails, a borrowed right one does not. Forbid `image::` as well.
- **N5.** Credits test: `f.contains("0")` for the life that never credits is true of almost any text (`2500`). Ask for `found 0`, or drop it; `cycle_payments` carries the test.
- **N6.** `Demands` and `KillRunSpec` are written out in full in the tests, and `kill_run_with` has two arguments. A new field for the values read after each kill breaks the
  compilation of the tests. The implementer needs another entry point; `Finished::new` allows for a run without that check.
- **N7.** `Finished::new` enters `(VALUES, 49, 0)` when the run has none. The real 49 is therefore held only by the three aimed cases inside `the_suite_kills_passes…`.
- **N8.** The credits test runs four kill runs of up to 60 lives at once, each life limited to 60 seconds. On a loaded machine it can fail by a timeout.
- **N9.** `the_process_of_a_life_that_may_credit_a_payment_wrongly` passes today. It is the helper process and says so.

## FORKS

- **F1. Exit 0 without a `life` line.** (a) Reached, by the words of `908` to `910`. (b) Not reached, since `finish` then leaves no `summary`. The case fails either way; only the extra checks differ. No test tries it.
- **F2. "Name the first that is missing or different" (`1100`).** (a) Name the kill in the order of the list. (b) Name the epoch and the call, as `906`. The test asks for (b) for commit and restore calls and
  for no name when the torn write, a TICK or the pull is missing.
- **F3. `914` "the code of `card-year attack kills`".** (a) The function that makes the check. (b) The suite down to its verdict. The tests take (a) for rows 1, 2 and 8. T1 and T2 rest on (b), because the line goes on "require that the suite fails".

## Recomputed and right

- The root of 2,500 slots, with Python's `hashlib` from the text of `NC-CORE-STATE-012` and `013`: `7125356d…4fddc`. Padding the last chunk gives another value, so the literal also catches that error.
- Positions of the aimed plans from the construction of the streams: P1 607, 608, 609; P2 606, 608, 609; P21 no TICK, 235, 236.
- 62, 62 and 61 kills; 49 looks (1 + 18 + 1 + 10 + 1 + 18) in each case. Byte 224 is the middle of slot 3 (bytes 192 to 255).
- The values of all six image rows and of statement 1 in slot 6, from `rules-design.md` §6.4, §6.5 and §10.2.
- Case counts 18, 104 and 427, and 18 passed cases at `fast`. Kills at `fast`: 391, given 18 intervals with dead letters.
- The columns of `epochs.tsv` that the damage edits, and the call names `header`, `write_at` and `sync_header` against the probe.

## Where I looked hardest, and what I did not check

Hardest: which failure can be dropped between a helper and the verdict, the planted life of the credits test, and ruling 2. Not checked: that `hostile-payments` has 18
intervals with dead letters (I may run nothing else; the suite test will show it); that the damaged runs behave as described, since they stop on `todo!()` before that point; the run time of the
finished suite; documents outside §5.3 to §5.5 and §9.3.
