# Call 44: report

Branch `cc/line`, worktree `~/projects/nanocrick-line`, not pushed. Amounts are cents. Short ids stand for `NC-GYM-CARD-RULES-…`. "By hand" means worked from the lines before a model was asked (`HAND.md`); "played" means run on both joined models, which were equal at every state unless it says otherwise. W is the reading of `PAY-201` that item 44 rules and that is built; N is call 43's (the payments of this step only); R1 is a cure candidate (a returned payment that was credited and not yet returned on the day of the claim).

## 0. First: the ruling is wrong in two cases I built, and the draw found three more things

**The wider reading of `PAY-201` (point 1) is built as written and is wrong in two built cases.** Both by hand first, then played to the cent.

| Case | Records | W, as built | Account without the payments | Cents |
|---|---|---|---|---|
| PB24 | 30,000 of statement 0 paid 20 January, back on the 22nd, before the claim. No TICK from 24 January 23:00 to 25 January 11:00. Claim of 25 January taken by the late step (set aside). 15,000 paid on the 27th, 15,000 found wrong on the 28th, the 15,000 back on the 30th | judged again, `marks` 0: 35,925 / 36,966 / **38,111** (2 February, 2 March, 2 April) | 35,805 / 36,498 / **37,629** (N and R1 the same) | **482 against the cardholder** |
| PB25 | PB21 with 1,000 paid on 5 January and back on the 7th | the claim of 6 February is judged again at the return of 27 February and set aside: 35,925 on 2 March, **36,693** on 2 April | 36,015 / **37,131** (N and R1 the same) | **438 against the issuer**: the error that call 43 mended, open again |

Cause: the line asks for the earliest credit among all returned payments, not whether one of them stood on the day of the claim. Drawn as well: seeds 4410092 (314 against the cardholder) and 4410689 (9 against the issuer). Both cases are examples marked as named limits; `payments-design.md` §19 item 7 has them with the cure R1; B-147, open. Where W is right and N is not: PB22 (two steps, 467 against the issuer under N), a case with three returns (467), seeds 4416133 (281), 4416966 (454), 4431553 (940).

**The draw also found, independent of the reading** (an investigator agent read the runs record by record; page `WRONG8.md`; I replayed its built cases and got its figures):

- **A closed day below 0** (B-148): `PAY-200` lowers a closed day below 0, `DISP-091` stops the running sum at 0, `PAY-142` forms the cycle anew without a bound. Both models do what the lines say, and `PAY-213` fails: smallest case 31,816 against 31,826 on 2 March, **10 for the cardholder**; late-cut form 31. Six drawn runs (8 to 89 cents).
- **A claim set aside through a credit and a late payment stays set aside when the payment comes back** (B-149): smallest case 42,016 against 43,750 on 2 April, **1,734 for the cardholder**. `PAY-201` can be read two ways (section 6, choice 2); **both models take the reading under which `PAY-213` fails, and I left them so.** Five drawn runs (145 to 1,494 cents).
- Two consequences of the first: a return after the cut leaves `LEDGER.returned_interest` at −30, which `PAY-123` and `PAY-072` exclude (B-150); a purchase that a late step put on the statement before bears interest after it was credited in full, with or without a return, 690 cents on 30,000 (B-151).
- **Three runs with a late fee of 3,000 are wrong by 18, 25 and 124 cents and are not explained** (seeds 4418553, 4418746, 4418929; equal `marks`, the same under every reading, neither of the two kinds above).

In 11,100 drawn runs W does not come out better than N by count or cents: W departs from the account without the payments in 33 runs (8,948 cents in all), N in 30 (8,528), the 19 runs of `PAY-219` and the 389 with other late fees left out of both (section 3).

## 1. Commits

On `76e6a964`, in this order:

| Commit | What |
|---|---|
| `ed28d56a` | Part 2, points 5, 6, 8: lines that did not know the banks of version 19; B-139 to B-145 |
| `c96d3c0a` | Part 2, point 7: example BQ9 with its plant in both models, the decisions row about points, B-119 |
| `11bcd1bf` | Part 2, point 8: `WORLD-109` names W39; B-146 |
| `5cd61a91` | Part 1: `PAY-201` wider in the text and both models; CD31, PB22 to PB26; four plants in each model; §19 items 7 to 9; B-135, B-138, B-147 to B-151 |

Part 2 was done by a second agent in a clone and fast-forwarded into the worktree; its report is `PART2.md` beside this page, and section 2 below has its essentials. No Rust file, nothing under `crates/` or `conformance/`, no marker set to `[x]`, no new requirement number.

## 2. The eight points

| Point | Done | Shown by |
|---|---|---|
| 1. `PAY-201` wider | `PAY-201` takes the least `credited_day` of all payments of the account that have come back; `PAY-213` says it holds whether one step or several took them back; `payments-design.md` §8.6 and §19 item 7; model A `judge_disputed`, model B `relive_disputed`. PB22 (two steps) and PB23 (one step) by hand, then played: `marks` 0, 35,925 / 36,966 / 38,111 in both. B-135 mitigated. The search: section 0 and 3 | `joined_rows.py`: 121 examples, 2,145 values a model, 0 differ; `wrong44.py`; `ret44.py` |
| 2. B-138 | Example CD31, a named limit: 200,000 owed where 150,000 are, 50,000 against the cardholder; the loss is the amount by which the refund raised `refunded` beyond its own amount, so it grows with what the second claim lacks and not with the refund: a refund of 1 cent gives the same 50,000. Cure on copies of both models, not in the text: section 4 | `joined_rows.py`; `cure44.py` |
| 3. Finding 8 | Nothing to change. `credit-balance-design.md` §17 item 7, CD28 and B-131 already give the reasons that hold (`claim_amount` keeps what was asked; `DISP-131`; `DISP-049`); the words "not kept" stand nowhere (searched). The cure is in section 7 | read |
| 4. Plants | N6 and N12 (the payment credited last) have PB22; call 43's own condition is a plant now and has PB22; the reader's 5 has CD31; N5 has PB26. Listed with what each needs: section 5 | `joined_misread.py A 152 157` and `B` (all 38): each noticed |
| 5. "9 to 18" and the version-19 clauses | `ENGINE-OPS-151`, `-153`; `WORLD-609`, `-667` | `lines_check.py bounds` at Part 2's commits |
| 6. Bank bytes | `FRONT-039`, `WORLD-869`, a bullet in `engine-design.md` §23.4; `PROOF-1454` has 16, 18, 19. `WORLD-905` not decided: the reading that leaves the bank bytes is written, both stand in `world-design.md` §13 item 4, B-144 open, 0 cents either way | read; `PART2.md` §1 |
| 7. B-119, choice 5, H5 | B-119 names five streams. Choice 5: the figure 0 stands only in `steps/19.md`; `acquirers-design.md` has a decisions row with the other reading and 10,000 (section 7). BQ9: a take-back booked to the purchase's bank, by hand, 31 values at first play, plant in both models noticed by BQ9 | `PART2.md` §3, §4 |
| 8. Merge `495191fe` against both parents | `part2/lost8.py`: 63 lines listed, 7 losses corrected, 33 explained, 23 right. Two losses the reader did not have: `WORLD-109` lacked W39 (B-146); `ENGINE-OPS-354` held at 19 beside `-392` (B-143), found by following a chain | `PART2.md` §2 |

## 3. Fresh runs

`ret44.py`: one account, disputes, several payments of which several come back in separate steps; each run is judged against the same records without the returned payments. Models A and B had equal tables after every TICK in every run.

| Version, fee | Seeds | Runs | With returns on two days or more | W: same | nothing came back | `PAY-219` | PB19/PB20 kind | other late fees (not judged) | wrong |
|---|---|---|---|---|---|---|---|---|---|
| 15, 0 | 4410000 to 4417999 | 8,000 | 6,930 | 7,886 | 80 | 11 | 14 | | 9 |
| 15, 3,000 | 4418000 to 4418999 | 1,000 | 879 | 598 | 6 | 4 | | 389 | 3 |
| 16, 0 | 4430000 to 4430699 | 700 | 603 | 691 | 5 | 2 | 2 | | 0 |
| 19, 0 | 4431000 to 4431699 | 700 | 631 | 692 | 4 | 1 | 1 | | 2 |
| 21, 0 | 4432000 to 4432699 | 700 | 606 | 692 | 5 | 1 | 2 | | 0 |
| all | | **11,100** | 9,649 | 10,559 | 100 | 19 | 19 | 389 | **14** |

A trial of 30 runs (4400000 to 4400029) was all `same`.

- **Wrong, 14:** kind B-148: 4411504 (89), 4412027 (10), 4412863 (41), 4413055 (32), 4416618 (16), 4431491 (8). Kind B-149: 4410389 (405), 4410982 (498), 4413124 (1,494), 4413582 (145), 4431588 (489). Not explained: 4418553 (18), 4418746 (25), 4418929 (124). All for the cardholder. The first eight were read record by record and cut down (`WRONG8.md`); 4416618, 4431491 and 4431588 were put to their kind by two copies of model A only (`six44.py`).
- **PB19/PB20 kind, 19** (the judge finds `marks` different from the account without): twelve are the same under N. W alone: 4410092 (+314) and 4410689 (−9), the two of B-147, which R1 ends equal; 4412815 (−1,212), 4413449 (−122), 4415750 (+191), 4432599 (−247), which R1 leaves as they are; and 4430493 (−89), which N has as wrong by the same 89. I did not read these five record by record.
- **N wrong where W is same, 3:** 4416133 (281), 4416966 (454), 4431553 (940): the B-135 kind, drawn.
- The deliberate search, by hand then played (`wrong44.py`): a claim between two returns and a return after a late step (PB24, wrong); PB21 after an earlier payment (PB25, wrong); hourly steps instead of the late step (equal, 38,111); an older payment returned after a younger one (equal, 38,111); a return after a denied dispute (equal, 54,519; my first form of this case used a verdict the models did not take and was corrected); three returns (W equal, N 467 off).

## 4. B-138: the cure on copies

Two forms, each on a copy of A and of B; the copies were equal with each other everywhere.

| | Built | FREE: no upper bound on `stays` | COST: bound is the greater of what the refund takes off and what it cost the disputes (for each, `refunded` less what the play again finds, where above 0) |
|---|---|---|---|
| CD31 (right: 150,000) | 200,000 | 150,000 | 150,000 |
| CD31 with a refund of 1 cent (150,000) | 200,000 | 150,000 | 150,000 |
| C1, by hand: a refund of 1 cent taken back after two verdicts and a later part (100,000) | 100,000 | **50,000: 50,000 against the issuer** | 100,000 |
| CD26 (named limit) | 50,000 | 50,000 | 50,000 |

- Runs, FREE: 5,000 (dense 4420000 to 4421499, dense with one step a day 4422000 to 4422999, late 4424000 to 4425499, late with one step a day 4426000 to 4426999): no table changed. COST: 6,000 (dense 4420000 to 4421499, dense daily 4422000 to 4422999, late 4424000 to 4425499, late 4330000 to 4331999): the tables change in seed 4331031 alone, which ends equal to the run without the refund. Of the 121 examples only CD31 changes, under either.
- Lines it would change: `PAYOUT-143` (the bound), `PAYOUT-144` (the second piece's `refund_amount` can go below 0), `PAYOUT-104` (room against what is put on), and the sentences that say a take-back never lowers what is owed. `REFUND.stays` is an `i32` and holds it.
- What it costs whom: COST moves 50,000 from the cardholder's side to the right figure in the one kind found, and nothing elsewhere in what was run. FREE costs the issuer 50,000 in C1.
- In the late draws other runs end wrong under built and cure alike with equal tables: 12 of 4330000 to 4331999, which call 43 read (CD26 to CD28), and 5 of 4424000 to 4425499 (4424235, 4424268, 4424348, 4424617 by 50,000, 4424838 by 150,000), which I did not read.

## 5. Plants

List A has 157, list B 38. New in this call (after Part 2's one): A 153 to 156, B 34 to 37.

| Plant | Noticed by |
|---|---|
| the payment credited last says from when claims are judged again (N6, N12) | PB22 |
| only the payments of this step say from when claims are judged again (call 43's condition) | PB22 |
| more can stay than the refund takes off (the reader's 5) | CD31 |
| a claim of the day of the payment keeps what it found (N5) | PB26 (came out as forecast at its first play) |
| a take-back is booked to the bank of the purchase (H5, Part 2) | BQ9 |

Without an example, and what each needs:

- **N8** (an open claim is judged again whenever it was opened). I wrote PB27 for it and took it off again: its first forecast was wrong by a slip of mine (with 20,000 in dispute the statement asks for nothing; the models were right), the second came out, but a copy of model A with the plant gives the same values (`n8.py`), so the example held nothing. It needs an open claim older than every returned payment whose cycle a return turns and which a second judgment would mark otherwise; I did not find one.
- **N2** (the stamp goes before what was posted): two refunds of one day whose stamps are in the other order than their steps, with a part posted between them. Not worked out.
- **The reader's 8** (`PAYOUT-152`): a refund taken back earlier, credited after a verdict and before a later part, then a second take-back; CD23 with a second refund that goes. Not worked out.
- **The reader's 15** (`PAY-203`): two payments that come back in one step after a fee was charged once, with different `credited_cycle`; PB10 with a second payment. Not worked out.
- **The reader's 17** (`PAY-191`): a refund with a part of new money of which something stays, taken back at version 15 beside a returned payment. Not worked out.

## 6. Where I had to choose

1. **B-135's status.** *Mitigated*, since the case it names is corrected and held by PB22; the other reading is to leave it open because the correction opened B-147. I took the first and made B-147 its own open entry.
2. **Kind B-149: what "began charged" is compared with before the step.** Against `LEDGER.grace`, the claim is judged again and the account equals the one without the payment (`PAY-211` and §8.6 speak for it). Against the statement as it was cut, nothing changes and the claim stays set aside; both models do this. I did not change the models: the first reading is an investigator's and mine, no ruling has it, and a copy with it was played only on the eight seeds and 21 others, not on the examples. §19 item 9 has both readings and the price.
3. **Kind B-148.** The models follow `PAY-200` and `PAY-142`; `PAY-213` and `PAY-219` ask for something else. I changed neither line and named it in §19 item 8.
4. **§19 items 8 and 9 and B-148 to B-151 go beyond the eight points.** I wrote them because the fresh runs that point 1 asks for found them and `PAY-213` does not hold there.
5. **The form of the B-138 cure.** The brief names the bound by what the refund cost the dispute; I played that (COST) and the form without a bound (FREE), which the text had named before.
6. **Order of commits.** Part 2's three first, Part 1 on them; the line check of Part 1 has `11bcd1bf` as its base, Part 2's has `76e6a964`.
7. **Part 2, `WORLD-905`:** the reading that leaves the bank bytes is written (kind 100 then also breaks W39); the other lets the bank follow the merchant. Not decided by text or design.
8. **Part 2 reworded two `[x]` lines, markers kept:** `ENGINE-RUN-004` gains `Q`, `WORLD-109` gains W39. No Rust was changed, so whether the code does what the widened lines say is not shown. The other reading is to leave `[x]` lines alone and name the gap.
9. **Part 2, `ENGINE-OPS-354`:** the clause "comes from the right bank" is added; the other reading ends the line at 18, with the same behaviour.

## 7. For the owner and his specialist

1. **`PAY-201`:** the ruled condition is wrong both ways (PB24, 482 against the cardholder; PB25, 438 against the issuer). The cure R1 judges a claim again only where a returned payment was credited and not yet returned on the day of the claim; the slots have both days. On a copy of model A it ends PB22 to PB25, the three-return case and seeds 4410092, 4410689, 4416133, 4416966 equal to the account without the payments; it leaves four drawn runs of the PB19/PB20 kind as they are.
2. **B-138:** the bound COST of section 4. Price of leaving it: 50,000 against the cardholder in CD31. Price of the cure without a bound: 50,000 against the issuer in C1.
3. **Finding 8:** to raise `disputed` of a cut claim to the lesser of `claim_amount` and what is left when the refund goes. Smallest case CD28: 60,000.
4. **A closed day below 0** (§19 item 8): take each closed day at least 0 where a cycle is formed anew. 10 cents in the smallest case, for the cardholder; a copy of model A with it ends the six drawn runs equal.
5. **Grace that a late payment had brought back** (§19 item 9): which reading of `PAY-201` holds. 1,734 for the cardholder in the smallest case, 30 cents a day on 30,000.
6. **Whether a claim may name the later statement for a purchase of the `cut_day`** (`DISP-048`; B-151): 690 cents of interest on credited money in the smallest case.
7. **Choice 5 of step 19** (Part 2): as taken, a request through the wrong bank uses no points of version 20; under the other reading the cardholder's next keyed request of 10,000 is refused with code 11 (played on a copy of model A only).
8. **`WORLD-905`** (choice 7 above), 0 cents either way.

## 8. `BREAKS.md`

| Entry | Status | Seed |
|---|---|---|
| B-135 two returns in two steps | mitigated (corrected; PB22, PB23) | 4416133, 4416966, 4430493, 4431553 |
| B-138 a refund that cost a dispute more than its amount | open (CD31; cures tried) | 4331031 |
| B-139 to B-143, B-145, B-146 (Part 2) | mitigated | none |
| B-144 `WORLD-905` (Part 2) | open | none |
| B-119 (Part 2, rewritten for five streams) | open | none |
| B-147 a claim judged again for a payment that was gone on its day | open (PB24, PB25) | 4410092, 4410689 |
| B-148 a closed day below 0 | open | 4411504, 4412027, 4412863, 4413055, 4416618, 4431491 |
| B-149 a claim stays set aside | open | 4410389, 4410982, 4413124, 4413582, 4431588 |
| B-150 `returned_interest` below 0 | open | 4411504 |
| B-151 interest on a credited purchase after a late cut | open | 4411504, 4412863 |

The next free number is B-152.

## 9. Checks

At `5cd61a91` (the tree of the checks; no file changed after they started), through `light.sh`, `checks44.sh` in eight groups:

- 88 list lines, 86 end 0. Not 0, both known and unchanged: `pay_check.py misreadings` exit 1 (before and after); `acquirers_check.py dropped` exit 1, the same two rows of RQ37. `pay_prose.py` ends 0 and names the known five.
- `joined_rows.py`: models A and B each 121 examples, 2,145 values, 0 differ (at `76e6a964`: 114 examples; after Part 2: 115 and 1,985). Versions 18 and 19: 15 examples, 236 values; 20 and 21: 26 examples, 459 values; 0 differ.
- Requirement lines: 6,402 before, 6,402 after; none new, none lost, no marker changed. Reworded in Part 1: `PAY-201`, `PAY-213`, `PROOF-1511`; in Part 2 twelve (`PART2.md`).
- `joined_misread.py`: A 152 to 156 and all 38 of B, each noticed.
- `joined_payouts.py without 1000 0 15`: 2 of 1,000 under `PAY-219`, none wrong.
- `old_lines_v18.py`, `old_lines_v19.py`: 0 faults. `sections_check.py`: 0.
- `copyscan.py` over what Part 1 added to the repository and over this folder: 70 files, 0 runs.
- Rust, once, alone: see the last lines of this section.

Rust at `5cd61a91`, tree clean, the build first in a shared slot, then once under `flock ~/projects/turnstile.lock flock ~/projects/machine.lock`: `proof-core` 234 passed; `proof-errors` 74 passed, 2 ignored; `proof-evidence` 114 passed, 3 ignored; 0 failed, exit 0. The tests of `proof-evidence` that read `BREAKS.md` passed (`every_entry_of_breaks_md_has_its_fields_a_known_class_and_status_and_a_guard_when_fixed`, `breaks_md_has_an_entry_for_each_behaviour_of_the_engine_that_is_unsafe_on_its_own`, `breaks_md_names_every_case_of_b_072_in_its_entry`). `clock.log` before: `2027-01-02T06:04:02 back 0 worst 0.000 s`; after: `2027-01-02T06:05:02 back 0 worst 0.000 s`. Output: `~/projects/nanocrick-line/target/line-call-44.txt`.

## 10. Not verified

- The three runs with a late fee that end wrong (4418553, 4418746, 4418929) are not explained. Only 1,000 runs had a fee, and 389 of them were not judged.
- R1 was played on model A alone, on the built cases and on the seeds named; not on the examples, not on model B, and it was not computed for seeds 4410000 to 4415999 but the five W-only ones.
- The five W-only runs of the PB19/PB20 kind that R1 does not cure were not read record by record; that they are the named limits rests on the judge's test of `marks`.
- The kinds of 4416618, 4431491 and 4431588 rest on two copies of model A, not on a reading of their records.
- The investigator's reading of `PAY-201` for B-149, and its copies, as its page says: not played on the examples or plants; cut cycles not tried; model B traced only through its equality with A.
- COST and FREE were not played on the plants. The five late runs of 4424000 to 4425499 that end wrong were not read.
- PB26 and CD31 hold what both models give and what I forecast; no third program, no Rust, no oracle plays any example of this call.
- Part 2: engine, world and proof lines are read, not played; some chains were not followed link by link (`PART2.md`, last section).
- Versions 16, 19 and 21 had 700 runs each; versions 17, 18 and 20 none.

## 11. Context

I did not stop for context. The conversation was compacted once in the middle; I went on from its summary and from `STATE.md`, `HAND.md` and the outputs under `~/projects/cy-scratch/call44.KPMH/out/`.
