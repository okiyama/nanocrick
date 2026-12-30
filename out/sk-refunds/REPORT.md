# Merchant refunds: report on the decision draft

30 December 2026. Branch `cc/sk-refunds`, one commit, base `c73a4fde`. One new file, `docs/intent/gym/card-year/decisions/refunds.md`. Documents only: no Rust, no requirement line, no model.

## What it recommends

A refund is one cleared record with a numbered slot of its own (`F` per account, 64 by default). It names an approval, or none. It is credited in full at the next settlement step and marked where it does not fit. It is no payment, but a refund of a purchase already on the statement lowers what that statement asks for. The statement lists refunds from their slots, so STATEMENT needs no byte.

## Questions for Julian

Each is written out in §6 of the draft for a payments specialist, with what it rests on.

| # | Question | Recommended | Reversing later |
|---|---|---|---|
| 1 | Own numbered slot per refund, fixed number per account? | Yes | expensive |
| 2 | Cleared only, no refund authorization (a departure from rule 2.13.1 for the US)? | Yes | moderate |
| 3 | May a refund name no purchase and still be credited? | Yes | cheap |
| 4 | Credited in full even above the purchase, or for one never posted, expired, declined? | Yes, marked | moderate |
| 5 | Not a payment: the minimum stays due unless less than it is left? | Yes | cheap in bytes, changes outcomes |
| 6 | Only a refund of a purchase already on the statement lowers its minimum and helps grace? | Yes | cheap in bytes, changes outcomes |
| 7 | Late fee and interest charged earlier stay? | Yes | expensive |
| 8 | Counts from the day of receipt, not the day of return? | Yes | expensive once interest runs |
| 9 | Credit balance still carried, no payout? | Yes for now; payout after six months as the next small version | cheap to moderate |
| 10 | No taking back a refund sent by mistake? | Yes, stated | moderate |

**Look hardest at 5 and 6.** No source that was read speaks to them, and they decide fees. If refunds are ignored, an account whose only purchase was refunded in full pays a late fee while it owes nothing. If every refund counts, buying and returning something avoids any payment.

## For the coordinator

- **Numbers.** Version 9, so disputes becomes 10 (`RULINGS-LIST.md` item 5 has disputes at 9). Record kind 11, which the same item pencils in for tokens; tokens would take the next. No response code, no `legs` bit, no STATEMENT byte or `flags` bit.
- **APPROVAL byte 51** is claimed: the cycle of the first posting. Version 7 has to leave it free, and its first posting is what will write it. The provisional disputes text wanted the byte for nearly the same meaning.
- **I10 is kept.** Refunds are derived from a new slot kind and not from a second STATEMENT slot. This also keeps the one-bit idea for a payout alive, which subtraction would have used up.
- **`slot_count` changes**, so no run can switch into this version in mid-year (as with disputes).
- **Interest** has to know refunds in three places: the day's balance (also in a free cycle), the full-balance test, and the unpaid part charged when grace is lost.
- **No index exists** for the decisions directory, and the other drafts were not linked from any document, so nothing was linked. The source registry in `card-year-design.md` §8.1 still grades the Mastercard manual as read in summary; I did not edit it.

## How each source was read

| Source | How |
|---|---|
| 12 CFR 1026.12(e), 1026.11(a), 1026.7(b)(3), 1026.54, and their comments | opened at the eCFR API, issue 2026-12-22, and read as text |
| 12 CFR 1026.13 | section read; comments read from 13(b) to 13(f) |
| 12 CFR 1026.10, 1026.8 | sections read, comments not. Used for nothing the draft rests on |
| 12 CFR 1026.52(b)(2)(i)(A) | the comment's opening was read; the clause itself was taken from the tree, which grades it opened and verified |
| 1026.5, 1026.53 | searched only |
| Transaction Processing Rules, 9 June 2026 | the text copy, read for rules 2.13 to 2.13.2, 3.14, 3.14.1 with its US addition, 3.15, 3.15.1, and the refund passages of 2.1, 2.2, 2.8, 2.11, 2.11.1, 3.3.1, 3.8.4. The rest was searched for "refund"; those hits were listed by rule and line, and not each read in context |
| Chargeback Guide | not opened |

The hashes of the regulation files (1026.5, .7, .8, .10 to .13, .54, Supplement I) equal those in the tree's registry. The PDF of the manual has the hash given in `RULINGS-V7.md`; I did not compare the text copy with the PDF.

## Claims rested on and not verified

- That issuers commonly do not count a refund as the minimum payment. General knowledge, no source; the draft says so.
- That a cleared refund brings its money with it from the merchant's side. A reading of rule 2.13.2, not a sentence in it.
- The manual seems to disagree with itself on authorization: 2.13.1 requires it in the US since 1 October 2025, a table in 3.14.1 still allows completion without it. The draft names both. A specialist should say which holds.
- What versions 6, 7 and 8 leave free comes from their provisional texts and the ruling list, because their final texts are not written. If one of them takes APPROVAL 51, question 6 needs another byte.
- That the engine needs no change is from reading `engine-design.md`, not from code.
- The figures of the example in question 4 were computed with a few lines of Python, once, by one author. No model of the area exists.
- Nothing was built or run. That no test reads the decisions directory comes from a search of the tests: they open `proof-design.md` and `world-specs.md` and no other design document.
- Nobody but its author has read the draft.
