# Step 11: version 11, disputes

Worktree `/home/julian/Projects/nanocrick-line`, branch `cc/line`. Not pushed.

| | Commit |
|---|---|
| Head before | `f0302cba` |
| The text's head | `d7646ce1` on `cc/v11-text` |
| Renumbered copy | `41aaf95e` on `cc/line-in-v11-text` |
| **Head after** | **`@@HEAD@@`**, the merge |

No file under `crates/`, `conformance/`, `gym/card-year/src`, `gym/card-year/tests` or `gym/card-year/oracle`, and not `BREAKS.md`, differs from `f0302cba`. Proof §6.6 is the same byte for byte. `gym/card-year/third-model/joined/` and the vector files of versions 10, 12, 17, 20 and 21 are untouched.

## Repaired on the line, not on the text branch

**DV11 raised a false alarm on right tables.** `DISP-152` judged a claim refused with state 7 (account not open) or 8 (no such posting) with the AUTH and APPROVAL slots of the later table. A claim refused before the account was opened, or before the part was posted, is right in its own step; at the next barrier the slots say the opposite.

| Case | Records | State, both models | Checker at `d7646ce1` | Checker now |
|---|---|---|---|---|
| **E95** | claim on 2 Jan, account opened and purchase posted on 3 Jan, barriers after each | 7 | `DV11` | silent |
| **E96** | claim on a part that is posted a day later | 8 | `DV11` | silent |
| **E97** | account, purchase and claim in one step, right table; then 7 and 8 planted | 1; planted 7, planted 8 | — | silent; `DV11 VI5` for both |

I ran E95 and E96 on an untouched export of `d7646ce1` with its own two models and its own checker before changing anything. My result agrees with the inspector's in both cases.

**Which form, and why.** Two were on offer: an exception by the earlier barrier, and a test from the ingress. The line has the second: *at the TICK that refused the claim, the account was open, or the part there, exactly when an accepted record that opens or posts it stands before that TICK*. It is the more exact one. With the exception, a claim that was wrongly refused with 7 or 8 passes when the account was opened, or the part posted, between the earlier barrier and the TICK, because the earlier table does not have it yet; E97 is that case. DV11 has the ingress already (it needs it for the receipt), so nothing new is asked of a caller.

Changed: `DISP-152`; the row and the paragraph of DV11 in `disputes-design.md` §12; `finding()` in `disputes_invariants.py`, which both models' tables are judged with; examples E95 to E97; four rows of planted images in `disputes_check.py` and `proof-design.md` §21.4. The dispute streams are 92, not 89 (`PROOF-1775`).

The chargebacks text's VB14 is another line and is not touched. It has no ingress, so there the exception is right.

## What the texts do not decide

No reading below is a ruling. Each is what the line says after the join, with the smallest case and both values.

| # | Question | As the line has it | The other value |
|---|---|---|---|
| 1 | **A purchase in parts over three cycles.** `DISP-162` takes from the table what a statement still charges for a purchase. The table keeps the last cycle's postings only (`last_cycle_posted`). 100,000 on 1 Jan and 50,000 of another purchase; second part of 100,000 on 10 Jan; refund of 100,000 on 19 Jan; dispute about the first part on 29 Jan; third part of 100,000 on 9 Feb; upheld | Verdict on 5 Feb, before the third part: fee back 0, interest back 6,200. Verdict on 10 Feb, after it: fee back 2,500, interest back 7,740 | 0 and 6,200 on both days. It needs what each statement charged to be stored; DISPUTE `36..40` is free. Until then `DISP-166` leaves the kept-book invariants out for such an account, and design §13.1 says so |
| 2 | **Order of a refund and a verdict in one step** (`DISP-042`, RD11): 100,000 disputed, upheld and refunded in one step | Refund first: `credited` 0, `debit` 0, balance 50,000 | Verdict first: `credited` 100,000, `debit` 100,000, balance 50,000. The money is the same; a statement as text would show another credit |
| 3 | **Minimum payment** when a disputed purchase is refunded: statement 1,500,000, of which 1,000,000 are disputed and then refunded | 15,000: the minimum of the cut, not above what is asked for (`refunds-design.md` §7.4) | 5,000: 1% of what is left |
| 4 | **A refund after the due test, when a credit judges the statement again** (`AFTER_TEST`). Statement 150,000, nothing paid, fee 2,500 on 24 Jan; 50,000 refunded on 26 Jan; dispute about the other 100,000 upheld on 30 Jan | The fee of 2,500 stays, because 50,000 were owed on the due day | 0: after both, the statement asks for nothing |
| 5 | **A refund of a purchase on two statements, the old part in dispute.** 100 earlier, 50 in the running cycle, refund 120, dispute about the 100 upheld | The refund takes 100 old and 20 new; the dispute credits 30. Neither the statement nor the cycle's new money takes these 30 off: 30 stay in the new money that the balance no longer has | A refund that goes to what is not disputed first: 50 new, 70 old, and the dispute credits 30 off the statement. The cycle's new money would be 0 and not 30 |
| 6 | **`credited_day` in a step that closes several days**, when a refund and a dispute meet | The last day of the step, for both | The day of the record. The statement as text shows it; no amount depends on it |

**Ruled already, and the owner has not seen it:** the step takes the surplus back itself when a refund comes after the credit (T6, HR-D15). It writes `REFUND.debit` at bytes 28 to 31, **from version 11 on**. `ALLOCATION.md` and the chargebacks text (`CHARGEBACK-110` to `-113`) have that field from version 23.

## Open, for step 22

These are the four points where disputes meets the statement text. Nothing of them is settled here.

1. `DISP-145` is not enough for a moved payment. Case J1, over two cycles: right is 50,000; judged in the cycle of the correction it gives −50,000, in the cycle of the entry 54,942.
2. A late payment on the corrected statement counts in the disputes text and not in the statement text.
3. There are two rules for one sum, `late_sum` and `DISP-079`. One has to go.
4. An order is missing between disputes and the places where another correction enters.

For the chargebacks text: its readers of the old DISPUTE layout (bytes 32 to 35) are listed in `out/v11/text/FOR-INSPECTOR.md`, "Third fix round", §3.

## What the fresh reader should look at first

1. **Refunds and disputes** (`disputes-design.md` §13.1, `DISP-155` to `-166`, `disputes-refunds-examples.md`). The disputes text was written on version 8 and had these six rules as a page of examples without lines. The lines are mine. `REFUND-035` still says "in full"; `DISP-156` adds the `debit` in the same step.
2. **The repair of DV11**, above.
3. **Where two lines could hold at once.** 21 lines of refunds and interest end at 10. For each the count of true lines at 9, 10, 11, 12, 17, 20 and 21 should be one.
4. **`DISP-116`, `-133`, `-149`, `-046`** hold at 11 alone. From 12 on `TOKEN-073`, `-077`, `-062` and `-059` hold, and these now build on the disputes lines and not on those of version 10.

## Settled as the brief asked

| Point | What the line has |
|---|---|
| RD3, 80,000 and not 110,000 | `refunds-design.md` §11 has the wording of `FOR-FIX-ROUNDS.md` with 80,000; example RD3 gives it |
| `DISP-142` cites `REFUND-083` | It does. *Left* is what `REFUND-083` leaves, less the credits of ended disputes, plus the debits |
| `turn` and `beside` | Bytes 32 to 35 of DISPUTE; `rules-design.md` §12 holds 36 to 39 for the other side of a dispute. The row "No area; free for any" is gone |
| `DISP-146` | A line of another file that holds at 11 and names a line ended at 10 or below means its disputes counterpart. Where I found such a citation I also changed it |

## Disputes and versions 12, 17, 20 and 21

| Meeting | What the texts say | What I did |
|---|---|---|
| Dispute on a purchase with a virtual card | `card_left` gets nothing back for a credit (tokens design §13). A claim names an approval, not a number | Nothing to change. `TOKEN-062` now lists what a claim and a verdict write |
| Claims and verdicts carry `secondary_value` 0 | `DISP-028`; `TOKEN-010` and `NUMBER-011` refuse any other value for every kind that is not named there | Nothing. `NUMBER` files and `resolve` leave the records as they are |
| Record kinds that are refused | `REFUND-017` ended at 9 to 10 and `TOKEN-021` listed the kinds without 9 and 10. False from 11 on: every claim would be a dead letter at 12 | `TOKEN-021` lists 9 and 10; a `DISP` line does it for 11 |
| Slot count | `TOKEN-001`, `-003`, `-004` compared with `R = 10` and forgot `A × D` places | They compare with `R = 11` |
| Bytes a step or a record may change | `TOKEN-059`, `-062`, `STANDIN-138`, `-157`, `ENTRY-039`, `-041` forbade DISPUTE slots | Each builds on `DISP-046` and `DISP-149` and names a DISP line among the reasons |
| Reserved bytes, V13 | `TOKEN-073`, `STANDIN-173`, `ENTRY-055` named `REFUND-065` alone. False: `flags` bit 2 and REFUND `28..32` are in use | `DISP-116` is named |
| Dispute on a stand-in approval | A claim asks for a posting and not for who approved. A late answer that says no changes neither `posted` nor the dispute (17) | Nothing to change |
| Claims and the limits by entry method | The counts take authorization legs alone (`ENTRY-014`). A claim is none | Nothing; disputes design §13 says "Request limit: none" |
| The generator's order | A late answer (17) stood last before the end, and the credentials (12) after the requests | One order: requests, refunds, credentials, late answers, claims, verdicts. `WORLD-992`, `-1460`, `-1805` |
| Numbers of a manifest | 128, 141, 152 and 154 lines at 12, 17, 20 and 21 | 135, 148, 159 and 161 |
| Mutation kinds | 105 at version 10, 139 at 21 | 115 at 11, then 124, 134, 140 and 149. "`unknown_kind`" offers 12 at version 11 too |

Example rows that gave `R = 11` as a version that does not exist now give 25. The other agent's `joined_examples.py` reads such rows; its list of versions lacks 11.

## The old lines against version 11

`checks/old_lines_v11.py`: 92 examples of `disputes-examples.md` with no place for a refund and the 17 runs of RD1 to RD11 with eight, on the lane's model A. @@OLDLINES@@ Every line that ended at 10 and has a test is broken by at least one example. No line in force at 11 is broken. `REFUND-056` has two tests and neither can break it.

**In the other direction** no model has disputes together with 12, 17, 20 or 21, so the table above rests on reading: every line at 11 or higher that names a line ended at 10 or below, or `R = 10`, was listed by script and read. The joined pair is the first thing that can run it.

## Pieces settled by hand

161 conflicts. 76 were left after the script, each in one of three shapes: a list of versions that both sides had grown; a formula of version 8 with an added term on each side; and world and engine lists that count kinds, lines or streams. The formulas of §6 to §10 of the disputes design stand on `refunds-design.md` §7 now: the due test, the full-balance test, the day's addition and the sum put back at a due day each take off what refunds and disputes take together, by T1 to T6.

## Checks

@@CHECKS@@

## Not verified

- The disputes lane's invariant checker knows no refunds. DV1 to DV11 beside a refund are judged only in `disputes_refunds.py runs`, by DV4, DV5 and VI2.
- E61 speaks of version 10 and is played by the lane's version 8 model. That versions 9 and 11 give the same tables without a dispute is shown by `disputes_refunds.py` on the refunds examples.
- The numbers of world §19 and of the sets `credentialed` and `standin-days` were counted by models without the versions beside them. Those places say so.
- `gym/card-year/third-model/disputes/vectors.json` is made by the lane's models, with no place for a refund.
- The marker for built lines (`[x]`) stands as before; nothing of version 11 is built.

## Changes to scripts

`disputes_a.py` has places where a second file adds refunds, and is unchanged in what it computes. `disputes_refunds.py` is new and holds T1 to T6 and the examples RD1 to RD11. `disputes_invariants.py`: DV11. `disputes_examples.py`, `disputes_check.py`, `disputes_prose.py`, `disputes_world.py`: the examples E95 to E97, their planted rows, and section numbers. `tokens_docs.py`, `front_docs.py`, `entry_docs.py`, `numbers_docs.py`, `interest_prose.py`: version lists, counts and section bounds that grew.
