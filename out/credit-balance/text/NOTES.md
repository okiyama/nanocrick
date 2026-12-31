# Version 14, payout of a credit balance and take-back of a refund: notes

Started 30 December 2026. Worktree `nanocrick-v14-text`, branch `cc/v14-text`, base `c9e66137`. Amounts in cents.

## Bytes on the base
REFUND `1`, `20..28`, `51`, `60..64` are free in version 9 (refunds-design 5.1, REFUND-020, -065). REFUND `28..32` stays free for chargebacks.

## Sources read as text, 30 December 2026
- eCFR issue 2026-12-22: 1026.11(a), 1026.2(a)(6), Supplement I comments 11(a)-1, -2, 11(a)(2)-1, 11(a)(3)-1, -2, 25(a)-1.
- Transaction Processing Rules, 9 June 2026: 2.11.1 (refund paragraph), 2.13, 2.13.2.

### Where they say something else than the draft
1. Rule 2.13 lets a refund be reversed "for the purchase Transaction amount" or adjusted for less *than the purchase*. The draft reads "for the whole amount" of the refund. A refund of half a purchase, taken back whole, is an adjustment for less in the manual's words, and one above its purchase (shipping) cannot be reversed above the purchase amount.
2. Day zero is the day of the clearing message at the network, not the day of crediting. 2.11.1 counts from the submission of the message, 2.13 from its business date.
3. Comment 11(a)-2 measures the amount "at the time the creditor is required to make the refund", which is the seventh business day. The draft pays on the fifth calendar day and reads the comment as "the day of the payout". A credit that arises between the two is not paid. See "days".
4. The payments draft at 6384f698 pays out up to one credit limit of a payment that can still come back. The rulings page says such a credit is not paid out.

## Every way to draw cash, before any model
Limit L = 100,000 unless said. K = 5,000,000. C cardholder alone, M merchant alone, CM together.

| # | Who | Way | Closed by, or open with a figure |
|---|---|---|---|
| 1 | CM | refund K credited, paid out, taken back next day | condition 5 (PAID_SINCE): refused. Owes 0 |
| 2 | CM | the same, killed between payout and take-back | the mark stands in the image: refused after a restart too |
| 3 | CM | take-back first, then the payout, in one step | take-backs are judged before the closed days: the payout sees the credit without K |
| 4 | CM | missing TICKs: one step credits a refund on the 8th and pays for the 6th; take-back on the 9th | a mark, not a comparison of days |
| 5 | CM | refund K, no payout, purchases K approved on it, take-back | condition 6: room would be L - K < 0: refused |
| 6 | CM | the same, the purchases already posted | the same |
| 7 | C | pays in K, buys K on it, asks; the holds are open on the pay day | pays min(credit, room): 100,000, owes 100,000 at most |
| 8 | C | the same on a payout nobody asked for | not made; next close |
| 9 | C, CM | pays in K, buys K, waits until the hold has ended, payout K, then the clearing | OPEN: owes K. The clearing is posted in full (version 4) |
| 10 | CM | refund K, purchases K on it, the merchant reverses the approvals the same day, take-back in time (no holds left), then clears after the reversal | OPEN: owes K. The term of the hold does not matter |
| 11 | M | a clearing nobody approved, or above its approval | OPEN, and needs neither payout nor take-back |
| 12 | C | two requests | one waits at a time |
| 13 | C | a request and six statements in one step | asked first; the close then finds 0 |
| 14 | C | request after the approval's first leg, second leg after the payout | the hold appears later: owes up to the approved amounts. Only a broken stream; WORLD.recon_breaks counts it |
| 15 | anyone | the run is killed after the payout is decided and before it is committed; decided again | same slot, same amount; payer rule 1 |
| 16 | anyone | the payer sees two images with the same payout | payer rule 2 (tag and slot) |
| 17 | anyone | the next run has the same slot numbers | the number holds the tag |
| 18 | C | a payment that is returned after its payout | needs payments completed; no payment can be returned before |
| 19 | CM | one refund under two numbers, both paid out | the merchant's side pays both: no loss to the issuer |
| 20 | C | request for an account that is not open | no payout; the request ends |
| 21 | CM | free credit: refund on the due day, taken back a day later, monthly | OPEN, stays within the limit |

Wider than the rulings page: "a purchase charged after its hold has ended" is one of five ways a clearing is posted without a hold that covers it: hold expired, hold reversed (10), final part already given, above the approval, never approved. One sentence covers all: what an account owes beyond its limit was posted without a hold, or is a late fee.

### 9 for one account and a year
Run by the judge (`credit_check.py cash`), on both models. HOLD_DAYS 7, K = 5,000,000 on the account for the year. In each round purchases of L + K = 5,100,000 are approved, nothing is cleared, the holds expire, the next ones are approved. A hold counts until the close of its last day, so a round takes 8 days: 366 / 8 gives 46 rounds that start (45 whole ones and the last), 46 x 5,100,000 = 234,600,000 approved, less the credit of 5,000,000: owes 229,600,000. The payout of K does not change this: a K that is paid out is no longer there for the next round. With reversals the term of the hold does not matter, and only the number of approvals bounds it: N = 1,024 gives 1,024 x 5,100,000 - 5,000,000 = 5,217,400,000.
My first figure by hand was 52 rounds and 260,200,000, or 265,200,000 with the payout. Both were wrong: the round is 8 days, and the payout adds nothing.

## Days
- Seven business days hold at least seven calendar days. R + N + 1 at 00:00 with N <= 6 is at latest the end of day R + 6. Never late, with TICKs.
- Script days.py: the seventh weekday after receipt lies 9 to 11 days on; if every day is a business day, 7.
- **Against the cardholder:** credit that arises after the pay day and before the deadline. Request on Fri 3 March 2028, pay day 8 March, seventh weekday 14 March. A refund of 5,000 credited on 10 March is a credit on 14 March, and comment 11(a)-2 takes the amount at that time. The draft pays nothing of it. A second request does.
- Missing TICKs: the day received is the day of the step. TICKs missing from 3 to 10 March: received 10 March, paid for 15 March, one day after 14 March.
- Six statements: over all start days of 2028 to 2031 and closing days 1 to 28, 151 to 184 days, never after six calendar months. (Draft: 152, for 2028 alone.) Seven: 39,564 cases too late.

## A fault in the draft: N = 0
A request in the window that the TICK at START_NS ends has the day START_DAY - 1. With N = 0 its pay day is START_DAY - 1, which no step closes. "The step that closes day R + N" never comes, the request waits for ever and blocks the place. Rule: the first closed day that is not before R + N.

## Found while the text was made
- A take-back judged after the closed days would miss a payout of the same step. Order: approvals, payments, refunds, take-backs, then closed days.
- A take-back plus a reversal needs no waiting for the end of a hold: rows 9 to 11 are one hole, "posted without a hold that covers it".
- Dead-letter reason for a slot behind version 9's table: 11 in version 14 where version 9 says 8 (RX2 and RX5), because those slot numbers now belong to PAYOUT slots.
- `credit_world.py`: a duplicate is drawn by the index of the refund and not by its amount; keyed by amount the pre-pass counted far too many places.
- A misreading that no stream showed: "paid on its pay day alone, never on a later one". Only a pay day before the first closed day (PAYOUT_DAYS 0) or missing TICKs show it. The streams with PAYOUT_DAYS 0 now begin with a request.
- Suspends of the laptop in the kernel log on 30 December: 10:59 to 11:06 and 14:14 to 15:12. No run of this area uses the wall clock.
- The payer that reads the live table was wrong on no stream at first, because every killed run was resumed and decided the same again. In every second stream the run now ends for good right after a step that paid; it is then wrong on 22 of 54.
- Five misreadings were silent on earlier generators (paid on the pay day alone, an aged payout in part, four bytes, the mark by days, the due test after a take-back). `credit_streams.py` now makes each situation on purpose.
