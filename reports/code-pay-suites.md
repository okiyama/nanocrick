**Counts.** Lines in scope 35: 30 as written, 0 differ, 0 not found, 5 not judged (PROOF-597 to 601, the oracle's own
interface, whose source is forbidden to me). BLOCKING 0, NON-BLOCKING 7, FORK 1. Shown 4, by reading 3, suspected 0.

Part `pay-suites`, commit `686d8e6`. Copy: `~/projects/card-year-run/scratch/code-pay-suites` (`plants.diff` there holds every
change I made; the switches are the environment variables `CY_PLANT` and `CY_M`). Plants ran in debug builds, the
unmodified suites in the one release build.

## The questions of the dispatch

**Baseline.** `attack kills --scale fast`: 12 cases, 184 of 184 kills landed, passed. `--scale release` (once): 98 cases,
passed. Not run: `long`, the year, `attack mutants`, `attack external`.

**PROOF-725, the plant (a restart zeroes LEDGER bytes 32..38 of every restored slot).** `P2-uncredited` FAILS, on three checks:
digest against the reference, the `epoch` lines from 26 on, and the oracle ("epoch 61, slot 1, open_to_buy: required
22500, found 20000"). No other kill case fails: the 11 others of `fast` pass, and so do `payments-seed-516` to `520` and
`hostile-payments-seed-617` to `620` of `release`. My log of restores shows why: `P2-uncredited` at epoch 25 is the only
restore in any of these cases that finds a window other than 0. So the state is under the kill harness, by this one case
alone. (My first form of the plant also dropped the leaf cache at every restore and failed two version-1 cases for that
reason; the result above is from the form that touches nothing when no window is lost.)

- *Is the kill after the commit of that image?* Yes. Survivor 25 is predicted from the plan and the evidence and then read
  from disk; commit 26 cannot have begun.
- *Before the settlement step that credits it?* On disk yes, in memory no: see N1.
- *How does the case know that the image holds the payment?* Not from the run. A unit test ties epoch 25 to the values §9.3
  states for P2, and `attack oracle --case P2` holds pipeline and oracle to those values, each by itself. I read the image
  of epoch 25 with a script of my own: `payments_window` 2,500, `payment_next` 1, `cycle_payments` 0, `past_due` 1.

**PROOF-623, wrong versions.** "Unit" is `proof::kills::tests` and `proof::parent::tests`, 62 tests; "suite" is
`attack kills --scale fast --case P2-uncredited`.

| Wrong version | Unit | Suite |
|---|---|---|
| Compare after the removal | 2 fail | fails |
| Compare only lengths | 2 fail | passes, as it must: the outputs are right |
| Skip when the run passed | 2 fail | fails, "checked 0 times, not 1" |
| Version-1 oracle | 2 fail | fails |
| Comparison never called in `one()` | **all pass** | fails, "checked 0 times, not 1" |
| `kills()` runs `year` in the pool | **all pass** | cannot show it, no `year` there: see N2 |

The path from the schedule to the verdict holds: `drive` keeps `killed/`, `compare_and_remove` compares and then removes,
`tally` demands one comparison by the case's id, also for a single case. An unreadable or lost last image fails, and an
error of the comparison is a failed case. The directory of many lives is covered by the rehearsal over `payments`, which
changes both ends of the sink and one slot.

**PROOF-664, 665.** "Alone" is `case.stream == "year"` in `run_in_turn` (`kills.rs`): the others run on the pool, then `year` on
the calling thread. The limit of 3,600 s comes from `demands()` for `year` only and holds for the reference life too.

**Version 1.** Ids, seeds, kill counts, order and floors are unchanged by merge `31f8598`. In the `fast` run version 1 alone
(total minus the version-2 notes) reaches every sum that `judge` demands. Seed ranges are disjoint (15.., 116.., 216.., 316..,
416, 516.., 616.., 716).

**PROOF-724.** The notes count what they say. At `fast`, version 2 has 0 `dlq` kills and 0 `restore` kills as `after`; at
`release` 2 and 5. The line asks only for the print.

**Payment cases.** Each payment case runs `card-year run` on files with `--check-invariants --keep-images all`, is compared with
the oracle at every barrier the oracle has, and pipeline and oracle are each held to the table. An empty barrier list, a
missing table or a run that ends wrongly fails it. All 22 cases in the code state what §9.3 states. P2, P6 and P9 worked out
by hand from rules §6 agree with §9.3 and with the kept images (P6 at 2 February: statement 1 `payments` 2,500,
`new_balance` 27,500, `minimum_due` 2,500, `PAST_DUE`, `cycle_payments` 0; P9: `posted_balance` -10,000, `minimum_due` 0, no
mark at epoch 56).

**N13.** Both cases pass. Compared byte by byte, the moved image differs from the original in `epoch_id`, the ingress offset
(803 to 814) and the header CRC, and nowhere else. Record 813 and record 814 share sequence and time: the `AUTH_DECIDE` and
its `AUTH_RECORD`, so 814 is directly after the decision. The raw half requires success, a start at that offset, the record
once in the undisturbed egress and 0 times in the attacked one. The guarded half requires exit 65, the code by name, and a
snapshot of all files unchanged. B-012 states the same numbers.

**Mutants** (`cc/pay-proof-evidence` at `8bbba11`, read and not run). 24 entries for the 24 rows. Each fragment occurs exactly
once in that branch's source, none is a no-op, and each names the case of its row. By hand, each named case fails for the
row's reason. The silent test of `M-PAY-CREDIT-AFTER-CLOSE` requires V1 to V23 evaluated from epoch 33 on.

## NON-BLOCKING

- **N1 (shown), PROOF-725, `kills.rs`, `uncredited_plans`.** With the default batch of 4,096 the kill lands on the return of the next
  TICK (`life-0.tsv`: `phase after`, `call on_tick`, in 3 of 3 runs), so the life has already credited the payment in memory
  when it dies. Nothing of that is durable, and the restart does begin from the uncredited image. With `b1/r1` the same plan
  dies on `pull`, directly after the commit, with the same digest. Fix: batch 1 in that plan's topology.
- **N2 (shown), PROOF-664.** No test fails when `kills()` calls `run_cases` in place of `run_in_turn`: the 62 unit tests pass, and
  no test runs `kills()` with a `year` case. The function is tested, its use is not. Fix: let `kills()` take the runner of a
  case as an argument (or split off the loop) and run the existing test through it.
- **N3 (shown), PROOF-616 (and 650), `compare/payments.rs`, `CardYear::pipeline` and `EdgeCase::judge`.** `pipeline` leaves out an
  image it cannot read, and the cases `golden-versions`, `P0-versions` and `P1-and-P2` discard `ran.comparison`. With every
  table left out all three still pass, having compared the pipeline's sinks and no slot. Not blocking, because in a whole
  run the payment cases and `calendar` then fail, and a test asserts 61 tables for P0. The rejected cases pass their slot
  check in the same way, but their comparison with the oracle still judges every barrier. Fix: an unreadable image is an
  error in `pipeline`, and these cases judge `disagreement` too.
- **N4 (shown), PROOF-611, `CardYear::stopped`.** Nothing shows that the second run resumed: with `--fresh` on it, P2 passes. A test
  asserts that the flag is absent, and the kill suites check resume offsets. Fix: require that the run began at the offset
  of epoch 25.
- **N5 (read), design §13.2.** The row "A kill right after the commit of an image that holds an uncredited payment ... no kill is
  aimed at one" is false since PROOF-725. §5.5 does not mention the case.
- **N6 (read), `scale.rs`, `FLOORS`.** The floors of `kills` are half of what version 1 alone evaluated. Version-2 cases now add to
  the same counts (at `fast` 161 evaluated, floor 72), so they guard version 1 less than before. Fix: measure them again.
- **N7 (read), design §11.2.** No mutant loses `payments_window` at a restart, and only one kill case sees that defect. My plant is
  such a mutant (`plants.diff`, `savepoint.rs`); its test would be
  `a_run_killed_right_after_the_commit_of_an_uncredited_payment_resumes_from_that_image_and_equals_the_oracle`.

## FORK

- **The ruling "no reference run" over `year`** against PROOF-105 ("when a kill run starts, it shall run the stream once
  uninterrupted"). (a) No uninterrupted life at all; (b) none that is compared with the oracle. The code took (b): `drive`
  runs `reference/` over the whole year first, draws the plans from it and compares digests with it. The rewording of
  PROOF-459 and 700 should say which.

## Where I looked

Hardest: `kills.rs`, `parent.rs`, `compare_cmd.rs`, `compare.rs`, and the restore under the plant. Not checked: the schedule over
`year` itself; PROOF-597 to 601; `calendar`'s month table beyond reading; the 19 other payment cases by hand (I compared
their coded values with §9.3, not with the rules); any mutant by running it.
