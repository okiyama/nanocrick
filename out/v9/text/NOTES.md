# Version 9, merchant refunds: notes of the text lane

Base `cc/v7-text` at `8836746e`, branch `cc/v9-text`. This part was written before any model of version 9 existed.

## 1. Cases worked by hand, before any model

Setting: account 0, cycle day 1. S0 is cut by the TICK of 2 January 00:00 and due on 24 January (tested by the TICK of 25 January 00:00). S1 is cut by the TICK of 2 February 00:00. Fees 3,000 first, 4,100 again, never above the required amount. Minimum of a balance `b`: 0 for `b <= 0`, else `min(b, max(2,500, b/100 + fee))`. All amounts in cents.

Rule as tested: `left = max(0, S0 - old parts since the cut)`, `required = min(minimum, left)`, fail when `paid < required`, `fee = min(amount, required)`.

Two ways to split a refund that names a purchase with `E` posted before the current cycle and `L` in it:
- **newest first** (the draft): `new = min(amount, L - new parts taken)`.
- **oldest first**: `new = min(L - new parts taken, amount - max(0, E - given back of E))`, at least 0.

They differ only where both `E` and `L` are above 0.

### 1.1 The review's cases

| Case | S0 | Bought since | Refund | New | Old | Left | Required | Paid | Result | Owed before payments |
|---|---|---|---|---|---|---|---|---|---|---|
| W1 | 60,000 | 0 | 60,000 old purchase | 0 | 60,000 | 0 | 0 | 0 | passes | 0 |
| W2 | 60,000 | 60,000 | 60,000 new purchase | 60,000 | 0 | 60,000 | 2,500 | 0 | fee 2,500 | 60,000 |
| W3 | 60,000 | 0 | 58,000 old | 0 | 58,000 | 2,000 | 2,000 | 0 | fee 2,000 | 2,000 |
| W4 | 60,000 | 10,000 | 60,000 old | 0 | 60,000 | 0 | 0 | 0 | passes | 10,000 |
| W5 | 60,000 | 0 | 60,000, nothing posted | 0 | 60,000 | 0 | 0 | 0 | passes | 0 |
| W6 | 2,500 | 60,000 | 61,000 new | 60,000 | 1,000 | 1,500 | 1,500 | 0 | fee 1,500 | 1,500 |
| W7 | 60,000 | 0 | 70,000, nothing posted | 0 | 70,000 | 0 | 0 | 0 | passes | -10,000 |
| W8 | 60,000 | 60,000 | 60,000 unnamed | 0 | 60,000 | 0 | 0 | 0 | passes | 60,000 |
| W9 | 60,000 | 0 | 60,000 old | 0 | 60,000 | 0 | 0 | 60,000 | passes | 0 |
| W10 | 60,000 | 0 | 58,000 old | 0 | 58,000 | 2,000 | 2,000 | 1,999 | 1,999 < 2,000, fee 2,000 | 2,000 |
| W11 | 60,000 | 60,000 | 60,000 unnamed | the records of W8 | | | | | passes | 60,000 |

In every row `left <= owed` where owed is above 0 and `required` is 0 where nothing is owed. Both splits give the same rows, since no purchase of W1 to W11 is posted in two cycles.

### 1.2 Cases of my own

| Case | What happens | By hand | Verdict |
|---|---|---|---|
| H1 | 100,000 bought 1 Jan, 40,000 refunded 1 Jan 15:00 | S0 = 100,000 - 40,000 = 60,000, minimum 2,500; the refund is in cycle 0 and takes nothing off in cycle 1; unpaid: fee 2,500 | right |
| H2 | 60,000 bought 1 Jan, refunded 1 Jan 23:30 | credited by the step that cuts, before the cut: S0 = 0, minimum 0, no test | right |
| H3 | the same, refunded 2 Jan 00:30 | S0 = 60,000; old 60,000; left 0; passes; S1 = 60,000 - 60,000 = 0 | right |
| H4 | cleared 1 Jan 23:30, refunded 2 Jan 00:30 | posted by the cutting step into cycle 0, so old as in H3 | right |
| H5 | authorized 1 Jan, cleared 2 Jan 10:00 (10,000), refunded 5 Jan; 60,000 other on S0 | posted in cycle 1, so new: left 60,000, fee 2,500; S1 = 60,000 + 10,000 - 10,000 + 2,500 = 62,500; minimum 625 + 2,500 = 3,125 | right; the day of the charge counts, not of the sale |
| H6 | 60,000 on S0, refunded 24 Jan 23:30 | credited by the step that tests: left 0, passes | right |
| H7 | the same at 25 Jan 00:30 | tested first: fee 2,500; refund `AFTER_TEST`; S1 = 60,000 + 2,500 - 60,000 = 2,500, minimum min(2,500, 25 + 2,500) = 2,500 | the merchant was late, the cardholder pays; owned up to |
| **H8** | an order in two parcels: 12,000 posted 1 Jan (all of S0, minimum 2,500), 18,000 on 3 Jan; **the first parcel goes back**, 12,000 | newest first: new 12,000, old 0, left 12,000: **fee 2,500**. Oldest first: old 12,000, left 0, passes. Owed 18,000, none of it on a statement yet | **the draft's split charges a fee to somebody who sent back all the statement asked for** |
| H9 | as H8, the second parcel goes back, 18,000 | newest first: new 18,000, left 12,000, fee 2,500. Oldest first: old 12,000, new 6,000, left 0, passes; owed 12,000 | oldest first lets a minimum of 2,500 pass once; the effect of W8 |
| H10 | as H8, everything goes back, 30,000 | both: new 18,000, old 12,000, left 0, owed 0 | right |
| H11 | as H10 in two refunds, 12,000 and then 18,000 | newest: new 12,000 then 6,000, old 0 then 12,000. Oldest: new 0 then 18,000, old 12,000 then 0. Sum 18,000 and 12,000 either way | the order of refunds decides nothing once all is back |
| H12 | as H8, 11,999 back | oldest: old 11,999, left 1, required 1, fee min(3,000, 1) = 1. newest: left 12,000, fee 2,500 | right to the cent |
| H13 | as H8, 31,000 back | new 18,000, old 13,000, `OVER_REFUNDED`; left 0; owed -1,000 | right |
| H14 | H8 with 48,000 of other purchases on S0 (60,000) | newest: left 60,000; oldest: left 48,000; required 2,500 both | the split matters for the minimum only when little is left of the statement; for the full balance it matters always |
| H15 | 30,000 on S0, paid 10 Jan; 40,000 bought 5 Jan: S1 = 40,000; on 5 Feb the first purchase is refunded | old 30,000 although long paid; left 10,000, required 2,500; owed 10,000 | right |
| H16 | as H15 with 30,000 bought 5 Jan and 10,000 more on 4 Feb | S1 = 30,000, old 30,000, left 0, passes; owed 10,000, none of it asked for yet | right |
| H17 | 60,000 on S0, 60,000 bought 5 Jan, refunds of 40,000 and 30,000 for the new one | new 40,000 then min(30,000, 20,000) = 20,000; old 0 then 10,000, `OVER_REFUNDED`; left 50,000; owed 120,000 - 70,000 = 50,000; fee 2,500 | right |
| H18 | 60,000 on S0; in one window a payment of 2,000 and a refund of 58,000 | left 2,000, required 2,000, paid 2,000: passes; balance 0 | right, and the order in the step decides nothing |
| H19 | no TICK from 24 Jan 12:00 to 26 Jan 06:00; refund of 60,000 on 26 Jan 05:00 | the step credits first and tests the due day afterwards: passes; `credited_day` = 21,209 (26 Jan), no `AFTER_TEST` | as payments are treated behind missing TICKs |
| H20 | no TICK until 2 Feb 00:00; refund of 60,000 on 1 Feb 12:00 | credited in cycle 1, then test of 24 Jan passes, then S1 = 60,000 - 60,000 = 0 | right |
| H21 | 60,000 on S0; refund of 10,000 on 5 Jan, its purchase of 10,000 cleared on 6 Jan | `NOT_POSTED`, old 10,000 for good; left 50,000, fee 2,500 | right here |
| H22 | as H21 with S0 = 8,000 | left 0: passes, although 8,000 are owed | the effect of W8, owned up to |
| H23 | refund of 10,000 on 1 Jan, purchase cleared 2 Jan; 60,000 other on 1 Jan | S0 = 50,000; the refund stands on S0, nothing off in cycle 1; unpaid: fee 2,500; S1 = 50,000 + 10,000 + 2,500 = 62,500 | right |
| H24 | approval of 20,000 of 2 Jan never cleared, expired by the TICK of 9 Jan or 10 Jan; refund of 20,000 on 10 Jan; clearing on 12 Jan | `NOT_POSTED`, old; the clearing is posted in full with the mark of a late one; the two cancel out | right |
| H25 | 60,000 on S0, 57,499 / 57,500 / 57,501 back | left 2,501 / 2,500 / 2,499; required 2,500 / 2,500 / 2,499; unpaid fees the same; with 2,499 paid the first two fail and the third passes | right at the edge |
| H26 | S0 = 60,000 unpaid: fee 2,500, S1 = 62,500, minimum 3,125; on 10 Feb all 60,000 back | old 60,000, left 2,500 (the fee), required 2,500, unpaid: fee min(4,100, 2,500) = 2,500; S2 = 62,500 - 60,000 + 2,500 = 5,000 | a fee is asked for a fee alone; it is owed, so the rule holds; the earlier fee stays (question 11) |
| H27 | 60,000 on S0, 2,500 paid 10 Jan, all back 15 Jan | left 0, passes; balance -2,500; S1 = -2,500, minimum 0 | right; the credit is carried |
| H28 | W9, then 60,000 or 60,001 bought on 28 Jan | S1 = 60,000 - 60,000 - 60,000 + 60,000 = 0, minimum 0; or 1, minimum 1 | right |
| H29 | S0 = -5,000 after an overpayment; 60,000 bought, 60,000 back unnamed | minimum 0: nothing to test | right |
| H30 | the account is not open; refund of 10,000 | `NOT_POSTED` or no mark; balance -10,000 | right, as a payment |
| H31 | one refund slot twice, 5,000 and then 7,000, in one window or in two | 5,000 credited once | right |
| H32 | 30,000 authorized, 10,000 reversed, 20,000 cleared, all in cycle 1; refund of 25,000; S0 = 60,000 | posted 20,000: new 20,000, old 5,000, `OVER_REFUNDED`; left 55,000; owed 60,000 + 20,000 - 25,000 = 55,000 | right |
| H33 | a purchase in three parts, 10,000 in each of the cycles 0, 1 and 2; refunds of 10,000 in cycle 1 and 15,000 in cycle 2 | in cycle 1: E 10,000, L 10,000: old 10,000. In cycle 2: E 20,000, given back 10,000, L 10,000: old 10,000, new 5,000 | right |
| H34 | W8 repeated in cycle 2: S1 = 60,000, again 60,000 bought and refunded without a link | S1 asks 2,500, left 0, passes again | 60,000 owed for ever without a minimum, as long as a new purchase is returned without a link in each cycle. Owned up to by the draft |
| H35 | the merchant names the new purchase although the old one came back | new: fee 2,500 although the old one was returned | the link is taken at its word |
| H36 | a refund after the last cycle close of the run | credited, on no statement | right |

### 1.3 What the hand work says

1. *Never more than is owed* holds in every case. Reason: owed before payments = (new balance - old parts) + (bought since - new parts). New parts of an approval are never above what it had posted in the cycle, so the second bracket is at least 0.
2. **The draft fails its own tie-break in H8.** It rests on "between two stories with the same records the tie is broken for the cardholder", and breaks it the other way for a purchase cleared in parts on both sides of a cut. The smallest repair is the split *oldest first*. It needs no byte more: `E = posted - last_cycle_posted`, and what earlier refunds gave back stands in the REFUND slots. Its cost is H9.
3. Late merchants (H7), wrong links (H35) and missing links (H34) are the places where the outcome depends on the merchant. The first two go against the cardholder, the third for them. No rule can see more than the records.


## 4. Documents saved on 30 December, searched for refunds

- Switch Rules of 16 December 2025, 5.4.14: since 17 October 2025 a refund's authorization request and/or clearing has a field with the link identifier of the purchase. One sentence without a verb. So a missing link should be rarer than the 100 in 1,000 that the generator invents. The rule stays: the fewer links are missing, the cheaper is the reading for the cardholder.
- Mastercard Rules of 1 December 2026: refunds only in connection with gambling (5.1.2.2), surcharges (5.12.2.5) and dual-currency details. Nothing for the issuer's side.
- Chargebacks Made Simple, 6.1: a cardholder can be credited twice, by a chargeback and by a merchant's refund. Belongs to disputes; design section 11 says that the refund goes first.
- Security rules for merchants, quick reference booklet, subscription papers: nothing.

## 5. A case the misreadings asked for

RF53: a refund counts for one statement. 60,000 on S0, 58,000 back and 2,000 paid in January, 30,000 bought on 20 January. S1 = 60,000 + 30,000 - 2,000 - 58,000 = 30,000. On 24 February left 30,000, required 2,500, nothing paid: fee min(3,000, 2,500) = 2,500, balance 32,500. A program that takes the January refund off again finds 30,000 - 58,000 < 0 and passes. No earlier example showed that. Both models agreed at the first run.

Three more misreadings showed on the streams and broke no example. Each got one, worked out before the models ran; both agreed at the first run.

- RF54, a waiting refund gives no credit at intake. 60,000 posted, 60,000 waiting at 10:30: open to buy 1,000,000 - 60,000 = 940,000, so 960,000 is declined with code 2. After the step at 11:00 it is approved: 1,000,000 - 960,000 = 40,000. Minimum on 1 February 1% of 960,000 = 9,600.
- RF55, `AFTER_TEST` also where the minimum was paid. 60,000 - 2,500 = 57,500 on 25 January, 10,000 back on 26 January (day 21,209): 47,500, marks 4.
- RF56, the day of the message is not the day of the credit. Message 10 January 12:20 (second 10 x 86,400 + 44,400 = 908,400), next TICK 12 January 06:00: credited_day 21,195.

Two misreadings are rare on the streams: "a refund of the last window before the due day comes too late" shows first on the 525th stream (seed 524) and "the late fee is bounded by the printed minimum" on the 125th (seed 124). The examples catch both (RF15; RF3 and five more), and the set `refunds` has 2 fees below the printed minimum.

## 6. Fix round: the examples RF57 to RF61, RI11 and RI12, worked by hand

- **RF57, an unnamed refund uses up no purchase.** 1 January: 14,000 for slot 10 and the first parcel, 12,000, of slot 9. S0 = 26,000, minimum 2,500. 3 January: the second parcel, 18,000. 8 January: 12,000 back without a link, old in full. 10 January: 20,000 back for slot 9. E = 12,000 with nothing given back, L = 18,000: old 12,000, new 8,000. All refunds of slot 9 are 20,000 of 30,000: no mark. Left 26,000 - 12,000 - 12,000 = 2,000, required 2,000, unpaid: fee 2,000. Balance 26,000 + 18,000 - 32,000 + 2,000 = 14,000. Counting the unnamed one among those of slot 9: E is used up, new 18,000, left 12,000, fee 2,500, mark 1. Taking it off the new pot: new 0, left 0, no fee.
- **RF58, the day before the range.** Stamp `OPEN_NS`, so `refund_s` 0. The TICK at `START_NS` credits it in cycle 0. `credited_day` = (S - 1) / DAY_NS = 21,183. S0 = 60,000 - 5,000.
- **RF59, the greatest amount and a foreign issuer.** 60,000 - 99,999,999 = -99,939,999; open to buy 1,000,000 + 99,939,999 = 100,939,999.
- **RF60, numbers 1 and 2 left out.** 60,000 - 10,000 - 20,000 = 30,000. 25 January: fee 2,500; S1 = 32,500, minimum 325 + 2,500 = 2,825.
- **RF61, over a cut.** 40,000 back in cycle 0 (S0 = 20,000), 30,000 in cycle 1: 70,000 for 60,000, the second marked, the first not. Balance -10,000.
- **RI11, a purchase and its refund in one late step, free cycle.** Step of 13 January 06:00 closes 10, 11 and 12 January. Cycle purchases 50,000, new part 20,000, fresh 20,000 of which 20,000 came back: 30,000 on each day. 30,000 x 20 (5 to 24 January) + 60,000 x 23 + 90,000 x 8 = 2,700,000. Taken off twice: 60,000 less, 2,640,000.
- **RI12, the same in a charged cycle.** 61,860 on each of the 29 days from 2 February to 1 March: 1,793,940.

All values were worked before a model ran. Both models agreed on RF57 to RF61 at the first run; the layer for interest agreed on RI11 and RI12 at the first run.
