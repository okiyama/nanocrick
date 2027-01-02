# Numbers and bytes through the final version: who has what

Coordinator's allotment, first issue, 30 December 2026. It rests on `INVENTORY.md` (facts, with sources) and on the drafts as first written; reviews are still out. An author claims nothing beyond this page. Where a draft asked for something this page gives to another area, the draft's revision moves. Every line here is a recommendation of the coordinator that Julian has not seen one by one; the register carries it.

**Rule of precedence:** built code first; then committed text (versions 6, 7); then what a ruling names; then the earlier area in the landing order. The later claimant moves.

**Nothing here needs an engine change.** Record kinds are a `u16` with no table in the engine; a new slot kind costs slots, not bytes; operators stay at four. The scarce things are the 4-bit response code, the bytes of AUTH and APPROVAL, and the bits of `legs`.

## Record kinds (plenty: `u16`)

| No. | Name | Area |
|---|---|---|
| 1 to 6 | built | versions 1 to 5 |
| 7 | `ADVICE` | stand-in (6) |
| 8 | `REVERSAL` | reversal and parts (7) |
| 9, 10 | `DISPUTE_CLAIM`, `DISPUTE_VERDICT` | disputes |
| 11 | `REFUND` | merchant refunds |
| 12 | `CREDENTIAL` | tokens and virtual cards |
| 13 | `REFUND_ANNOUNCE` | kinds of authorization (if kept after review) |
| 14, 15 | `PAYOUT_REQUEST`, `REFUND_TAKE_BACK` | credit balance |
| 16 | `RATE_OFFER` | second rate |
| 17 | late answer | stand-in completed |
| 18, 19 | `CHARGEBACK`, `SECOND_PRESENTMENT` | chargebacks |
| 20 to 29 | held for the versions the triage adds | |

Interest, the front of the path, acquirers and entry limits add none. The provisional disputes text still says 6 and 7; its rewrite uses 9 and 10.

## Response codes (4 bits; 15 is taken)

0 to 5 built; 6, 7 stand-in; 8 front of the path; 9, 10 tokens; **11** entry limits (`DECLINED_ENTRY`); **12, 13** stand-in completed (the late answer's two outcomes); **14 is the last free code** and is held by the coordinator. An area that wants a code and is not named here states its decline with an existing code and a mark, or says it cannot.

## AUTH (64 bytes, then full)

`6..8` rate (interest). `32..39` stand-in (6); byte `38` is split by stand-in completed into a count of at most 31 and three bits for the day of the block. `39` count of claimed requests (entry limits). `40..46` request limit (5). `46..48` card counter (entry limits; given up first if anything else needs AUTH room). `48..64` tokens. **Nothing is left.** A further per-account fact goes on a slot kind of its own.

## LEDGER

`28..32` and `60..64` are free and held by the coordinator. `40..48`, `57` interest. Second rate takes no LEDGER byte (its balances live on its own slots).

## STATEMENT

`56..64` interest: then full. `flags`: 0 built, 1 `NO_GRACE` (interest), 2 `IN_DISPUTE` (disputes); 3 to 7 free, held. Statement completeness gets no STATEMENT byte: what it adds is computed at export or stands on a slot kind of its own.

## APPROVAL

| Bytes | Given to |
|---|---|
| `1` | front of the path (7 bits) and entry limits (1 bit: made with a virtual card) |
| `24..32` | reversal and parts (7) |
| `32..36` | merchant refunds (`last_cycle_posted`) |
| `36..40` | kinds of authorization (`added_amount`) |
| `40..42` | acquirers (`acquirer`, u16) |
| `42..44` | free, held |
| `44..48` | chargebacks (the amount not honoured late) |
| `51` | merchant refunds (`last_cycle`) |

The old sentence that holds `40..48` for "a rule added to a running year" gives way: no design uses it, and no later version changes into a running year through an APPROVAL byte. The text that lands first on these bytes rewrites that sentence. Who may write `40..48` (the engine leaf gives that zone of a slot to `card.limit`) is for the acquirers text to settle: either the issuer copies the acquirer at the record leg and the mask moves, or the field moves to the intake zone of a slot kind of its own; if neither works without an engine change, acquirers keep it on their PARTY slots and off the approval.

`legs`: 0, 1 built; 2 stand-in; 3, 4, 5 parts; **6, 7 kinds of authorization**; then full. `flags`: 0, 1, 2 built; **3 kinds of authorization** (`UNMATCHED`); 4 to 7 free, held. `state`: 0 to 4 built, 5 `REVERSED` (7), 6 kinds of authorization.

## Payload of the two authorization legs

`16..20` stand-in (answer time). `20`, `21`, `24..32` front of the path. `22..24` card counter (entry limits). `32` free again (tokens' channel is dropped, since the front of the path lands first). `33..36` kinds of authorization (kind, first approval). `36..38` acquirer (also on `CLEARING`, `REVERSAL`, `REFUND` at an offset their texts fix). `38..64` held for tokens and later. Envelope `secondary_value`: tokens.

## Slot kinds beyond the four built

One kind per area, numbered in the id plan in landing order after the approvals: REFUND (refunds), DISPUTE (disputes), PAYOUT (credit balance), OFFER and OFFER_STATEMENT (second rate), PARTY (acquirers), CHARGEBACK (chargebacks). `slot_count` grows with each, so **no run changes into any of these versions in mid-year**; each text says so.

Conflicts on the REFUND slot: kinds of authorization (the announcement) and credit balance (the take-back) both want `20..28` and `60..64`. Kinds of authorization lands first and keeps them, **if** the review finds the announcement worth building; the take-back then takes `1`, `2..4`, `28..32` in the intake zone and `36..48`, `51` beyond it, or a slot of its own. If the announcement is dropped, the take-back keeps what its draft asked.

The DISPUTE slot's `50..52` (day of the credit) is one field wanted by disputes, interest and chargebacks for the same day: it is disputes' field, and the others read it.

## Names and series

Invariants: V1 to V31 built or in text of 3 to 5 and 7; VS stand-in; VI interest; later areas take a two-letter series of their own (VR refunds, VD disputes, VF front of the path, VT tokens, VK kinds of authorization, VC credit balance, VA second rate, VP acquirers, VE entry limits, VB chargebacks). House rules likewise: HR-S, HR-I, HR-F and so on. No area continues another's number series.

Versions 6 and 7 collide in requirement ids, mutation kinds 54 to 64, draw concerns 14 and 15, stream rank 7 and world property W21: **version 6 keeps its numbers and version 7 moves**, at the step that brings version 7 onto version 6.

## Version numbers

Numbers follow the landing order and are not fixed until an area's text is accepted. The order as it stands, by area: 6 stand-in; 7 reversal and parts; 8 interest; 9 merchant refunds; 10 front of the path; 11 disputes; 12 tokens and virtual cards; 13 kinds of authorization; 14 credit balance; 15 second rate; 16 stand-in completed; then acquirers, entry limits with the card counter, statement completeness, chargebacks, and whatever the triage of the backlog adds. Two drafts ask for a split (acquirers apart from entry limits; the change of version in a running year apart from stand-in completed), so the last version will have a number above 19. Texts say "N or higher" and name their own number in one place.

## Changes after the first reviews (30 December, afternoon)

- **Kinds of authorization:** the added amount of an extension raises `request_amount` at settlement and takes no byte, so APPROVAL `36..40` is free again and held; the announcement of a refund is dropped (a stated omission), so record kind 13 is free again and the REFUND slot's `20..28`, `60..64` go to the take-back of credit balance as its draft asked. `mcc` is not reused; where the first approval's number of an extending request lives is for that draft's revision (`36..40` or `42..44` if the zones allow).
- **Entry limits:** the card counter is dropped (a stated omission), so AUTH `46..48` and payload `22..24` are free again and held. Acquirers and entry limits are two versions; a third document may add card numbers resolved in front of the engine.
- **Chargebacks** may take APPROVAL `36..40` as its draft asked, in place of `44..48`, if kinds of authorization's revision leaves it free.
- New areas from the triage: record kind 20 a returned payment (payments completed, with a slot kind PAYMENT); 21 a change to an account (with a slot kind CHANGE); 22 the fee correction of statement completeness.

## APPROVAL `36..48`, settled after the revisions of the first drafts (30 December, evening)

| Bytes | Given to |
|---|---|
| `36..40` | chargebacks (the amount not honoured late) |
| `40..42` | acquirers (`acquirer`) |
| `42` | acquirers (the mark on a charge that names another merchant than the approved one) |
| `43` | free, held |
| `44..46` | kinds of authorization (the first approval's number of an extending request), if its revision needs a place on the slot |
| `46..48` | free, held |

Who may write `40..48` is settled by the first text that lands there (the acquirers draft's fallback is settlement).

## Texts written side by side: who renumbers

Requirement ids in the shared facets (ENGINE-OPS, ENGINE-RUN, ENGINE-SETTLE, ENGINE-TICK, PROOF, WORLD), mutation kinds, draw concerns, stream ranks and world properties are taken by each text lane as "the next free on my base", so lanes written on the same base collide. That is accepted. **The branch that is brought onto another moves; the branch already accepted keeps its numbers.** The step that brings a text onto the line renumbers it by script (old id, new id, as a table kept in the notes), reruns the lane's Python checks at the new head, and is inspected on the changed lines only. The order of the line is the order of the versions.

## Card numbers

The revision of the entry-limits draft confirmed in the code that the card year's own source can resolve a card number to its account before the engine looks up the slot, with no engine change. It is taken as an area of its own after tokens (`decisions/card-numbers.md` on `cc/sk-entry-limits`): the list of numbers is a side file that a kill can lose, which is the failure it brings the proof. The reviewer would have kept "check only"; the register carries both views.

## Stand-in completed: room for the comparison at the end of a block (30 December, evening)

The revision of `decisions/stand-in-complete.md` asks for room for one comparison when a block of stand-in ends (the network's own count and sum against the reports received, and a mark on an approval whose report never came). Given: LEDGER `28..30`; WORLD `32..36`; APPROVAL `flags` bit 5 (bit 3 is kinds of authorization's, bit 4 the second rate's). Response code 13 stays unused under the rule taken for a late answer and is held with 14. Still free and held after this: LEDGER `30..32`, `60..64`; WORLD `36..64`; APPROVAL `flags` 6, 7; APPROVAL `43`, `46..48`; AUTH `46..48`; STATEMENT `flags` 3 to 7.

## Chargebacks after its revision (30 December, evening)

Given: APPROVAL `flags` bit 6; REFUND slot bytes `28..32`. On the REFUND slot that leaves `2..4` and `32..48` free and held (the take-back of credit balance has `1`, `20..28`, `51`, `60..64`). APPROVAL `flags` bit 7 is the last free bit there.

## An account that changes during the year (30 December, evening)

Given: record kind 21; a slot kind of its own; LEDGER `30..32`. Free and held on LEDGER after this: `60..64`.

## Payments completed (30 December, evening)

Given: record kind 20 (a returned payment); a slot kind PAYMENT; bit 2 of `LEDGER.grace` (byte 57; bits 0 and 1 are interest's). It frees LEDGER `32..40` from its own version on (versions 3 to N−1 keep the window of five there); those bytes are held by the coordinator and given to nobody yet.

## Statement completeness after its revision (30 December, evening)

Given: record kind 22 (a late fee waived or corrected); one slot kind of its own; two run settings for the house ceiling of the late-fee amounts. No byte of an existing slot.

## Kinds of authorization after its revision (30 December, evening)

Given: APPROVAL `44..46` (the first approval's number of an extending request, written by `card.limit`) and `46..48` (the day of first confirmation, for the longest total life of an estimate); `legs` bits 6 and 7; `flags` bit 3; state 6; payload `33..36` on the authorization legs. No record kind (the announcement of a refund is dropped). APPROVAL `43` is the last free byte of the slot.

## Payments completed after its revision (30 December, night)

Changed: the area keeps LEDGER `32..40` for itself from its own version on (a count and a sum of refused payments, in place of the window of five, which versions 2 to N−1 keep there); bit 2 of `LEDGER.grace` goes back and is held. Record kind 20 and the slot kind PAYMENT stand.

## Series names, completed (30 December, afternoon)

VB and HR-B are chargebacks' alone. Statement completeness takes VM and HR-M (its page first said VB by the coordinator's mistake; corrected before any line was committed). Accounts opened during the year VO and HR-O; account changes VG and HR-G; payments completed VY and HR-Y; card numbers VN and HR-N. Stand-in completed continues VS and HR-S. The year-change landing takes no series.

Acquirers: the draft's report asks for APPROVAL `44..46` and `46`; what is given is `40..42` and the mark at `42`. Who may write byte `42` (which operator's mask covers it) is for the acquirers text to show from the code, before any line relies on it.

## LEDGER `30..32` after the split of account changes (30 December, 16:45)

LEDGER `30..32` belongs to **accounts opened during the year** alone (the opening day; a stored 0 means "not yet found", and an account opened before the year holds 1, as that text has it). **Account changes** (credit limit and request limit by numbered records) takes record kind 21, one slot kind and one run setting, and no byte of LEDGER; the earlier line that gave it `30..32` was written before the draft was split in two.

## Payments completed after its second revision (30 December, 17:20)

Slot kinds PAYMENT and HISTORY (24 HISTORY slots per account). LEDGER `32..40` holds the interest added in the cycle, from that version on. Record kind 20 stands.

## Series names, checked against the texts (30 December, 18:00)

Checked by search over every text branch, after two mistakes by the coordinator. **In use before today's lanes:** invariants V1 to V31, VL1 to VL5 (life of an approval), VP1 to VP8 (version 7, reversal and parts), VS (stand-in); house rules HR-M (the request limit and the mid-year change, HR-M1 to HR-M9), HR-L, HR-S. **Given, one area each:** VI/HR-I interest; VR/HR-R refunds; VF/HR-F front of the path; DV/HR-D disputes; VT/HR-T tokens; VK/HR-K kinds of authorization; VC/HR-C credit balance; VY/HR-Y payments completed; VA/HR-A second rate; VO/HR-O accounts opened during the year; VG/HR-G account changes; **VQ/HR-Q acquirers** (not VP, which is version 7's); VE/HR-E entry limits; VN/HR-N card numbers; **VM/HR-W statement completeness** (its invariants keep VM; its house rules move from HR-M10 on to HR-W1 on at its fix round, because HR-M is the request limit's); VB/HR-B chargebacks.

## The last version number (30 December, 18:15)

Account changes (credit limit and request limit by numbered records) is planned as rules version 24, the last, so that no number already given to a text moves: 18 accounts opened during the year, 19 acquirers, 20 entry limits, 21 card numbers, 22 statement completeness, 23 chargebacks, 24 account changes.

## Card numbers after its text (30 December, 18:54)

Given: the error name `CARD-E-NUMBERS` (the side file of numbers is missing, torn or longer than committed), which the text needed and the allotment had not foreseen. The reading "build it" stands; the decision page gives both readings with their costs. World property W24 and the mutation kinds it took overlap with neighbouring texts and move at the joining step.

## After the joining plan (30 December, 19:19)

- House rules of the year change: **HR-X** (HR-X1 to HR-X5). It had used HR-Y1 to HR-Y5, which is payments completed's series; the year change had been given none. HR-Y stays with payments.
- Version numbers replace the placeholders in the documents: `PV` is 15 (payments completed), `RV` is 16 (second rate), `R_STATEMENT` is 22.
- Free house-rule series after this: HR-H, HR-J, HR-P, HR-U, HR-V, HR-Z.

## Acquirers after its text (30 December, 19:33)

- APPROVAL `40..42` (the bank that first posted): written by settlement, at the first posting.
- APPROVAL `42` **goes back to free**: no operator can write a wrong-bank mark there (a charge that names another merchant's bank is posted, and only the input shows it).
- REFUND slot byte 2, bit 0: the wrong-bank mark on a refund.
- Payload bytes `36..38` on the five record kinds that carry a bank: the bank's number. (Kinds of authorization holds payload `33..36`: no overlap.)
- VQ1 to VQ8, HR-Q1 to HR-Q8.

## APPROVAL byte 1, stated (13:27, 31 December)

The allocation never named this byte; the texts did. It is whole: bits 0 to 6 are `presentation` of version 10 (front of the path; written by the first accepted request of the approval), and bit 7 is entry limits' (version 20), as the front-of-the-path design's table of later areas gives it. No bit of it is free. So the acquirers text (version 19) keeps "no wrong-bank mark on an approval", and its reason is room: bytes 0 to 31 are all the issuer's operator may write, and byte 1 is taken by versions 10 and 20. It is not that a mark is impossible.

## AUTH `46..48` goes to openings (16:30, 31 December)

Given: AUTH `46..48`, `stated_day` (`u16`), to openings (version 18), for the working reading of its first fork (the first statement's day is the day the opening message states, held inside its window). The bytes were free and held since entry limits dropped the card counter. Checked by search over `cc/line` and every text branch not yet joined (11, 13, 14, 15, 16, 19, 22, 23, 24): the only other mention is the row "A further rule added to a running year" in `rules-design.md` §12, which holds AUTH `46..48` and APPROVAL `40..48` for a planned area; the year-change text is final and on the line and did not take them. **For join step 18:** amend that row (AUTH `46..48` is taken by version 18), and bound the lines that count bytes 46 and 47 as reserved (`ENTRY-051`, `ENGINE-TICK-037` and the others the openings page lists under "Second round"). If the owner later picks the second reading (the stored day), the two bytes are free again.

## DISPUTE `32..36` is used by disputes itself (16:42, 31 December)

The third fix round of the disputes text (`cc/v11-text` `df5829d6`) puts `turn` and `beside` into bytes 32 to 35 of the DISPUTE slot and drops the marks `TAKEN_UP` and `AGAIN`. The range `32..40` was "no area; free for any" in `rules-design.md` §12; the slot is disputes' own, and by search no other text branch uses those bytes (the chargebacks text names them only as reserved). So: DISPUTE `32..36` disputes; `36..40` stay free. The chargebacks text carries the old layout until its join.

## CHANGE `60..62` is used by account changes itself (19:09, 31 December)

The second round of the account changes text (`cc/changes-text` `495d6b45`) puts `next_request` (`u16`) into bytes 60 and 61 of the CHANGE slot, formerly reserved, for the working reading of the payout fork (call 35: after a cut of the limit only holds approved before the cut count). The slot kind is version 24's own.

## DISPUTE `36..40` goes to the cap of a dispute's credit (20:41, 31 December)

Given at the fresh reading of join step 11 (call 39): what a dispute could still credit when a refund of its purchase was credited. With `32..36` (`turn`, `beside`) the range `32..40` is now full. The chargebacks text's fallback of a `u16` in these bytes is not needed: `credited_on` holds the verdict's day, by a version 23 form of `DISP-066` and `DISP-130`.

## The block `PROOF-676` to `-699`, by branch (21:40, 31 December)

676 version 4's `image judged`; 677 version 5's first part's file comparison; **678 to 683** version 4's later steps (joining, suites, closing); **684 to 689** version 5's checker lane (P5a); **690 to 695** version 5's comparison lane (P5b); 696 to 699 free. A lane that needs more says so before it takes one. Break numbers are not shared out: version 5's lanes number from B-110 in the order they merge, and a break found on `cc/v4` after this is renumbered when version 4 is merged into version 5 a second time.

## REFUND `32..40` and PAYMENT `12..16`, `36..40`, `60..64` (02:50, 1 January 2027)

Taken by the joining agent for the rulings of call 40. By search over `cc/line` and the renumbered texts of steps 16 and 18 nobody else names these bytes; the texts of versions 19, 22, 23 and 24 were searched in their own numbering and name none of them for REFUND or PAYMENT.

| Slot, bytes | Field | Version | For |
|---|---|---|---|
| REFUND `32..36` | `posted_then` (`u32`) | 14 | what was posted to the purchase when the refund was credited (call 42, `PAYOUT-142`; it was `raised`) |
| REFUND `36..40` | `stays` (`i32`) | 14 | what stays of a refund that was taken back, since a dispute was won; below 0 when its `debit` outlives it (ruling 14-3, call 42, `PAYOUT-143`) |
| REFUND `2` | `wrong_bank` (`u8`) | 19 | 1 when the refund came through another bank than that of its merchant (`ACQUIRER-028`) |
| APPROVAL `40..42` | `acquirer` (`u16`) | 19 | the bank that is owed, set at the first posting by settlement (`ACQUIRER-030`, `-031`). `42` stays free: no mark for a charge of another merchant |
| PARTY `0..28` | `position`, `day_net`, `last_net` (`i64`), `last_day` (`u32`) | 19 | `I + Q + 1` slots, the last ones of the table |
| record `100..102` | `acquirer` (`u16`) | 19 | on the kinds 2, 3, 4, 8 and 11 |
| PAYMENT `12..16`, `36..40`, `60..64` | `sum0`, `sum1`, `sum2` (`u32` each) | 15 | the cent-days of the cycle of a returned payment and of the two after it, without the payments that came back (ruling 15-2, `PAY-195`) |
| PAYMENT `49`, bit 2 | `FEE_AGAIN` | 15 | `fee_charged` is a fee that a dispute had given back (ruling 15-1, `PAY-203`) |

Still free and held: REFUND `3` and `40..48`; of PAYMENT byte 1 alone.

**For the last join: a payment that comes back beside an offer has no place yet.** The page of step 16 (`join/steps/16.md`, question 1) had counted on PAYMENT `12..16`, `36..40` and `60..64` for two fields of it. They are taken by the rows above. What it needs (what a payment took from which balance) has to be given other bytes, and byte 1 alone is free in the PAYMENT slot.

### `PROOF-676..699`, state on 1 January 2027, 06:15

Used: 676, 677, 678, 679 (version 4), 685, 686, 687 (version 5). Version 4 is closed and gives back 680 to 683. Shared out anew for version 5's last lanes: **688 to 691** the suites lane (P5c), **692 to 695** the lane of `attack change` (P5d), **696 to 699** the closing (C5). 680 to 684 stay free.
