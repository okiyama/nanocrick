# Rules version 11 (disputes, the issuer's side): what is settled

"Working" marks a reading by the coordinator that Julian has not seen; he proceeds on recommendations and reviews each with a specialist at the end (`out/DECISIONS-FOR-REVIEW.md`).

## Ruled (28 December 2026, `out/rulings/RULINGS-LIST.md` item 2.5 and item 5)

- The provisional text was **sent back**: its decisions D1 to D13 are accepted as listed there, the text is reworked once against clearing in parts and interest, inspected afresh, and built last of the first group.
- D1 the network is left out of this version and the word "chargeback" is not used in it. D2 disputes come after interest. D3 silence credits in full. D4 the minimum of the balance without the item is still owed. D5 an item may be disputed before a statement shows it. D6 **not as designed**: APPROVAL byte 51 cannot name parts, and STATEMENT flag bit 1 is interest's. D7 unauthorized use may be claimed at any time. D8 one dispute per purchase (**widened below**). D9 a payment after the due day, up to the next cut, counts when a fee is judged again. D10 a fee credited in full does not make the next one a repeat. D11, D12 what may be withheld of an earlier related fee and of a later repeat fee. D13 the past-due mark stays after a credit shows the smaller minimum was met, for now.
- Numbers: record kinds 9 `DISPUTE_CLAIM` and 10 `DISPUTE_VERDICT`; a slot kind DISPUTE, `D` per account; STATEMENT `flags` bit 2 `IN_DISPUTE`; house rules HR-D; invariants in a series of its own (the provisional text's DV1 to DV13; `out/vfinal/ALLOCATION.md` says VD: keep DV, which the ruling's table already has).
- `slot_count` grows: no run changes into this version in mid-year.

## Working

- The text is written now on `cc/v8-text` at `0b46ff5a` (versions 1 to 5, the text of 7, and the text of 8, interest, just finished and not yet inspected). Version 6 (stand-in), 9 (merchant refunds, being written beside it on `cc/v9-text`) and 10 are not under it; they reach it later by merges.
- From the sweep of the backlog (`out/vfinal/TRIAGE-DESIGN.md`, section 4, "Version 11"; the items are in `BACKLOG-DESIGN.md`), each to be settled by the text or stated as left out with its reason:
  - 80: a dispute names the posting it contests (a purchase cleared in parts has several), and the 60 days run from the first statement that shows that part. This is the answer to D6: the dispute slot names the part and holds what it needs; no byte of APPROVAL.
  - 161: kind 4 of 1026.13(a), a payment or a refund not credited, is added; kinds 2, 5, 6 and 7 are stated as not modelled.
  - 163: a cardholder can withdraw a claim (comment 13(b)-1): one more verdict value.
  - 165: **D8 is widened**: 1026.13(h) bars only the same error again, so a different error, or another part, of the same purchase can be claimed; a common bound keeps the disputed amounts within the posting.
  - 167: withholding the disputed amount does not cost grace on the rest (comment 13(d)(1)-3).
  - 168: the credit brings back the interest on the amount (1026.13(e)(1)).
  - 169: after a denial, the account gets its time to pay without interest again if it had grace when it complained (comment 13(g)(2)-1).
  - 170: a payment goes to undisputed amounts first.
  - 171: the day of the credit is stored on the dispute slot (`50..52`); 168 and 169 need it; the later network side reads it.
  - 184: a stream with more claims for an account than it has places is refused at the start where the text can say so, else dead-lettered and counted; no claim is lost in silence.
- D13 is revisited by a later area (statement completeness: a corrected statement counts as met). This text keeps D13 and states the need.
- Later areas, stated as needs and not written: the network's side (chargebacks: it reads the day of the credit and what is left of a posting; one figure for what is left of a purchase after refunds, dispute credits and chargebacks, `decisions/chargebacks.md` on `cc/sk-chargebacks`), merchant refunds (a refund and a dispute on one item must not be subtracted twice: the pair is written as worked examples in a file of their own, marked as waiting for the merge), a second rate, payments completed (a returned payment after a credit).
