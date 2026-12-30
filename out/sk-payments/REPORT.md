# Payments completed: report on the draft

Draft: `docs/intent/gym/card-year/decisions/payments.md` on `cc/sk-payments`, worktree `/home/julian/Projects/nanocrick-sk-payments`, base `c73a4fde`. One commit, not pushed. Documents only.

**No engine change is needed** (`crates/**`, `conformance/**`). By reading, not by a build.

## Questions (numbers as in section 6 of the draft)

| # | Question | Recommended | For the specialist first |
|---|---|---|---|
| 1 | A slot for each payment | yes | |
| 2 | Start refused below `2 × C + 8` places per account | yes | |
| 3 | A payment beyond the last place is a dead letter, not credited | yes | |
| 4 | A payment is always returned whole | yes | |
| 5 | A return before its payment waits for it | yes | |
| 6 | A return with the wrong amount is refused and marked | yes | |
| 7 | The statement shows payment and return as two items | yes | |
| 8 | The minimum is tested again after a return, up to the end of the next cycle | yes | **yes** |
| 9 | At most one late fee per cycle, also with two missed minimums | yes | **yes** |
| 10 | For the repeat amount, lateness counts in the cycle of the return | yes | **yes** (inference) |
| 11 | A fee a cycle late is limited to the lesser of the two minimums already due | yes | |
| 12 | Returned after the close: interest from the day of the return only | yes | **yes** |
| 13 | Returned before the close: full-balance test remade by the ordinary rule | yes | |
| 14 | A credit is paid out although its payment could still come back | yes | |
| 15 | No hold on new money | yes, stated omission | |
| 16 | No returned-payment fee | yes, stated omission | |
| 17 | A fee found out by a return may fall on an account now in credit | yes | |
| 18 | LEDGER `32..40` zero and free from this version on | yes | |
| 19 | No change into this version in mid-year | yes | |

Question 17 breaks a sentence of the tree and of the refunds draft: "a late fee never uses up a credit balance". It needs a decision, not just a nod. The alternative costs one mark in the slot.

## Numbers and bytes (nothing claimed)

| Needed | Found |
|---|---|
| one record kind | 20, held for this area in `ALLOCATION.md`. `PAYMENT` keeps 5, but is addressed to its own slot |
| one slot kind, PAYMENT | 32 places per account in `year`: 32,000 slots, 2 MB, 1.6% more |
| one bit of `LEDGER.grace` (byte 57) | bits 2 to 7 are zero in the interest text. **Not in `ALLOCATION.md`; please allot** |
| one run parameter and manifest line | places per account |
| response codes, bytes of STATEMENT, APPROVAL, AUTH | none |
| set free | LEDGER `32..40` from version N. Versions 3 to N−1 keep it. Only `card.network` may write it at intake |
| letters | VQ, unused by the drafts I know of |

## What others have to know

- **Statement completeness** takes the PAYMENT slot from here. The first bytes (`legs` 0, `amount` 4, `state` 48, `credited_cycle` 50, `credited_day` 52) are where its draft has them.
- **Interest:** V26 and V27 must allow for the new bit. V30 no longer needs the stream.
- **Refunds, disputes:** what was left, or in dispute, on a past due day must be computable later.
- **Second rate:** must say which balance rises when a payment comes back after a close.

## Sources

| Source | How read |
|---|---|
| 12 CFR 1026.5, .7, .10, .11, .13, .52 to .55 and Supplement I, eCFR issue 2026-12-22 | downloaded as text; the passages named in the draft read |
| 12 CFR 229.31, 1005.6, 1005.11, same issue | downloaded as text; 1005.6 and 1005.11 read for their time limits only. A first request got HTTP 406 with the message that compression is required; sent again with compression, as the message asks |
| Transaction Processing Rules, 9 June 2026 | searched for payments; 6.1, 6.1.1, 6.1.2, 6.11.7 read in part. The search found nothing on a cardholder paying the bill from a bank account |

The eCFR text puts the late fee at $8 with no higher repeat amount. The draft keeps the card year's 3,000 and 4,100, as the rules do.

**To fetch by hand:** the Nacha Operating Rules on return time frames, https://www.nacha.org/rules (I did not try to download them; address from memory). No value rests on them.

## Checked and not checked

- The late fees of choices F and G, the interest of choice I (I1 to I3 and the never-paid figure) and the full case of section 4 come from a small Python model that I wrote. It reproduces 930 for interest example E1. The I4 column is separate arithmetic.
- All other tables (A to E, H, J, K, L and return with refund) are worked by hand. A partial run of the model agrees with choice H1.
- **One author, one model, no second reader.** The model has no refunds, disputes or payouts, and one TICK a day.
- Not verified: the claim that version N gives the same balances and statements as N−1 on ordinary streams; the effect of missing TICKs; that a remade test can be computed from the refund and dispute slots; the rates of returns (invented).
- `cc/sk-second-rate`, `cc/sk-account-changes` and disputes were searched for payments, not read whole.
