# Step 14: version 14, payouts of a credit balance and take-backs of a refund

Worktree `/home/julian/Projects/nanocrick-line`, branch `cc/line`. Not pushed.

| | Commit |
|---|---|
| Head before | `ea557ead` (the fixes of 11 and 13) |
| The text's head | `14b43681` on `cc/v14-text` |
| Renumbered copy | `42956984` |
| **Head after** | **`@@HEAD@@`**, the merge |

No file under `crates/`, `conformance/`, `gym/card-year/src`, `gym/card-year/tests` or `gym/card-year/oracle`, and not `BREAKS.md`, differs from `ea557ead`.

## What the texts do not decide

None of these is ruled here. "As the line has it" is what its words give now. The figures of 1 to 3 are given by both joined models; 4 to 7 are worked from the lines.

| # | Question, with the smallest case | As the line has it | The other value |
|---|---|---|---|
| 1 | **Charges that no hold covers** (CB16, CB17; call 38). Limit 100,000; 5,000,000 paid in and paid out again. Charges that come after their hold has ended, after the merchant reversed it, above the approval or without one are posted in full | 5,000,000 are owed on a limit of 100,000, and the account can do it again. VC9 names the sum and does not forbid it | Not designed, as the call says. The owner is the area of chargebacks (23) |
| 2 | **An asked payout falls on the day on which a dispute lapses** (CD1; design §17, item 8). 30,000 in dispute, no other credit | The disputes first (`PAYOUT-036`): the credit of that day goes out, 30,000. The order is mine: neither text has both | The payout first: it finds a balance of 0, the request ends, and 30,000 stay on the account until the next request |
| 3 | **A dispute decided, or a claim judged, while the purchase stood refunded; then the refund is taken back** (CD7; design §17, item 7). A purchase of 60,000, refunded on 10 January | Found for the cardholder on the 11th, before the take-back: the dispute credits 0, and after it the cardholder has won and owes 60,000. Claimed on the 11th: refused, nothing is left, and 60,000 are owed without a dispute | 0 owed, or the take-back is refused. For the claim: 60,000 in dispute, judged again |
| 4 | **A refund and its take-back in one window behind missing TICKs**, their days further apart than the term for a take-back (design §17, item 9) | The step knows one day for both (HR-C9) and accepts the take-back | Refused, by the days of the records. They are in no slot |
| 5 | **A take-back and a claim on the same purchase in one window** | Take-backs are judged before claims, so the claim sees the purchase whole. This order is my reading of two lists that each leave the other out | Claims first: refused, because nothing is left, and the 60,000 are then owed without a dispute |
| 6 | **The `refunded` of a dispute can end too low** when a part of the purchase was posted between two refunds and one is taken back (`PAYOUT-140` lowers it, not below 0) | The dispute can credit up to that part too much, never more than was posted. In favour of the cardholder | A record of which refund took which part. No byte is free for it |
| 7 | **An approval by the network that the issuer does not know yet** (6 and later) | It has no hold, so a payout keeps nothing back for it. The report comes later, and the account owes the amount | The sum of the block is counted in the room |

## What the fresh reader should look at first

1. **`PAYOUT-135` to `-141`, the seven lines that neither text has.** They join take-backs to interest and disputes: the days between a refund and its take-back (`-135`, `-136`), what a statement counts of it (`-137` to `-139`), what an open dispute can credit after it (`-140`), and the form of VI5 (`-141`). Examples CD3, CD4 and CD6.
2. **The places for payouts make the table of every version from 14 on longer.** `Y` cannot be 0: with 31 days there are eight places an account. Three example rows named the first slot behind the table by number (S42, S117, N18). They name 63 now, and the heads of the pages of 17 and 21 state `D`, `PAYOUT_DAYS` and `PAYOUT_CYCLES`. The vectors of 17, 20 and 21 have another `table_sha256` and the two new parameters, and no other difference.
3. **Lines that 11, 13, 17, 20 or 21 replaced and that 14 replaces too**: `TOKEN-003`, `-021`, `OPS-241`, `-245`, `TICK-141`, `-145` end at 13; `PAYOUT-021`, `OPS-272`, `TICK-161`, `-162` at 16. Lines of 17 that compared with 13 compare with 14.
4. **DISP-108 and the amounts of a statement** with a refund that has a `debit` and is taken back: the line of the report lists both in full, and `credits` carries the difference, once with each sign.

## Settled as the brief asked

| Point | What the line has |
|---|---|
| A dispute credit that makes a credit balance | It is a credit like any other: paid out on request or after six statements (CD1, CD2) |
| … and the refund that comes after the payout | `DISP-156` holds as it stands: 30,000 credited and paid out, then refunded: the refund takes nothing off, its `debit` is 30,000, and no debt arises. Its take-back adds nothing either (CD2) |
| A payout while a claim is open | The open claim keeps nothing back: until the verdict the amount is owed or paid as it was. The take-back of a refund raises what the open claim can credit (`PAYOUT-140`, CD6) |
| 12, a virtual card | A refund gives a virtual card nothing back, so a take-back takes nothing from it |
| 13, an estimate's hold | Counted in the room for its thirty days, since the room takes every open hold (CD5): an estimate of 140,000 on a limit of 100,000 and a credit of 50,000 lets 10,000 go out. With seven days it would be 50,000, and the clearing would leave 140,000 owed |
| 17 | The report of an approval by the network can come after the payout: question 7. Settings of 14 in the sets of 17, 20 and 21 are 0 |
| 20, 21 | No meeting: no leg of 14 has an entry method or a number |
| REFUND `20..28` and `60..64` | Free of contest against 13 as joined: 13 writes no byte of a REFUND slot. `28..32` is `debit` of version 11; version 14 leaves it alone. Planted image CB1 therefore has its wrong byte at 32 and not at 28 |
| The surplus rule and RD3 | Unchanged. A payout makes no surplus: it can only bring a credit to 0 |
| `PAYOUT-116` | Has the colon |
| The price in the note on fork 1 | "12 for 54,247" is of the old seed; with seed 2 it is 4 for 11,585. It stands in the author's note and in no document of the repository, so nothing was changed |
| The floor of the set `credits` | Counted again after the join, see Checks |
| `PROOF-676` to `-699` | Not used by the line, `ID-PLAN.md` says so |

## Payouts and versions 8 to 13, 17, 20 and 21

| Meeting | What I did |
|---|---|
| **8.** Interest of the days between a refund and its take-back | A day on which the refund stood is not charged (CD3: 2,200,000 cent-days, and 2,300,000 without that). The interest of a cycle is charged before the sixth statement is counted, so it comes out of the credit first (CD8: 8,548) |
| **9.** `REFUND` lines on what is left zero, on V2, V4, VR1, VR7, VR8 | End at 13; the forms of 14 are `PAYOUT-073` to `-080` |
| **11.** What a credit gives back (`DISP-089`, `-101`, `-114`, `-118`, `-119`), and the sums on a statement | Each says "and, where `R` is 14 or higher, …" for take-backs and payouts |
| **13.** The eight rules of a step | Take-backs and requests stand after them, payouts after the day's close |
| **17.** "Every other record as at version 13" | As at 14 |
| Numbers of a manifest | 157 lines at 14, then 170, 181 and 183 |
| Mutation kinds | 136 to 148 are version 14's: 173 in all |
| The allocation test (proof §11.4) | 76 cases |
| Named sets | nineteen with `credits`; `standin-days`, `limited` and `resolved` have no payouts, so their counts stand |
| `--rules-version 14` and the six flags | Proof §3 and §24.1; `PROOF-1454` names 14 |

## The old lines against version 14

- **Versions 12, 13, 17 and 20** by `checks/old_lines_v14.py`, on the 77 examples and the joined model A: @@OLD@@
- **Versions 1 to 9** by the author's `old_lines_v14.py` on the text's own model: @@OLD9@@
- **In the other direction**: every page of every version on both joined models with version 14 in them, and the pages of 11, 13 and 14 at every later version (`joined_check.py examples`, `later`): all values as printed, but for two rows of the disputes page that name a slot by number (E58, E61).

## Examples of the joined version

CD1 to CD8 in `versions-together-examples.md`, worked by hand first: 763 values on both models, 0 differ. **One error in joined model A was found only at step 15**, by longer seeded runs: on a day on which a refund stood that was taken back later, a won dispute took the refund off twice, so 5,000 cent-days were left of a purchase that was wrong as a whole (B and the lines: 0). Repaired in the step 15 commit, with CD9 as its example; no line and no stated value changes. `joined_payouts.py` is new: seeded runs of payouts and take-backs beside interest, disputes and estimates, both models equal after every TICK, a stop and a resume, and the invariants judged at every barrier.

## Numbers moved

PAYOUT 1–134 stay. OPS 95–99 → 271–275, TICK 48–53 → 161–166, SETTLE 101–106 → 211–216, RUN 244–251 → 381–388, WORLD 624–706 → 1141–1223, PROOF 1430–1495 → 1961–2026. New: `PAYOUT-135` to `-141`. @@LINES@@

@@CHECKS@@

## Not verified

- Nothing of version 14 is built; the counts of `credits` come from `credit_world.py`, which stands on version 9 and has no presentation, interest or dispute. The set switches these off, but the bytes of a leg are others at 14, so its digest has to come from the built generator.
- Questions 4 to 7 were not played with values of their own. Both joined models are mine and share my reading of them.
- That E(j, t) of the disputes text needs no change for take-backs is my analysis, supported by DV4 and DV5 in the seeded runs, not a proof.
- The 197 long older lines that the inspector left unread were not read again.

