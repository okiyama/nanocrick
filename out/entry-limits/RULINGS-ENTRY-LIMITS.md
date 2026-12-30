# Limits by entry method, and giving back what a virtual card had spent: what is settled

"Working" marks a reading by the coordinator that Julian has not seen; he proceeds on recommendations and reviews each with a specialist at the end (`out/DECISIONS-FOR-REVIEW.md`).

## Ruled

- 28 December (`out/rulings/RULINGS-LIST.md` 4.1, F3): a request without proof may be approved on credit alone, recorded as "claimed"; limits by entry mode can follow as a version (register entry D-157).
- The same day (4.2, T4; D-166): what a virtual card approved is gone for good **in the first slice** of tokens; giving it back needs one bit. This area is that later step.
- Julian then asked (30 December) for every set-aside item to be covered by the final version (`out/vfinal/PLAN.md`). Fraud detection is only a proposed line for the never list (`out/vfinal/NEVER.md`).
- The recorded digests, pins and texts of earlier versions do not move.

## Working

- The text is written now on `cc/v12-text` at `ace46660` (versions 1 to 5, the texts of version 6, stand-in, version 10, the front of the path, and version 12, tokens and virtual cards, just finished and not yet inspected). Versions 7 to 9, 11 and 13 to 19 are not under it; they reach it later by merges.
- The source is the decision draft `decisions/entry-limits.md` on `cc/sk-entry-limits` at `05fed9db`, after an independent review of the draft it was split from (`out/sk-entry-limits/REVIEW.md`) and the revision (`out/sk-entry-limits/REPORT.md`, section "Revision"). Nobody but its author has read the revision.
- 7 questions, all taken as the draft recommends. The revised draft marks none "specialist first"; the first version's report asked to look hardest at giving back at the end of a hold (now 6) and at the figures (now 1 and 2).
- Ceilings for one unproven purchase: swiped 500, typed 200, on file 1,000, online 500 dollars. No source gives an issuer's figure.
- Points per account and cycle: one per request and one per full 100 dollars, 100 in all, used also when then declined for credit. It keeps a thief below 10,000 dollars a cycle. The new decline is one code for three causes.
- A request the network answers for a late issuer is outside these limits; stand-in's own limits decide.
- A virtual card gets its amount back after a reversal, after a lower charge, and when the hold ends without a charge. Stated price: a card limited to 100 dollars can be charged up to 5,200 dollars in a year by a merchant who charges everything late. The amount left is signed and never wraps.
- **Coordinator's call:** the card transaction counter is dropped and **proposed for the never list** (`out/vfinal/NEVER.md`, proposed line 10, not confirmed). The text says: a copied chip that holds the card's key is not detected.
- Order of the tests: route, credential, open account, presentation, request limit, entry limit, the virtual card's own controls, credit.
- A request number below the highest seen is refused and costs no points, so that a repeat or a descending run cannot evade them.
- **Not closed, stated.** 100 requests of one cent by a stranger lock out unproven purchases for a cycle; legs that contradict each other can raise a card's amount left (15,000 or 18,900 on a card of 10,000); a virtual card is no cap against late charges.
- Numbers (`out/vfinal/ALLOCATION.md`): planned as rules version 20; response code 11 `DECLINED_ENTRY`; AUTH `39` (points used); the last bit of APPROVAL byte `1` (made with the virtual card); invariants VE. No slot kind, payload field or mask change; AUTH `46..48` and payload `22..24` go back and are held. No run changes into this version in mid-year.
- **Later and neighbouring areas, stated as needs and not written.** It needs stand-in, reversal and parts, the front of the path and tokens before it, and nothing of acquirers. Tokens: the amount left becomes signed and no longer only falls. Stand-in: AUTH `39` stays free of other uses. Kinds of authorization: an extending request is a decision of its own and has taken its amount. Disputes and chargebacks: an issuer's credit gives a virtual card nothing back.

- **Reversal and clearing in parts (version 7) are not under this text.** Giving back after a lower charge and at the end of a hold is written on versions 1 to 5 as they are; giving back after a reversal, and anything about parts, is written as worked examples in a file of their own against `cc/v7-text`, marked as waiting for the merge.
