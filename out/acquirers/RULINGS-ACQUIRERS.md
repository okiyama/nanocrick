# Acquirers, the banks on the merchants' side: what is settled

"Working" marks a reading by the coordinator that Julian has not seen; he proceeds on recommendations and reviews each with a specialist at the end (`out/DECISIONS-FOR-REVIEW.md`).

## Ruled

- On 28 December Julian ruled that acquirers are split off from the front of the path, with both documents saying so (`out/rulings/RULINGS-LIST.md` 4.1, F4; register entry D-158).
- He then asked (30 December) for every set-aside item to be covered by the final version (`out/vfinal/PLAN.md`).
- Money between banks (interchange, real transfers) is only a proposed line for the never list; he has not confirmed it (`out/vfinal/NEVER.md`).
- The recorded digests, pins and texts of earlier versions do not move.

## Working

- The text is written now on `cc/v9-text` at `c9e66137` (versions 1 to 5, the text of version 7, reversal and clearing in parts, and the text of version 9, merchant refunds, just finished and not yet inspected). Versions 6, 8 and 10 to 13 are not under it; they reach it later by merges.
- The source is the decision draft `decisions/acquirers.md` on `cc/sk-entry-limits` at `05fed9db`, after an independent review of the single draft it was split from (`out/sk-entry-limits/REVIEW.md`) and the revision (`out/sk-entry-limits/REPORT.md`, section "Revision"). Nobody but its author has read the revision.
- 7 questions, all taken as the draft recommends. The revised draft marks none "specialist first"; the first version's report asked to look hardest at the wrong-bank rule, now 3 to 5.
- Each merchant belongs to one of `Q` acquirers by `1 + (merchant mod Q)`, default 3. A request through another has no route (code 4). Each bank has a position and a daily net on a slot of its own; no money moves between banks.
- From the wrong bank: a charge is refused as a dead letter until the right bank sends it; a refund is credited and marked; a reversal takes effect.
- A charge that names another merchant than the approved one is charged, and the approved merchant's bank is owed (an approval of 10,000 cleared as merchant 78: merchant 77's bank is owed). With no record of the request, the posting goes to an "unassigned" bank, number `Q + 1`.
- Such a charge is marked if there is a byte the issuer's operator may write; otherwise it is posted and only the input tells it apart.
- Settlement alone writes the positions; payments, fees, interest and an issuer's own dispute credit move none.
- The attack that lands with it adds each bank's position up again from the approvals; a test that all positions add up to zero is too weak alone.
- **Not closed, stated.** No bank pays another; a merchant has one bank for the whole run; a bank can be owed money another claimed; a posting without a request names no creditor.
- **Not closed, for the text to settle.** Who may write APPROVAL `40..48` (`card.limit`'s mask covers it): settlement can write the acquirer's number. The mark at byte `42` is compared and set at intake by `card.issuer` in the draft, and the draft's way of freeing a byte was not the one allotted. If neither a moved mask nor another writer works without an engine change, there is no mark.
- Numbers (`out/vfinal/ALLOCATION.md`): planned as rules version 19; APPROVAL `40..42` the acquirer's number, `42` the mark; payload `36..38` on the authorization legs, an offset the text fixes on `CLEARING`, `REVERSAL` and `REFUND`; a slot kind PARTY (`I + Q + 1` slots); invariants VP. No record kind, response code, AUTH, LEDGER, STATEMENT or WORLD byte. `slot_count` grows: no run changes into this version in mid-year.
- **Later and neighbouring areas, stated as needs and not written.** It needs merchant refunds before it, because it books them. It needs nothing from the entry limits and gives them nothing. Chargebacks (planned later) takes its slots and positions, needs the acquirer of every posted purchase also of one never requested, and needs the daily net closed after that day's exchanges have ended. The REFUND slot takes one bit at intake for the wrong-bank mark: the text fixes it beside the bytes of refunds, the take-back and chargebacks. A refund taken back adds a term to the sums of the positions. The parent design's "positions add up to zero" gives way to the sum over the approvals.
