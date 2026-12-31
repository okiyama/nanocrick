---
parent: rules
prefix: NC-GYM-CARD-RULES-ACQUIRER
---

# rules — Acquirers (rules version 19)

Parent: `rules-design.md`, which this document extends and whose terms it uses
Stands on: `approval-life-design.md` (rules version 4, the expiry of an approval), `mid-year-rule-design.md` (rules version 5, the request limit), `approval-parts-design.md` (rules version 7, reversal and clearing in parts), `refunds-design.md` (rules version 9, merchant refunds)
Specs: `acquirers-specs.md` (`NC-GYM-CARD-RULES-ACQUIRER`)
Examples: `acquirers-examples.md`
Decision: `../decisions/acquirers.md`

## 1. Context

A card payment has two banks. The issuer gave out the card and answers the request. The acquirer works for the merchant: it sends the request, claims the money and is owed it. Up to version 9 the card year has issuers only. A posted purchase raises what a cardholder owes, and nobody is owed anything for it.

Version 19 is version 9 with **acquirers**. Every merchant belongs to one of `Q` acquiring banks. Requests, charges, reversals and refunds name the bank they come through. Settlement keeps a position and a daily net for each bank, issuers included, and what each bank is owed can be added up again from the approvals and the refunds. No money moves between banks: a position says what is owed, and nothing pays it.

Version 19 adds one run parameter, two payload bytes on five record kinds, one slot kind, two bytes on an approval, one bit on a refund and nine invariants. It adds no record kind, no response code, no reason code, and nothing on WORLD, AUTH, LEDGER or STATEMENT. "Version 19" as a mark means every run with `R >= 19`, as `rules-design.md` §1 says for the other versions.

**Beside version 9.** When every record comes through its merchant's own bank, no cardholder's money changes: every balance, hold, answer, statement and fee is that of a run with `R = 9` over the same records without the bank. The tables differ in the two bytes on the approvals and in the slots of the banks, which version 9 does not have (`ACQUIRER-006`).

**A version for a whole run.** The new slots change `slot_count`, so no image of another version fits a table of version 19. A program that is asked to apply another version to a stream whose manifest names 19, or version 19 to a stream whose manifest names another, refuses before it applies a record (`NC-GYM-CARD-RULES-SWITCH-037`, example RQ38). Nor can a year that has begun go on under version 19: a table of another version has no place for the slots of the banks, so such a change is not possible, and not merely not offered. A change from version 19 to a higher version with the same slots is not ruled out by this.

## 2. Terms

| Term | Meaning |
|---|---|
| Bank | An issuer, an acquirer, or the unassigned bank |
| Bank of a merchant | The acquirer `1 + (merchant mod Q)` |
| Right bank, wrong bank | Of a record: the acquirer it names is, or is not, the bank of the merchant it names. The merchant of the approval has no part in this |
| Unassigned bank | Number `Q + 1`. It stands for "a charge was posted and no record says for whom". It sends nothing |
| Position | What a bank is owed for everything posted so far or, when negative, what it owes |
| Net of a day | The part of the position that the steps of a day booked |
| Another merchant | Of a charge: it names a merchant that is not the one of the approval. Its bank can well be right for the merchant it names |

"Charge" is a `CLEARING` record, whole or a part.

## 3. The Run Parameter `Q`

`Q` is the number of acquirers, `1 ..= 65,534`, by default 3. The bound leaves room for the number `Q + 1` in 16 bits. Below version 19 it is not read. A manifest of version 19 always states it, as `acquirers`, because the length of the table depends on it.

**Why a formula.** An account finds its issuer by `1 + (a mod I)`, and a merchant its acquirer in the same way. No table of merchants is needed, and every program can say of a record by itself whether it comes from the right bank. A proof that a later area computes over the merchant then covers the bank as well.

**The table.** With `Y0 = 1 + A × (2 + C + N + F)`, the number of slots in version 9:

| Slots | Kind |
|---|---|
| `0 ..= Y0 − 1` | as in version 9 |
| `Y0 + i − 1` | PARTY of issuer `i`, `1 <= i <= I` |
| `Y0 + I + q − 1` | PARTY of acquirer `q`, `1 <= q <= Q` |
| `Y0 + I + Q` | PARTY of the unassigned bank |

`slot_count = Y0 + I + Q + 1` is at most `2^32 − 1`. With 4 issuers and 3 acquirers the table is 8 slots longer.

## 4. The Records

| Record | New in version 19 | Before |
|---|---|---|
| `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING`, `REVERSAL`, `REFUND` | payload `36..38` (record bytes 100 and 101): `acquirer`, `u16` | had to be 0 on all five |

The offset is the same on all five, so one check reads it. Every other byte of the payloads that has to be 0 still has to be (example RQ34). `ACCOUNT_OPEN`, `PAYMENT` and `LIMIT_SET` have no merchant and name no bank.

**The application checks** of `rules-design.md` §3.4 gain two reasons to dead-letter a record, both with reason 11 and `dlq_op_index = 0`:

- a `CLEARING` from the wrong bank;
- any data record addressed to a PARTY slot (example RQ33).

A wrong bank is no reason to reject any other kind. The numbers 0, `Q + 1` and above are wrong like any other wrong number (example RQ31).

## 5. The Slots

**PARTY**, one for each bank:

| Off | Type | Field | Written by |
|---|---|---|---|
| 0 | i64 | `position`: everything booked so far | settlement |
| 8 | i64 | `day_net`: what was booked since a day was last closed | settlement |
| 16 | i64 | `last_net`: `day_net` as it stood when a day was last closed | settlement |
| 24 | u32 | `last_day`: the day that was closed last, as days since 1970-01-01; 0 before the first | settlement |
| 28 | 36 × u8 | reserved | — |

**APPROVAL.** Bytes `40..42` are `acquirer`, `u16`: the bank that is owed what is posted. 0 means that nothing is posted. Settlement writes it.

**REFUND.** Byte 2 is `wrong_bank`: 1 when the refund came from the wrong bank. `card.issuer` writes it at intake with the rest of the slot. It stands apart from `marks`, which settlement writes.

## 6. Intake

| Record from the wrong bank | What happens |
|---|---|
| `AUTH_DECIDE` | answered with code 4, no route |
| `AUTH_RECORD` | taken as if the bank were right |
| `CLEARING` | dead letter |
| `REVERSAL` | takes effect |
| `REFUND` | taken, and `wrong_bank` is set |

No intake reads or writes a PARTY slot or bytes `40..42` of an approval.

### 6.1 A request

A request through the wrong bank gets code 4, `DECLINED_NO_ROUTE`, the code of a request that names the wrong issuer. The route is looked at before the account and the money, so the code is 4 also when the account is not open or the amount is too high (example RQ36).

**It counts toward the request limit,** as every request does that is answered. The limit test does not look at the bank: it has run and has counted when the route is judged. The request is counted (example RQ4), and one beyond the limit gets code 4 from the wrong bank and code 5 from the right one. It also uses its request number, as any declined request does.

An `AUTH_RECORD` decides nothing. The two legs of a request can name different banks; the answer follows the bank of `AUTH_DECIDE`.

### 6.2 A charge

**A charge from the wrong bank waits in the dead letters until the right bank sends it.** The approval is not touched: its part number stays free, a "no more follows" on the refused charge is not heard, and the hold stands (examples RQ6, RQ11). The term of the hold runs on as if no charge had come. If the right bank sends the charge within the term, it is posted like any other. If it sends the charge later, the hold has ended by expiry, and the charge is posted in full and marked `AFTER_END`, as every late one is (example RQ7).

**A charge that names another merchant** and that merchant's bank does not contradict itself. It is posted, and the cardholder pays it. Which bank is owed the money is said in §7.1, and §9 says what cannot be seen afterwards. It takes the number of its part like any other charge, so what comes after it depends on that number:

| After a charge of merchant 78 for an approval of 10,000 of merchant 77 | The cardholder pays | Bank 3 is owed | Example |
|---|---|---|---|
| 10,000 from 78, final, and nothing else | 10,000 | 10,000 | RQ9 |
| 10,000 from 78, final, then the true 10,000 as the same part | 10,000 | 10,000 | RQ8 |
| 1 from 78, final, then the true 10,000 as the same part | 1 | 1 | RQ39 |
| 10,000 from 78, final, then the true 10,000 as the next part | 20,000 | 20,000 | RQ40 |

The error is as large as the foreign charge, or as large as the true charge that it pushes out. In the third row the true claim is taken for a repeat, and no dead letter says that it is gone.

### 6.3 A refund

**A refund from the wrong bank is credited, and marked.** Refusing a refund costs the cardholder a fee on goods that went back; refusing a charge costs the cardholder nothing, and the bank that wants the money can send it again. That is the whole reason for treating the two differently.

The mark is that of the first record with the refund's number. A repeat neither sets nor removes it (examples RQ16, RQ17). The merchant that counts is the one that the refund names, also when its purchase names another (example RQ19).

### 6.4 A reversal

**A reversal from the wrong bank takes effect.** It lowers a hold and moves no money, so no bank's position depends on it (examples RQ23, RQ24). Nothing on the table shows that its bank was wrong.

## 7. Settlement

A step keeps the order of `refunds-design.md` §7 and gains one item, the last: for each account window close, approvals, payments and refunds; the closed days with their due tests and cycle closes; open-to-buy; **then the banks' days**.

### 7.1 Which bank is owed

The step that first posts something to an approval names its bank and never changes it:

| At that point | `acquirer` | Example |
|---|---|---|
| the `AUTH_RECORD` has come | the bank of the approval's merchant | RQ1, RQ9, RQ15 |
| it has not | `Q + 1`, unassigned | RQ13 |

- **The charge is not asked.** An approval of merchant 77 that is cleared as merchant 78 is owed to the bank of merchant 77 (example RQ9). The approval is the one record of who was meant. If the sender were owed, the right charge would come second, be taken for a repeat, and the wrong bank would keep the money (example RQ8).
- **Parts follow the first.** The parts of one approval can come through two banks, each right for the merchant it names. All of them are owed to one bank (example RQ10).
- **A record that comes later does not move the money.** The bank stays unassigned (example RQ13). A record that comes in the window of the first charge is in time, in whatever order the two stand (example RQ14).
- **The two halves of a request can name different merchants.** The one of the `AUTH_RECORD` stands on the approval, so its bank is owed, also when the request was approved for the other one (example RQ41).
- **The state of the approval does not matter.** A declined request that is charged all the same is owed to the bank of its merchant (example RQ15).

### 7.2 What moves a position

| Event | Issuer of the account | Other side |
|---|---|---|
| a step posts `d` to an approval | `−d` | `+d` to the approval's bank |
| a step credits a refund of `x` | `+x` | `−x` to the bank of the merchant that the refund names |

Both `position` and `day_net` move. Nothing else moves either of them: no payment, no late fee, no expiry, no reversal and no statement (example RQ29). Those are between the cardholder and the issuer, or no money at all. The same will hold for interest and for a credit that an issuer gives by its own decision in a dispute.

- A refund whose purchase stands under the unassigned bank is booked to the bank of its merchant. That bank then owes what the unassigned one is owed (example RQ22). One for a purchase that was taken back before anything was posted is booked in the same way (example RQ45).
- An acquirer's position can fall below 0, when more is given back than was posted for its merchants (examples RQ20, RQ21). A refund above its purchase is booked whole, as it is credited whole (example RQ43).
- A position could leave the range of `i64` only with more than 2.8 billion approvals, each posted in 32 parts of the highest amount. The arithmetic wraps as everywhere.

### 7.3 The net of a day

A step that closes at least one day ends with this, for every PARTY slot, whether or not anything was booked:

    last_net = day_net;  day_net = 0;  last_day = the last day that the step closes

- **A day's net is what its steps booked.** The step at midnight posts what waits and then closes the day, so the last window of a day belongs to it. A charge that comes after that step belongs to the next day, whatever time it bears (example RQ27).
- **Missing TICKs.** A step that closes several days stands for all of them. Their joint net stands under the last one (example RQ25). When the TICK of midnight is missing, the next step posts first and closes afterwards, so charges of the following morning fall into the day before (example RQ26).
- **A refund of an earlier day's purchase** lowers the net of the day on which it is credited. The net of the earlier day is not corrected (example RQ18).
- **A restart in the middle of a day** finds `day_net` in the image. Charges that waited at the barrier are booked by the next step, once (example RQ28).
- **One day back, no further.** The slot keeps the day that was closed last. The net of every day of a run is read from the barriers behind its midnights.

## 8. Invariants

`rules-design.md` §7 says what a barrier is. The invariants of version 9 hold in version 19 in the form that version 9 gives them, V13 with other free bytes: it leaves out APPROVAL `40..42` and bit 0 of REFUND byte 2, and covers bytes 28 to 63 of PARTY. Nine are new:

| Id | Read from | Invariant |
|---|---|---|
| VQ1 | one table | An approval names a bank exactly when something is posted to it, and the number is at most `Q + 1` |
| VQ2 | one table | A named acquirer is the bank of the approval's merchant, and the record of the request has come. An approval of the unassigned bank carries `NO_APPROVAL` |
| VQ3 | one table | The position of an acquirer, and of the unassigned bank, is the sum of `posted` over the approvals that name it, less the credited refunds of its merchants |
| VQ4 | one table | The position of an issuer is the sum of the credited refunds of its accounts, less the sum of `posted` over their approvals |
| VQ5 | one table | The positions of all banks add up to 0, and so do `day_net` and `last_net` |
| VQ6 | one table | `last_day` is the last closed day. After one closed day `last_net + day_net` is the position. Behind a step at 00:00 that closed a day `day_net` is 0 |
| VQ7 | two tables | A bank once named and the mark of a refund once received stay. Between two barriers at most one closed day apart, each position moves by what the nets say |
| VQ8 | one table and the ingress before the barrier | Each refund carries the mark that its first record deserves, and each approval the bank that the order of its records gives |
| VQ9 | one table and the ingress before the barrier | Where `response` or `decision_log` says that a request was approved, the first accepted `AUTH_DECIDE` with its number named the right issuer and came from the right bank |

All hold at every barrier of every stream, clean or not. In a run with `R <= 18` a checker neither evaluates nor names them.

**Why the sum of all positions is not enough.** One step writes both sides of a booking, so a wrong pair adds up to 0 as well as a right one. In example RQ2 a program that books the 7,000 of bank 1 to bank 2 leaves 4,000 and 17,000 where 11,000 and 10,000 are right. The sum is 0 both times. VQ3 adds up the approvals of bank 1, finds 11,000, and names the slot. A program that books one charge to the wrong bank and another of the same amount back has the right positions; its approvals name banks that are not their merchants', and VQ2 finds it. VQ5 is evaluated because it is the only check of `last_net` across the banks.

**Why VQ9 needs the ingress.** An approval keeps the merchant of the `AUTH_RECORD` and no bank of the request, so a table cannot say by which way an approved request came. The first `AUTH_DECIDE` with a number is the one that decides; a repeat through the wrong bank changes nothing and is not looked at (example RQ44).

## 9. What No Check Can See

- **That a charge named another merchant.** It is posted, and the table is byte for byte the one that a charge under the right name leaves (example RQ9). Only the input tells the two apart. **In plain words: one shop can charge a purchase that was approved for another, the cardholder pays, and no savepoint ever shows it.** No invariant notices it either. `card.issuer` could compare the two merchants. That it does not is a question of room. It may write bytes 0 to 31 of a slot, and on APPROVAL all of them are in use or held for later areas. Held are byte 1 for how the card was used and for entry limits, bit 2 of `legs` for stand-in, and bits 6 and 7 of `legs` for kinds of authorization (`../decisions/acquirers.md`, choice 7).
- **That a bank is owed money which another bank claimed.** This follows from the first point. The bank of the approved merchant is owed the money, whether or not it ever sent a charge. A later version that wants to close this has to store the bank or the merchant of a charge on the approval, in a byte that the operator at intake may write, and then say who is owed when the two differ. It needs a byte outside the operator's mask, or another layout of bytes that another version fills.
- **That the claim of the right bank was pushed out** by a charge with the same part number (example RQ39). It is a repeat, and a repeat leaves no dead letter.
- **That the halves of a request named different merchants.** The table and the ingress satisfy every invariant (example RQ41).
- **Who is owed what stands under the unassigned bank.** `acquirer = Q + 1` says that nobody knew at the time. A record that comes later names the merchant, and the money stays where it is.
- **Why a request got code 4.** The code has two causes, the wrong issuer and the wrong bank. The slot keeps the code and not the cause.
- **That a request from the wrong bank was refused under another code, or did not use up its number and was never asked again.** With the ingress at hand VQ9 finds one that was approved, also when a later request with the same number was. Without it no invariant finds any of them. The comparison with the oracle finds all (example RQ3).
- **That a refused charge left no dead letter.** The invariants read the table, and the table is right. The comparison of the outputs finds it (example RQ6).
- **That a reversal or an `AUTH_RECORD` came from the wrong bank.**
- **The nets of single days behind missing TICKs** (§7.3).
- **That a refused charge was never sent again.** The dead letters hold it, the table does not. The merchant's bank is then not paid for a sale, and no cardholder is charged.

**Wrong tables that satisfy every invariant** when the checker is not given the ingress. The comparison with the oracle finds both:

| Wrong rule | Example | Right | Wrong |
|---|---|---|---|
| A refund from the wrong bank is not marked | RQ16 | `wrong_bank` 1 | 0 |
| The net of the last day is lost on both sides of a booking | RQ18 | `last_net` 1,000 and −1,000 | 0 and 0 |

With the ingress VQ8 finds the first. The second is found by VQ7 where a barrier of the day before is at hand.

## 10. Well-Formed Streams

A version 19 stream is well formed when it has the properties of `refunds-design.md` §10 and every record that names a merchant comes from the right bank. A request and its charges and refunds name one merchant in such a stream, as before.

In such a stream no request gets code 4 for its bank, no refund is marked, and the unassigned bank has a position and nets of 0 throughout (`ACQUIRER-053`). A value there is a sign of a lost record.

## 11. How the Area Meets the Others

| Area | Meeting point |
|---|---|
| Expiry of an approval (version 4) | A refused charge neither ends nor extends a hold (RQ7) |
| Request limit (version 5) | A request from the wrong bank counts (RQ4) |
| Reversal and clearing in parts (version 7) | The parts of an approval are owed to one bank (RQ10). A refused part leaves its number free (RQ11) |
| Merchant refunds (version 9) | Every credited refund is booked, those above their purchase and those without one included (RQ20, RQ21, RQ43) |

What areas that are not on the tree need from this one, or give to it:

- **Chargebacks** take the PARTY slots and their positions. A chargeback moves an amount from an acquirer back to an issuer, so VQ3 and VQ4 each gain a term. It needs the bank of every posted purchase, also of one whose request was never recorded: that is the unassigned bank, and a chargeback against it takes back money that no bank was ever named for. It needs the net of a day to be closed after the exchanges of that day have ended. The banks' days are the last item of a step for this reason: whatever a step does on behalf of a closed day has to be booked before them, or it falls into the next day.
- **A refund that is taken back** moves the positions as a charge does, in the step that takes it back, with the bank to which the refund was booked. VQ3 and VQ4 then add up the refunds that stand, or gain a term for those taken back.
- **Stand-in** answers a request in place of the issuer. Such a request came through a bank and is judged as in §6.1, before the network answers it. The advice that tells the issuer afterwards comes from the network and names no acquirer. If a charge can follow an advice without an `AUTH_RECORD`, that area has to say whether the advice's merchant names the bank; as the rules stand, the charge goes to the unassigned bank.
- **Kinds of authorization** may change the amount of an approval after it was given. A record that does so names a merchant and should name a bank; whether it is refused from the wrong bank is for that area to say.
- **Entry of the card, checkout and tokens** need nothing from this area and give it nothing. A proof computed over the merchant covers the bank, because the one follows from the other.
- **Limits by entry method** need nothing and give nothing.
- **Interest and disputes between cardholder and issuer** move no position.

## 12. House Rules and Sources

| Id | Rule | Value |
|---|---|---|
| HR-Q1 | The bank of a merchant | `1 + (merchant mod Q)`, for the whole run |
| HR-Q2 | A request from the wrong bank | no route, code 4; it counts toward the request limit |
| HR-Q3 | A charge from the wrong bank | a dead letter; the approval is untouched |
| HR-Q4 | A refund from the wrong bank | credited, booked to the bank of its merchant, marked |
| HR-Q5 | A reversal from the wrong bank | takes effect |
| HR-Q6 | A charge that names another merchant | posted, and the bank of the approved merchant is owed |
| HR-Q7 | A charge without a record of its request | owed to the unassigned bank, for good |
| HR-Q8 | The net of a day | what the steps up to the one that closes it have booked |

**What the sources say.** The manual is Mastercard's Transaction Processing Rules, edition of 9 June 2026; the rules are the Mastercard Rules, edition of 1 December 2026; the regulation is 12 CFR Part 1026.

| Source | Substance | Grade |
|---|---|---|
| Manual 1.2, 2.1 | An acquirer obtains authorizations for its merchants. That it passes the answer on is said for refunds and implied for the rest | read as text |
| Manual 2.11.2 | An issuer releases a hold once it has matched a reversal with its request. The sender's bank is not among the data named for the match | read as text |
| Manual 2.13.1, 3.15 | A merchant hands a refund to its acquirer within three business days, and the acquirer clears it within five calendar days | read as text |
| Manual 2.13.2 | The issuer is advised to approve a refund when the account is open, and posts it or raises the open-to-buy within one day of its clearing | read as text |
| Manual 2.18.1 | A customer of the network sends accurate clearing data, corrects and sends again what was rejected where that is appropriate, and balances its clearing against the network's net settlement advisement of each day, which is the record that counts | read as text |
| Manual 2.20 | A customer that an error has enriched without cause reimburses those that bore the loss. It speaks of any error, and not of a claim by a wrong bank | read as text |
| Manual 3.15.1 | A purchase is presented within a set time. A late one has to be accepted when the account is in good standing or the charge can be honoured | read as text |
| Rules 5.4.1, 5.13 | A merchant submits its sales to its acquirer. The acquirer that acquired a sale pays the merchant for it | read as text |
| Rules 8.2, 8.2.3 | Customers that use the network for authorization and clearing settle net through it, unless two of them agree to settle with each other. They reconcile each day | read as text; the Settlement Manual that these rules refer to was not opened |
| Rules 8.1, 8.3 | An interchange fee passes between acquirer and issuer | read as text |
| 1026.12(e)(2) | The issuer credits a refund within 3 business days of receiving the credit statement. It names no exception for one that came through the wrong bank | read as text (`refunds-design.md` §12) |

**No source covers a claim by a wrong bank.** The manual and the rules were searched for a claim by an acquirer that is not the merchant's, and nothing was found. The network's clearing specifications and its Chargeback Guide were not opened. HR-Q2 to HR-Q7 are therefore house rules. The nearest text for HR-Q3 is manual 2.18.1: what is rejected is corrected and sent again, which is a duty of the sender and no promise that the charge comes. The nearest for HR-Q4 are manual 2.13.2, which has the issuer post a refund within a day, and the regulation, and for HR-Q5 manual 2.11.2. For HR-Q6 and HR-Q7 it is manual 2.20: whoever holds money by an error gives it back to the one who bore the loss. The card year leaves such money where it was booked.

### 12.1 Where the card year departs from the sources

| Source | What the card year does |
|---|---|
| Rules 8.1, 8.3: interchange and other fees between banks | **None, and none is planned.** A position is the plain sum of purchases and refunds, so it is not what real banks would settle |
| Rules 5.4.1, 8.2: the acquirer pays the merchant, and the banks settle | No money moves. Positions grow for the whole run |
| Manual 2.18.1: the net advisement of a day is balanced against the clearing sent | The net stands on a slot, and no bank answers it |
| Manual 2.20: errors are put right between the customers | Nothing is moved afterwards. What a bank is owed by an error stays under it (RQ9, RQ13) |
| Manual 2.18.1: rejected claims are corrected | A refused charge is not reported to its sender. It stands in the dead letters |
| None that was read | A merchant has one bank for the whole run. Large merchants are known to use several |

## 13. Decisions & Alternatives

What was decided about the area as a whole, with its options, is in `../decisions/acquirers.md`.

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Where positions stand** | A slot for each bank | WORLD `32..64` | Four 64-bit sums are too few for several banks, and a check by bank finds what a check of the total cannot. |
| **Who writes the bank of an approval** | Settlement, at the first posting | `card.limit`, whose mask covers bytes `40..48`; `card.issuer` at the `AUTH_RECORD` | `card.limit` may not read the merchant. `card.issuer` may not write the bytes. Settlement runs while no operator does and may write any byte. |
| **When the bank is named** | At the first posting | With the `AUTH_RECORD` | A bank on an approval to which nothing is posted says nothing, and VQ1 could not tie the two. |
| **The record comes after the first posting** | The bank stays unassigned | The money moves to the merchant's bank | A second booking that no record of money brings would change the net of a day that may be closed. |
| **A mark on a charge that names another merchant** | None | Byte 42, set by `card.issuer`; a bit of bytes 0 to 31; a wider mask for `card.issuer` | Byte 42 lies outside its mask. In its mask no bit is free. The third moves bytes that a later area holds. The price is stated in §9. |
| **The mark of a refund** | Byte 2 of its slot | A bit of `marks` | `marks` is written by settlement, at the credit. The bank is known at intake only. |
| **The place of the number in the payload** | Bytes `36..38` on every kind | The lowest free bytes of each kind | One offset for all five, and no byte of the issuer's bookkeeping moves. |
| **`last_day` on a quiet day** | Written on every PARTY slot | Written where something was booked | With one value on all slots a missing close shows, and `last_net` 0 means "nothing that day". |
| **Files** | A design, a specs and an examples file of the area's own, with a facet `ACQUIRER` | More sections in `rules-design.md` | As for refunds: the area reads as one piece. |

## 14. Requirement Lines

The lines are in `acquirers-specs.md`; the numbers stand for `NC-GYM-CARD-RULES-ACQUIRER-…`.

| Section | Lines |
|---|---|
| §3, the run parameter and the table | 001 to 004, 007, 008 |
| §1, beside version 9, and a version for a whole run | 005, 006 |
| §4, the records | 009 to 018 |
| §5, the slots | 019 to 022 |
| §6, intake | 023 to 029 |
| §7.1, the bank of an approval | 030 to 033 |
| §7.2, what moves a position | 034 to 039 |
| §7.3, the net of a day | 040, 041 |
| §7, what a step leaves alone | 042, 043 |
| §8, V13 and VQ1 to VQ9 | 044 to 052, 058 to 060 |
| §10, streams without a wrong bank | 053 |
| §8, the checker | 054 to 057 |

## 15. Open Questions

1. What a network does with a charge from a bank that has no part in the purchase.
2. Whether an issuer declines, or the network rejects, a request that names the wrong acquirer, and with which code.
3. How large the share of merchants with several acquirers is.
