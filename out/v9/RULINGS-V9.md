# Rules version 9 (merchant refunds): what is settled

The history of this area's choices is in `out/sk-refunds/RULINGS-REFUNDS.md` (the draft, its review, its revision). This page says what the text lane takes as given. "Working" marks a reading by the coordinator that Julian has not seen; he proceeds on recommendations and reviews each with a specialist at the end.

## Ruled

- Merchant refunds are an area of their own, after interest and before disputes (rulings list L5 and 2.6).
- The recorded digests, pins and texts of versions 1 to 7 do not move.

## Working

- The decision draft `decisions/refunds.md` on `cc/sk-refunds` at `c2b994eb` is the source, with its 14 final questions all taken as it recommends (`out/sk-refunds/REPORT.md`, "Final questions"). The revised rule of questions 9 and 10 (which refunds lower what the last statement asks for; a refund that names no purchase) has been read by nobody but its author: the text lane is where it is tested, with two models, and the lane says at the top of its page if the rule does not survive.
- Numbers (`out/vfinal/ALLOCATION.md`): rules version 9; record kind 11 `REFUND`; a slot kind REFUND, `F` per account; APPROVAL `32..36` and byte `51`; invariants VR1 on; house rules HR-R. No response code, no `legs` bit, no STATEMENT byte or flag bit. On the REFUND slot, bytes `20..28` and `60..64` are kept free for a later area (the announcement of a refund), and `1`, `2..4`, `28..48`, `51` for another (taking a refund back).
- `slot_count` grows, so no run changes into version 9 in mid-year.
- The text is written now on `cc/v7-text` at `8836746e`, beside interest (version 8, being written on the same base as `cc/v8-text`). What refunds need from interest is stated as needs in three places (the day's balance also in an interest-free cycle, the full-balance test, the unpaid part charged when grace is lost), with the rule a version-9 run follows until interest's text is under it: write the pair "refund and interest" as worked examples against the provisional interest rules where they are stable, mark them as waiting for the merge, and keep them in a file of their own.
- From the triage of the backlog: say in both tests of the due day, the minimum and the full balance, whether a refund counts; refuse at the start a stream with more refunds for an account than it has places, so that no refund stays uncredited in silence (the draft dead-letters the 65th: a stream that a generator of this project wrote never has one; a hostile one is refused where the text can say so at the start, else dead-lettered and counted, stated).
- Left to later areas, stated as needs and not written: paying out a credit balance and taking a refund back (version 14), an announcement of a refund (kinds of authorization), a refund and a dispute on one item (disputes), the acquirer of a refund (acquirers).
