# Plan: take the card year to a true final version

**Goal.** VFinal holds every area ruled so far and every item set aside. Anything left out is named in a written "never" list that you approve.

**Step 1, backlog (2 hours).** Two agents sweep every design page, decision page, the review register and the Regulation Z gaps for each "given up", "left out", "later" and open question. Result: one backlog, each item with its source and what it depends on.

**Step 2, one map (I do this).** I cluster the backlog into versions and fix order and numbers once, through VFinal: versions, record kinds, response codes, flag bits, slot bytes. Parallel authors then cannot collide, which is what cost us rework before.

**Proposed version line.**
- 3 to 7: in progress now (late fee, expiry, request limit, stand-in, reversal and parts).
- 8 interest. 9 merchant refunds. 10 front of the path, with acquirers. 11 disputes. 12 tokens and virtual cards.
- 13 kinds of authorization: estimate against final, 30 and 7 day holds, the extending request, refund authorization.
- 14 credit balance payout, and taking back a refund sent in error.
- 15 a second interest rate, with payment allocation.
- 16 stand-in completed: limits over a multi-day outage, a separate answer record, the switch from 5 to 6 in a running year, the successor manifest.
- 17 limits by entry method, a card counter, a slot per card number.
- 18 statement completeness: what Regulation Z asks for and we leave off, fee waiver and reversal.
- 19 the network's side of disputes (chargebacks).
- No version: the message converter for the wire edge.

**Step 3, the next 24 hours.** Design work is documents and Python and does not need the test lock, so it runs wide:
- now: interest text, front-of-the-path text, the backlog sweep, and a decision draft for each of versions 13 to 19 (seven drafts at once);
- as each lands: a fresh review of it, then the rules texts for refunds, disputes and tokens;
- about 12 to 15 agents at a time, mostly Opus, with Sonnet for sweeps and the register.

**What stays serial.** Code and tests wait on the one machine lock (a leg is 15 minutes, one at a time). Versions 3 to 5 keep the queue. Code for 6 and later mostly happens after the move to the main PC.

**Main risk.** Slot bytes are nearly used up. Several set-aside items need new slot kinds or more room. If the map shows the room is not there without an engine change, I stop and bring that to you, since no engine change is allowed on a card-year branch.

**Quality bar, unchanged.** Every text gets two models and an inspection by a fresh agent before code. Every call goes into the review register.

**Proposed "never" list, for you to confirm.** A live listener (already ruled). Debit, ATM and cash advances. More than one currency. Real card numbers. Installment plans. Annual and other fees beyond the late fee. Closing an account.

**After 24 hours you would have:** the backlog, the final map, reviewed decision drafts for 13 to 19, and written texts for 6, 7, 8 and the front of the path.

---

Approved by Julian on 30 December 2026 ("go"), after he asked: "I want VFinal to really, truly be VFINAL. Can you at least plan out what it would take to cover absolutely everything, including the 'set aside' items? We should be parallelizing and working on as much as possible." The "never" list above is taken as confirmed by that; it goes into the review register as his.

---

## Second issue of the version line (30 December 2026, afternoon)

After the two backlog sweeps (`BACKLOG-DESIGN.md`, 453 items; `BACKLOG-NOTES.md`, 255 loose ends), their placement (`TRIAGE-DESIGN.md`, `OWNERS.md`), the first drafts of versions 13 to 19 and the first reviews. Coordinator's recommendations; Julian has not seen them one by one. Numbers follow the landing order and are not fixed until a text is accepted.

1 to 5 built or in proof lanes. 6 stand-in. 7 reversal and clearing in parts. 8 interest. 9 merchant refunds. 10 the front of the path. 11 disputes. 12 tokens and virtual cards. 13 kinds of authorization. 14 paying out a credit balance, and taking a refund back. **15 payments completed** (new: a place per payment, returned payments; closes the lost payment of the window of five). 16 a second interest rate with payment allocation. 17 stand-in completed (its draft asks for the change of version in a running year as a landing of its own, with no rules version, right after 6: decided when its review is in). **18 an account that changes during the year** (new; the first to drop if time runs short). 19 acquirers. 20 limits by entry method, and giving back a virtual card's limit. 21 card numbers resolved in front of the engine (if its revision finds it worth building; the first review found it needs no engine change). 22 statement completeness and fee correction. 23 chargebacks.

Dropped with a stated omission: the card transaction counter. Not a version: the message converter; the hardening package of seven work packages after the last version; the clean-up lane for the design text of versions 1 and 2; the engine list for Julian (18 items from the design backlog and the engine breaks of the notes backlog).

Acquirers were named under version 10 in the first issue; the ruling on the front of the path split them off, and they stand at 19.
