# Inspection of lane kills-v2 (C): code, head 71830db

**Counts:** 21 lines (`700`, `900` to `914`, `1100` to `1104`): 21 as written, 0 differ, 0 not found (`700`, `910` and `913` over `year` by reading
and by the rehearsal over `payments` only; `long` was not run). 0 BLOCKING, 3 NON-BLOCKING, 0 FORK. Shown: 1 (N1). Suspected: 0.

## BLOCKING

None found.

## The claim

- **391 kills at `fast`: holds.** `cargo test --test proof-kill`: 12 passed. The suite test there asserts 391 landed.
- **2,472 kills at `release`: holds.** `card-year attack kills --scale release`, optimised build of 71830db: 104 cases passed, 2,472 planned, 2,472 landed,
  exit 0. All twelve counts by version and phase equal the `release` cells of `MEASURED`, and each floor is half of its count.
- **"All judged against the oracle": too strong.** Compared directly with the oracle are the killed runs of the three aimed cases and `P2-uncredited`,
  186 kills at each scale, and one `reference/` for each stream (6 at `fast`, 9 at `release`). The other kills (205 at `fast`, 2,286 at `release`) are judged
  against the `reference/` of their own run, which the same binary wrote. For a seeded run that reference is not itself compared. This is what the
  design says (§5.5) and no defect; the claim should be worded so.

## The three blocking findings of report B

- **T1 closed.** `a_finished_aimed_run_…` removes a commit call and changes the `after` count, and requires the failure by name. Plant S2 fails it.
- **T2 closed.** `the_suite_kills_passes…` requires the twelve lines, the twelve checks and the line of references. Plant S1 fails it.
- **T3 closed at `fast`.** The same test requires each floor to be half of the printed count. For `release`, see N1.

## Plants

Engine (in the pipeline itself, active only after a resume; suite at `fast`): all four caught.

| Plant | Result |
|---|---|
| E1 first payment credited twice | Caught. All three aimed cases name `cycle_payments` 5000; `P2-uncredited` and both `hostile-payments` runs with drawn or dead-letter kills fail too |
| E2 due mark never set after a resume | Caught. `P2-aimed` names `past_due` at epoch 25 |
| E3 window not cleared after the credit | Caught |
| E4 `payment_next` not advanced | Caught |

Suite code:

| Plant | Result |
|---|---|
| S1 `floors::judge` not called | Caught |
| S2 failure of "every aimed kill landed" dropped | Caught |
| S5 the look at the payment never installed | Caught, by two tests |
| S6 final digest not compared | Caught, by the toy pipeline in `parent/tests.rs` |
| S7 killed run against the oracle always passes | Caught, by three tests |
| S9 a pull, TICK or DLQ kill that lands later than aimed is accepted | Caught, by `a_kill_has_landed_only_when_…` |
| S11 `release` cells of `MEASURED` replaced by those of `fast` | **Survived** (N1) |

## NON-BLOCKING

- **N1 (shown). No test holds the `release` numbers of `MEASURED`** (`901`; `kills/floors.rs`). With S11 the suite test and all 44 tests of `proof::kills` pass, and
  the floor for version 1 `commit` falls from 259 to 19. The numbers in place are right today. *Smallest fix:* where `release` is run, require
  each floor to be half of the printed count, as the test at `fast` does.
- **N2. The 21 lines still carry `[ ]`** in `proof-specs.md`, though the code is there. Mark them when the lane lands.
- **N3. The floors come from one run of the suite.** They are regression floors, as the design says: they notice a loss of half the kills in a place, not
  that a place was thin from the start. At `fast`, version 2 has 3 kills in `egress` and 3 in `tick`, with a floor of 1 each. The report prints it.

## Where I looked hardest, and what I did not check

Hardest: the path from each check to the verdict in `hold`, `tally` and `drive`, and what a kill needs in order to count as landed. The position of a TICK
or pull kill is held by `check_landed` and not by `all_landed`; its comment says so.
Not checked: scale `long`, so no kill over `year` was made, and the `long` floors in `scale.rs`, which are computed; tables of more than one page under aimed
kills (the design states that limit). Plants for "references not named" and "`fast` cells all 1" were prepared and not run; the assertions at
`tests/proof-kill.rs` 148 to 159 cover both by reading. E1 to E4 ran against the suite only, S6, S7, S9, S2 and S5 against the unit tests only.

Scripts and logs: `~/projects/card-year-run/scratch/code-kills-v2/plants/` (`run.py`, `results*.txt`), `rel.log`, `base.log`.
