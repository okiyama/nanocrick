---
parent: rules
prefix: NC-GYM-CARD-RULES-PAY
---

# rules — Payments Completed (rules version 15)

Parent: `rules-design.md`, which this document extends and whose terms it uses
Stands on: `credit-balance-design.md` (rules version 14, payout of a credit balance and take-back of a refund) and what it stands on, above all `interest-design.md` (rules version 8), `refunds-design.md` (rules version 9) and `disputes-design.md` (rules version 11)
Specs: `payments-specs.md` (`NC-GYM-CARD-RULES-PAY`)
Examples: `payments-examples.md`; those with payouts, refunds and disputes: PB1 to PB8 of `versions-together-examples.md`
Decision: `../decisions/payments.md`

## 1. Context

Up to the version before this one a payment is a sum on the account. One that arrives too far out of turn, or under a number that was used before, is accepted and leaves no trace, and a payment that the bank does not honour can never be taken back. This version gives each payment a place of its own:

- **No payment vanishes.** Every accepted payment is credited, or is counted and summed on the account as refused.
- **A payment can come back** within 60 days of its credit, by a record of its own. It has then repaid nothing: what the account owes, its interest and its period free of interest become what they would have been without it.
- **What a payment brings beyond what was owed is held** while the payment can still come back. It raises no room for purchases beyond the credit limit.

**This is rules version 15.** It stands on version 14, and every line that holds from it on says "15 or higher".

The version adds the record kind 20 `PAYMENT_RETURN`, the slot kinds PAYMENT and HISTORY and the run parameter `PLACES`. It gives the record `PAYMENT` another address and the bytes `32..40` of LEDGER another meaning. It adds no response code and no reason code, and no byte of an AUTH, an APPROVAL or a STATEMENT slot.

**Beside version 14.** A payment has another address, so a stream of one version is no stream of the other. Take a version 14 stream in which each account's payment numbers are 0, 1, 2, … in order, no payment is more than what is owed when it is credited, and every number has a place. Address its payments to their places. The run at version 15 then agrees with that of version 14, byte for byte, in every AUTH, STATEMENT, APPROVAL, REFUND, DISPUTE and PAYOUT slot, in LEDGER but for `32..40`, in WORLD but for `run_tag`, and in egress. The dead letters agree but for the addresses of payments.

**No run changes into it.** The new slots change `slot_count`, and a table of another size is no table of the run. A stream at version 15 is followed with version 15 from its first record to its last, and a stream of another version is never followed with it (§14).

**The window of payment numbers** (`rules-design.md` §5.6) stays as it is at versions 2 to 14, with every result.

## 2. Terms

| Term | Meaning |
|---|---|
| Place | The PAYMENT slot kept for one payment number of one account |
| Return | The record that says that a payment was not honoured. It is no refund, no reversal of a purchase and no payout |
| Returned payment | A credited payment whose return was accepted in time and applied |
| Refused payment | An accepted payment that is not credited: another payment had its number, or its number has no place |
| `f` | The first day that is not closed before a step: `last_settle_ns / DAY_NS`, or `START_DAY` for the first step |
| Day of the credit, day of the return | `f` of the step that credits the payment, and of the one that takes it back. Days are epoch days |
| In time | Of a payment that was credited after statement `z` was cut and before the next one: its day of credit is not after `z.due_day` |
| What stands | The payments in time that have not come back |
| Missing on a statement | What of its balance is still to be paid for the cycle after it to stay free of interest: `new_balance`, less the payments in time, and raised again when one of them comes back |
| Day figures | For a closed day, what the account owed and the new purchases of its cycle: the two amounts from which the day's addition is formed (`INTEREST-033`, and `DISP-099` for an amount set aside) |
| Held money | The part of a payment that was more than the account owed when it was credited |
| Room | `AUTH.open_to_buy` |
| Bad payment | One that comes back, seen from before its return |

## 3. What It Takes from the Regulations

The sections are those of 12 CFR Part 1026 (§16), unless another part is named.

| The regulation | How this version meets it |
|---|---|
| A payment is credited as of the date of receipt (1026.10(a)). A cheque is received when the creditor gets it, not when the funds are collected (comment 10(a)-2.i) | A payment is credited at the end of its window, also one that later comes back. One that is refused is not credited (§16.1) |
| When grace is lost, no interest on days of earlier cycles and none on what was repaid in time (1026.54(a)(1)); neither applies to "Adjustments to finance charges as a result of the return of a payment" (1026.54(b)(2)) | §8: the interest of closed cycles is made good at the return |
| No finance charge for the loss of grace when "a payment that satisfies the terms of the grace period is received by the creditor within 21 days" (1026.5(b)(2)(ii)(B)) | §8.4 has the two readings |
| A finance charge that belongs to an earlier cycle, a cheque returned unpaid being one of the cases named, may stand on the statement as an adjustment (comment 14(c)-5.ii.B) | A line of its own on the statement of the cycle of the return (§10) |
| A late fee is never more than the required minimum that was due immediately before the fee (1026.52(b)(2)(i)(A)); for a returned payment, before the day of the return (comments 52(b)(2)(i)-2.i and -2.ii) | The limit of §7.2 |
| One event brings at most one penalty fee, and an issuer may comply by "imposing no more than one fee" in a billing cycle (1026.52(b)(2)(ii)). A cheque of the due day, returned after the next statement: one fee may still be charged for the minimum it had met, and no second one if the next minimum is paid (comment 52(b)(2)(ii)-1.vii) | A return in the cycle after the credit still makes the test again; at most one fee in a cycle (§7, HR-Y7) |
| For the higher amount of a repeat, a late payment falls in the cycle in which it "may first be treated as late", and a returned payment in that of its return (comment 52(b)(1)(ii)-1.i) | The six statements before the cycle in which the fee is charged (§7.2) |
| A credit balance is paid out on written request, less later debits (1026.11(a)(2), comment 11(a)-2) | Version 14 pays it out. Held money bounds what a payout may take (§9.4, §16.1) |

**60 days is a house rule** (HR-Y3). No source read limits the time in which a payment on a card account can come back. A cheque that is not paid is to be back at the bank where it was deposited by 14:00 on the second business day after it was presented (12 CFR 229.31(b)(1)). A consumer has 60 days to report an unauthorized transfer, counted from the bank's statement and not from the transfer (12 CFR 1005.6(b)(3)), so a debit can come back later than it does here (§16.1).

## 4. Parameter, Records and Slots

### 4.1 `PLACES`

`PLACES` is a run parameter of version 15 and higher: the payment numbers of each account that have a place. It is accepted from `2 × C + 51` to 65,535, and any other value refuses the run. The default is the least. A manifest states it in the line `payment_places` (HR-Y1).

The least value lets every stream that the card year's own tools write have a place for each of its payments. A generated stream has at most two payments for each statement and eight that repeat a returned one. The tool that edits streams puts 43 payments behind another one, or moves a number ahead by up to 16; `43 + 8` places beyond `2 × C` hold the one, and `16 + 8` the other. What is left are the numbers that the tool makes unusable on purpose, and records written by hand. They are counted (§5.3).

### 4.2 The id plan

With `BASE = 1 + A × (2 + C + N + F + D + Y)`, version 14's `slot_count` (`Y` the PAYOUT slots of an account):

| Kind | Slot ids | Slot of |
|---|---|---|
| PAYMENT | `payment(a, m) = BASE + a × (PLACES + 1) + m`, for `m` in `0 ..= PLACES` | account `a`, payment number `m`; for `m = PLACES` every number from `PLACES` on |
| HISTORY | `history(a, k) = BASE + A × (PLACES + 1) + 24 × a + k`, for `k` in `0 ..= 23` | account `a`: four days for each `k` up to 22, and for `k = 23` four statements |

`slot_count = BASE + A × (PLACES + 25)`, computed without overflow, is at most `2^32 − 1`.

All slots before `BASE` keep their ids.

### 4.3 `PAYMENT` (kind 5) and `PAYMENT_RETURN` (kind 20)

Both are addressed to `payment(a, min(m, PLACES))`, with `m` the `payment_number`. `primary_value` is the amount, `secondary_value` 0.

| Payload off | Type | Field | `PAYMENT` | `PAYMENT_RETURN` |
|---|---|---|---|---|
| 0 | u32 | `account_slot` | `auth(a)` | `auth(a)` |
| 4 | u16 | `payment_number` | `0 ..= 65,535` | the number of the payment that came back |
| 6 | u16 | — | zero | zero |
| 8 | u64 | `paid_ns` | zero | the `timestamp_ns` of the payment that came back |
| 16 | 48 × u8 | — | zero | zero |

A return is for the whole payment (HR-Y4). A cheque that is presented again is a new payment with a new number.

**The return names the payment by number, amount and time** (HR-Y4), because a number alone can stand for two payments: the one that was credited, and one that was refused under the same number. The same amount is common, since two payments of a minimum are often equal (P36).

**What is tested.** `rules-design.md` §3.4 holds, with these in the place of its items on payments: the kind is 5 or 20; `account_slot` is an AUTH slot; `domain_id` is the place above; `1 <= primary_value <= MAX_AMOUNT`; every byte listed as zero is zero. Every number is accepted, 65,535 too. `paid_ns` is not tested: a return that names a time at which no payment was made fits nothing, and is counted. All failures give reason 11, before any slot changes.

### 4.4 The PAYMENT slot

| Off | Type | Field | By | Meaning |
|---|---|---|---|---|
| 0 | u8 | `legs` | I | bit 0 a payment has the place, bit 1 a return has come for it |
| 1 | u8 | reserved | — | |
| 2 | u16 | `returns_refused` | I | returns that fitted nothing here; stops at 65,535 |
| 4 | u32 | `amount` | I | of the payment, or of the return that waits for it |
| 8 | u32 | `refused_count` | I | payments refused at this place |
| 12 | u32 | `sum0` | S | cent-days of the cycle of its credit as they are without the payments that came back (§8.6); stops at `2^32 − 1` |
| 16 | u64 | `refused_sum` | I | their sum |
| 24 | u64 | `paid_ns` | I | `timestamp_ns` of the payment |
| 32 | u32 | `held` | S | the held money (§9.1) |
| 36 | u32 | `sum1` | S | the same of the cycle after it |
| 40 | i64 | `interest_added` | S | interest of closed cycles charged at this return (§8.1) |
| 48 | u8 | `state` | S | 0 not credited, 1 credited, 2 returned |
| 49 | u8 | `marks` | S | bit 0 `TOO_LATE`: its return came after 60 days; bit 1 `MINIMUM_MISSED`: a minimum was found unpaid because it came back; bit 2 `FEE_AGAIN`: `fee_charged` is a fee that a dispute had given back (§8.6) |
| 50 | u16 | `credited_cycle` | S | `cycles_closed` at the credit |
| 52 | u16 | `credited_day` | S | day of the credit |
| 54 | u16 | `returned_cycle` | S | `cycles_closed` at the return |
| 56 | u16 | `returned_day` | S | day of the return |
| 58 | u16 | `fee_charged` | S | late fee charged because of this return |
| 60 | u32 | `sum2` | S | the same of the one after that |

I is `card.issuer` at intake, S settlement. A cycle that closed between a payment and its return is one of three (§8.3). The slot `payment(a, PLACES)` uses only the refused figures.

### 4.5 The HISTORY slots

Written at settlement alone.

| Slot | Holds | Bytes of entry `j`, at `16 × j` |
|---|---|---|
| `k` in `0 ..= 22` | the closed days `d` with `d mod 92 = 4 × k + j` | `balance` `i64`: posted balance less what was posted after the day, below 0 too, or `−2^63` for a day on which the account was not open; `purchases` `i64`: the new purchases of the cycle less the same, below 0 only where a dispute has given back what an earlier day had left out (`PAY-200`) |
| 23 | the statements `c` with `c mod 4 = j` | `missing` `i64`; `charged`, 7 bytes, the interest charged for cycle `c` so far; `next_charged`, 1 byte, 1 when cycle `c + 1` began charged |

An entry holds the last day, or the last statement, that fell on it.

### 4.6 LEDGER

`32..40` is `returned_interest`, `i64`: the interest that returns added in the running cycle. The cycle close reads it for the minimum payment and sets it to 0. `payments_window`, `payments_owed` and `payment_next` do not exist at version 15.

### 4.7 Ranges

An account has at most `PLACES` credited payments, so `cycle_payments` is at most `65,535 × 99,999,999`, as before. `posted_balance` is not below `−PLACES × 99,999,999`. `charged` has 56 bits; the interest of a cycle at the greatest rate on the greatest balance of `interest-design.md` §5 is below `2^56`. `refused_sum` is at most `2^32 × 99,999,999`, below `2^59`. `credited_day` and `returned_day` are at most 63,660, the last day a run can have, and fit in 16 bits.

## 5. Intake

`card.issuer` applies both records and writes bytes `0..32` of the place. The operator that took payments before has none to take. A record sees one slot, so nothing is judged here but whether it fits the place. In the two sections below *fits* means: the amount and the time are those in the slot.

### 5.1 A payment

| The place | Outcome |
|---|---|
| is empty (`legs` 0) | the payment takes it: bit 0, `amount`, `paid_ns` |
| holds a payment, and the record fits | the same record again: nothing changes |
| holds a payment, and the record does not fit | refused (HR-Y2): `refused_count + 1`, `refused_sum + amount` |
| holds a return alone, and the payment fits | the payment takes the place; the return stays |
| holds a return alone, and the payment does not fit | the payment takes the place; the return is dropped and counted in `returns_refused` |
| is `payment(a, PLACES)` | refused, always |

Two payments with one number, one amount and one time stamp cannot be told from one that was delivered twice. No source of the card year writes two.

### 5.2 A return

| The place | Outcome |
|---|---|
| is empty | the return waits: bit 1, `amount`, `paid_ns` |
| holds a payment, no return, and the return fits | bit 1 |
| holds a payment or a return that it does not fit, or a return already | refused: `returns_refused + 1` |
| is `payment(a, PLACES)` | refused, always |

A return that arrives before its payment waits for it (HR-Y5), so the order of the two does not matter (P40). It waits for no other payment (P41). One that waits for good is seen by its slot: `legs` 2 at the end of the run.

### 5.3 Nothing vanishes

For each account, at every barrier: the accepted payments are the places with bit 0, plus the sum of `refused_count`, plus the exact copies. The same holds for the amounts. A copy is no payment, since nobody paid twice; the ingress tells how many there were. A refused payment that is delivered twice is counted twice. So is the return of a payment that has come back already: `returns_refused` does not tell a second delivery from a return that names no payment, and the ingress does. A second delivery of a credited payment is counted nowhere, because it neither moves money nor asks for any.

A refused payment is no dead letter. Only the first operator of the chain rejects records, and it reads no slot, so it cannot know that a number was used. The count and the sum are on the account, in the slot of the number. A program that reports the result of a run shows both, added up over all accounts, and the refused returns beside them.

**What the card year's own tools write.** A generated stream numbers the payments of an account in order and refuses none. Of the edits of `../world/world-design.md` §8:

| The edited stream has | At versions 3 to 14 | At version 15 |
|---|---|---|
| a payment six or more numbers behind | lost | credited |
| a number moved ahead by up to 16, and the account's own payment of that number later | the second is lost | the second is counted as refused; which one is credited is decided by the order of arrival |
| the same payment again | nothing | nothing |
| 43 payments of the greatest amount behind one | credited; later payments whose numbers they took are lost | credited; the later ones are counted as refused |
| the number 65,535 | a dead letter | counted as refused |

### 5.4 What a time stamp decides

The time stamp of a request, a clearing, a return and every other record but a payment is stored or passed on at most, as `rules-design.md` says (`NC-GYM-CARD-RULES-PAY-108`). That of a payment is a part of its name: a return that states it one nanosecond wrong fits nothing. It decides nothing else. The day that counts is the one of the TICK that credits the payment, so the same new time in the payment and in all that names it changes `paid_ns` alone (`NC-GYM-CARD-RULES-PAY-109`).

## 6. Settlement

### 6.1 Order

An effective TICK does this for each account:

1. window close, then the approvals, as in version 14;
2. it takes back the payments credited by earlier steps whose return has come, in ascending number;
3. it credits the payments that are not credited yet, in ascending number, each with its held money (§9.1);
4. it takes back those of them whose return is there already;
5. if a payment was taken back, it forms the interest again (§8) and then makes the test of the minimum again (§7), once for all of them.

Then come the refunds, the take-backs, the claims and the verdicts, as at version 14 (`PAYOUT-036`), and the closed days in ascending order, each with the day's addition, the due tests, the disputes that lapse, the asked payout and the cycle close with its aged payout, and at the end the room (§9.2).

**Refunds and take-backs** move what is missing on the last statement as they move the balance, by the amount that the due test counts (`PAY-190`, `PAY-191`). The payments of the step come before them; the sums do not depend on it, and what a payment holds is weighed against the balance before the step's refunds.

**Taken back before credited.** A cheque that bounces is often replaced on the same day. The new money must meet the debt that came back with the old. The other way round it would meet a debt of 0 and be held whole (P8).

### 6.2 The credit

`posted_balance −= amount`, `cycle_payments += amount`; `state` 1, `credited_cycle`, `credited_day`, `held`. If a statement is cut and `f` is not after its due day, what is missing on it falls by the amount.

An account that is not open is credited like any other. A payment counts for a due day as in `rules-design.md` §6.5: by the step that credits it.

### 6.3 Taking back

A return that has come for a credited payment is accepted when `f − credited_day <= 60` (HR-Y3). Then `posted_balance += amount`, `state` 2, `returned_cycle`, `returned_day`. `cycle_payments` and every cut statement stay: the payment was received, and the statement on which it stands says so.

Otherwise the payment stays credited for good, with the mark `TOO_LATE`. The mark stands in the slot; nothing else says that money was asked back. The report of a run gives the number of such payments and their sum (`NC-GYM-CARD-RULES-PAY-156`, `NC-GYM-CARD-RULES-PAY-157`), which is what the issuer has lost by them.

Both days are days of steps, not time stamps. When TICKs are missing, a late step credits as of the first day it closes, and the 60 days count from there.

### 6.4 A closed day

Before the day's addition its two figures are written into HISTORY. An account that is not open gets `−2^63` and 0.

**The test of the minimum** compares `minimum_due` with what stands: `cycle_payments` less the payments of the cycle that have come back. If it fails and `cycle_late_fee` is 0, the fee is charged as in `rules-design.md` §6.6. If it is not 0, a return has already charged one in this cycle, and this one is given up; `past_due` is set all the same (P25).

**The full-balance test** fails when something is missing on the last statement. What is missing is the unpaid part that is multiplied by the days from the cut to the due day. Without returned payments it is what `INTEREST-034` and its successors compare, what the statement asks for less the payments and the refunds since (`PAY-187`). A disputed account is tested by what `DISP-086` asks for.

### 6.5 The cycle close

As in version 14. In addition the entry of the new statement is written into HISTORY: `missing` its new balance, `charged` the interest of the cycle, `next_charged` 1 when its full-balance test, that is the test of the statement before it, has failed. The minimum payment contains `returned_interest` (§8.5), which then becomes 0.

## 7. The Test of the Minimum, Made Again

A payment that comes back by the due day is simply not there when the test is made. This section is about a test that was passed.

### 7.1 Which test

A payment in time for statement `z` was credited in the cycle after it. If it comes back in that cycle or in the next one, and the test of `z` was made, the test is made again with what still stands. It fails when that is less than `z.minimum_due`. A payment after the due day does not help it (P19).

- **At most one failure for a statement.** Where `past_due`, the flag `PAST_DUE` or the mark `MINIMUM_MISSED` on a payment of that cycle says that it was missed, nothing follows.
- **A test that was not made is not made now.** A statement that was cut late can be due after the next close, and is never tested (P11).
- **More than one close after the credit** no test is made again (P4). Comment 52(b)(2)(ii)-1.vii describes a return after one close, and nothing read goes further. 1026.52(b)(2)(ii) does not forbid a later fee; leaving it out is a house rule (HR-Y6).

When it fails, the payment with the lowest number among those of `z` that this step took back gets `MINIMUM_MISSED`. In the cycle of the due day `past_due` is set too. In the next cycle it is not, because there it speaks of a later statement (P21).

### 7.2 The fee

`min(amount, limit)`, where

- the *amount* is `LATE_FEE_REPEAT` when one of the six statements before the running cycle has a fee, else `LATE_FEE_FIRST`;
- the *limit* is `z.minimum_due`, or the `minimum_due` of the statement after `z` when that one is less and its due day is closed (P22, P23).

**Where a dispute or a refund has made what had to be paid smaller**, both the test and the limit take that smaller amount, the one that `DISP-087` and `REFUND-049` give on the day of the return.

It joins `posted_balance` and `cycle_late_fee` in the step of the return, and `fee_charged` on the slot that has the mark. It is owed from the day of the return on.

**One fee in a cycle** (HR-Y7), with the exception of §8.6. If `cycle_late_fee` is not 0, no fee is charged and `fee_charged` stays 0. The minimum is recorded as missed all the same (P24). The one that was charged first stands, also when the second would be higher.

**A credit balance can be charged.** A fee of a due test on its due day meets an account that owes something. A fee uncovered by a return can meet one that good money has put in credit since (P27).

### 7.3 What is not charged

There is no returned-payment fee (HR-Y8). The regulation allows one in place of the late fee (1026.52(b)(1), comment 52(b)(2)(ii)-1.ii); the card year has one kind of penalty fee. So a cardholder whose bad payments each cover the whole balance pays the interest of never paying and few of the fees:

| 30,000 owed on 1 January, 24%, nothing ever paid but by payments that come back; fees 3,000 and 4,100 | Late fees to 1 January | Owed then |
|---|---|---|
| no payment at all | 46,955 | 90,510 |
| one each second month, on the 3rd, back on the 3rd of the next | 22,977 | 63,771 |
| one each month on the 20th, back on the 3rd | 6,456 | 45,498 |
| one each month on the 3rd, back on the next 3rd when the new one comes | 2,708 | 41,374 |
| one each month on the 20th, back on the 2nd two closes later | 2,519 | 40,570 |

**The fee six statements back.** The six statements are the same for a due test and for a return: a fee on the sixth from the end makes the higher amount, one on the seventh does not (P59, P60).

Interest on the fees that were never charged is missing with them. Without fees all five are charged 8,064 in interest (P46 to P49).

## 8. Interest, Made Again

### 8.1 The rule

Let payments come back in a step with first open day `f`, `k0` the earliest cycle in which one of them was credited, and `v` the running cycle.

1. For each of them, the `balance` of every kept day from its day of credit on rises by its amount. What is missing rises by it on every statement cut after the credit, and on the one before when it was in time.
2. For each cycle `k` from `k0` to `v`, in this order, the cent-days are formed anew:

   | Cycle `k` | Its cent-days |
   |---|---|
   | began charged: the entry of statement `k − 1` says so, or this step found it for `k > k0` | the sum of `max(0, balance)` over its closed days |
   | did not, and the due day of statement `k − 1` is closed in it with something missing | what is missing × (`due_day + 1 − cut_day`), plus `purchases` of its days up to the due day, plus `max(0, balance)` of its days after it |
   | neither | 0 if it is closed. If it is the running one, the sum of `purchases`, as `LEDGER` keeps it (`INTEREST-033`) |

3. If cycle `k` is closed, its interest is one division (HR-Y9), `cent-days × rate / 3,650,000`, truncated. What that is more than `charged` is *added*: it joins the `balance` of every day after the cycle and what is missing on every statement from `k` on. `charged` and `next_charged` are written anew.
4. If it is the running one, the cent-days become `interest_sum`, and `grace` is written as judged. The days still to close go on from there by the ordinary rule.
5. The sum of what was added joins `posted_balance`, `returned_interest`, and `interest_added` of the lowest number taken back among the payments credited before the running cycle (P55), whichever of them was credited first (P56). A second return in the cycle adds to `returned_interest` (P62).

The days raised start with the day of the credit, not with that of the time stamp (P58).

Nothing is ever taken away: no figure falls when a payment comes back, so no cycle costs less than before. No cut statement changes.

### 8.2 The claim

**After the step, `posted_balance`, `interest_sum` and `grace` are those of the same records in which the payments returned so far had been credited with 0**, with the late fees held as they were charged and on the days on which they were. The same holds at every later step.

It holds by induction over the cycles. The figures of a day are those of the other account: they differ by the payments, which step 1 undoes, and by the interest of closed cycles, which step 3 adds. The case of a cycle is decided by the entry before it and by what is missing, which are those of the other account by the same two steps. Each cycle is divided once, as the other account divides it. So the results are equal and not only close: there is no tolerance, and none is needed.

"The same records" keeps every purchase, every other payment and every approval. An account without the bad payment might have been refused a purchase, or been charged another fee; neither is asked. **Nor is the room.** Held money is weighed against what was owed when it came. Limit 50,000, 30,000 owed: a bad payment of 30,000 on day 2, a good one of 30,000 on day 10, and the bad one comes back on day 12. The good one met no debt and is held whole, so the account has 20,000 to spend until its hold ends on day 71, where one without the bad payment has 50,000 from day 11 on. What it owes is the same.

### 8.3 The kept figures are enough

**Days.** The days read run from the first day of cycle `k0` to `f − 1`. The day of the credit is not closed when the payment is credited, so it lies in cycle `k0`, and at most 30 days after its first day: a cycle is a month between two closing days of one day of the month, 31 days at most. The return is accepted only when `f − 1` is at most 59 days after the day of the credit. That makes `30 + 1 + 59 = 90` days, and 92 are kept.

**Statements.** The 60 days from the day of the credit to `f − 1` contain at most three closing days: a fourth would lie at least 89 days after the first. So the entries read, from statement `k0 − 1` to `v − 1`, are at most four, and four are kept.

**The longest case is real.** With cycle day 28, a credit on 28 January 2029 and a return on 29 March, three closes lie between, and all four statements are read (P5).

**A late cut makes neither longer.** A step that closes several days takes them one by one. A cycle ends on its closing day, whenever the step comes, and `f` counts closed days.

**The first cycle of an account** can be longer than a month, when the account is opened late in the run. The days before the opening count nothing in either version, and the days from the opening to the first close are at most 31. They have to be left out before HISTORY is read: once the cycle is longer than 92 days, the slots of its first days hold later ones (P57).

So 23 slots of days and one of statements are enough for 60 days, and nothing is ever read that was overwritten. With more days than 62 they would not be. The 60 are therefore no run parameter.

### 8.4 One doubt, shared with `interest-design.md`

A statement is paid in full, in time and with good money. The statement before it turns out unpaid, because the payment for it came back. Do the purchases on the second statement bear interest?

Here they do. The cycle began charged, as it does for an account that never paid the first statement, and by `interest-design.md` a cycle that began charged stays charged when its own statement is paid (HR-I5 of that document). **This is one question, not two.** It is asked there of an account that paid nothing, and here of one whose payment came back. If the answer changes there, it changes here with it, because §8.1 reads the case from the same mark and no line of this document has to be written anew.

| | Words | What follows |
|---|---|---|
| For charging | 1026.54(a) limits interest when grace is lost, and by (b)(2) does not apply to "Adjustments to finance charges as a result of the return of a payment" | Interest of earlier days may be charged at a return |
| Against | By 1026.5(b)(2)(ii)(B)(1)(ii) no finance charge may be imposed for lost grace "if a payment that satisfies the terms of the grace period is received by the creditor within 21 days". 1026.54(b)(2) lifts only 1026.54. And by comment 10(a)-2.i a cheque is received when it arrives, not when it is paid | Money that paid the second statement in time keeps its purchases free. In the strictest reading even the bad cheque kept the first ones free |

Example P13 has the two figures for the second statement: 50,000 of purchases, paid in time. The cycle after it costs **1,189** by the rule and **598** in the kinder reading, which spares the 50,000 their 18 days.

### 8.5 The added interest and the minimum

The minimum payment of the statement cut in the cycle of the return is

`min(new_balance, MAX_AMOUNT, max(2,500, new_balance / 100 + late_fee + interest of the cycle + returned_interest))`, and 0 for a balance of 0 or less.

So interest that a return adds is asked for like the interest of the cycle (P3, HR-Y9). A cardholder who has got used to the smaller minimum can miss this one, and is then charged a late fee more than an account that never sent the bad payment and pays the same amounts. That is counted in §17.

### 8.6 An account with a dispute

**What a return does to an account is the same whether or not it has a dispute: it becomes the account without the payment** (HR-Y11). 30,000 are bought on 1 January and 28,000 of them disputed on the 3rd; 2,000 are paid on the 20th and come back on the 28th. The statement stands unpaid with 2,000, so 52,000 cent-days are in the sum after the step, and the 28,000 in dispute bear nothing (PB9 of `versions-together-examples.md`).

§8.1 cannot do that with what it keeps. What a dispute leaves out of a day, of a statement and of a minimum is worked out from the cut statements, by the kept book of `disputes-design.md` §7. A statement that was cut before the return says what was so with the payment. Three things are therefore read otherwise for a cycle that closed between the credit and the return:

| Of the cut statement | Read | Line |
|---|---|---|
| the cent-days | from `sum0` to `sum2` of the payment | `PAY-195`, `PAY-210` |
| the balance | added up from purchases, payments that stand, refunds, credits, payouts, fees and interest | `PAY-196` |
| whether its full-balance test failed | from the payments that stand and were in time | `PAY-197` |

Then the cycles are judged one after the other as in §8.1. For each the book says what every statement before it would have cost by then, in interest and in fees, and the difference to what it said before the step joins the days and what is missing. Whether a claim found interest running decides if its amount is set aside on the days (`SET_ASIDE`). That is judged again too, where the return gives the cycle another beginning or its test another end: with the payment the cycle was free, without it it was not. In every other cycle the claim keeps what it found (`PAY-201`, PB14). A step that comes late can take a claim and then close the due day before it, and that claim came while nothing ran.

**A late fee can be charged again** (HR-Y12). A minimum is missed, the fee is charged, a dispute shows that what was paid late covered what was really due, and the fee goes back. Then the payment comes back. Nothing was paid, and the same account without the payment owes the fee, up to what the minimum would have been. It is charged at the return, although the cycle has had its fee, and stands on the payment with the mark `FEE_AGAIN`. 30,000, minimum 2,500, 28,000 of them disputed, 2,000 paid a day late: 2,500 charged, 2,500 back, and after the return 2,000 charged (PB10). What the dispute has given back stays written on it. A second dispute can give back what is charged and no more: 2,000 in PB10. Without the new charge on the payment the two would have given back 4,500 of 2,500 (`PAY-214`).

**The end of a dispute after a return, or before one,** moves the kept days of the running cycle and what is missing on the last statement by what it moves in the sum (`PAY-199`, `PAY-200`, `PAY-206`). The due day of a disputed account writes what was missing then (`PAY-205`). So a payment that comes back later finds the figures of the account as it is judged now, and a claim that was denied long ago changes nothing (PB11).

**How far it goes.** Where the return does give the test another end, a claim opened after the due day is taken to have found interest running, also when one late step took the claim and closed the due day behind it. No slot says so. A `sum` stops at `2^32 − 1` cent-days, an average balance of 1,385,000 dollars over a cycle of 31 days. Beyond that the book of a disputed account reads too little for the cycle. The fee that is charged again is owed from the day of the return, like every fee of a return, so the interest on it is not that of the account without the payment. And a credit that leaves days in credit takes more off the sum of an account than those days had cost (`disputes-design.md` §7.4, item 1); a sum that is formed anew from the days does not (§19).

## 9. Money Beyond What Was Owed

### 9.1 What is held

What a payment brings beyond what is owed is held (HR-Y10). When a payment of `x` is credited, `owed = max(0, posted_balance + confirmed_holds)`, both as they stand in that step after the approvals, the payments taken back and the payments credited before it. `held = max(0, x − owed)`. It is written once.

An open hold counts as owed: the purchase is approved, and the payment is weighed against it (P31). A fee or interest not yet charged does not, because nobody can say what it will be. A cheque that replaces a returned one and contains the interest that the return brings is held by that part, since the interest is added after the money of the step has moved.

### 9.2 The room

At the end of every step:

`open_to_buy = credit_limit − posted_balance − confirmed_holds − H`

where `H` is the sum of `held` over the account's payments with `state` 1 and `today − credited_day <= 60`, `today` being the first day that is not closed after the step. On the 60th day the money is still held and a return is still accepted; on the 61st neither is so (P29).

- A payment of what is owed, or less, gives its room at once (P30).
- A purchase during the hold can use the limit. The held money pays for it, because the balance is one sum, and it opens no room beyond the limit.
- When a payment comes back, its held part and its amount leave the sums together.

### 9.3 The bound

**An account that begins within its limit `L` never owes, holds included, more than `L × (1 + n)`, where `n` is the number of its payments that came back or will. Fees, interest and amounts posted without an approval or above it are apart.** So a payment that comes back within the 60 days costs the issuer at most one credit limit. **One that comes back later has no such bound**: its held part was released on the 61st day, and it stays credited. With a limit of 50,000 and 50,000 owed, a payment of 99,999,999 gives room for 99,999,999 from that day on. If the account spends it and the payment then comes back, the account owes 50,000, and the issuer has lost 99,999,999.

*Why.* Let `E` be posted balance plus open holds, and `D = E + H`, so that the room is `L − D`. For a bad payment let `w = x − held` be the part that met a debt, and `W` the sum of `w` over the bad payments that are credited and not back yet. Look at `B = D + W`.

| What happens | `D` | `W` | `B` |
|---|---|---|---|
| a bad payment is credited | `− w` | `+ w` | the same |
| it comes back; its held part was still held | `+ w` | `− w` | the same |
| a good payment is credited, or its held part is released | not higher | the same | not higher |
| a hold expires, an approval is reversed, a clearing posts what was held | not higher | the same | not higher |
| a purchase is approved | at most `L` after it | the same | at most `L + W` |

A bad payment has `w <= max(0, E) <= D`, so crediting it makes `W` at most the greater of `W` and `B`. By induction over the bad payments, after `n` of them `W <= n × L` and `B <= (1 + n) × L`. And `E <= D <= B`. The bound is reached: two bad payments of what is owed leave 150,000 on a limit of 50,000 (P33).

The second row needs the held part to be held as long as the payment can come back. That is why the two periods are one number.

**What a cap would not do.** A rule that gives a young payment at most the credit limit of room looks the same and is not. While a payment of 99,999,999 stands, every step would find the room full again, and an account with a limit of 50,000 could buy for 50,000 at each of them: 3,650,000 in three days of hourly steps. Here the first purchase uses the room up, because it is subtracted from the same sum (P32: 100,000 owed after one bad payment).

**A hold that expires** can leave room above the limit without any money having been held (P31): the payment had met a hold, and the hold went. That room is inside the bound, since `w` counted.

### 9.4 What may leave the account

A payout is treated like a purchase: it is made only up to the room of §9.2 (`PAY-192`), so the bound above holds. Money that is held is not paid out, and up to one credit limit is: 99,999,999 are paid to an account that owes nothing and has a limit of 50,000, a payout is asked for, and 50,000 are paid. When the payment comes back the payout stands, and 50,000 are owed.

A payout is decided in the middle of a step. It reads the held money of the first day that is still open there, so a payment that can come back tomorrow holds its money today. The same room decides whether a refund can be taken back (`PAYOUT-037`).

## 10. The Statement as Text

A program that shows a cut statement adds these to what the versions before ask:

| Shown | From |
|---|---|
| Each payment that came back in the cycle: its amount, the day it was credited and the day it came back | the PAYMENT slots with `returned_cycle` that of the statement |
| Interest added because it came back, on a line of its own that names the payment | their `interest_added` |
| Total Interest of the period: the interest of the cycle and what was added | `interest_sum` and those slots |
| Total Interest of the calendar year to date, with what was added | the same, over the statements of the year |
| For a late fee that a return brought, the due day of the minimum that was missed | the slot with `fee_charged` |

The Balance Subject to Interest Rate stays `STATEMENT.interest_sum`. The added interest is not in it: its days belong to earlier cycles.

`previous_balance + purchases − payments + payments that came back + late_fee + interest + interest added = new_balance`.

The S2 of P8, in words: previous balance 0.00; payment of 3 February, 300.00; payment of 3 January, returned on 3 February, 300.00; interest added for it, 9.30; late fee for the payment due on 24 January, 25.00; interest 1.26; new balance 35.56.

A statement that was cut before the return says that the payment was received. It was, on that day.

## 11. Restart

What a return needs is in slots: the payments with their days and cycles, a return that waits, the kept figures, `returned_interest`. A run that ends after any barrier and goes on from the table gives the bytes of one that never ended (P50). A program that keeps the kept figures beside the table is right until a process ends and a payment credited before that comes back, up to 60 days later.

## 12. Invariants

V1 to V30, VL1 to VL5, VP1 to VP8 and VI1 to VI6 hold at version 15, some in another form:

| Id | At version 15 |
|---|---|
| V2, V3, V4 | the amounts and the `interest_added` of the payments that came back are added, in the cycle of their return |
| V13 | leaves out the bytes that §4 claims, and has the reserved bytes of the two new slot kinds |
| V14 | VY4 takes its place |
| V19 | the minimum is that of §8.5 |
| V20, V24, V25 | VY5 takes their place for an account without a dispute. For one with a dispute they hold as at version 14, as long as no payment has come back |
| V21, V22 | not evaluated and not named: the window of payment numbers does not exist |
| VI1, VI2 | of what they say, the bits that must be 0 stay; the rest is in VY9 |
| DV4, DV5 | at the end of each cycle for an account without a returned payment (`DISP-127`, `DISP-128`), and for the state of the table on one with a returned payment (`PAY-215`, `PAY-216`): what was printed and added less what the disputes gave back is what the book asks for |
| VI5 | not evaluated and not named. VY9 has its place, with the recount as it was known when each statement was cut |

Ten are new:

| Id | Read from | Invariant |
|---|---|---|
| VY1 | one table; the ingress for the rest | *None is lost.* A count of refused payments and their sum are both 0 or both not, and fit each other. With the ingress: accepted payments = places with bit 0 + refused + exact copies, in number and in amount, per account |
| VY2 | one table | *States.* What may stand beside what in a PAYMENT slot: a returned one has both legs, days at most 60 apart and no `TOO_LATE`; an uncredited one has nothing of settlement; the last place only refused figures. At a clean barrier every payment with a place is credited, and every return that fits is applied or `TOO_LATE` |
| VY3 | one table | *The sum of a cycle.* `payments` of each statement, and `cycle_payments`, are the sum of the amounts credited in that cycle |
| VY4 | one table | *Room.* At a clean barrier `open_to_buy` is that of §9.2, with the held money of the slots |
| VY5 | one table | *Marks and fees.* For each statement, `PAST_DUE` or `past_due` says that what stood when it was last judged was below the minimum, and `MINIMUM_MISSED` that this was found by a return. At most one payment of a cycle has the mark. The fee of a cycle is that of its due test or one `fee_charged`, never both, and its amount follows §7.2 |
| VY6 | one table | *Added interest.* `returned_interest` is the sum of `interest_added` over the payments that came back in the running cycle. None is below 0, and none is above 0 on a payment that came back in the cycle of its credit |
| VY7 | table and ingress | *Kept figures.* Every day and every statement in HISTORY equals the recount |
| VY8 | table and ingress | *Each place is what its records say*, with the days that the steps give. Of the payments that one step took back, the lowest number credited before the running cycle has the interest that the recount adds for the step, and the lowest one in time for the statement has `MINIMUM_MISSED` |
| VY9 | table and ingress | **A payment that came back has repaid nothing.** Balance, sum and marks equal a recount from the records without the payments that came back, with the fees as charged. The sum of a cut statement equals the recount as it was known at its cut |
| VY10 | two tables | *Nothing changes back.* A returned payment stays as it is, a credited one keeps its credit, a refused count never falls |

**The recount** of VY9 keeps a list of what was owed with its days: every posted part, every payment that has not come back, every fee and every interest. It reads no sum, no kept figure and no mark of the table. An oracle must do the same for itself. One that reads HISTORY of the table it judges agrees with every error in it.

## 13. What No Check Can See

- **Whether a payment was honoured.** The return says so, and nothing else.
- **Why it came back.** The record carries no reason.
- **Two payments made in the same nanosecond with one amount and one number.** They look like one record delivered twice.
- **Whether a refused payment was the cardholder's fault.** The count says that money came under a number that was used, not who numbered it.
- **What HISTORY held on days that were overwritten.** Nothing reads them any more.
- **Lines on a statement as text.** The added interest is on a slot; that it is shown, and with which payment, is in none.
- **From one table alone:** whether the interest added is right. VY6 compares it with a sum of the same step. The ingress decides it (VY8, VY9).

**Wrong programs that pass every invariant.** Planted in a model, each gave wrong results on drawn streams, and no invariant said so on the streams that were judged, not even with the ingress at hand. Only a second program or a worked example finds them.

| Wrong program | What finds it |
|---|---|
| The whole payment is held | P1, P8, P16, P30 |
| An open hold is not owed | P31 |
| New money is credited before the old is taken back | P8 |

**A disputed account with a returned payment is judged by less.** Its printed minimum, its past-due marks and the sums of its statements rest on what was so before the return, and one table no longer has that. V19, V20, V24, V25, VI1, VI2, VI5, VY5, VY7 and VY9 are named as skipped for it (`PAY-194`). Balance, interest, grace, credits and fees are held by V2, V3, V4, DV4 and DV5, and by `PAY-213`: a second run of the same records without the payments that came back.

The three of the table are one gap: `held` is written once, from what was owed at one moment of a step, and VY4 takes it as it stands. What was owed at that moment is in no table when several steps lie between two barriers: a purchase requested at 01:00, held by the step of 02:00, and reversed before midnight has its APPROVAL slot in the next image, but no slot says in which of the day's steps the payment was credited, before the reversal or after it. No invariant can be made of it that holds for every pair of images. Two more programs keep state beside the table. They are right until a process ends, and VY7 and VY8 say so only of a table written after that.

## 14. How the Area Meets the Others

| Area | Meeting point |
|---|---|
| Late fee | §7. The sentence that a fee never uses up a credit balance (`rules-design.md` §6.6) holds up to version 14 |
| Payments out of turn | Every number with a place is credited on the day it arrives, however far behind (P39) |
| Life of an approval | An open hold counts as owed (§9.1); one that expires gives back what the limit gave |
| Request limit | Nothing. Neither a payment nor a return is a request |
| Reversal and parts | They change what is owed, and the day figures with it. A part posted by a late step is left out of the days before it (`LIFE-142`) |
| Merchant refunds | The day figures are written after a refund has lowered the balance, and what is missing on a statement falls with a refund of a purchase on it (§6.1). A test made again takes what had to be paid as it was on the due day: a refund that came after the test does not help it (`AFTER_TEST`). PB3, PB5 and PB8 of `versions-together-examples.md` |
| Disputes | An amount that is set aside is in no day figure and in no test. What a dispute gives back is worked out without the payments that came back (`PAY-188`, `PAY-189`), so a payment that was not honoured earns no fee back (PB6, PB7). A payment can come back after a credit was given; both stand. Interest and fees are then those of the same account without the payment (§8.6, PB9 to PB12) |
| A credit balance paid out | §9.4. A payout can now be followed by a failed test, when the payment behind it comes back, and an account can have been paid out more than it gave for good. `PAYMENT` slots keep what came back, so VC12 holds as it is stated (PB1) |
| A merchant takes a refund back | It joins the missing amount again, unless the refund came after the test (PB4). Held money leaves it no room (PB2) |
| Interest | §8 writes the results of its rules anew and changes none of them |
| A change of version inside a run | None, in either direction. `--apply-rules` with any version on a stream at version 15, and `--apply-rules 15` on a stream of another version, refuse the start (`SWITCH-037`). A change into 15 between two runs would have to begin with empty places and an empty HISTORY: no payment credited before it could come back. A manifest names 15 in `rules_version` and `PLACES` in `payment_places` |

**What areas that are not under this version need.** Nothing of it is written here.

- **A second rate.** A payment that comes back undoes its division. Each balance rises by the difference between the division with it and without it, and each has day figures and an amount missing of its own. **Accrued deferred interest follows the same rule and the same 60 days: a payment that comes back has completed no offer.** What an ended offer had gathered is kept for 60 days after the payment that completed it, and charged at its return. A sofa for 60,000 bought on 10 February, free of interest if paid by 1 September, at 24%: a cheque for all of it on 20 August that comes back on 4 September brings the 11,520,000 cent-days of 192 days, 7,574. No model has run this, and no line of version 16 says it (`second-rate-design.md` §12).
- **A complete statement.** The PAYMENT slots list a statement's payments with their days, and those that came back. A late fee can stand on the statement after the one whose minimum it is for; the slot names both cycles. A statement whose late fee was corrected because its payment had been in time is not tested again when that payment comes back.
- **Openings after the first day.** HISTORY exists for every account from the first step on, and a closed day before the opening has the balance `−2^63` and no purchases (§4.5). The first cycle can be longer than the kept days (P57).
- **A payment entered on a wrong day.** Moving its day moves `credited_day` and the day figures with it, by a rule that this version does not have. Section 19 has what is open.
- **An account that changes.** A credit limit that is lowered changes `L` of §9.3 for what is approved from then on. A rate that changes needs the kept `charged` of a cycle to be worked out at the rate of that cycle.

## 15. House Rules

| Id | Rule | Value |
|---|---|---|
| HR-Y1 | Places of an account | a run parameter, `2 × C + 51` or more |
| HR-Y2 | A number that was used, or that has no place | not credited; counted and summed |
| HR-Y3 | How long a payment can come back | 60 days from the day of its credit, a constant |
| HR-Y4 | What a return names | number, amount and time stamp; the whole payment |
| HR-Y5 | A return before its payment | waits for it |
| HR-Y6 | A test of the minimum made again | in the cycle of the credit and the one after it |
| HR-Y7 | Two fees in one cycle | the first that is charged |
| HR-Y8 | A returned-payment fee | none |
| HR-Y9 | Added interest | charged at the return, one division for each cycle, in the next minimum |
| HR-Y10 | Held money | what a payment brings beyond balance and open holds, for as long as it can come back |
| HR-Y11 | A return on an account with a dispute | interest, grace and fees become those of the account without the payment |
| HR-Y12 | A fee that a dispute gave back | charged again when the payment behind it comes back, also in a cycle that has had its fee |

## 16. Sources

The regulations were read at the eCFR's versioner service in the issue of 2026-12-22 (`../card-year-design.md` §8.2), sections and official interpretations.

| Used for | Source | Grade |
|---|---|---|
| Date of receipt; payments that do not conform; correction in the next cycle | 1026.10(a), (b)(4)(i), (c); comments 10(a)-1, -2 | opened and verified |
| Limits when grace is lost, and the exception for a payment that comes back | 1026.54(a)(1), (b)(2) with the comments. No comment speaks of (b)(2) | opened and verified |
| Grace, and a payment within 21 days | 1026.5(b)(2)(ii)(B) | opened and verified |
| A finance charge that belongs to an earlier cycle | comment 14(c)-5.ii.B | opened and verified. It speaks of the rate that a statement shows, and names the case in passing |
| The limit of a fee, one fee for one event, the case of a cheque returned after the next statement | 1026.52(b)(2)(i)(A), (b)(2)(ii); comments 52(b)(2)(i)-1, -2 and 52(b)(2)(ii)-1 | opened and verified |
| The cycle of a violation, for the higher amount | comment 52(b)(1)(ii)-1.i | opened and verified. For a late fee found out by a return it is an inference |
| Paying out a credit balance | 1026.11(a)(1) to (3); comment 11(a)-2 | opened and verified |
| When a cheque comes back | 12 CFR 229.31(b)(1) | opened and verified |
| How long a debit can be disputed | 12 CFR 1005.6(b)(3) | opened and verified |
| A cardholder who pays the card bill from a bank account | the transaction processing rules of a card network, edition of 9 June 2026, 6.1 and 6.11.7 | opened and searched. A payment transaction there sends money to a card account through the network, and a notice of return is about deposits at another bank's machine. Nothing is taken from it |
| How long a debit can be returned between banks | the rules of the US clearing house for bank debits | **not opened**; no value rests on them |

### 16.1 Where the card year departs from a source

| The source | What the card year does | Whom it disfavours |
|---|---|---|
| 1026.10(a) and (c): every payment is credited as of its receipt, and a charge that late crediting caused is given back | A payment under a used number, or one without a place, is not credited. It is counted and summed. A late fee and interest can follow | the cardholder. Never in a generated stream |
| 1026.11(a)(2): a credit balance is refunded within seven business days of a written request, with no exception for money that may come back | Held money gives no room, and a payout is bounded by the room, so what a credit has above the credit limit waits up to 60 days | the cardholder who pays far ahead |
| 1026.5(b)(2)(ii)(B), in the kinder reading of §8.4 | Purchases of a statement paid in time bear interest when the payment for the statement before comes back | the cardholder; the two readings are in §8.4 |
| 12 CFR 1005.6(b)(3): 60 days run from the bank's statement | 60 days run from the credit | the issuer, for a debit disputed late |
| 1026.52(b)(1): a returned-payment fee is allowed in place of a late fee | None is charged | the issuer |

## 17. Decisions & Alternatives

What was decided about the area as a whole is in `../decisions/payments.md`.

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **What a return names** | Number, amount and time of the payment | Number and amount | A payment refused under a used number can have the same amount. Its return would take back the good one (P36) |
| **What a copy is** | The same amount and the same nanosecond | The same amount and second | Two payments within a second are two |
| **Numbers without a place** | One slot more for each account, which only counts | Dead letters | The money is then found on the account that sent it, like every refused payment |
| **The 60 days** | A constant | A run parameter | The number of HISTORY slots, and the proof that they are enough, are for 60. A smaller number would be allowed by both, and nobody has asked for one |
| **Day of the credit** | The first open day of the step | The day of the time stamp | It is the day on which version 8 lets the money count, and it says by itself whether a payment was in time, also when a TICK is missing. No mark is needed |
| **Order in a step** | Back, then new, then back again | New money first | A cheque that replaces another meets the debt it is meant for |
| **What is kept of a day** | The two figures of the addition | The addition itself | What a cycle owes after a return depends on which of the two counts, and that is what the return changes |
| **Added interest in the minimum** | It is in it | It is left out of the minimum of the statement that first shows it | Below |
| **What is missing on a statement** | Kept, and moved by payments and returns | Computed from `new_balance` and the payments of a cycle | After a return it also contains interest that no statement had shown |
| **`interest_added` for several returns in a step** | On the lowest number credited before the running cycle | Divided among them | Which cent belongs to which has no answer: together they made the cycle free |
| **A return on an account with a dispute** | It becomes the account without the payment | What was missing when the statement was cut counts again | The second charges interest on money in dispute: 696,000 cent-days for 52,000 in PB9 |
| **A fee that a dispute gave back** | It is charged again when the payment behind it comes back | One fee in a cycle stays one | The second lets a bad payment undo a fee. 0 is charged in PB10, and 2,000 without the payment |
| **Where the cent-days of a closed cycle are kept** | On the payment that came back | In HISTORY, or worked out from the kept days | HISTORY has four statements, and a dispute can end years later. The days are kept for 92 |
| **Files** | A design, a specs and an examples file of its own | Sections in those of the versions before | The version reads as one piece |

**The added interest in the minimum, counted.** An account with payments that came back was compared over a year with the same account without them, each with the late fees of its own, in 6,000 drawn years. The good payments are the same on both sides. *Dearer* counts the years at whose end the account with returned payments owes more.

| The good payments are | Years | Dearer, in the minimum (chosen) | Dearer, left out | Dearer, left out with the fee of the return |
|---|---|---|---|---|
| drawn amounts | 2,000 | 33 | 13 | 0 |
| the minimum that the account reads on its own statement | 2,000 | 10 | 2 | 0 |
| the minimum that the account without the bad payments reads | 2,000 | 596 | 165 | 0 |
| the greatest difference, in cents | | 40,184 | 31,701 | none |

- **Leaving the interest out does not reach its aim.** The fee that a return brings is in the minimum as well, and a cardholder who goes on paying the old minimum misses the new one by it. So years stay dearer, and what is given up is that the interest is asked for.
- **Leaving out the fee too** ends every dearer year, and makes the debt cheaper to carry. Who pays 30,000 at 24% by a bad cheque in every second month is charged 15,000 in late fees in a year instead of 22,977, and owes 54,959 at its end instead of 63,771.
- **Who pays the minimum of the statement they get** ends dearer in 10 of 2,000 years. In all ten a minimum is missed as well, and late fees make more than half of the difference: what a return brings raises the minimum, and with it the cap of the fee. Who pays by habit what the other account asks for does so in 596.
- In most years the account with returned payments ends cheaper under each of the three, by up to 68,589, because of the fees of §7.3.

## 18. Requirement Lines

| Lines | About | Section |
|---|---|---|
| `NC-GYM-CARD-RULES-PAY-001` to `NC-GYM-CARD-RULES-PAY-010` | The version, the parameter, the size of the table, and what is equal to version 14 | 1, 4.1, 4.2 |
| `NC-GYM-CARD-RULES-PAY-011` to `NC-GYM-CARD-RULES-PAY-020`, `NC-GYM-CARD-RULES-PAY-110` to `NC-GYM-CARD-RULES-PAY-114` | The two records and what is tested of them | 4.3 |
| `NC-GYM-CARD-RULES-PAY-021` to `NC-GYM-CARD-RULES-PAY-032`, `NC-GYM-CARD-RULES-PAY-115` to `NC-GYM-CARD-RULES-PAY-122` | What a record does to its place | 5 |
| `NC-GYM-CARD-RULES-PAY-108` to `NC-GYM-CARD-RULES-PAY-109` | What a time stamp decides | 5.4 |
| `NC-GYM-CARD-RULES-PAY-033` to `NC-GYM-CARD-RULES-PAY-038`, `NC-GYM-CARD-RULES-PAY-123` to `NC-GYM-CARD-RULES-PAY-124` | Fields and ranges | 4.4 to 4.7 |
| `NC-GYM-CARD-RULES-PAY-039` to `NC-GYM-CARD-RULES-PAY-048`, `NC-GYM-CARD-RULES-PAY-125` to `NC-GYM-CARD-RULES-PAY-132`, `NC-GYM-CARD-RULES-PAY-186` | The order of a step, credit and return | 6.1 to 6.3 |
| `NC-GYM-CARD-RULES-PAY-049` to `NC-GYM-CARD-RULES-PAY-059`, `NC-GYM-CARD-RULES-PAY-133` to `NC-GYM-CARD-RULES-PAY-138` | Closed days, the tests and the cycle close | 6.4, 6.5, 8.5 |
| `NC-GYM-CARD-RULES-PAY-060` to `NC-GYM-CARD-RULES-PAY-065`, `NC-GYM-CARD-RULES-PAY-139` to `NC-GYM-CARD-RULES-PAY-141` | The test of the minimum made again, and its fee | 7 |
| `NC-GYM-CARD-RULES-PAY-066` to `NC-GYM-CARD-RULES-PAY-074`, `NC-GYM-CARD-RULES-PAY-142` to `NC-GYM-CARD-RULES-PAY-154` | Interest made again, the claim, and that the kept figures are enough | 8 |
| `NC-GYM-CARD-RULES-PAY-075` to `NC-GYM-CARD-RULES-PAY-078` | Held money, the room and the bound | 9 |
| `NC-GYM-CARD-RULES-PAY-079` to `NC-GYM-CARD-RULES-PAY-084`, `NC-GYM-CARD-RULES-PAY-155` to `NC-GYM-CARD-RULES-PAY-157` | The statement as text and the report of a run | 10, 5.3, 6.3 |
| `NC-GYM-CARD-RULES-PAY-085` | Restart | 11 |
| `NC-GYM-CARD-RULES-PAY-086` to `NC-GYM-CARD-RULES-PAY-105`, `NC-GYM-CARD-RULES-PAY-158` to `NC-GYM-CARD-RULES-PAY-185` | Invariants, and who can evaluate which | 12 |
| `NC-GYM-CARD-RULES-PAY-187` | What is missing and the full-balance test | 6.4 |
| `NC-GYM-CARD-RULES-PAY-188` to `NC-GYM-CARD-RULES-PAY-189` | The fee and the payments of a statement, for a dispute that ends | 14 |
| `NC-GYM-CARD-RULES-PAY-190` to `NC-GYM-CARD-RULES-PAY-191` | Refunds and take-backs in what is missing | 6.1 |
| `NC-GYM-CARD-RULES-PAY-192` | The room inside a step | 9.4 |
| `NC-GYM-CARD-RULES-PAY-194`, `NC-GYM-CARD-RULES-PAY-215` to `NC-GYM-CARD-RULES-PAY-218` | What a checker judges and passes over on a disputed account, and the kept cent-days | 12, 13 |
| `NC-GYM-CARD-RULES-PAY-195` to `NC-GYM-CARD-RULES-PAY-214`, `NC-GYM-CARD-RULES-PAY-219` | A payment that comes back to an account with a dispute | 8.6 |
| `NC-GYM-CARD-RULES-PAY-106` to `NC-GYM-CARD-RULES-PAY-107` | The worked examples | `payments-examples.md` |

## 19. Open Questions

1. Whether a cardholder who had a payment come back should give no room by the next one until it is safe. It would close the one credit limit that is left.
2. Whether a returned-payment fee should exist. It would take most of §7.3 back.
3. What becomes of interest that was given back with a corrected payment when that payment then comes back. No line here gives any back or charges it.
4. Whether a second payment under a used number should be credited under a number of its own. The sender's numbers would then no longer say which payment is which.
5. Whether the credit of a dispute may take something off days that it does not concern (open, for the owner). `DISP-092` takes `amount × days` off the sum of the running cycle and stops at 0 for the whole sum, so days that the credit leaves below 0 take something off the others. §8.1 forms the sum from the days, and each of them stops at 0 by itself. **As built, a payment that comes back ends that favour: from then on the sum is the one formed from the days (`PAY-219`).** 100,000 bought on 1 January at 36.5%, nothing paid until 80,000 come on 10 February; 60,000 claimed on 5 February and found wrong on the 20th. The sum is 0 from then on. If 1,000 more were paid on 11 February and come back on the 25th, it is 329,920 cent-days, 329 cents more than without them. Nobody is charged more than a sum formed from the days; the account loses what the stop for the whole cycle gave it. Of 200 drawn runs with disputes and returns one is of this kind, with 92 cents.

   *The other way out:* from version 15 on `DISP-092` reads the days. Then both accounts pay the 329 cents, and the return changes nothing. Of 104 drawn endings of a dispute 4 have another sum then, by up to 117,110 cent-days, each against the cardholder. Not taken: it would change version 11 against the cardholder to make one rule even.
