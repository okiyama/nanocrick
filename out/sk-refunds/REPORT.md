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

# Revision

30 December 2026, after `REVIEW.md` and the section "After the fresh reading" of `RULINGS-REFUNDS.md`. Commit `c2b994eb` on `cc/sk-refunds`, on top of `59498dc7`; not pushed. The tables above this heading describe the first version. Documents only; no test was run.

## Final questions

| New | Old | Question | Recommended |
|---|---|---|---|
| 1 | 1 | Own numbered record per refund, places per account from refund rate and run length, one beyond the last not credited? | Yes |
| 2 | 2 | Cleared only, no request before it, no pending refund shown? | Yes, a departure |
| 3 | 3 | Credited when it names no purchase? | Yes |
| 4 | 4 | Credited in full when larger than the purchase? | Yes, marked |
| 5 | 4 | When the purchase was never charged? | Yes, marked |
| 6 | 4 | When the approval had expired or been reversed? | Yes, marked |
| 7 | 4 | When the purchase was declined? | Yes, marked |
| 8 | 5 | No payment; minimum still due unless less than it is left? | Yes |
| 9 | 6, changed | Lowers the last statement except for the part that gives back purchases charged since it? | Yes |
| 10 | 6, split off | Does a refund without a link count for the cardholder there? | Yes |
| 11 | 7 | Earlier late fee and interest stay? | Yes |
| 12 | 8 | Counts from receipt, the cardholder bears the merchant's delay? | Yes |
| 13 | 9 | Credit balance not paid out, against 1026.11(a)(2) and (3)? | Yes for this version |
| 14 | 10 | No taking back? | Yes |

The design choices of section 3 now have letters A to F, so "question 5" means one thing.

**For the specialist first: 9 and 10, then the refund rate in 1, then 8.** Question 10 is separate because it can be answered no while 9 is yes.

## Things the coordinator should know

1. **The cap is not a second rule.** With the new part limited to what was posted in the current cycle, "never more than the account owes" follows from the rule. The draft says so and keeps it as a check. Reasoned out, and tried on 300,000 random small accounts in a scratch script without a counterexample; the script is by the author of the rule.
2. **Byte 51 is not enough.** For a purchase cleared in parts over two cycles the rule needs the amount posted in the current cycle. The draft takes byte 51 (cycle of the latest posting) **and four more bytes, APPROVAL `32..36`**. On the tree these are held for stand-in. The version 6 text (`cc/v6-text`) writes nothing there on APPROVAL and drops the hold; the uncommitted version 7 text leaves them and byte 51 reserved. **Please keep `32..36` free as well.** The version 7 text says that a later version may keep "something of the first posting" in byte 51; it is now the latest posting.
3. **Case W8 has a twin.** W11 (everything on the bill returned without a link, a new purchase kept) gives the issuer the same records as W8. No rule can separate them. That is the argument for question 10.
4. **A mark was added on the refund slot**, `AFTER_TEST`: the refund came after the due test. With it the late fee can be checked exactly at every barrier, also behind missing TICKs, which was the reviewer's possible failing invariant. By reasoning; no model was made.
5. **Places.** 33 refunds for 1,000 purchases (invented). `year`: 366 x 2.055 = 752 purchases, 24.8 refunds, 66 places. Ten years at that rate: 7,507 purchases, 248 refunds, 512 places. Version 7 admits at most 2,047 approvals per account, so that ten-year run cannot exist; for 2,047 approvals the places are 152. The one figure found points higher: the National Retail Federation reports 15.8% of retail sales returned in 2025, by value and for retail only; read through a summarising tool.

## The review, point by point

"Taken" means that the statement was checked against the tree or the source, held, and is in the draft.

| Review | Done |
|---|---|
| Fee on an account that owes nothing (W5 to W7) | Taken. W5 and W7 pass, W6 costs 1,500 |
| Missing option, compare with what is owed | Taken as D3, not recommended: wrong for W4 and for grace |
| Byte 51 held on the tree, and wrong for the 60 days | Taken. The table names who holds what; the offer to disputes is gone |
| Refund beyond the last place | Taken: choice A, the outcomes, "What is given up", question 1 |
| Default of 64 without a rate | Taken. The reviewer counts 732 purchases, without bursts; with bursts it is 752 |
| Too few places in a generated stream | The generator refuses them, as it does for approvals, instead of leaving refunds out |
| 1026.13(a)(4) too broad | Taken, read narrowly |
| "Credit" not enough on a correction notice | Taken |
| Return after a notice of goods refused | Taken, left to disputes |
| Comments on grace conditions and on "payment" | Taken |
| Manual: both table rows, 3.3.1, refund forbidden to be answered "invalid", pending refund a must, three clocks, issuer's agreement | Taken |
| Question 4 is four | Taken: 4 to 7, each with the hold as the alternative |
| Discover's page | Opened by me. The passage is there, and a second sentence says to pay the minimum when the refund comes after the due date |
| Citi | The page of the search result leads to an overview without the text. Not used |
| Wording of question 6 | Taken: says "this statement or any earlier one, also one long paid for" |
| Interest in an interest-free cycle; spill | Taken. New parts only come off the new purchases. A spill cannot matter, because grace is kept whenever the old statement is covered |
| Refund and dispute on one item | Taken: the refund comes off first, the dispute only by what exceeds it |
| Refund between two parts | Taken: marks speak of the step that credits |
| No mid-year change | Taken |
| Closed accounts | Taken |
| Table of numbers, kind 11 and tokens | Taken: next free at landing, 9 and 11 expected |
| Silences 1 to 14 | 1 to 8, 10 to 12 and 14 answered in the text. 9 (merchant number that differs): no mark, both numbers stand in the table. 13 (payment returned after a refund): not covered, because no returned payments exist |

## Declined or put differently

- *"D is simpler"*: not taken for the fee alone, because the fee and grace would then follow two rules.
- *The two help pages are not two sources.* I also opened Capital One's page, which says the same of statement credits, refunds included. Discover's page calls itself a Capital One page. The draft counts them as one voice.
- *The second half of question 8* (less than the minimum is left) is not said by the page. The draft calls it our inference.

## Not verified

No cardholder agreement, no chargeback guide, no state law. No source for a split into old and new, for the share of refunds without a link, or for a refund rate on cards. Versions 6 and 7 were read as drafts, version 8 as its old draft. The worked cases were done by hand and recomputed with the script; nobody else has checked them under the new rule.
