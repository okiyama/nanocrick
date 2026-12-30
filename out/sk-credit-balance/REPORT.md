# Credit balance payout and refund take-back: report on the decision draft

30 December 2026. Branch `cc/sk-credit-balance`, commit `3dbadb09`, base `c73a4fde`, not pushed. One new file, `docs/intent/gym/card-year/decisions/credit-balance.md`. Documents only; no Rust, no requirement line, no model.

**Engine change: none needed.** This comes from reading `engine-design.md`, not from code. Only the option of writing a payout on the egress (A4, not recommended) would need one: record emission from a tick handler, `engine-design.md` §8 row 4.

## The untested idea of one flag bit

It fails as a record. The missing amount on a statement is indeed the sum of the cycle's payouts when everything else is right. But two payouts look like one, nothing explains the balance between two cuts, and a payment that was lost would pass as "paid out" (case X5). It works only if payouts happen at a cycle close and always down to 0, which excludes the payout on request.

## Questions

Written out in §6 of the draft, with what each rests on.

| # | Question | Recommended | Reversing later |
|---|---|---|---|
| 1 | A numbered record per payout? | Yes | expensive |
| 2 | Amount as it stands on the payout day? | Yes | cheap |
| 3 | Paid in full although approved purchases are still open? | Yes | cheap |
| 4 | Five calendar days after the request? | Yes | cheap |
| 5 | Six months counted as six statements in a row in credit? | Yes | moderate |
| 6 | Money that came in recently is paid with it? | Yes | expensive |
| 7 | Any amount, even one cent? | Yes | cheap |
| 8 | Request accepted without proof of sender, since it can name no destination? | Yes | moderate |
| 9 | Request ends when there is nothing to pay on its pay day? | Yes | cheap |
| 10 | Take-back of a refund: whole, until the day after it was credited? | Yes | moderate |
| 11 | Issuer always agrees when those conditions hold? | Yes | cheap |
| 12 | Taken back before the due day: original minimum due after all? | Yes | cheap in bytes |
| 13 | Taken back on the due day: cardholder spared fee and interest? | Yes | cheap in bytes |
| 14 | Paid out, then taken back: cardholder owes it? | Yes | cheap in bytes |
| 15 | Payout counts as done once decided; no returned checks, no tracing? | Yes, a stated gap | moderate |

**Look hardest at 14, 3 and 12.** They decide money and no source read speaks to them.

## Numbers and bytes

| | Needed | Found free |
|---|---|---|
| Record kinds | two | 13 and up, if tokens take 12 |
| Slot kind | one; `Q + ceil(C / k)` slots per account, 7 with the defaults and 13 cycles | |
| REFUND slot | `1`, `20..28`, `51`, `60..64`, `legs` bit 1, a `state` value, a `marks` bit | `1..4`, `20..48`, `60..64`; `51` only if `credited_cycle` is one byte, which the refunds draft does not say |
| Response codes, STATEMENT, LEDGER, AUTH, APPROVAL, WORLD | none | see §2 of the draft |
| Version | one, 14 as planned | |

- `slot_count` changes, so **no run can change into this version in mid-year**.
- When I looked, the parallel drafts (second rate, chargebacks, approval kinds, stand-in completion, entry limits, statement) had no commits, so clashes over kinds could not be checked.
- The two halves can be landed separately if you want smaller versions.
- D-003, D-150 and D-151 of the register are what this draft takes up. I did not edit the register.

## How each source was read

| Source | How |
|---|---|
| 12 CFR 1026.11, .7(b), .5(b)(2), .2(a)(6), .12(e), .21 and their comments; Supplement I searched for "credit balance" | eCFR API, issue 2026-12-22, read as text. The SHA-256 of .5, .7, .11, .12 and Supplement I equal the registry's |
| 12 CFR 1026.25(a), comment 25(a)-1; 1026.8 | same issue, read as text; not in the registry comparison |
| 15 U.S.C. 1666d | govinfo PDF, edition 2024, read in full |
| Transaction Processing Rules, 9 June 2026 | the text copy: refund passages of 2.11.1, 2.13 to 2.13.2, 3.14, 3.14.1. Searched for "credit balance" and "overpay": nothing. The US additions to 2.11 were not read in full |
| U.S. Bank help page KB0096266; CFPB "Ask" page 42 | fetched 30 December 2026 and read. Help pages, not agreements |
| Nationwide Bank cardholder agreement, CFPB collection no. 7975 | the clause on credits was read; undated, probably old |

**To fetch by hand:** nothing refused a download. Useful would be a current cardholder agreement with a clause on credit balances. U.S. Bank's agreement of June 2026 was searched and has none under that name.

## Checked by script, by the author alone

- The sixth close comes 152 to 184 days after the credit starts, never after six calendar months (all start days of 2028, closing days 1 to 28); with 7 closes 182 to 215 days, with 5 closes 121 to 153.
- Cases S1 to S5 under all five readings were recomputed and agree with the hand values. S6, choice C, X1 to X6, L1 to L4, T1 to T6 and K1 to K4 were worked by hand only.
- 200,000 random small accounts under the refunds draft's rule for old and new parts: a payout without a take-back never made a due test or the full-balance test fail.

## Not verified

- Nothing was built or run. Nobody but its author has read the draft.
- Free bytes come from the drafts of versions 6 to 12, not from final texts.
- "225 of 1,000 accounts in credit" and "account 75 for 186 days" are taken from the earlier notes and were not rerun.
- The generator's rates are invented.
- That issuers pay out in spite of open holds is an inference from one help page that names only posted items.
- Whether state law speaks to credits of  or less was not looked at.

# Revision

30 December 2026, after `REVIEW.md` and the coordinator's calls. Commit `09e3536f` on `cc/sk-credit-balance`, on top of `3dbadb09`; not pushed. The parts above describe the first version. Documents only; nothing was built.

## Decide first

1. **The reviewer's cure for finding 2 does not close the hole.** Refusing a take-back after a payout (H2) leaves this: limit 100,000, a refund of 5,000,000, no payout, purchases of 5,000,000 approved on the raised open-to-buy, take-back the next day. The account owes 5,000,000 (case K6). I added a second condition that you did not call: a take-back is refused when the account would end over its limit (H4, question 16). In a scratch model of 20,000 random small accounts with payouts under O3, balance plus holds went over the limit in 19,134 with H2 alone and in none with H4, with or without H2.
2. **With H4 in place, H2 only decides who bears a payout within the limit**, the merchant or the cardholder. It is kept as called.
3. **One hole stays open and is not mine to close.** A purchase charged after its hold has ended is posted in full by version 4, also over the limit. Credit 5,000,000, purchases of 5,000,000 approved, holds end after seven days, payout, then the clearings: 5,000,000 owed. O3 sees no hold any more. The draft names it as given up and as a need from the area that treats late clearings (chargebacks).

## The findings

| Finding | Checked | Done |
|---|---|---|
| 1.1 day received | Holds: the first version stored the stamp only | `received_day` is stored in the request place. "Received" is the day of the settlement window everywhere, as for payments. Tables with cases on each side of midnight for the request and the take-back |
| 1.2 cash machine | Holds: 5,000,000 per round, 20,000,000 in four; at most 6,399,999,936 for one account with 64 refund places. Under H2 the same stream costs the issuer 0 | H2, and H4 beside it |
| 1.3 open holds | Holds | O3 for asked payouts, seven cases (V1 to V7). Written as a departure: the comment speaks of purchases or other debits *to the account* that lower the credit, and an open approval has done neither. An aged payout is made in full or put off to the next close, because a part payout would collide with its place |
| 1.4 places | Holds; my sentence on forged requests was false | One request waits at a time; the place of a payout follows from its day. No count to exhaust, no dead letter, no parameter `Q`. Costs 64 slots per account for a year (about 3% more than its 2,048 approvals) instead of 6. Given up: a request made before there is a credit, while an earlier one waits |
| 1.5 marked past due | Holds (M1) | The relief stays for the minimum, the fee and the mark; it goes for grace when the take-back comes before the due day. Seven cases, across a due day, a close and missing TICKs. The required amount can only fall after the cut, so whoever paid it once is safe |
| 1.6 early take-back | Holds | Refused and marked when its refund has not come by the end of its own window. It names its refund by the slot (account and refund number) and the whole amount |
| 2.1 bytes | Settled by the allotment | Bytes as allotted. The day at `60` is kept instead of one bit, because the statement shows it |
| 2.2 free credit by a refund on the due day | Holds | Stated under choice G and as given up |
| 2.3 interest | Holds; figures recomputed: 1,578 and 1,512 cents | The need names the place and the amount to subtract |
| 2.4 underpaid payout passes | Holds | "exactly", with the held-back case |
| 2.5 `N = 7` | Holds | Range 0 to 6 |
| 2.6 run tag | Holds | The number of a payout is run tag and slot |
| 2.7 returned payments | Holds | A need from payments completed, with the case. The bank page's sentence on research was added |
| 2.8 "whole" | Holds | Both rules cited; day zero owned up as a house choice; "whole only" is a question |
| 2.9 restricted flag bit | Holds, on X5 itself | Sentence corrected |
| 2.10 to 2.12 | Hold | Stated: waits in the final table; index work for the card year's engine leaf; the second duplicate stays old |
| 2.13 | Holds: `year` has 12 cycles | New sizes use 12 |
| Section 7, playing the payer | Good | Added to the attack as a check |

**Put differently from the reviewer.** He says H2 needs no byte. It needs one bit: after missing TICKs one step can credit a refund on the 8th and then make a payout due on the 6th, and a comparison of days would let the take-back through.

**Your wording on open holds.** "Does not pay out what open holds still claim" could also mean credit less all holds (O2). I took O3 as the reviewer defines it: holds are set against the unused limit first. The two differ in V2 and V7.

**The manual on who bears it.** 2.11.1 makes the issuer's agreement a condition even inside the day, so refusing is within the rule. After the day there is no way back in clearing. It does not say who bears an error inside the day when the money has gone; the draft calls that an inference.

## Final questions

| New | Old | Question | Recommended |
|---|---|---|---|
| 1 | 1 | A numbered record per payout? | Yes |
| 2 | 2 | Amount as it stands on the payout day? | Yes |
| 3 | 3, **changed** | Keep back what open approvals beyond the limit still claim? | Yes, a departure |
| 4 | **new** | Put an aged payout off whole in that case? | Yes |
| 5 | 4 | Five calendar days? | Yes |
| 6 | 5 | Six statements in a row? | Yes |
| 7 | 6 | Recent money included? | Yes |
| 8 | 7 | Any amount? | Yes |
| 9 | 8 | No proof of who asked? | Yes |
| 10 | **new** | One request waits at a time, others change nothing? | Yes |
| 11 | 9 | A request ends when there is nothing to pay? | Yes |
| 12 | 10 | Take-back until the day after crediting? | Yes |
| 13 | 10, **split off** | Whole amount only? | Yes |
| 14 | 11, **changed** | Issuer agrees, except in 15 and 16? | Yes |
| 15 | 14, **changed** | Refused when a payout followed? | Yes |
| 16 | **new** | Refused when the account would end over its limit? | Yes |
| 17 | 12, **changed** | Lower minimum stays, no fee and no mark? | Yes |
| 18 | 12, **split off** | Taken back before the due day: full balance needed for grace? | Yes |
| 19 | 13, **changed** (grace only) | Taken back on the due day: grace kept? | Yes |
| 20 | **new** | Refused when its refund has not come? | Yes |
| 21 | **new** | A corrected take-back after a refusal? | Yes |
| 22 | **new** | Cardholder learns of it from the next statement only? | Yes, a gap |
| 23 | 15 | No returned payouts? | Yes, a gap |
| 24 | 15, **split off** | No tracing? | Yes, a gap |

**For the specialist first:** 15 with 14 and 16, then 3, then 17 and 18.

## Not closed, and why

- The late clearing above: another area's rule.
- Payout of a payment that is then returned: payments completed comes after this area. Until it lands no payment can be returned, so nothing is lost before then.
- Free credit by a refund on the due day, taken back the day after: every rule tried allows it. It stays within the credit limit.
- Nothing checks which merchant sent a take-back, as nothing does for a refund.
- A copy of an early take-back that comes within the day after the refund is accepted; it cannot be told from a new one.

## Not verified

- The cases Q, V, T, M and K were worked by hand, by me alone. The scratch model covers the limit and the places of payouts and leaves out clearings above or after the hold, fees, interest and missing TICKs.
- The size of 64 slots per account was computed, not measured.
- Whether a notice to the cardholder is required when a refund is taken back was not searched for beyond the rules already read.
- Nobody else has read the revised draft.
