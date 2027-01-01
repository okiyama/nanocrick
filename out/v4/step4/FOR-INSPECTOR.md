# Version 4 of the card year: the whole difference, and its closing step

For a reader who wrote none of it and judges `cc/v3..cc/v4-close`. The branch stands in `/home/julian/Projects/nanocrick-v4b`, head `0aee7e50`, from `21c5b716`. Not pushed. `cc/v3` is `068c789d` and an ancestor.

150 files, +16,728 / -1,380; 112 commits and 8 merges. Nothing under `crates/` or `conformance/`. One file outside the card year: `AGENTS.md`, the release run of `settle` in the card-year gate, which Julian approved on 30 December (`out/v4/TODO.md`, last section).

## What the version is

In versions 1 to 3 a hold ends only by its clearing. In version 4 it also ends after a term, `HOLD_DAYS`, 7 by default.

- **When.** The term runs from the settlement step that confirmed the approval. The hold ends at the first step that stands at or after the end of the term and closes a day. That step posts clearings first.
- **After it.** A later clearing is posted in full and flagged `AFTER_END`; the approval stays `EXPIRED`.
- **What is new in the bytes.** One run parameter, one value of `APPROVAL.state`, one bit of `APPROVAL.flags`. No record kind, no slot byte, no rule at intake.
- **The centre of the code.** `end_holds`, and the `EXPIRED` case of `post`, in `gym/card-year/src/settle/settlement.rs`; the same rule written apart in `gym/card-year/oracle/src/settle.rs`.
- **Read first:** `docs/intent/gym/card-year/rules/approval-life-design.md`, 185 lines or so; the worked examples in `approval-life-examples.md`; why, in `decisions/approval-life.md`.

## Where the evidence of each area stands

All verdicts were MERGE. Paths are under `/home/julian/Projects/nanocrick-notes/out/v4/`.

| Area | Author's page | Inspection |
|---|---|---|
| The text of the rules, examples, design | `text/FOR-INSPECTOR.md` | `text-inspect/INSPECT.md`, `INSPECT-2.md`; a third model in `text-inspect/model/`, and in the repository in `gym/card-year/third-model/approval-life/` |
| Oracle | `oracle/FOR-INSPECTOR.md` | `oracle/INSPECT.md` |
| Pipeline, settlement | `pipe/FOR-INSPECTOR.md`, `pipe/FIXES.md` | `pipe/INSPECT.md` |
| World, manifest | `world/FOR-INSPECTOR.md` | `world/INSPECT.md` |
| Pipeline and world joined | `join/FOR-INSPECTOR.md` | `join/INSPECT.md` |
| Version 3 merged in, twice | `v3-merge/FOR-INSPECTOR.md`, `step0/`, `step0b/` | the `INSPECT.md` in each |
| Checker V26 to V30, reports | `L4a/FOR-INSPECTOR.md` | `L4a/INSPECT.md` |
| Comparison, fixtures | `L4b/FOR-INSPECTOR.md` | `L4b/INSPECT.md` |
| Both proof lanes joined | `step2/FOR-INSPECTOR.md` | `step2/INSPECT.md` |
| Attack suites, 24 mutants | `step3/FOR-INSPECTOR.md` | `step3/INSPECT.md` |
| Closing | this page | not yet |

`TODO.md` there lists what was carried forward, and `L4.md` the plan. One sentence of `step3/FOR-INSPECTOR.md` is wrong: that no test could see a flush in `end_holds`. ENGINE-TICK-009 forbids it and a test holds it (finding 1 of that inspection).

## What this step changed

| Commit | What |
|---|---|
| `15eafdd5`, `3636b683` | PROOF-642: `measure` names the rules version of its stream from version 2 on, and not at 2 alone. Test first |
| `2d489f2f` | findings 3 and 5 of the inspection of step 3 |
| `d5402008` | an ignored test that times the settlement steps of `year` at versions 3 and 4 |
| `4ff2debc`, `6420bf18` | PROOF-757 asks for the digest of `expiry` in the README too. Test first, then the README section on version 4; `BREAKS.md` on the 24 mutants; the decision on Regulation Z says that versions 1 to 4 are built |
| `28644b70`, `08e22978`, `0aee7e50` | the timing test without floating point and with the first step apart; `RESULTS.md`, §12.2 and §13.2 of the proof design, §4.1 of the engine design, the README's table of what was run |

The only change to the program is `==` to `>=` in `src/proof/measure/section.rs`. No command of today reaches it: `measure` runs `slice` (version 1) and `year` (version 2).

## The leftover lines

**All 34 were `[x]` already, and all 34 stay.** They are PROOF-935 to 954, 1110 to 1119, 1160 and 1161, PROOF-407 and ENGINE-RUN-113. `cc/v3-close` closed them, each with a plant. The suite `errors` and its tests are byte for byte those of `068c789d`. I did not take that for enough and ran the plants again over this tree (`d5402008`): **67 of 67 red**, among them every one of the 34 lines, and the same tests green without a plant (`logs/plants.out`, `errplants.py`, `runplants.py`). Which test holds which line is in `out/v3/L6/FOR-INSPECTOR.md`, whose table this run repeats.

The suite `errors` runs version 1 and version 2 streams only. Its lines name their streams, so nothing in them claims version 4; §13.2 says that `errors` runs no version 4 stream.

No line of the card year is `[ ]` now: 2,228 are `[x]`.

## Findings 3 and 5

- **Finding 3.** The loop of `a_killed_run_of_l26_...` binds the second result and requires `vec![(1, 1)]` for each of the twelve changes. With `equals_oracle` deaf to slots the test is red (plant `DEAF`); it was green at once without the plant, as it should be.
- **Finding 5.** The sentence stands over `rows()` and says four tables.

## Stale version tests

I searched both packages for comparisons with a version number, ranges and `matches!`, and read each hit. Only `section.rs` was stale. `== 2` in two test helpers of the world (`mutate/tests.rs`, `pay_tests.rs`) is right: they replay a version 2 world at 3 and 4 as well. This was a search by pattern and by eye, so a test of a version written another way can have escaped it.

## RESULTS

Laptop, i7-1255U, native Linux, at `6420bf18`; no suspend in the turn. The program is the same at the head.

| Suite at `release` | Cases | Time | Load |
|---|---|---|---|
| `kills` | 106 (2,354 kills) | 7.8 s | 6.5 |
| `matrix` | 504 | 13.4 s | 7.6 |
| `determinism` | 10 | 1.3 s | 7.3 |
| `oracle` | 189 | 10.4 s | 7.9 |
| `invariants` | 56 | 2.5 s | 7.9 |

None failed. The load is that after each suite.

- **`expiry`**: digest `1ee4b27c...`, 174 expired, as pinned; the same under `--kill-seed 7`.
- **`year` at version 4**, which nobody had run: 763,908 records, 2,276 expired, digest `56155d4a...`, the same under 25 kills. `compare --epochs all` held all 367 savepoints against the oracle.
- **The look at every approval**, at `08e22978`: about 28 ms for each day closed against 0.4 ms at version 3, so about 10 s over the year. A commit takes 210 to 320 ms on average. Three runs of each version in turn, load 3.0 to 6.0. The program is the same as at `6420bf18`; only the test differs.

## The other items

- **`BREAKS.md`**: B-001 to B-107, no gap and no number twice, by script. This step found no break, so B-108 is free. Thirteen entries give no command or seed and say why, such as a failure seen once under load; they are older than version 4 and I left them.
- **Project pages**: nothing changed; the proposed text is in `PROPOSED-PROJECT-PAGES.md`. Two rows are stale, one sentence is incomplete.

## The runs

Every turn is in `logs/turn.txt`, with load and suspends (18 before and after each).

| Run | Head | Result | Time | Load at the start |
|---|---|---|---|---|
| PROOF-642, red | `15eafdd5` | 1 failed, as meant: no such line at version 3 | 0 s | 6.8 |
| plants, README commands, PROOF-757 red | `d5402008`, `4ff2debc` | 69 of 69 red (67, and one each for PROOF-642 and finding 3); the README test failed as meant | 697 s | 6.7 |
| suites, version 4 runs, first timing | `6420bf18` | all passed | 1,476 s | 5.4 |
| whole leg, first | `28644b70` | 3,220 passed, **1 failed**, 20 ignored | 1,154 s | 4.3 |
| timing again, source scan | `08e22978` | passed | 766 s | 6.2 |
| **whole leg** | `0aee7e50` | **3,221 passed, 0 failed, 20 ignored** | 1,146 s | 3.91 |
| **settlement, release** | `0aee7e50` | 203 passed | 3 s or less | |

**The failure of the first leg was mine.** The timing test formatted its numbers with `f64`, which the house rules forbid in every source file of the card year, and the source scan found it. The test counts in whole microseconds now, and the timing was made again with that form.

**Names against the leg of step 3** (3,221 passed, 19 ignored): no test is lost. Two carry a new name, because they now say more: `the_rules_version_is_a_line_of_its_own_at_version_2_...` is `..._from_version_2_on_...`, and `a_run_of_slice_of_payments_and_of_fees_...` is `a_run_of_slice_of_payments_of_fees_and_of_expiry_...`. One is new, the ignored timing test. No other result changed.

## Decided by the author

- **PROOF-642 and PROOF-757 ask for more than before.** No new requirement line; PROOF-680 to 683 stay free.
- **The timing test is in the repository**, so that the numbers of `RESULTS.md` have a command. It judges no speed and cites no requirement line.
- **The README's section of version 4** took over what stood in one long item of *What was not attacked*.

## Not verified

- The gate, as asked. Of the suites, `barriers`, `sim`, `power`, `errors`, `engine`, `external` and the whole list of 114 mutants have no run at this head; the 24 of version 4 ran at `21c5b716`.
- Any suite at `long`, and the ignored tests but the new one and those that step 3 ran.
- `measure` itself, and any time on the reference machine.
- The README's older console blocks: only the digests of `slice`, `payments`, `fees` and `expiry` are held by a test. The blocks of version 4 come from real runs (`logs/demo/`), made by the program itself and not through `cargo run`.
- The earlier inspections: I name their verdicts and did not repeat their work.
