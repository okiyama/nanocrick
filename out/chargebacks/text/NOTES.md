# Chargebacks, rules version 23: notes while writing

Worktree `/home/julian/Projects/nanocrick-cb-text`, branch `cc/cb-text`, base `78a76198`. Everything in "Worked by hand" was written before any model of this version existed.

## The four things the draft assumed of disputes, checked against the text on the base

1. **An ending credits at most what is left at that moment: does not hold.** `DISP-052` applies the bound when the claim is taken in; `DISP-061` and `DISP-063` do not apply it again.
2. **The credit for the purchase stands apart, with its day: holds.** `credited`, `fee_credited`, `interest_credited`, `credited_on`. A verdict's day is the last day of its step, a lapse's its own.
3. **Only the debit after a refund lowers it, and that stands with the refund: holds** as far as nothing lowers it (`DISP-069`). The debit itself is written nowhere yet (T6 of `disputes-refunds-examples.md`).
4. **What an open dispute takes off a due test can be read for each purchase: in part.** The slot names the approval and has `disputed`; no field has the sum, and a dispute counts for a statement also after it has ended (`DISP-070`).

**The line the disputes text has to take at its fix round** (needed for refunds; this area no longer needs it for its own credits, see D2): "when a dispute with reason 1 or 3 ends, by a verdict or by lapse, `credited` is at most what is left of the approval at that moment: `posted`, less its credited refunds, less the standing credits of its ended disputes and of its ended exchanges". `DISP-124` then has to allow states 2 and 5 with a `credited` below `disputed` where the approval has a refund.

Pair example: 60,000 disputed, 60,000 refunded while it is open, upheld: without the line 60,000 + 60,000 come back for one purchase; with it the dispute ends with 0.

## Design points settled before the models

- **D1, days on the slot** are counted from `START_DAY`, as on a DISPUTE slot (the draft: since 1970).
- **D2, money that is in an open dispute is credited by the dispute.** The draft lets an exchange that ends credit the cardholder at once and the dispute find nothing left. Then (a) the disputed amount of the open dispute would be withheld and set aside a second time beside the credit, on every later test and day, and the slot has no field to say how much of it came back; (b) a cardholder who complained would lose the fee and the interest that 1026.13(e)(1) gives back with the purchase, because the merchant was silent first. So: an exchange that ends credits at most what is left less what is in open disputes; and a dispute that ends, with whatever verdict, credits at least what the merchant's side has finally given up and nobody has been credited yet. At the end the same money lies in the same place as in the draft, in every ordering (O6, O6b).
- **D3, the bit for a complete final part** is set by any step that posts to an approval whose final part has come and whose numbers have no gap. The draft: only by the step that posts the final part. No table says which step that was. The effect is wider by one case and safe: once 0 to the highest are there, every later part has a higher number.
- **D4, what a due test left out is stored** (12 bytes and 3 numbers on the CHARGEBACK slot). A later credit of a dispute judges old statements again, and what was open on a past due day cannot be worked out from a later table (`last_cycle_posted` is gone, a step behind missing TICKs has several days).
- **D5, `ANSWER_DAYS` is 1 to 50.** At most three due tests can then meet one exchange (design). The draft has 1 to 366.
- **D6, a day rule for messages**: as the draft, that of payments (in time when taken by the step that closes the last day, or an earlier one). A claim and a verdict go by the day of their timestamp. The difference shows only behind missing TICKs.
- **D7, a chargeback that waits for a dispute that lapses** is applied on the same closed day, after the lapse.
- **D8, places per account** are `H`, because `K(i, t)` is the kept fee of the disputes text.

## Worked by hand: one purchase, every way back

Statement 100,000: the purchase of 60,000 and 40,000 that nobody questions. Nothing is paid. All after the cut and before the next due day. *Balance*: what the account owes. *Asked*: what the statement asks for in full. *Bank*: what the issuer owes the merchant's bank for the purchase (below 0: the bank owes). *Issuer*: what the issuer has lost so far, `bank − (60,000 − refunds − standing credit)`. Thousands.

The rules used: left = posted − refunds − standing. Given up `G` = ended exchanges less what answers took. An exchange that ends credits `min(G − standing, left − in open disputes)`, not below 0. A dispute that ends credits the greater of its verdict and `min(disputed, G − standing)`, at most left. A refund is credited in full and its debit is what refunds and standing credit are above the posting, at most the standing credit. The issuer keeps of `G` at most standing + min(in open disputes, left).

| Ordering | Step | Balance | Asked | Bank | Issuer |
|---|---|---|---|---|---|
| all | before | 100 | 100 | 60 | 0 |
| O1 | claim 60 | 100 | 40 | 60 | 0 |
| | upheld 60 | 40 | 40 | 60 | 60 |
| | chargeback 60 | 40 | 40 | 0 | 0 |
| | silence: `G − standing = 60 − 60 = 0` | 40 | 40 | 0 | 0 |
| O2 | as O1, answer 60 | 40 | 40 | 60 | 60 |
| O3 | as O1 to the chargeback, refund 60, debit `60 + 60 − 60 = 60` | 40 | 40 | −60 | −60 |
| | answer 60 | 40 | 40 | 0 | 0 |
| O4 | as O3, silence: kept `min(60, 0) = 0`, 60 go back | 40 | 40 | 0 | 0 |
| O5 | as O1 to the credit, refund 60, debit 60 | 40 | 40 | 0 | 0 |
| | chargeback refused: standing − held = 0 | 40 | 40 | 0 | 0 |
| O6 | chargeback for want of approval 60 | 100 | 40 | 0 | −60 |
| | claim 60 | 100 | 40 | 0 | −60 |
| | silence: `min(60, 60 − 60) = 0` credited | 100 | 40 | 0 | −60 |
| | upheld: 60 | 40 | 40 | 0 | 0 |
| O6b | as O6, denied, withdrawn or silence of the issuer: `min(60, 60 − 0) = 60` | 40 | 40 | 0 | 0 |
| O7 | want of approval 60, claim 60, upheld 60 | 40 | 40 | 0 | 0 |
| | silence: `60 − 60 = 0` | 40 | 40 | 0 | 0 |
| O8 | as O7, answer 60 | 40 | 40 | 60 | 60 |
| O9 | want of approval 60, claim 30 upheld | 70 | 40 | 0 | −30 |
| | answer 30: `G = 30`, 0 credited | 70 | 70 | 30 | 0 |
| O10 | want of approval 60, claim 40 upheld | 60 | 40 | 0 | −20 |
| | answer 25: `G = 35`, 0 credited | 60 | 60 | 25 | 5 |
| O11 | want of approval 60, refund 20 | 80 | 40 | −20 | −60 |
| | silence: `min(60, 40) = 40` credited, 20 go back | 40 | 40 | 0 | 0 |
| O12 | want of approval 60, silence, credit 60 | 40 | 40 | 0 | 0 |
| | refund 60, debit 60, 60 go back | 40 | 40 | 0 | 0 |
| O13 | refund 20 | 80 | 80 | 40 | 0 |
| | claim 60, in dispute `min(60, 40) = 40` | 80 | 40 | 40 | 0 |
| | upheld 40 | 40 | 40 | 40 | 40 |
| | chargeback 60 refused, 40 applied | 40 | 40 | 0 | 0 |
| O14 | claim 60, refund 60 | 40 | 40 | 0 | 0 |
| | upheld: at most left, 0 | 40 | 40 | 0 | 0 |
| O15 | want of approval 60, claim 60, refund 20 | 80 | 40 | −20 | −60 |
| | upheld: at most left, 40 | 40 | 40 | −20 | −20 |
| | silence: 0 credited, `60 − 40 = 20` go back | 40 | 40 | 0 | 0 |
| O16 | claim 60, denied (still withheld to the next due day) | 100 | 40 | 60 | 0 |
| | want of approval 60 | 100 | 40 | 0 | −60 |
| | silence: 60 credited; not taken off beside what is withheld | 40 | 40 | 0 | 0 |
| O17 | want of approval 60, claim 60, denied: `G = 0`, 0 credited | 100 | 40 | 0 | −60 |
| | answer 25: `G = 35` credited; 25 of the denied claim still withheld | 65 | 40 | 25 | 0 |
| O18 | want of approval 60, claim 20, silence: `min(60, 60 − 20) = 40` | 60 | 40 | 0 | −20 |
| | denied: `min(20, 60 − 40) = 20` | 40 | 40 | 0 | 0 |
| O19 | approved 60, posted 60, reversed 60 after it: nothing moves, the excess is now 60 | 100 | 100 | 60 | 0 |
| | want of approval 60 | 100 | 40 | 0 | −60 |
| O20 | of the 60 only 40 stand on the statement (80 in all); want of approval 40 | 80 | 40 | 0 | −40 |
| | a part of 20 is posted late, after the cut | 100 | 40 | 20 | −40 |
| | silence: `min(40, 60) = 40` credited, the old part first | 60 | 40 | 20 | 0 |

Each ordering that paid twice under "each area limits itself" (O4, O5, O6, O12, O14, O15) ends with a balance of 40, which is what nobody questioned. The issuer loses only what an answer took (O2, O8) or credited without having it given up (O10).

## The day after a credit balance was paid out

Limit 100,000; 5,000,000 paid in; a purchase of 5,000,000 approved; its hold runs out on 9 January; the balance is paid out on 12 January; the claim comes on 15 January and is posted over the limit. The account met every minimum, so it is in good standing: 3.15.1 has the issuer accept the claim, and an order to contest it is refused with "no right". The cardholder bought for 5,000,000 and owes them. If the account were past due the part would not fit the open-to-buy of 100,000 either, and the whole 5,000,000 could be contested.

## The base has a blocking fault (B1 of `out/v11/text-inspect/INSPECT.md`)

`DISP-071`, `074`, `075` and `084` take money that is claimed again off twice. Two lines here rested on 071 and 084: what a due test leaves out, and how much of it still counts after a later dispute credit. Both now read one figure, `D(p, i, t)`, what the disputes take off a statement for one purchase, and none of the terms behind it. What is left of a purchase is this area's own rule and rests on no line of disputes. 074 and 075 are not used here. `NEED-OF-DISPUTES.md` has the lines asked for, and one difference: the inspection's rule for a later refund takes back more than the rule for chargebacks does. The base still has the fault, so streams with money claimed again are right here only as far as version 11 is.

## Added after the models ran

- **One order of events more**, O19 of the design (O19 above became RB32 there): approved for nobody, 60 posted; want of approval 60; claim of 60; the answer takes 25, so 35 are given up and wait for the dispute; denied: 35 credited. Balance 65, asked 40, bank 25, issuer 0. *Asked* is 40 because a denied amount is still left out of the test after its notice.
- **Two amounts held on one due day** (RB55). 60,000 posted, 20,000 in dispute, 30,000 contested. Left out: 30,000 in all, 10,000 of them by the exchange. A sum would give 50,000. No example told the two apart before.
- **A chargeback for a dispute leaves nothing out** (RB56). The credit has already lowered the statement.
- **Two orders for one dispute while the first still waits** pass a desk that looks at judged exchanges only. A well-formed stream has one unjudged order for a purchase at a time.

## Fix round: worked by hand before a model ran

- **A withdrawn claim, made again (RB57).** 60,000 and 40,000 posted on 1 January. The bank takes 25,000 of a chargeback of 60,000, so 35,000 are given up, and the withdrawal of 16 January credits them. The same claim on 10 February is opened for `60,000 − 35,000 = 25,000`. Nothing is set aside after the withdrawal: 2 to 14 February give `55,000 × 13 = 715,000`. Under the other reading the claim is a duplicate, and 25,000 would be set aside each day.
- **A late part on the due day (RB58).** S0 is missed. On 24 February, the due day of S1, the last closed due test is still that of S0: not in good standing, `100,000 − 47,500 = 52,500` free, 60,000 not covered. My first draft named the wrong request numbers; the amounts stood.
- **Two postings in one cycle (RB59).** 10,000 old, 50,000 new; the credit of 60,000 leaves out 10,000 of S0.
- **Reversed in full and posted (RB60).** `flags` is `4 + 2 + 64 = 70`.
- **Each bound by itself (RB61).** `100,000 − 60,000 − 20,000 = 20,000` for want of approval; `60,000 − 40,000 = 20,000` for a dispute.

## Last round: worked by hand before a model ran

Rate 0 throughout.

- **No order, a claim withdrawn inside a step of five days (the inspector's case, over the final layout).** 60,000 and 40,000 on 1 January, claim of 60,000 on the 5th, payment of 10,000 on the 10th, withdrawn on the 29th; no TICK from 27 to 30 January; `DAYS = 30`. S0 asks for 40,000 and gets 10,000. 2 to 24 January and 25 to 28 January: `100,000 − 10,000 − 60,000 = 30,000` on `23 + 4 = 27` days. 29 and 30 January: 90,000. Sum `30,000 × 27 + 90,000 × 2 = 990,000`. With nothing set aside on 26 to 28 January it is `30,000 × 24 + 90,000 × 5 = 1,170,000`.
- **The same with an order, so that the withdrawal credits a part (over the final layout).** Chargeback of 60,000 for want of approval on 5 January, claim on the 8th, answer of 25,000 on the 12th, the rest as above. 35,000 are given up and credited in the step of the withdrawal: state 3. 26 to 28 January: `100,000 − 10,000 − 35,000 − 25,000 = 30,000`; 29 and 30 January: 55,000. Sum `30,000 × 27 + 55,000 × 2 = 920,000`. With the day from `credited_on`, which is the last day of the step, 30 January: `30,000 × 28 + 55,000 = 895,000`. With nothing set aside in the step: `30,000 × 24 + 55,000 × 5 = 995,000`.
- **A chargeback beside two claims (RB62, RB63).** The inspector's values, worked again: on 24 January the disputes leave out `20,000 + 15,000` when both were open together and the greater of the two, 20,000, when not; the exchange 20,000 both times. S0 asks for 45,000 or 60,000 and gets 45,000.
- **A claim above what an open chargeback leaves (RB64).** 60,000 posted, 20,000 contested, 50,000 claimed: opened for 50,000. On the due day 10,000 are left of the purchase, so the exchange leaves out 10,000 and not 20,000.
- **A claim made and credited after the due day, in its step (RB65).** 60,000 contested, 40,000 credited on 27 January, the due test of the 24th made after it: `min(60,000, 20,000 + 40,000) = 60,000` left out. Of these `60,000 − 40,000 = 20,000` still count beside the credit, and S0 asks for 0.
- **Withdrawn and credited in full (RB66).** 60,000 given up by silence, claim withdrawn: state 2. The same claim again finds nothing left, 11 and not 9.
- **Credited before the cut (RB67).** S1 has `100,000 − 40,000 = 60,000`; of the contested purchase 20,000 stand on it; it asks for 40,000. My first draft had the wrong last day to answer (2028 is a leap year); the amounts stood.
