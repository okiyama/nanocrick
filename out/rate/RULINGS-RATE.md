# A second interest rate with payment allocation: what is settled

"Working" marks a reading by the coordinator that Julian has not seen; he proceeds on recommendations and reviews each with a specialist at the end (`out/DECISIONS-FOR-REVIEW.md`).

## Ruled

- For version 8 (interest) Julian ruled one balance and one rate, and that nothing may then claim that 12 CFR 1026.53 is met (rulings list 2.4, I3). He then asked for every set-aside item to be covered by the final version (`out/vfinal/PLAN.md`); this area takes up the second rate.
- Cash advances, balance transfers and installment plans stay out for good (`out/vfinal/NEVER.md`).
- The recorded digests, pins and texts of earlier versions do not move.

## Working

- The source is the decision draft `decisions/second-rate.md` on `cc/sk-second-rate` at `11405646`, after an independent review (`out/sk-second-rate/REVIEW.md`) and its revision (`out/sk-second-rate/REPORT.md`, section "Revision"): 20 questions, all taken as the draft recommends. For the specialist first: the minimum to the lowest rate first (the least favourable order by rate that 1026.53 allows; documented in agreements of 2016 to 2019, none current was read); deferred interest entering the next minimum in full; grace per balance against the practice a 2014 agency bulletin describes; interest accrued on goods later returned (the draft: given back; Regulation Z is silent).
- Taken with the revision: one issuer offer per account and run (a promotional rate on purchases of a period, or deferred interest); payments divided by the last statement's balances; money above the statement's balances is placed once and stays (the strict rule; its case is comment 53-2.ii, not cost: on the author's streams it was not cheaper for cardholders overall); in a deferred offer's last two cycles the statement names the whole balance; membership of a purchase in the offer is fixed once, at its first posting.
- Numbers (`out/vfinal/ALLOCATION.md`): planned as rules version 16 by the landing order (the text names its number in one place); record kind 16 `RATE_OFFER`; slot kinds OFFER (0 or 1 per account) and OFFER_STATEMENT (one per account and cycle where an offer exists); APPROVAL `flags` bit 4 `IN_OFFER`; invariants VA1 on; house rules HR-A. No byte of an existing slot beyond that bit. `slot_count` grows: no run changes into this version in mid-year.
- The text is written now on `cc/v8-text` at `0b46ff5a` (interest, just finished and not yet inspected). It stands on interest's sum in cent-days and its statement fields; where interest's text changes under inspection, the change reaches it by a merge.
- Later and neighbouring areas, stated as needs and not written: payments completed (a returned payment undoes an allocation; whether accrued deferred interest is charged when the payment that completed an offer comes back after its end is decided there), merchant refunds and disputes (a refund or dispute credit lowers its purchase's balance; a refund that names no purchase goes to the higher rate first), statement completeness (deferred interest on the page), an account that changes (no rate change by notice exists, so no protected balance is shown anywhere: said plainly).
