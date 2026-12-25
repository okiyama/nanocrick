---
node: card-year
---

# Decision: Disputes

**Status: draft for decision. Nothing described here is built.** Slot kinds, record kinds, fields and states that the rules leaf does not already have are proposals.

## Context

The card year posts every clearing in full, also one without an approval or above it, and flags the irregular ones. Nothing follows from the flag, and a cardholder cannot object to a purchase. The row *Disputes* of the path (`../card-year-design.md` §5) is absent. This area changes it to *simplified*: the issuer's side is built from a published source, and the network's side stays absent.

**What an error here costs.** An issuer that misses its deadline generally has to credit the amount. An issuer that marks a cardholder past due for money the cardholder may withhold breaks the regulation. Both are a matter of single days.

**What the source fixes.** Regulation Z, 12 CFR 1026.13 and 1026.12, with the comments of Supplement I (registry: `../card-year-design.md` §8).

| Paragraph | It says | Meaning here |
|---|---|---|
| 13(a) | Seven kinds of billing error, each about a periodic statement. (1) is credit not extended to the consumer or an authorized person; (3) is property or services not accepted, or not delivered as agreed | An item is a posted approval. (1) and (3) are cured by crediting money; the other kinds are discussed in Q4 |
| 13(b)(1) | The notice is received no later than 60 days after the creditor transmitted the first statement that reflects the error | Counts from `cut_day` of that statement |
| 13(c)(1) | Written acknowledgement within 30 days of receipt, unless resolved by then | Q2 |
| 13(c)(2), comment 13(c)(2)-1 | Resolution within two complete billing cycles, in no event later than 90 days after receipt. The cycles are actual cycles: a notice received mid-cycle leaves the rest of that cycle and the next two | The earlier of two dates |
| Comment 13(c)(2)-2 | After that time a credit may not be reversed because of new evidence. A creditor that fails to comply generally must credit the disputed amount and related finance or other charges | A late answer has no effect; silence credits, a related late fee included |
| 13(d)(1) and (2) | Until resolution the consumer need not pay the part of a required payment that belongs to the disputed amount. The creditor may not collect it or report it as delinquent | The due test must not count it |
| 13(d)(3) and (4) | The account may not be restricted because of the dispute. The disputed amount may still use up the credit limit and may appear on the statement, if the statement says it need not be paid meanwhile | Balance and open-to-buy may stay as they are |
| 13(e), (f), (g) | Error found: credit it, with related charges. Not found, or a different one: explain, credit the part that was wrong. What is still owed becomes payable after the disclosed grace period, and may be reported after that period or 10 days, whichever is longer | Three endings, and a fresh time to pay |
| 13(h) | Substantially the same error asserted again creates no new duty | One dispute per item is enough |
| 12(b), comments 12(b)(2)-1 and 12(b)(3)-3 | Liability for unauthorized use is at most the lesser of $50 and what was obtained before the issuer was notified, an issuer may choose to impose none, and this protection does not depend on the deadlines of 1026.13 | The house imposes none, and a claim of unauthorized use is not refused for being late |
| 12(c) | A right to hold merchant claims against the issuer, independent of 1026.13. The cardholder must first have tried in good faith to settle with the merchant. The item must be above $50 and bought in the cardholder's state or within 100 miles, two limits that do not apply where the issuer and the merchant are linked as 12(c)(3)(ii) describes | Not modelled: no account or merchant has a place |

Of the card networks, Mastercard's public Transaction Processing Rules can be opened; they were read only as a summary, which shows rules for authorizations and clearing. Of a document on chargebacks only an edition of 2018 could be opened. Every rule about chargebacks or their time limits would therefore be a house rule.

**Words.** Leg, intake, window, settlement step, approval, open-to-buy and due test are those of `../rules/rules-design.md` §1.1. A *claim* is the leg that carries the cardholder's billing-error notice, a *verdict* the leg that carries the issuer's finding. A dispute *lapses* when no verdict came in time. The *disputed amount* is the claimed amount, at most what the item posted.

## Decision Elements

**Gates.** *G1*: streams of rules versions 1 and 2 give the same table, egress and dead letters as before. *G2*: the engine stays as it is; a record reaches one slot, and only settlement joins slots. *G3*: state is bounded by the run parameters.

**Criteria, in the project's order**

- **C1, resilience**: major. The table shows whether a deadline was kept, so a checker can judge a barrier without the stream.
- **C2, an attack that can fail**: major. An implementation that is wrong by one day is caught.
- **C3, thinnest complete slice**: major. A dispute can begin and end in every way the source names.
- **C4, bytes left for other areas**: major. Stand-in, the life of an approval, interest and a rule added mid-year all wait for the reserved bytes of existing slots (`../rules/rules-design.md` §12).
- **C5, commit cost**: moderate. Every commit after a handled TICK writes the whole table.

## Q1. What is a dispute in bytes?

### A. Fields in the APPROVAL slot

The claim and the verdict are legs addressed to the disputed approval, recorded by unused bits of `legs`.

- **Bytes.** A dispute needs a claimed amount, a verdict and its amount, the day of receipt, the credit, a state and the cycle in which it ended: about 20 bytes. The slot has 26 free: `1`, `24..32`, `32..40`, `40..48`, `51`. All are held for stand-in, the life of an approval or a rule added mid-year. Taking 20 leaves those areas without room (C4 weak).
- **Stream.** Two record kinds. A second claim finds its bit set, so a repeat is recognised at intake.
- **Table, invariants, oracle, engine.** No new slots, and no second slot to match, the simplest of the three. G1 holds. Works on the engine as it is.
- **Attack.** "Unknown item" is an approval that has not posted. "Already disputed" is a set bit.

### B. A block of DISPUTE slots per account

A new slot kind, `D` per account, after the approvals: `dispute(a, k) = 1 + 2A + A × C + A × N + a × D + k`. The claim and the verdict are addressed to the DISPUTE slot and name the approval in their payload. Settlement joins the two.

- **Bytes.** A slot of its own, zoned like AUTH and APPROVAL, so that no operator's mask changes:

| Bytes | Content | Written |
|---|---|---|
| `0..24` | legs received, reason, verdict, approval slot, claimed amount and second, verdict amount and second | intake (`card.issuer`) |
| `24..32` | reserved: charges related to the item, once interest exists | — |
| `32..40` | reserved: the network's side (the bytes `card.network` may write) | — |
| `40..48` | reserved: slack | — |
| `48..64` | `state`, `closed_cycle`, `opened_day`, `resolve_by`, `credited` | settlement |

- **Elsewhere** it needs two things. APPROVAL byte `51` holds the statement cycle an item was posted in. `C` is at most 122, so one byte is enough. Without it the table does not say which statement first showed an item when a statement was cut late. One bit of STATEMENT `flags` holds "an amount on this statement is in dispute".
- **Stream.** Two record kinds and a run parameter `D`, given only at the new rules version. At versions 1 and 2 `D` is 0, and since the block comes last no slot id moves (G1 holds). `slot_count` changes, so a version 2 year cannot be resumed as a version 3 year.
- **Oracle.** One more slot kind and one more parameter.
- **Invariants.** Two slots may name one approval, which needs a rule (the first one opened holds, in slot order within a step) and an invariant.
- **Attack.** A claim with another account's approval is a dead letter. A claim on an item that has not posted, or is already disputed, ends in a visible state of its own.
- **Engine.** Works as it is. `card.edge` checks the new legs and `card.issuer` records them. At each step the handler visits the DISPUTE slots that legs have addressed, found as it finds approvals today, and once per closed day it passes over all of them for deadlines.

### C. One DISPUTE slot for every approval

As B, with `N` slots per account and `dispute(a, n)` belonging to `approval(a, n)`.

- **Bytes and table.** As B, without the approval's id. Nearly twice the slots, almost all empty for ever, written by every commit (C5 weak).
- **Stream, oracle, invariants, attack.** The address names the item, so a duplicate is impossible and a repeat is recognised at intake. No parameter `D`.
- **Engine.** Works as it is, at the cost named.

**Recommended: B.** It takes one byte and one bit from existing slots, and leaves room for interest and for the network's side. The price is the rule on duplicates and a bound on claims. An account can make at most `D` claims in a run, refused ones included. A real issuer may not have such a bound, so the generator must choose `D` large enough and refuse parameters that are not.

## Q2. Where do the clocks run, and what is a day?

### A. In settlement, on epoch days fixed when the dispute opens

The step that takes in the claim stores `opened_day` and `resolve_by`. The day loop, which already makes due tests and closes cycles, ends every dispute whose `resolve_by` closes without a verdict.

- **Bytes.** Two `u32` in the DISPUTE slot.
- **Invariants.** `resolve_by` can be computed again from `opened_day` and `cycle_day`, and no open dispute may stand behind it (C1 strong).
- **Attack.** Each clock can be hit from both sides of one TICK, as the payment cut-off is.
- **Engine, stream, oracle.** Nothing new; one more rule in the day loop.

### B. In settlement, from the legs' own seconds, nothing stored

- **Bytes and invariants.** None, and nothing to check a deadline against.
- **Rules, stream, oracle, engine, attack.** Nothing new in the stream or the engine. A leg's timestamp would decide something, which it does in no rule today. A leg with a wrong timestamp would set its own deadline.

### C. Timer records in the stream

The generator writes a record at each deadline.

- **Stream and invariants.** The deadline becomes a property of the file. A lost timer extends the dispute, and no table shows it (C1 weak).
- **Attack and engine.** The attack would test the generator's calendar and not the pipeline's. Works on the engine as it is, with a third record kind.

**Recommended: A**, with these rules for days.

- **Counted in days.** The last day for a claim is `cut_day + 60`. A day count crosses month ends, 29 February and 31 December without a special case. No day is moved for a weekend, since these paragraphs do not speak of business days.
- **Counted in cycles.** Let `r` be the day of receipt and `e` the first day from `r` on whose day of the month is `cycle_day`. The second complete cycle ends on the cycle day two months after `e`. Cycle days are 1 to 28, so that date always exists. `resolve_by` is the earlier of it and `r + 90`. It comes from the calendar and not from `cycles_closed`, so it is also right after the last cycle of the range.
- **Inclusive.** An act on the last day is in time. The day ends at 00:00 UTC, as for payments.
- **A window that spans several days** (missing TICKs) is read in the cardholder's favour: a claim counts as received on its first day, a verdict on its last. In a well-formed stream the two are the same day.
- **Acknowledgement.** The step that opens a dispute acknowledges it, electronically, as the step that cuts a statement delivers it (house rule HR-15). The 30 days are kept by construction, and no attack on them is claimed.

| Cycle day | Event | Deadline | Why |
|---|---|---|---|
| any | statement cut 2 January 2028 | claim by 2 March 2028 | 60 days; in 2027 it is 3 March |
| 15 | claim received 10 January 2028 | verdict by 15 March 2028 | rest of the cycle and two more |
| 15 | claim received 15 January 2028, the closing day | verdict by 15 March 2028 | that day still belongs to the cycle it closes |
| 15 | claim received 16 January 2028 | verdict by 15 April 2028 | both limits fall on this day; in 2027 the 90 days end on 16 April |
| 15 | claim received 16 March 2028 | verdict by 14 June 2028 | the cycles end on 15 June, the 90 days one day earlier |
| 1 | claim received 2 October 2028 | verdict by 31 December 2028 | the cycles end on 1 January 2029, the 90 days one day earlier |

Two consequences matter for the attack. The 90-day limit decides only for a claim received on the first day of a cycle, in seven months of the year, and then by exactly one day. And with a TICK at every midnight no deadline of 2028 falls on 29 February; deadlines span it.

## Q3. What does an open dispute do to the account's money?

All three options work on the engine as it is.

### A. The amount stays in the balance and leaves the due test

`posted_balance`, open-to-buy and the statement's figures do not change until the dispute ends. The due test asks for less: the minimum payment that the formula gives for the statement's balance without the disputed amounts.

- **Which disputes count** for a statement `z` of cycle `c`: those whose item was posted in cycle `c` or before, that were opened on or before `z.due_day`, and that are open or ended after `z` was cut. The disputed amount is left out whole, also when the dispute ended with a credit after the cut, because `z` still contains it.
- **After a denial** the item counts again from the next statement on. Its due day is at least 21 days after its cut, more than the 10 days of 13(g)(3).
- **Bytes.** None beyond Q1. The statement keeps `minimum_due` as computed from its whole balance and sets the flag, as 13(d)(4) permits.
- **Stream.** The generator's model must say how little an account may pay.
- **Oracle and invariants.** The due test, and with it the past-due invariant V20, also reads the account's DISPUTE slots. Every input stays in the table.
- **Attack.** Claims on both sides of a due day; payments on both sides of the reduced minimum.

### B. A provisional credit when the dispute opens

The amount is credited at once and debited again on denial. Comment 13(c)-1 permits it.

- **Bytes.** As A, and a mark for the reversal. A debit that is not a purchase has no place in the statement's sums and needs one.
- **Invariants and attack.** Two movements of money per denied dispute, the second perhaps after the cardholder has used the freed credit.
- **Stream, oracle.** The generator meets more open-to-buy meanwhile; otherwise as A. The due test still needs a rule for claims that arrive after the cut.

### C. Nothing until the dispute ends

- **Bytes, stream, oracle.** The least of all.
- **Rules and attack.** The due test marks past due a cardholder who withholds a disputed amount, against 13(d)(1) and (2). Once a late fee hangs on the mark, it costs money. The attack loses half its subject.

**Recommended: A.** Money moves at most once per dispute.

**Where a credit is shown.** A credit lowers `posted_balance` and has to appear in the statement's sums. The free bytes of STATEMENT and LEDGER are held for interest and fees. The recommendation takes none: `credited` and `closed_cycle` stand in the DISPUTE slot, and a statement's credits are the sum over the account's disputes with its cycle, as a statement's purchases are already identified from the approvals. Given up: the figures of one STATEMENT slot no longer add up by themselves. A dispute credit is not a payment and does not count towards a minimum.

## Q4. How does a dispute end, and is the network part of it?

All three options work on the engine as it is.

### A. A verdict from the stream; silence credits

The verdict is a leg to the DISPUTE slot: upheld, with an amount, or denied. An amount below the disputed one is the "different error" of 13(f). The generator decides it, as it decides what merchants do. When `resolve_by` closes without a verdict in time, the step credits the whole disputed amount. A verdict that comes later is recorded and changes nothing.

- **Bytes.** As in Q1. A denial has no amount, and an amount of 0 is rejected at intake (`../rules/rules-design.md` §3.4), so a denied verdict repeats the claimed amount and the verdict byte decides.
- **Oracle and invariants.** Four endings of an opened dispute: credited, credited in part, denied, lapsed.
- **Attack.** Every deadline matters, because both sides of it give a different balance.

### B. Every claim in time is credited at once

Comment 13(c)-2 allows a correction without investigation.

- **Bytes and stream.** The thinnest: one record kind, no verdict, no `resolve_by`.
- **Oracle, invariants, attack.** One ending, no clock but the 60 days, nothing to withhold. Lawful, but it leaves the area's attack little to hit.

### C. The network's side as well

After crediting, or before deciding, the issuer sends the item back to the acquirer, who may contest it.

- **Bytes.** DISPUTE `32..40`, which the network's operator may write, could hold it. The money moves between issuer and acquirer, for which the card year has no positions yet.
- **Stream, oracle, invariants.** At least two more record kinds, each with a time limit, and positions that sum to zero.
- **Sources.** Reasons, limits and order would all be house rules, because no current network document on chargebacks could be opened. An attack would show that two programs agree with the house, not with card practice.

**Recommended: A.** What is lost without C: nobody recovers the money, so the issuer bears every credit. No merchant answers, so a verdict has no cause inside the simulation. A merchant's refund for an item the issuer has already credited, which comment 13(c)(2)-2 treats, does not occur. The word *chargeback* must not be used for what is built.

**Kinds of error.** The slice takes kinds (1) and (3) of 13(a), carried as a reason that decides only whether the 60 days bind. The others are left out: (2) and (6) may be cured without money, (4) concerns a payment, which has no slot, (5) concerns the issuer's own arithmetic, and (7) concerns a whole statement.

## Recommended First Slice

One rules version, **version 3**, which contains version 2 and adds:

1. **`DISPUTE_CLAIM` and `DISPUTE_VERDICT`**, two record kinds of one leg each, addressed to a DISPUTE slot, and the run parameter `D`.
2. **Opening**, at the step that ends the claim's window, after postings and payments. The claim ends at once, with a state of its own and no effect on money, when
   - the account is not open: it has no cycle to count;
   - the item has not posted;
   - another dispute of the account, open or ended after opening, names the item;
   - its reason is (3), a statement shows the item, and the claim came more than 60 days after that statement's cut. A claim of unauthorized use, reason (1), is opened however late it comes, with the same clocks, because comment 12(b)(3)-3 keeps that protection apart from the 60 days.

   Otherwise the dispute is open. An item that is posted but not yet on a statement may be disputed. The regulation speaks of errors on a statement, so accepting the claim early is a house rule in the cardholder's favour.
3. **Verdicts in time**, taken in after the openings of the same step. A credit is at most the disputed amount.
4. **The day loop**: for each closed day the due tests, then lapses, then cycle closes. A lapse on a closing day is therefore on the statement that closes, which is the ordinary case, since most deadlines are closing days.
5. **The due test** as in Q3 A, and the flag on a statement that contains an open dispute.

**Invariants a checker can evaluate at every barrier**

- No open dispute has a `resolve_by` that is already closed.
- `resolve_by` is the date that `opened_day` and `cycle_day` give, and no dispute of reason (3) was opened after its 60 days.
- No two disputes that were opened name one approval.
- `credited` is at most the disputed amount, and is not 0 exactly when a dispute was credited or lapsed.
- V2 to V4 hold with dispute credits. The approvals of one posting cycle sum to the `purchases` of its statement.
- V20 holds with the amount left out as in Q3 A.
- Between two barriers a dispute that has ended does not change, apart from what a late leg records at intake.

**Given up.** The network's side, and with it all recovery of money; five of the seven kinds of error; claims and defences under 1026.12(c); withdrawal of a claim; a claim on another part of an item that already has a dispute; letters: acknowledgement, correction and explanation are states in the export. Records for them need record emission (`../engine/engine-design.md` §8, request 4). The slice itself needs no request of that list.

**What would follow**

- *With interest and fees*, whichever area lands second: a credit includes the charges related to the item (13(e)(1)); withholding may not cost the grace period of undisputed amounts (comment 13(d)(1)-3); a denied item gets a full grace period if the account had one (comment 13(g)(2)-1); payments are applied so as to spare the disputed amount (comment 53-3).
- *With acquirers*: the network's side, in the bytes held for it.
- *With clearing in parts*: one approval may post in several cycles, which one byte cannot hold. A dispute must then name the presentment.

## The Attack That Lands With It

**Cases**, each with its dates and amounts worked out by hand beside the rules, each held against pipeline and oracle separately:

- **The 60 days.** A claim in the last window of day 60 and in the first window after it, for statements cut in December, January and February, in a range that crosses 31 December and 29 February. The same late claim with reason (1), which opens.
- **`resolve_by`.** For every cycle day from 1 to 28, claims received on the closing day, the day after it and mid-cycle. A verdict in the last window of the deadline, one in the first window after it, and none. A claim at the 60-day limit of a December statement needs about six months of stream to reach its own deadline.
- **The 90-day limit.** Claims received on the first day of a cycle that has 92 days together with the next two. A denial on day 90 holds, and on day 91 the amount has already been credited. For cycle day 1 and 2 October 2028 the deadline is the last day of the year.
- **Items.** Not yet posted; declined and never posted; posted without an approval; another account's; an account that is not open; the same item twice in one window and in two; again after a denial and after a refusal.
- **Order.** Verdict before claim; both in one window; a verdict repeated with another result; a claim repeated with another item; a verdict for a slot that never had a claim.
- **Money.** A claim above the posted amount; a credit on an item already paid for, which leaves a credit balance; a claim in the last window of the due day and in the first after it; payment of exactly the reduced minimum, and one cent less.
- **Time and kills.** Missing TICKs over a deadline; a claim, its deadline and its lapse in one step. Kills after commits that hold a claim not yet taken in, an open dispute on the eve of its deadline, and a verdict not yet applied.

**How it could pass while the feature is wrong**

1. *Random dates miss the 90-day limit.* With receipt days spread evenly it decides for about one claim in fifty, and moves the deadline by one day. A stream with few disputes may hold no such claim, and a program without the limit passes it. Prevention: the hand-worked cases above, a mutant that drops the limit and must be caught, and a count of disputes in which the limit decided the ending, with a floor.
2. *Nothing is ever disputed in earnest.* A program that refuses every claim satisfies every invariant about open disputes, and if every cardholder pays in full, the due test never needs the disputed amount. Prevention: every claim of a well-formed stream must open, those of hostile streams must reach each refusal; floors on each ending; a kind of payer that pays exactly what must be paid and one that pays a cent less, with a floor on due tests in which only the dispute decides.

Both programs could also read "two complete billing cycles" alike and wrongly, counting the cycle in progress. No comparison shows that. The dates of Q2 are derived from the wording of comment 13(c)(2)-1 for this reason, and belong in the test as constants.

## What Only Julian Can Decide

1. **May the first slice leave the network out**, so that the issuer bears every credit and nothing is called a chargeback? *Recommended: yes; without an open source it would only test the house against itself.*
2. **Should disputes land before interest and fees (area 6) instead of after?** *Recommended: yes. The slice is thinner without related charges, and the late fee would then be built on a due test that already leaves disputed amounts out.*
3. **Does silence credit the cardholder in full** when the issuer misses the deadline? *Recommended: yes; comment 13(c)(2)-2 says a creditor that fails to comply generally must.*
4. **How much of a minimum payment may be withheld?** Either the account owes the minimum of the balance without the item, or the whole disputed amount comes off the minimum. On $300.00 with $100.00 in dispute the first asks for $25.00 and the second for nothing. The regulation speaks of the portion the consumer "believes is related" to the disputed amount. *Recommended: the first; undisputed amounts stay due.*
5. **May a purchase be disputed before a statement shows it?** *Recommended: yes; refusing would only make the cardholder send the claim again.*
6. **May disputes take APPROVAL byte 51**, which is held for the life of an approval, and does that area then leave it alone? *Recommended: yes; interest may want the posting cycle too.*
7. **May a claim of unauthorized use come at any time**, while a claim about undelivered goods is refused after 60 days? *Recommended: yes; the $50 limit on liability does not depend on the 60 days, and the house charges nothing.*
8. **Is one dispute per purchase enough**, whatever its reason or amount? *Recommended: yes for this slice; 13(h) covers the same error asserted again, but not a different error on the same item.*
