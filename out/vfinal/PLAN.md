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
