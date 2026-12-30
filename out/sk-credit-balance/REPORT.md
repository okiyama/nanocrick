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
