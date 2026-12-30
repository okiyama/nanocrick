# Accounts opened during the year: what is settled

"Working" marks a reading by the coordinator that Julian has not seen; he proceeds on recommendations and reviews each with a specialist at the end (`out/DECISIONS-FOR-REVIEW.md`).

## Ruled

- Julian asked (30 December) for the final version to cover everything that was set aside (`out/vfinal/PLAN.md`). A sweep of the design found that every account opens before the year starts and that the day an account opened is stored nowhere, so that after missed settlement steps a new account can get statements for days before it opened (`out/vfinal/BACKLOG-DESIGN.md`, items 203 and 256).
- The recorded digests, pins and texts of earlier versions do not move.

## Working

- The source is the decision draft `decisions/account-openings.md` on `cc/sk-account-changes` at `d54a2d63`, split from a larger draft after an independent review (`out/sk-account-changes/REVIEW.md`: "a rules text for openings may be written now") and its revision (`out/sk-account-changes/REPORT.md`, section "Revision"). Its 4 questions are taken as it recommends.
- Numbers (`out/vfinal/ALLOCATION.md`): planned as rules version 18 by the landing order (the text names its number in one place and says "N or higher" elsewhere); LEDGER `30..32` for the opening day; no record kind (the record `ACCOUNT_OPEN` exists), no slot kind, no response code. Invariants VO1 on; house rules HR-O.
- No slot kind is added, so the slot table does not grow: the text says whether a run can change into this version in mid-year, with the rule or the refusal.
- The text is written now on `cc/v7-text` at `8836746e`, beside the texts of versions 8, 9, 10 and 13. It needs nothing of versions 6 to 17 except what it states as needs: what interest, a credit balance, a second rate, a request limit and stand-in do for an account that is not yet open, and for its first, short cycle.
- The companion draft `decisions/account-changes.md` (credit limit and request limit changed by numbered records) is a later version of its own and is not written here. The cycle day does not move and no rate changes: stated omissions of that draft, named here only where an opening touches them.
