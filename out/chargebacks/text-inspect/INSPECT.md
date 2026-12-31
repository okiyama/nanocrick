# Inspection of rules version 23 (chargebacks), the text

**DO NOT MERGE.** Code lanes must not start from `77cde989` as it stands. Two findings of this text block, each with a small closing change, and the base under it has its own known blocking fault. The money itself is right: I found no cent created or lost in any test.

Inspected: `78a76198..77cde989` on `cc/cb-text` (the author's head `02cb8ab3`, the same tree). My model was written from the text before I read either of the author's; its base part is the model of version 11's inspector, not the author's. Paths are under `docs/intent/gym/card-year/` unless they start otherwise. Amounts are cents unless a table says thousands. "Base" marks a fault that is not this text's.

## Blocking

### C1. Five earlier lines that hold at version 23 forbid what version 23 does

**Whose fault.** This text's. The author's list of 37 bounded lines leaves them out, and no preamble excepts them.

| Line | What it says at 23 | What version 23 does |
|---|---|---|
| `NC-GYM-CARD-PROOF-186` `[x]`, no version | in a well-formed stream the checker reports a violation when an approval has a flag set | `CHARGEBACK-046` sets `FINAL_COMPLETE` on every purchase whose final part has come without a gap; the world of version 23 also makes well-formed claims without approval, above it and after it (`WORLD-634`, `-647`) |
| `NC-GYM-CARD-WORLD-486`, "7 or higher" | the table of a generated stream has no approval with `flags` other than 0 | the same |
| `NC-GYM-CARD-RULES-LIFE-008` `[x]`, "4 or higher" | bits 3 to 7 of `APPROVAL.flags` stay zero | bit 6 is `FINAL_COMPLETE` (`CHARGEBACK-031`) |
| `NC-GYM-CARD-RULES-SETTLE-049` `[x]`, no version | a TICK leaves bytes 0 to 47 of every APPROVAL slot unchanged | a posting writes bytes 32 to 39 (`CHARGEBACK-032`, `-045`) |
| `NC-GYM-CARD-ENGINE-TICK-040`, "7 or higher" | the same | the same; `ENGINE-TICK-060` allows it |

`LIFE-079` ("7 or higher": the post rule leaves `flags` of an open approval unchanged) needs the same look, since the final part is posted while the approval is open.

**How it is known.** By reading, and by a run of the author's generator with the author's model A (`model/oldlines.py`). On the author's plain set, with no irregular claim, no tip and no order, 2,665 of 3,118 posted approvals end with a flag set, and 424 of 426 TICKs change bytes 0 to 47 of an approval. An invariant checker built to `PROOF-186` therefore reports a violation on every ordinary run of version 23. The Rust place is `gym/card-year/src/proof/check.rs:35`, which the author's list for builders does not have.

**Smallest closing change.** End `SETTLE-049`, `LIFE-008`, `ENGINE-TICK-040` and `WORLD-486` at 22 (on the refunds and acquirers branches `SETTLE-049` already ends lower) and give each its counterpart for 23: bits 3 to 5 and 7 stay zero; bytes 0 to 31 and 40 to 47 stay unchanged. For `PROOF-186` say at 23: no flag but bit 6 on an approval, or, where the stream has irregular claims, name `approval_flags` as skipped. Except `FINAL_COMPLETE` in `LIFE-079`.

### C2. A claim that the cardholder withdrew bars the same claim, once a chargeback gave part of it

**Whose fault.** This text's: `CHARGEBACK-075`, read with `DISP-049`. On the disputes text of today (`da318e69`) it is the same: `DISP-062` lets the credit through, and `DISP-049` still exempts state 6 alone.

**What is wrong.** `CHARGEBACK-075` gives a withdrawn dispute state 2 or 3 when the merchant's side had given something up. `DISP-049` finds a later claim a duplicate unless the earlier one is in state 6. `disputes-design.md` §5.1 says: "A claim that was withdrawn can be made again."

**The case.** 60,000 posted and contested for want of approval; the cardholder claims 60,000; the bank's answer takes 25,000; the claim is withdrawn. The dispute ends in state 3 with 35,000. The cardholder then claims the remaining 25,000 for the same reason and is refused as a duplicate (state 9). Without the partial answer's credit the same second claim is opened. My model and both of the author's agree (`model/c1.py`). In the same way the withdrawn remainder of 25,000 goes on being set aside as after a denial, although `DISP-096` ends that at once for a withdrawal.

**Smallest closing change.** At version 23 read `verdict` = 3 in place of state 6 in `DISP-049` and `DISP-096` (on the disputes text of today `DISP-140`), and add the case as an example. The verdict stands on the slot already.

### Base. Money claimed again comes off twice

This text stands on `78a76198`, whose fault B1 (`out/v11/text-inspect/INSPECT.md`) is inside every version 23 stream in which money is claimed again. The disputes text has had two fix rounds since. The section "For the fix round and the join" says what this text must change to stand on it. None of that is a reason for a round by itself, but its item 1 would be a contradiction at the merge.

## For the fix round and the join

These points come from texts that moved after this one was written: disputes at `da318e69`, refunds at `0a0e6de1`, statement completeness at `eeabad44`. Take them along in the round that C1 and C2 need.

**What I ran.** I put the rules of the first fix round (`d68ac8cf`) under my version 23 (`model/fixbase.py`). All 2,079 values of the 51 examples with a stream stay, and no sum breaks. Of 150 random streams 3 differ: one with money claimed again, and two with a claim withdrawn behind missing TICKs, which that round changed on purpose. The second round (`da318e69`) I have read and not run.

**Disputes**

1. **Say that an exchange's credit is no correction in the sense of `DISP-144` and `DISP-145`.** `DISP-144` judges cut statements again, with their fees, "when an amount is credited that a cut statement of the account had asked for". `DISP-145` asks every text that brings such a correction, "one that is no dispute", to enter it. Read plainly that takes in an exchange's credit and contradicts `CHARGEBACK-072` and HR-B13 (forks 4 and 5).
2. `CHARGEBACK-040` and `-074`: name the exchanges' `credited` as the amounts that `DISP-142` leaves open ("what the merchant's side has given back"). `DISP-052` goes back to "11 or higher". `CHARGEBACK-113` is replaced by `DISP-143`.
3. `CHARGEBACK-075`: `DISP-061` and `-062` now leave room for a greater credit, so take their end at 22 back and state only the greater amount. There the state follows from the credit before the cut of `DISP-143`; here it follows from what is credited.
4. `D(p, i, t)` is now said by `DISP-139`: its `L(i, t)` with only the disputes about `p`. Define it so. `CHARGEBACK-078` still looks behind it.
5. `L(i, t)` of `CHARGEBACK-079` and `-080` has the same name and arguments as that figure and means another one. Rename it. `DISP-084`, which this text ends at 22, has a new wording.
6. `CHARGEBACK-085` caps what is set aside for a purchase. `DISP-096` now gives one figure for several disputes about the same money, by `H` of `DISP-141`. Write the cap on that figure.
7. The additions for kinds 18 and 19 (`sent_s`, `answer_s`, bytes 0 to 31 of a CHARGEBACK slot) belong on `DISP-147` to `-149`, which replace `WIRE-016`, `WIRE-017` and `INTEREST-012` from 11 on.
8. `CHARGEBACK-096` against the reworded `DISP-124`: most of it is said there, and "state 2 exactly when `credited` is `disputed`" is no longer true. `CHARGEBACK-106` to `-108` must name DV10 and DV11 (`DISP-151`, `-152`).
9. Design §13: the first and the fourth need are now given.

**Refunds**

10. `REFUND-022`, `-054` and `-065` hold from 9 on without an end. They keep bytes 36 to 39 of an approval, bit 6 of its `flags` or bytes 28 to 31 of a REFUND slot unwritten, so they need the same bound as the lines of C1. `REFUND-062` and `-064` (V2, V4) lower the balance by the whole refund; at 23 it is the refund less its debit, and no waiting line says so for these invariants.
11. `refunds-design.md` line 337 still says that the refund goes first and only the rest of the disputed amount comes off as well. Read literally it gives 110,000 for RD3. 80,000 is right: 40,000 refunded and 30,000 claimed fit beside each other in the 100,000 posted, and 1026.13(d)(1) does not allow asking for the 30,000. BR3 here agrees with 80,000.

**Statement completeness.** `statement-design.md` §7.5 and §13 give *counts as missed* for good standing, and `CHARGEBACK-120` asks for exactly that. The further reason for returning a fee is still a need.

**Which rules here rest on the faulty lines.** The author says none rests on `DISP-071`, `-074`, `-075` or `-084`. That is imprecise: `CHARGEBACK-078` to `-081` read them through `D`, `T` and `E`, `-080` replaces `DISP-084`, and the charges that `-075` returns go through `DISP-090` to `-092`. Of the four unbounded lines, this text rewords `WIRE-016`, `WIRE-017` and `INTEREST-012`; `INTEREST-055` it does not touch and does not need.

## Not blocking

| Id | Place | What is wrong | Closing change |
|---|---|---|---|
| N1 | `CHARGEBACK-100` (VB4), second clause | "What is given up is at most the standing credit and what is in dispute" is false once refunds are on the tree. Chargeback 60, silence, refund 60: given up 60, standing 0. No waiting line says so, and the checker would report a right table | Add a line beside `CHARGEBACK-110` to `-113`: less what went back to the bank |
| N2 | design §13, table, "It starts no new time to send an order" | False when the reversal ends a standing hold. Approved 100,000, a part of 60,000 on day 0, reversed to 30,000 on day 8, `SEND_DAYS` 10: an order on day 15 is accepted, because `settled_s` moved. For a purchase already cleared the sentence holds | Limit the sentence to a cleared approval |
| N3 | design §8, `CHARGEBACK-075` | A dispute that is **denied or withdrawn** returns the fee and interest of the purchase when the merchant's side has let the money go. 60,000 at 24.99%, nothing paid, contested and won in silence: without a claim 13,207 of fees and interest stay; with a claim that is denied, or made and withdrawn, the account ends at 0. The design says only "worse off than one who complains" | State it, and put it to the specialist with forks 2, 4 and 5: a claim that failed decides about the fee |
| N4 | design §8, `CHARGEBACK-110`; BR7 | Under the surplus rule a merchant's bank can win although the merchant has refunded. 60,000 posted, 30,000 credited after a dispute and charged back, the merchant refunds 30,000 (debit 0), the bank answers 30,000. The cardholder has 60,000 and the issuer has lost 30,000. That is right if two different halves were meant, and wrong if the refund was for the disputed half. The table cannot tell | Say so in §8 and in fork 8 |
| N5 | design §15.1, last row; comment 13(c)(2)-2 | The comment allows the reversal after a merchant's credit only if the remaining credits cover the error and no charge comes from the timing. The text does not name these two conditions. It meets both, since refund and debit fall in one step | Name them |
| N6 | `CHARGEBACK-082` | It can be read with the subtraction inside or outside "the greater of 0" of `DISP-102` | Say inside |
| N7 | `CHARGEBACK-087` | With missing TICKs `ended_day` can lie after the closing day of the statement that lists it, so a printed statement can carry a later date | State it |
| N8 | design §4.1 | The reason why three places suffice leaves out that the step which applies an order closes earlier due days too. The conclusion holds: at most three in my search of all day patterns, with missing TICKs (`model/places.py`) | One sentence |
| N9 | design §12.1 | 29 wrong programs pass every invariant. 28 of them need not: see hard place 6 | Four more checks |
| N10 | `chargebacks_prose.py`, `lines_check.py` | No check reads the values in a requirement line. Eight lines changed in their sense and eight facts changed in the prose passed every script (see the plants) | None in the text. Builders should know that only the examples guard the lines |
| N11 | examples | None has a late part posted on the due day of a statement that follows a missed one, two postings to one approval in one cycle that a credit then splits, or an answer stamped exactly at `END_NS` | Three short examples |

## The eleven hard places

**1. Who holds the money.** For each purchase I kept four holders (cardholder's debt, refunds, issuer, merchant's bank) from the records alone, beside my model and the author's two. On the 51 examples with a stream: 262,070 checks, 0 broken. On 400 streams of my own: 0 differences between the three models, a restart after every barrier changes nothing, 1,056,260 checks, 0 broken. The other five examples (RB47 to RB51) have no stream and pass too. One purchase with refunds, by exhaustion to five events (33,039 states, `model/joined.py`): nothing created or lost. It cannot be made to fail except in VB4's wording (N1).

**2. "An ending may credit more than its verdict."** The cardholder is never credited money that the issuer neither holds nor chose to give, and at rest the issuer never keeps a cent of the merchant's. Both hold in every state of the search. A denied claim is credited exactly with what the merchant's side gave up. What it costs is N3.

**3. Fork 8, the surplus rule.** `CHARGEBACK-110` and the pair file can be played on the joined line; the order of refund and dispute credit changed no balance in 252 pairs. A purchase of 60,000, by hand:

| Case | Events | Debit | Cardholder has back | Bank is owed | Issuer lost |
|---|---|---|---|---|---|
| Refund before the credit | claim 60,000; refund 60,000; upheld: 0 left, 0 credited; an order for the dispute is refused, no right | 0 | 60,000 | 0 | 0 |
| Refund after the credit | upheld 60,000; refund 60,000; the order is refused, nothing left to recover | 60,000 | 60,000 | 0 | 0 |
| Between chargeback and answer | upheld 60,000; order 60,000; refund 60,000: the bank is at −60,000 | 60,000 | 60,000 | silence: 60,000 go back, 0. Answer 60,000: 0 | 0 |

When a refund was already issued the merchant's bank can answer with the amount, and any answer in time wins, or stay silent, and the surplus goes back unasked. The text gives it both (BR2, BR3). The message carries no reason, so "credit already issued" cannot be told from any other answer. N4 is the case where this costs the issuer.

**4. Terms and edges** (`model/edges.py`; three models agree on each).

| Edge | Result |
|---|---|
| Order on day 60 after the cause; day 61 | in time; late (state 6) |
| Answer on the last day; the day after | wins; silence stands, credited, marked `ANSWER_LATE` |
| No TICK over the last day to answer | every answer taken by the next step counts, however late its stamp |
| No TICK over the last day to send | the order is judged by the first day of the step, so it is accepted too |
| Two orders, 20,000 answered, then 40,000; 40,001 | accepted; refused (state 7) |
| Parts of 25,000 and 35,000: 35,000; 35,001 | accepted; refused |
| Late part of 10,000 after the final: 10,000; 10,001; a part that was overtaken | accepted; refused; no ground (state 5) |
| Purchase reversed after posting | the excess becomes contestable (RB32); N2 for the term |

**5. The unreported stand-in approval.** Without version 6 nothing on this tree can set the bit that `CHARGEBACK-041` reads. The text may claim only that the table then shows no approval and an order has a ground, and that a set bit takes the ground away, as RB22 shows with a planted bit. It says so. That a report in fact sets the bit, also after the posting, and that the two misreadings are then found by streams, belongs to the joined line and has to be on its list as open.

**6. Misreadings that pass every invariant.** 29 is the author's count of those that some stream shows. The two about stand-in approvals pass as well, since no stream shows them. The table names the ten that move the most money on the examples (balance or what the bank is owed, one example each), and the check that sees them. I ran the checks on tables alone (`model/silent.py`); the right program breaks none.

| Wrong program | Moves | Example | Check that would see it |
|---|---|---|---|
| A chargeback for a dispute needs the last day before the one allowed | 60,000 | RB13 | J |
| The days to charge back run from the claim | 60,000 | RB13 | J |
| An order is as late as the last day of its step | 60,000 | RB15 | J |
| An open chargeback bars a claim | 60,000 | RB37 | DV11 of the later disputes text, once its "left" is that of `CHARGEBACK-040` |
| An order does not wait for its dispute | 60,000 | RB18 | J |
| A day more to charge back | 40,000 | RB13 | J |
| The days to charge back run from the second of the step | 40,000 | RB14 | J |
| Every late claim can be contested | 30,000 | RB28 | C |
| The final part itself is a ground | 30,000 | RB28 | C |
| Money that the issuer holds can be charged back again | 30,000 | RB36 | J |

- **J**: an order judged between two barriers with one TICK between them has the state that the lines give on the later table. This is for orders what DV11 is for claims.
- **C**: `not_covered` rises by the part posted exactly when the earlier table shows a late part that the account could not honour, or `FINAL_COMPLETE`.
- **O** and **N**: what a due test left out, and the new part of a credit, worked out again from the later table when one TICK lies between.

The first five move the most, and an example catches each: RB13, RB13, RB15, RB37 and RB18. Of all 29, C sees 10, J 11, O 4 and N 3. That leaves only "an open chargeback bars a claim"; the check named for it in the table is my reading and was not run.

**7. RB54 to RB56 by hand.** I worked RB42, 44, 46 and 52 to 56 from the text before any model ran. All equal the page and my model. The three values that the author corrected after his models are right.

**8. Fees and interest.** While a claim is open, the disputed amount is not asked for, no fee arises on it, and its interest is set aside, as 13(d)(1) asks. Upheld: the related fee and interest come back. Denied with nothing given up: the amount is asked for again only after the notice, as 13(g) requires. For an order without a claim the due test leaves the amount out while the exchange is open, interest runs on and stays, and a fee charged before the order stays. 1026.13 does not reach that case, since there was no notice. The text departs from no clause here. N3 is the consequence it leaves unsaid.

**9. The 37 reworded lines.** By script (`model/lines.py`): 3,188 ids before, 3,383 after, 195 new, all `[ ]`, none lost or double, no marker changed. Each of the 37 only gets an end at 22 or a clause for 23. What is missing is C1. **Mid-year:** "refused" is right. `cc/year-change-text` at `79daa218`, §3, demands the same kinds and number of slots in both versions, and version 23 adds a kind. The change is therefore impossible and not merely not offered.

**10. Side by side.**

| Area | The case that most needs a rule | In this text |
|---|---|---|
| Acquirers | an order takes money from the unassigned bank, and a surplus goes back before the banks' day closes | yes, §10, `CHARGEBACK-114` to `-116`. The invariants VQ3 and VQ4 there gain a term, as `cc/acq-text` says itself |
| Merchant refunds | N4, and the clause of VB4 (N1) | the first in BR7 as numbers, the second not |
| Payments completed | a payment comes back after its due day, so good standing (`CHARGEBACK-043`) and what a test left out were judged on money that never came | **no sentence** |
| Account changes | the due day or closing day moves while an exchange is open, so the 28 days between due days behind the three places are no longer sure | **no sentence**. An account is never closed there, so a credit after closing does not arise |
| Statement completeness | a statement with the mark that does not count as missed | yes, `CHARGEBACK-120` |

**11. Rust.** At the head, in a clone, under the lock, on 31 December from 12:00:47 to 12:04:44, after the suspend had ended: `--lib` 826 passed, `proof-core` 234, `proof-errors` 74; 0 failed, 4 ignored. The load was 10 to 13. By my search, the author's two places are the only Rust tests that read a changed document.

## Terms and reasons: cited or house

| Statement | Which it is |
|---|---|
| Only the issuer starts; the money moves with each message; the bank may accept or answer | cited, overview 3.1, 5.1. Confirmed |
| 30 days of protection for an estimate and 7 for others; expired approvals count as 0 | cited, manual 2.8. Confirmed. The count from the last change of the approval is a house rule and is called one |
| A late claim must be accepted in good standing or if it can be honoured | cited, 3.15.1. Confirmed; what the two words mean is a house rule and is called one |
| 30% for tips | cited, 3.3.1, United States text. Confirmed. For every purchase, and after a final approval: house, called so |
| All of a larger excess is contestable | house. The manual supports it: it asks a further approval for all above the approved amount |
| No clearing after the final part | cited, 2.10.1.1. Confirmed. That it is a ground is house, called so |
| The issuer answers for a stand-in approval | cited, 2.2.2. Confirmed |
| Money kept by error goes back | cited, 2.20. That this is such a case, and that it goes unasked, is house, called so |
| 60 days from the cardholder's notice | cited, general rules 6.2.3. Confirmed; the departure is stated |
| 60 days to send, 30 to answer, at most 50 | house numbers, called so. The overview has 30 days of silence for pre-arbitration alone (5.2), and the text does not claim more |
| Silence loses; one answer ends the exchange; an answer in part; the day of a message | house, called so |
| The credit stays with the cardholder | comment 13(c)(2)-2 supports it after the time limit; before it, house, called so. Comment 13(c)-2, cited for `CHARGEBACK-076`, is about correcting without investigating and is weak support |
| "Chargeback" in 1026.12, 1026.13 and their comments | absent, as the text says |

I found no house number dressed as the network's, and no network is named in any added specs line.

## The forks

1. **Who credits in silence while a claim is open: the dispute.** I agree. The cardholder waits longer and gets the fee and interest back with it.
2. **A denied claim is credited when the merchant's side gave up.** I agree on the purchase: otherwise the issuer collects twice for one sale. That the fee and interest follow (N3) is a second decision and should be asked apart.
3. **The issuer bears a lost chargeback.** Safe under the regulation. An issuer that credits provisionally would, within its time limit, charge the cardholder again; the specialist should say which is meant to be shown.
4. and 5. **Interest and an earlier fee stay.** No rule asks for their return. They are hard to defend to a customer whose purchase nobody stands behind, and the desk has no message to return them until statement completeness is on the tree.
6. **60, 30, 30%.** Reasonable as settings. Real times differ by reason.
7. **The day of the step.** Harmless with daily TICKs. It favours the sender when they are missing.
8. **The surplus rule.** I agree: it alone gives the same total in either order. N4 is its price.
9. **An unreported stand-in approval can be contested.** Right as an account of what the issuer knows. The merchant's bank wins by answering.
10. **A part after the final one is contestable in full.** Defensible. The exception for a part that was overtaken is needed and is there.

## The author's evidence, run again at the head

| Command | Result |
|---|---|
| `examples`, `raised`, `planted`, `vectors` | 56 of 56 with 2,343 values each; 1,924 and 0 unnoticed; 20 of 20; 90 and 0 differences |
| `chargebacks_money.py`, `chargebacks_prose.py`, `prose mutants` | 17,520 orders without a fault; 0 wrong, 667 and 0 unnoticed; 0 wrong |
| `chargebacks_world.py` | as stated; sha256 `4f4782bc…b1e923` |
| `misreadings 5` | 61 of 63 shown by a stream and an example, the two about stand-in approvals by RB22 alone; 31 pass every invariant, the 29 of the page and those two |

**How independent it is.** The author's model A loads version 11's A and model B version 11's B, so both carry the base's fault. All examples, invariants and checks have one author, and the invariants use model A's arithmetic. Before judging version 11's invariants the checker blanks the new approval bytes and clears `FINAL_COMPLETE`, which is why the runs never met C1.

**Errors of my own, planted one at a time** (`model/plants.py`): 40, of which nothing noticed 19.

| Where | Planted | Noticed by |
|---|---|---|
| model B | 19 | an example 13. Only the author's streams 4 (an exchange for a dispute counted as contested; the open-to-buy held against all that was posted; `last_cycle_posted` not added up; a claim cut without the open claims). Nothing 2 (an answer stamped at `END_NS`; good standing on the due day itself, tried on 30 seeds) |
| examples | 4 | the models 3; a false title was not noticed |
| prose of design, world and decision page | 9 | 1, a setting of the world. Not noticed: 60 days as 61, 30 as 29, a wrong manual rule, a wrong comment number, a wrong field, a wrong bit, "the cardholder bears" for "the issuer bears", 50 as 51 |
| requirement lines | 8 | nothing |

## Edge audit

I took 30 of the 195 new lines by a fixed random draw (20 `CHARGEBACK`, 10 of the other leaves) and read each with only the lines it names.

**One real fork.** `WORLD-637`: the generator writes no claim "for an amount above what is left". One builder leaves the claim out, another lowers its amount, and the ingress differs in bytes. Design §18.2 says that it is left out, and the pinned digest (`WORLD-640`) would show it. Put "leave out" into the line.

**Known faults in the draw:** `CHARGEBACK-046` against `LIFE-008` and `-079` (C1), and `CHARGEBACK-100` (N1). Outside the draw, `CHARGEBACK-082` is a fork (N6).

**More than one behaviour.** In the draw: `CHARGEBACK-003`, `-046`, `-100`, `-107`, `WORLD-642`. By a search over all `CHARGEBACK` lines also `-004`, `-006`, `-031`, `-032`, `-060`, `-097`, `-098`, `-102`, `-103`.

**A layout or a list of cases:** `CHARGEBACK-013`, `-027`, `-029`, `-034`, `-036`, `-047`, `-049`, `-054`, `-058`, `-097`, `-098`; and `WORLD-634`, which refers to a table of the design. `-049` is the one to split: it adds three things to the order of a step, each testable by itself.


## Merge collisions

- New numbers in `ENGINE-OPS`, `-TICK`, `-SETTLE`, `-RUN`, `PROOF` and `WORLD` are taken on most other text branches. `RULES-CHARGEBACK`, VB and HR-B are free everywhere.
- Allotment, by script on every text branch: kinds 18 and 19, APPROVAL `32..40`, 51 and `flags` bit 6, REFUND `28..32` are as given. APPROVAL `32..36` and 51 are shared with merchant refunds, with the same meaning in both.
- Lines changed here and on other branches (as of 30 December): `LIMIT-048`, `WIRE-007`, `-013`, `-106`, `-124`, `WIRE-016`, `-017`, `INTEREST-012`, `ENGINE-OPS-102`, `ENGINE-TICK-053`, `-054`, `-057`; and on the disputes text `DISP-052`, `-061`, `-062`, `-084`, `-124`, `-133`.
- For the builders, beside the author's list: `src/proof/check.rs:35` and `:162` (`PROOF-186`).

## Not verified

- `CHARGEBACK-110` to `-120` against the real texts of versions 9, 13, 14, 19 and 22 on one tree. My search of refunds is a model of one purchase without days.
- Any run of version 23 on `da318e69`. The digest of the set `chargebacks` and every value with money claimed again must be computed anew there.
- The guide to chargebacks, which is not public.
- My reading of the later disputes, refunds and statement texts is not an inspection of them.
- I did not read the prose of proof §20 and world §18 line by line, beyond what the scripts and the searches for flags touched.
