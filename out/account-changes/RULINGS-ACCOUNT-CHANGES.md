# An account that changes during the year: what is settled

"Working" marks a reading by the coordinator that Julian has not seen; he proceeds on recommendations and reviews each with a specialist at the end (`out/DECISIONS-FOR-REVIEW.md`).

## Ruled

- Version 1 fixes an account's credit limit at its opening; version 5 lets a record set a request limit. Julian asked (30 December) for every set-aside item to be covered by the final version (`out/vfinal/PLAN.md`); a sweep of the design found that nothing about an account can change in mid-year in a numbered, ordered way.
- Closing an account stays out for good (`out/vfinal/NEVER.md`).
- The recorded digests, pins and texts of earlier versions do not move.

## Working

- The source is the decision draft `decisions/account-changes.md` on `cc/sk-account-changes` at `d54a2d63`, after an independent review (`out/sk-account-changes/REVIEW.md`) and its revision (`out/sk-account-changes/REPORT.md`, section "Revision"): 17 questions, all taken as the draft recommends. Its author is least certain of questions 4 and 9. Nobody but its author has read the revision; the text lane with its two models is its first test.
- Taken with the revision: the credit limit raised or lowered, and the request limit raised, lowered or removed, by numbered records; the highest number wins per kind of change; a change is refused and marked when three or more numbers before it are missing ("three" and "eight places" are guesses without a source: labelled so); a lowered limit below the debt or the holds lets approvals stand and charges no fee; a removed request limit no longer declines overtaken requests, from this version on (version 5's built behaviour does not move).
- **Stated omissions, each with its reason in the text:** the cycle day does not move (it reopens interest, credit balance, a second rate, disputes, the limits per cycle and statement completeness for one new failure; no published rule asks for it; the reviewer's case costs the cardholder 1,052 cents; the draft's worked bridge stays as an appendix "if it were ever added"); no rate changes (an issuer may change a rate and never must; 12 CFR 1026.55(b)(2) and (b)(4) allow rises in the first year, so "unlawful" is not the reason; no protected balance is shown anywhere); no suspending of a token or virtual card.
- Payout after a lowered limit (question 9): holds open at the cut are measured against the old limit; stated as a need on the credit-balance area (12 CFR 1026.11(a)(2)).
- Numbers (`out/vfinal/ALLOCATION.md` with its later sections): **planned as rules version 24, the last**, so that no other text's number moves (accounts opened during the year, split from the same draft, keeps 18); record kind 21; a slot kind CHANGE; one run setting; invariants VG1 on; house rules HR-G. No response code; no byte of LEDGER (`30..32` belongs to openings), AUTH, STATEMENT or APPROVAL. `slot_count` grows: no run changes into this version in mid-year.
- The text is written now on `cc/v7-text` at `8836746e` (versions 1 to 5 and the text of version 7; under inspection). Everything else reaches it later by merges and is stated as a need: kinds of authorization (an extension that raises an amount under a lowered limit), merchant refunds and credit balance, interest, stand-in (the network's limits are not the account's), accounts opened during the year (a change for an account not yet open), limits by entry method.
