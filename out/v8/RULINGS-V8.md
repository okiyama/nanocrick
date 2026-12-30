# Rules version 8 (interest): what is settled

Source of the rulings: `out/rulings/RULINGS-LIST.md` items 2.4 (I1 to I10), 2.6, 3.1 and 5, accepted by Julian on 28 December 2026; on 30 December he asked for every later version to be designed at once, on the coordinator's recommendations (`out/vfinal/PLAN.md`). "Working" marks a reading by the coordinator that Julian has not seen.

## Ruled

- Interest is **rules version 8**, after reversal and clearing in parts (7) and before merchant refunds (9).
- Taken with these conditions (2.4): a facet of its own for the requirement lines (`INTEREST`; 33 ids of the provisional text collide with the request limit's); an example that exposes the planted misreading of `STMT-120`, which no example of the provisional text exposed; and, since parts land first, it uses **the amount a step added to `posted`** and not "approvals whose `posted` changed from 0", with the invariant that recomputes the sum (V30 in the provisional text) taking posting days from the ingress.
- I1 an account that pays in full pays no interest (grace). I2 purchases cost interest from posting while a balance is carried (daily balance with new purchases). I3 one balance and one rate for now, and nothing may then claim that 12 CFR 1026.53 is met. I4 the minimum becomes 1% plus interest. I5 any rate from 0 to 100%, fixed at opening, with invented generator bands. I6 the cardholder keeps the part of a cent. I7 a purchase posted by a step after midnight is owed on none of the days it closes. I8 unpaid interest and late fees bear interest. I9 a statement without grace says there is no interest-free date. I10 interest takes the last eight free bytes of STATEMENT (`56..64`).
- Numbers (5): invariants VI1 to VI6 (not V26 to V30, which expiry holds); house rules HR-I; STATEMENT `flags` bit 1 is `NO_GRACE`.
- Refunding a credit balance held six months is "not now" for this version (3.1, question 2); it is planned as a later version of its own.
- The recorded digests, pins and texts of versions 1 to 7 do not move.

## Working (coordinator's readings)

- The text is written now on `cc/v7-text` at `8836746e` (version 7's text on version 5, not yet inspected, and without version 6, whose text is on `cc/v6-text`). Changes of 6 and 7 reach it later by merges.
- A second rate, with payment allocation (1026.53), is planned as a later version of its own (`out/vfinal/PLAN.md`, 15). Version 8 says what that version will need from it and writes none of it.
- Merchant refunds (version 9, `decisions/refunds.md` on `cc/sk-refunds`) need three things from interest: the day's balance also in an interest-free cycle, the full-balance test, and the unpaid part charged when grace is lost. Version 8 says where each is known; no text of refunds.
- The repayment estimates of 12 CFR 1026.7(b)(12) stay left out here; statement completeness is planned as a later version (18).
- A run cannot be said to change into version 8 in mid-year unless the text shows how the sum of a cycle starts in the middle of one; working reading: version 8 is a version for a whole run.
