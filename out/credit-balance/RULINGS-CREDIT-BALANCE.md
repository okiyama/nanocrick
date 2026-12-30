# Paying out a credit balance, and taking back a refund: what is settled

"Working" marks a reading by the coordinator that Julian has not seen; he proceeds on recommendations and reviews each with a specialist at the end (`out/DECISIONS-FOR-REVIEW.md`).

## Ruled

- On 28 December Julian accepted that a credit balance is never paid out, "not now; state it" (register entry D-003; `out/rulings/RULINGS-LIST.md` 3.1, question 2). He then asked (30 December) for every set-aside item to be covered by the final version (`out/vfinal/PLAN.md`); this area takes up the payout. That a refund cannot be taken back was the coordinator's reading (D-151), not his.
- Closing an account is left out for good, and so is a live listener (`out/vfinal/NEVER.md`).
- The recorded digests, pins and texts of earlier versions do not move.

## Working

- The text is written now on `cc/v9-text` at `c9e66137` (versions 1 to 5, the text of version 7, reversal and clearing in parts, and the text of version 9, merchant refunds, just finished and not yet inspected). Versions 6, 8 and 10 to 13 are not under it; they reach it later by merges.
- The source is the decision draft `decisions/credit-balance.md` on `cc/sk-credit-balance` at `09e3536f`, after an independent review (`out/sk-credit-balance/REVIEW.md`) and its revision (`out/sk-credit-balance/REPORT.md`, section "Revision"). Nobody but its author has read the revision.
- 24 questions, all taken as the draft recommends. For the specialist first: 15 with 14 and 16, then 3, then 17 and 18.
- Payout: on request, five calendar days after it (range 0 to 6), the amount as it stands on that day; without a request, after six statements in a row in credit. Any amount, even one cent. One request waits at a time; others change nothing.
- Credit that open approvals beyond the limit still claim is kept back (a departure from the regulation's words); a payout nobody asked for is then put off whole to the next cycle close.
- Take-back of a refund: the whole amount only, until the day after it was credited, the day being that of the settlement window. It is refused when its refund has not arrived; a corrected one may follow.
- **Coordinator's calls:** a take-back is refused when a payout has been made since the refund was credited, and also when the account would end over its limit.
- After an accepted take-back the lower minimum stays (no fee, no past-due mark); grace needs the full balance when taken back before the due day, and is kept when taken back on the due day.
- Whoever sends the money pays only what stands in a committed image, and each number (run tag and slot) once; the text states both rules and the attack plays the payer against every committed image.
- A request and a take-back count on the day their settlement window ends, never by the record's stamp.
- **Not closed, stated.** A purchase charged after its hold has ended is posted over the limit (credit 5,000,000, purchases approved on it, payout, then the clearings: 5,000,000 owed): **one hole, left to chargebacks**. Free credit for a cardholder and a merchant who work together; no returned payouts, no tracing, no notice of a take-back beyond the next statement; a minimum for one month after a mistaken refund.
- Numbers (`out/vfinal/ALLOCATION.md`): planned as rules version 14; record kinds 14 `PAYOUT_REQUEST` and 15 `REFUND_TAKE_BACK`; a slot kind PAYOUT (the revision counts 64 slots per account for a year); on the REFUND slot, bytes `1`, `20..28`, `51`, `60..64` for the take-back (the announcement of a refund is dropped, so they are free); invariants VC. No response code, and no STATEMENT, LEDGER, AUTH, APPROVAL or WORLD byte. `slot_count` grows: no run changes into this version in mid-year.
- **Later and neighbouring areas, stated as needs and not written.** Payments completed: that area's draft holds the part of a payment beyond what was owed for 60 days, so a credit balance made by a payment that can still return is not paid out; this area needs that from it and writes none of it. Interest: subtract the taken-back amount from the lost-grace charge (1,578 cents against 1,512 in the draft's case). Disputes: a refund that was taken back no longer reduces a disputed amount. Chargebacks: the late clearing above; a refund that carries a debit is not taken back. The card year's engine leaf: received take-backs among the addressed slots. The statement gains lines for payouts and take-backs.

- **From the refunds text (30 December):** its author found the draft's refund rule wrong in one case and repaired it: a refund gives back the oldest charge first (its fork 1). Where the credit-balance draft rests on the old rule, the text follows the refunds text and says where the draft differed.
