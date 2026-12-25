---
node: card-year
---

# Decision: The Life of an Approval

**Status: draft for decision. Nothing in this document is built, and no other document may describe it as working.**

## 1. Context

An approved request reserves credit: its approval holds the approved amount until something ends the hold. Under rules versions 1 and 2 one thing does, a single final clearing. A purchase that the merchant cancels, ships in two parcels or never submits has no true representation, and a hold whose clearing never comes is kept for the rest of the run. That is credit the cardholder has lost.

This area (the fifth of the landing order, `../card-year-design.md` §6) changes the row *Life of the approval* of the path (§5 there) from simplified to built, and lets the row *Clearing* take more than one presentment. It adds:

- **expiry**: a hold ends when nothing has happened to it for a set time;
- **reversal**: a message that takes back all or part of an approval before it is cleared;
- **clearing in parts**: several clearings against one approval, the last of them marked as final.

Leg, intake, window, settlement step, approval, hold and open-to-buy are used as `../rules/rules-design.md` §1.1 defines them.

**What published text says.** Regulation Z sets no life for a hold and no rule for reversing one. Two examples in Supplement I show that the amount charged may differ from the amount held: a hotel holds $1,000 and charges $1,100 (comment 55(b)(3)-4.iii), and a fuel pump holds $1 for a $50 purchase, under the heading "Settlement amount exceeds authorization amount" (comment 56(b)(2)-1.ii). The network rules that govern lifetimes and reversals could not be opened (`../card-year-design.md` §8). Every lifetime and every rule for a late message below is therefore a house rule, the card year's own.

**Versions.** The area lands as rules versions, each containing the ones before it. `V` below is the next free number when the first slice lands, `V + 1` the one after it.

## 2. Criteria

In this order.

1. **Resilience.** The result is the same after any kill, and does not depend on memory that a restart loses. A message that is late, repeated or out of order has one stated outcome, and no merchant's claim disappears without a trace.
2. **Earlier versions keep every byte.** Runs of the versions before `V` give the outputs they give without it.
3. **Thinnest complete slice first**, with an attack that can fail.
4. **State bounded by the run parameters.** It never grows during a run.
5. **Reach.** A record reads and writes one slot, at intake, and only bytes that an operator owns. Whatever joins the approval with the account's books happens at settlement.
6. **Checkable from the table.** An invariant can judge the feature at a barrier, without the stream.

**Bytes held for the area** (`../rules/rules-design.md` §12): APPROVAL `1`, `24..32` and `51`, unused values of `state`, `flags` and `legs`, and record kinds from 6. Bytes `0..32` belong to the operator `card.issuer`, so it can write them without a change to any ownership mask. AUTH `6..8` and the reserved bytes of LEDGER are held for the rest of the account, and AUTH and APPROVAL `32..40` for stand-in.

## 3. The Questions

### 3.1 May an approval's slot be used again?

One slot is allocated for each request an account may make in the whole period, `N` per account. The parameter set `year` has `N = 2,048`. By the generator's own formula (`../world/world-design.md` §9) an account makes about 258 requests in that year on average, an eighth of the block, and one of the busiest class about 750. Expiry gives every hold an end, which makes it possible to take a slot back.

#### A. Never. A slot belongs to one request for the whole run

What strains memory is then reduced by the size of the blocks: a smaller `N` (1,024 leaves room above the busiest class and halves the table; the generator's pre-pass refuses a value that is too small and names the one that suffices), or a directory with an exact block for each account, which gives back nearly all the unused slots.

- **Bytes:** none. A directory is a run constant and part of the manifest; it changes the id plan, and so belongs to a new run.
- **Stream, oracle:** unchanged, or one table of block sizes.
- **Invariants:** all stand. V2 (the balance is the sum of what the approvals posted, less payments) and V17 (each approved request has one egress record) keep their force, because every approval is still there.
- **Attack:** a message of any age finds the slot of its own request, so a repeat is always recognised.
- **Engine:** works as it is.
- **Given up:** the table grows with the period. The directory relies on knowing every account's requests beforehand, which a run over a finished file does and a live issuer does not.

#### B. A ring of `M` slots per account, reused after an end and a retention time

Request `n` uses slot `n mod M`. Settlement clears a slot whose approval ended long enough ago and marks it for request `n + M`.

- **Bytes:** a generation number in the slot (APPROVAL `1`); the full request number on every leg, in payload bytes that the authorization legs hold for stand-in; on AUTH the lowest number that has no free slot yet, since a decision cannot see the approval's slot (`6..8`, held for the rest of the account); on LEDGER the sum of what the cleared slots had posted, eight bytes, and the count of approvals among them.
- **Stream:** as above. A request that finds no free slot needs a decline code of its own.
- **Oracle:** the same bookkeeping, written a second time.
- **Invariants:** V2 and V17 rest on running totals that nobody can recompute from the table; V7 and V18 need new forms.
- **Attack:** this is where it fails. A clearing for a request whose slot was cleared can be told to be old, but not whether it was posted before. It must be dropped, which may lose a claim, or posted, which may charge twice. No rule avoids both once the slot is forgotten; a retention time only makes the case rarer.
- **Engine:** works as it is. The export would no longer hold every decision and approval, although it is where a run's results are read (`intake-and-settlement.md`).
- **What it saves:** a cardholder has 60 days to dispute an item, counted from the sending of the first statement that shows it (12 CFR 1026.13(b)(1)), and a dispute needs the approval. With a cycle before that and the hold's life before both, a slot is needed for about a hundred days. Over one year a ring is then about as large as a directory of exact blocks. It wins when the period is several years, or when the number of requests is not known beforehand.

### 3.2 Where is expiry decided, and what does a later clearing do?

#### A. At settlement steps that close a day, from the last step that changed the approval

`HOLD_DAYS` is a run parameter. At a step with timestamp `S` that closes at least one day, after all approvals have been confirmed and posted, an `OPEN` approval expires when the stored second of `S` is at least `HOLD_DAYS × 86,400` above its `settled_s`: `state` becomes `EXPIRED`, `settled_s` the step's second, and the hold leaves the slot and `LEDGER.confirmed_holds`. The open-to-buy pass of the same step returns the credit.

- **Bytes:** none. `settled_s` holds the second of the step that opened the approval. One value of `state` and one bit of `flags` are added. A hold lasts between `HOLD_DAYS` and one day more.
- **Stream:** no record. The manifest gains the parameter. The generator needs approvals that are never cleared.
- **Oracle:** one test per open approval on each closed day.
- **Invariants:** a checker can say from one table that no `OPEN` approval has outlived its term at the last closed day.
- **Attack:** the boundary is one settlement step, so a clearing in the window before it, and one in the window after it, decide the case.
- **Engine:** works as it is, with one addition to the handler. Its index of due approvals rests on the fact that only a leg or a window's close makes an approval due (`../engine/engine-design.md` §4.1). Expiry makes one due by the passage of time. The handler can keep, for each account, the lowest request number that is still open and look from there on when a day closes. That is a function of the table, rebuilt by the scan at a process's first step, as `NC-CORE-RT-083` demands.

#### B. At every settlement step, from the request's own timestamp

- **Bytes:** none; `request_s` is in the slot.
- **Invariants:** the same kind, to the second.
- **Attack:** an `AUTH_RECORD` leg that arrives late, or carries an odd timestamp, creates a hold that is born expired or outlives the others. The rules let position in the stream decide such things and never a leg's timestamp (`../rules/rules-design.md` §15).
- **Stream, oracle, engine:** as A, but the search runs at every step.

#### C. By a record in the stream

The issuer announces each expiry with a leg to the approval.

- **Bytes, stream:** a bit of `legs`; a record kind; the generator computes every expiry.
- **Oracle, invariants:** neither can say that an expiry is missing, because the rules do not say when one is owed.
- **Attack:** a lost record keeps the hold for the rest of the run, which is the defect the area is to remove.
- **Engine:** the simplest of the three; the approval becomes due through a leg like any other.

#### A clearing that arrives after the expiry

| Outcome | Effect |
|---|---|
| **Posted in full and flagged** `AFTER_END`; the state stays `EXPIRED` | The merchant's claim is on the books, as for every other irregular clearing (house rule HR-10). The account may exceed its limit, because the released credit may have been spent |
| Not posted; the slot keeps the amount | The books stay within the limit. A sale that took place is missing from the balance, and nothing in the area follows it up |
| Decided again against open-to-buy, at the step | A second credit decision outside the operator that makes them, whose result depends on the order in which one step treats an account's clearings |

### 3.3 Is a reversal acted on at intake or at settlement?

#### A. One leg to the approval, acted on at settlement

A record kind `REVERSAL` is addressed to the APPROVAL slot. Its amount is the *total* reversed so far, not a further deduction. Intake keeps the greatest total it has seen; settlement computes what the approval still stands at, `request_amount` less that total and never below 0, and lowers the hold to it, less what has been posted. When nothing is left to hold, `state` becomes `REVERSED`.

- **Bytes:** `reversed_amount`, `u32` at APPROVAL `28..32`; one bit of `legs`; one value of `state`.
- **Stream:** one leg. The generator draws reversals and must not clear what it reversed.
- **Oracle:** a maximum and a subtraction.
- **Invariants:** `hold` is what the approval stands at less `posted`; a checker recomputes it.
- **Attack:** the greatest total does not depend on order or repetition. Of two partial reversals that change places, the later total holds either way. A reversal before its request waits in the slot. One above the approval releases the whole hold, and the slot shows the excess. One that finds the amount already posted releases nothing and pays nothing back.
- **Engine:** works as it is; the leg is noted by the handler's index like a clearing.
- **Given up:** credit returns up to one window after the reversal arrives, as for a clearing.

#### B. Two legs, one of them to the account

A second leg to the AUTH slot raises what the account may spend at once.

- **Bytes:** room on AUTH to recognise a repeat. Two bytes of the operator's zone are free there, and they are held for the rest of the account.
- **Stream, oracle:** two legs that can disagree, arrive alone or change places.
- **Invariants:** open-to-buy is right only after the next step, and until then it may be too high.
- **Attack:** the account's slot does not say whether the approval exists, was approved or is already cleared. A stray or repeated reversal creates credit, and a request can be approved on it before settlement corrects the figure. In the rules only an opening raises what an account may spend at intake, and it does so once.
- **Engine:** works as it is.

#### C. Full reversal only, without an amount

- **Bytes:** one bit of `legs`, one value of `state`.
- **Stream, oracle, engine:** as A, smaller.
- **Invariants:** as A.
- **Attack:** *reversal above the hold* has no meaning, and a merchant who ships less than was ordered cannot say so before the clearing.

### 3.4 How is a clearing in parts accounted?

#### A. Numbered parts in the approval's slot: a bit for each, and one running sum

A `CLEARING` leg carries a part number `0 ..= 31` and a byte `more`, 0 on the final part. Intake takes a part when its bit is clear: it sets the bit, adds the amount to `clearing_amount`, and notes a final part. Settlement posts the difference between `clearing_amount` and `posted` and lowers the hold by it. The approval is `CLEARED` when a final part has been posted or nothing is left to hold.

- **Bytes:** `parts`, `u32` at APPROVAL `24..28`; two bits of `legs`, for a final part and for a second one; payload `16..18` of the `CLEARING` leg. With reversal this fills `24..32`; bytes `1` and `51` stay free.
- **Stream:** a clearing whose payload is zero there is part 0 and final, which is what the single clearing of earlier versions means. The generator splits some clearings.
- **Oracle:** a set, a sum and a difference.
- **Invariants:** `posted` never exceeds `clearing_amount` and equals it at a clean barrier; `clearing_amount` lies between the number of parts and that number times `MAX_AMOUNT`. 32 parts of the greatest amount fit in 32 bits, 43 would not.
- **Attack:** parts may arrive in any order and any number of times, and each counts once. Two final clearings with one number are a repeat; with two numbers they are two claims, both posted, and flagged.
- **Engine:** works as it is.
- **Given up:** the slot keeps the sum and the time of the last part, not each part. When parts fall into two billing cycles, each statement's sums are right, but the table alone no longer says which amount of which purchase each statement identifies (12 CFR 1026.7(b)(2)); the stream does. The rules make the same concession for single payments.

#### B. An ascending part number, as payments have

- **Bytes:** one or two bytes, and the running sum.
- **Stream, oracle, engine:** as A.
- **Invariants:** as A without the count of parts.
- **Attack:** a part overtaken by a later one has no effect. For a payment that is a stated weakness; here a merchant's claim would vanish whenever two messages change places, and changing places is the attack.

#### C. A slot for each part

- **Bytes:** a slot kind, with a block of slots for every approval. `slot_count` changes, and the table grows by that factor, in the part that already strains memory.
- **Stream, oracle:** the leg is addressed to the part's slot.
- **Invariants:** the strongest: every posting has its own amount and time, and `posted` is their sum.
- **Attack:** as A, with a line for each part.
- **Engine:** works as it is. The handler has far more slots to know about.

## 4. Recommended First Slice

**Rules version `V`: expiry, and the clearing that comes after it.** Options 3.1 A and 3.2 A, with the late clearing posted in full and flagged.

- It ends the one hold that otherwise lasts for ever, so it is complete in itself.
- It is all settlement: no record kind, no payload field, no slot byte. What it adds to the engine side is the one difficult thing of the area, work that falls due by time and not by a message.
- `HOLD_DAYS` is 7 by default, a house rule, and the same for every merchant category. The generator's longest ordinary delay between request and clearing is under six days, so an ordinary clearing is never late. The world leaf refuses parameters under which one would be.
- State 4 is `EXPIRED`; `flags` bit 2 is `AFTER_END`. A clearing above the approved amount that comes after the expiry carries `OVER_CLEARED` as well.
- The parameter set for a full year under `V` takes `N = 1,024`.

**Why slots are not reused.** The area's attack is the late and repeated message, and reuse is the one choice that has no right answer to it. Over a year it saves about what exact blocks save. The tenet *bounded memory and atomic crash safety over in-place convenience* asks for state bounded by the run parameters, which it is.

**What is given up.** The table still grows with the period. A hold ends at a day's end, not at an hour. No category has a longer life, and a merchant cannot extend a hold or raise it. A late clearing can take an account over its limit.

**What follows.** Version `V + 1`: reversal and clearing in parts together, options 3.3 A and 3.4 A. It is all intake: one record kind, eight slot bytes, no new way for work to fall due. The two share one piece of arithmetic (what the approval stands at, less what is posted) and are attacked by one set of permutations. Three rules change with it:

- `OVER_CLEARED` comes to mean *posted more than the approval stands at*, so a clearing after a reversal and a reversal after a clearing both show. It can then be set by a step later than the one that posts.
- A posted part renews the term, because `settled_s` moves with it.
- `cycle_purchase_count` has 16 bits, and 32 postings for each of `N` approvals can exceed them. The version must bound `N` or let the count wrap.

**What would reopen 3.1.** The engine lets a handler emit records (request 4 of `../engine/engine-design.md` §8), so that an ended approval can leave the table as a record; or a run is to cover several years or an open-ended stream. Byte `1` of APPROVAL stays free for a generation number.

No option recommended here needs a request to the engine. Request 3 there, marking only the pages a handler wrote, would take the unused slots out of the cost of a commit, though not out of memory.

## 5. The Attack That Lands with It

**Cases for `V`,** each with its values worked out by hand in the proof leaf and each program held to them by itself. The base is the worked example of `../rules/rules-design.md` §10.1: a hold of 30,000 cents confirmed at the step of 1 January 10:00. With seven days it expires at the step of 9 January 00:00, since 8 January 00:00 comes ten hours too early.

| Case | Must hold |
|---|---|
| No clearing | `OPEN` at the barrier of 8 January; `EXPIRED`, `hold` 0 and `open_to_buy` back at 50,000 at that of 9 January |
| Confirmed by the step of 2 January 00:00 | also expires on 9 January 00:00, exactly seven days later |
| Clearing in the last window before the expiry | `CLEARED`, no flag: the step posts before it expires |
| Clearing in the first window after it | `EXPIRED`, posted in full, `AFTER_END` |
| The same clearing on both sides of it | posted once |
| TICKs missing across the expiry | the late step posts first, then expires what is left |
| A request that needs the held credit, in the last window before and the first after | declined, then approved |
| A late clearing after that credit was spent | posted; `open_to_buy` is negative |
| `AUTH_RECORD` a window late | the term runs from the step that confirms |
| Expiry at a cycle close, a month's end, 29 February and the year's end | the statement shows no trace of it |

Around these stand the hostile streams with a mutation that moves a clearing past the expiry, seeded kills, and the oracle at every barrier.

**Cases for `V + 1`.** For one approval with a request, two parts and a reversal, every order of the legs, each leg once and twice, and every place of a TICK among them. The final `posted` and `reversed_amount` must be the same in all of them. Beside these: two final parts with one number and with two; a reversal above the approval, after a part and after the last one; a part before its request.

**How the attack could pass while the feature is wrong**

1. **Nothing expires.** In a generated world every approved purchase is cleared within its term, so a program without expiry agrees with an oracle without it. *Prevention:* a share of purchases is never cleared, and the fixture has a floor for each situation: expired, expired and then posted, cleared in the last window.
2. **The restart hides a broken index.** The first step of every process scans all approvals. Under a dense kill schedule most expiries could fall on such a step, and an index that forgets holds that fall due by time would never be used. *Prevention:* expiries far from any restart, a count of those found by the index, the check of the index against a scan in builds with debug assertions, and a mutant that drops the time clause and must be caught.
3. **The invariants stay silent.** A hold that never ends satisfies V1, V8 and V14: slot and ledger agree on the wrong figure. *Prevention:* two invariants of its own. In one table, no `OPEN` approval has reached its term by the last closed day. Between two barriers, an approval that went from `OPEN` to `EXPIRED` with nothing posted has a `settled_s` at least `HOLD_DAYS` later than before, which catches an expiry that comes too soon.
4. **Both programs misread the boundary alike.** *Prevention:* the values above are stated in the document, on both sides of each boundary.

## 6. What Only Julian Can Decide

1. **May a run ever forget an approval?** Recommendation: no. Every request keeps its slot, the year's block shrinks to 1,024, and exact blocks come if memory at scale demands them.
2. **Is expiry alone enough for the first version, with reversal and parts together in the second?** Recommendation: yes. The first brings the work that falls due by time, the second the messages.
3. **How long does a hold live, and is it the same for every kind of merchant?** Recommendation: seven days for all, a run parameter labelled as the card year's own.
4. **Is a clearing after the expiry charged in full, even when it takes the account over its limit?** Recommendation: yes, flagged, as every other irregular clearing is.
5. **Where do merchant refunds belong?** A reversal after the clearing returns no money here, and no area of the landing order has the refund that would, although 12 CFR 1026.12(e)(2) gives the issuer three business days to credit one. Recommendation: an entry of its own in the landing order, before disputes, which will need it.
6. **Should the engine offer timers as a library before the first feature that falls due by time?** Recommendation: no. The handler keeps its own index here, and the question is taken up when a second area needs the same thing.
