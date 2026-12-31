# Chargebacks, the network's side of a dispute: what is settled

"Working" marks a reading by the coordinator that Julian has not seen; he proceeds on recommendations and reviews each with a specialist at the end (`out/DECISIONS-FOR-REVIEW.md`).

## Ruled

- For disputes Julian ruled (28 December, `out/rulings/RULINGS-LIST.md` 2.5, D1; register entry D-121): the network is left out of **that** version and the word "chargeback" is not used in it (`out/v11/RULINGS-V11.md`). He then asked (30 December) for every set-aside item to be covered by the final version (`out/vfinal/PLAN.md`).
- Recorded digests, pins and texts of earlier versions do not move.

## Working

- The text is written now on `cc/v11-text` at `78a76198` (versions 1 to 5, the texts of version 7, reversal and clearing in parts, version 8, interest, and version 11, disputes, just finished and not yet inspected). Merchant refunds (`cc/v9-text`) and acquirers (`cc/acq-text`, being written) are not under it: what it needs of them is stated as needs, and pairs with them are worked examples in files of their own, marked as waiting for the merge. Versions 6, 10 and 12 to 22 reach it later by merges.
- The source is the decision draft `decisions/chargebacks.md` on `cc/sk-chargebacks` at `ef5c5167`, after an independent review (`out/sk-chargebacks/REVIEW.md`) and its revision (`out/sk-chargebacks/REPORT.md`, section "Revision"). Nobody but its author has read the revision.
- **The full guide to chargebacks is not public and was not read.** The area rests on the public 16-page overview of the dispute cycle and the two rule manuals (`out/vfinal/SOURCES.md`). Time frames and conditions they do not state are house numbers and stay so.
- 27 questions, all taken as the draft recommends. The draft marks no "specialist first" list; 10, 14 and 24 are what issuers do in practice, with no source. Question 15 (decide, then charge back) departs from the network's rules for a claim undecided after 60 days.
- The order to charge back is a message from the issuer's desk; 16 places per account; 60 days to send and 30 to answer; silence loses; one answer, whole or part, ends the exchange.
- Contested for want of approval: none at all; more than 30% above (the whole excess); after its term, only if the account is past due **and** the part did not fit its open-to-buy; a part after the final one. Never a stand-in approval once reported.
- Exceptions: no ground for want of approval once a stand-in report or a late record has arrived, and a part that the final one may have overtaken is let pass.
- The cardholder is credited only when the exchange ends; the contested amount is not asked for while it is open at the due test; interest and a late fee stay unless the desk returns them; a credit given in a dispute stays with the cardholder.
- One figure, what is left of a purchase, keeps refunds, dispute credits and chargebacks from giving money twice.
- **Assumed of disputes**, to recheck against its text: a dispute credits at most what is left when it ends; that credit stands apart from fees and interest, with its day; only the debit after a refund lowers it, and that debit stands with the refund; what an open dispute takes off a due test can be read for each purchase.
- **Needs other areas put on this one.** Three kinds of claim that kinds of authorization wrongly marks late (a late record, a late report of a stand-in approval, the 90 days of an estimate) must not be contested. Statement completeness: "good standing" asks whether a statement counts as missed, not the mark (the draft reads the mark). Credit balance: the late clearing that posts over the limit; by the draft's rule an account in good standing is not contested, so say what stays open.
- Every step must look at all chargebacks of an account whose dispute has ended, and at all open ones on each closed day; else a restarted run and one never stopped differ.
- **Not closed, stated.** No pre-arbitration or arbitration; only the two grounds (dispute, want of approval); no duty to charge back within 60 days; how practice differs.
- Numbers (`out/vfinal/ALLOCATION.md`): planned as rules version 23; record kinds 18 `CHARGEBACK` and 19 `SECOND_PRESENTMENT`; a slot kind CHARGEBACK; APPROVAL `36..40` and `flags` bit 6; REFUND `28..32`; invariants VB. No response code, AUTH, LEDGER, STATEMENT or WORLD byte; DISPUTE `32..40` and APPROVAL `44..48` go back. `slot_count` grows: no run changes into this version in mid-year.
- **What it needs of others, stated and not written:** disputes, merchant refunds, clearing in parts, stand-in, interest, kinds of authorization, acquirers (the positions), and one more reason for the fee credit of statement completeness. Credit balance: a refund and its debit are booked before a payout; no refund with a debit, or of a purchase whose exchange has ended, is taken back.

- **From the disputes text (30 December):** its author reports that one need of this area is not met there: when a dispute ends, what is left of the purchase must be checked again. This text states the rule it needs, in words the disputes text can take at its fix round, and writes none of that text. Its forks that touch this area: money withheld is never charged later; the past-due mark stays; a refund after a credit pays the cardholder twice until the two texts are merged.
- **Series:** invariants VB1 on, house rules HR-B (checked against every text branch: `out/vfinal/ALLOCATION.md`, last section). Acquirers' series is VQ and HR-Q.

## After the text (30 December, 20:35; coordinator's working readings, Julian has not seen them)

- The branch was rewritten once before its first push to take compiled Python files out of its history: the author's head `02cb8ab3` is now `77cde989` (nine commits, the same tree).
- **Fork 8, how much a later refund takes back: the surplus rule** (only what refunds and credits together are above the posting), as the text recommends, because it gives the same total whichever of refund and dispute credit comes first. The lesser rule is the other side of the fork. The disputes text takes the same rule in its fix round.
- DISPUTE `32..40` and APPROVAL `44..48` go back, by the text. (APPROVAL `44..48` is held by kinds of authorization; the text says it takes no byte there.)
