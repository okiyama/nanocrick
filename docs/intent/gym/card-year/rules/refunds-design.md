---
parent: rules
prefix: NC-GYM-CARD-RULES-REFUND
---

# rules — Merchant Refunds (rules version 9)

Parent: `rules-design.md`, which this document extends and whose terms it uses
Stands on: `approval-life-design.md` (rules version 4, the expiry of an approval), `mid-year-rule-design.md` (rules version 5, the request limit), `stand-in-design.md` (rules version 6, the network answers for a late issuer), `approval-parts-design.md` (rules version 7, reversal and clearing in parts), `interest-design.md` (rules version 8, interest)
Extended by: `credit-balance-design.md` (rules version 14, payout of a credit balance and take-back of a refund)
Specs: `refunds-specs.md` (`NC-GYM-CARD-RULES-REFUND`)
Examples: `refunds-examples.md`; together with interest: `refunds-interest-examples.md`
Decision: `../decisions/refunds.md`

## 1. Context

A cardholder returns goods, a service is cancelled, or a merchant lowers a price after the sale. The purchase stands on the account already, and the merchant sends money back for it. Up to version 8 no message does this: a reversal takes back an approval before it is cleared, an expiry ends a hold, and neither returns money for a purchase that was posted.

Version 9 is version 8 with **refunds**. A refund is one message, addressed to a slot of its own. The settlement step that ends its window lowers the balance by its amount. What it does to the statement that is waiting to be paid is the core of this document (§7.3, §7.4), and what it does to interest follows from that (§11).

Version 9 adds one record kind, one slot kind, one run parameter, five slot bytes on an approval and eight invariants. It adds no response code, no reason code, no bit of `legs`, no approval state, and nothing on AUTH, LEDGER or STATEMENT. "Version 9" as a mark means every run with `R >= 9`, as `rules-design.md` §1 says for the other versions.

**Beside version 8.** A run with `R = 9` and `F = 0` and one with `R = 8` over the same stream, all else equal, differ in two fields of APPROVAL slots and in nothing else, whatever the stream holds. With `F` above 0 the table is longer, and the statement holds for every stream in which no record is addressed to the slots that are new.

**A version for a whole run.** The new slots change `slot_count`, so no image of another version fits a table of version 9. A program that is asked to apply another version to a stream whose manifest names 9, or version 9 to a stream whose manifest names another, refuses before it applies a record (`NC-GYM-CARD-RULES-SWITCH-037`, example RX6). The change inside a run that `mid-year-rule-design.md` §9 defines, from 4 to 5, does not exist for this version, nor does a change between the two parts of a year (`year-change-design.md`).

## 2. Terms

| Term | Meaning |
|---|---|
| Refund | Money that a merchant sends back through the network, as one `REFUND` record. Not a reversal, not a payment by the cardholder, not a credit that the issuer decides on |
| Named, unnamed | Of a refund: it says which approval it belongs to, or gives only the account |
| Refund number | `k` in `0 ..= F − 1`, the place of a refund among those of its account, chosen by the sender |
| Waiting, credited | Received and not yet settled; settled |
| Current cycle | The cycle of an account that is open at that point of the step: `LEDGER.cycles_closed` |
| Posted earlier | Of an approval: the part of `posted` that steps of earlier cycles added |
| New part | Of a refund: what gives back money posted to its purchase in the current cycle (§7.3) |
| Old part | The rest of its amount. It is a wide word: money for a purchase of an earlier cycle, paid for or not, money above the purchase, and money that matches no purchase |
| Last statement | The statement cut last for the account |
| Left | Of the last statement: its `new_balance` less the old parts of the refunds credited since it was cut, never below 0 |
| Required | The lesser of the statement's `minimum_due` and what is left of it |
| Left after refunds | Of a purchase: what was posted for it less the credited refunds that name it (§7.7). Not to be taken for *left*, which is said of a statement |

"Part" alone is a part of a clearing, as in `approval-parts-design.md` §2.

## 3. The Run Parameter `F`

`F` is the number of refunds an account has places for in a run, `0 ..= 65,535`. Below version 9 it is not read. A manifest of version 9 always states it, as `refunds_per_account`. With `F = 0` there are no places and every refund is dead-lettered.

The number has to follow from how often purchases are refunded and from the length of the run. The generator's default is

    F = 2 × ceil(DAYS × (r + b × s) × 33 / 1,000,000) + 16

with `r` the purchases per 1,000 days of the busiest class of accounts and `b × s` those it makes in bursts. 33 refunds for 1,000 purchases is the generator's own rate: 30 purchases of 1,000 are refunded, 3 of them in two halves (`../world/world-design.md` §17). Twice the expected number and 16 more leave room for chance.

| Run | Purchases of a busiest account | Refunds expected | `F` |
|---|---|---|---|
| set `slice`, 31 days | 125.7 | 4.1 | 26 |
| set `year`, 366 days | 752.1 | 24.8 | 66 |

**A stream with more refunds than places.** Two things keep money from getting lost unseen:

- The manifest states `refunds_most_per_account`, the greatest number of refunds that the generator wrote for one account. A program refuses the run at its start when that is above `refunds_per_account`, and the generator refuses to write such a stream.
- A record that arrives all the same has a number of `F` or more. It names a place of the next account, or no slot at all, and is dead-lettered. **It is not credited** (example RX2). The dead letter keeps the record, and the summary of a run counts such records.

A real issuer has no such ceiling (§12.1).

**Table.** The REFUND slots stand after the approvals, `F` for each account: `refund(a, k) = 1 + A × (2 + C + N) + a × F + k`, and `slot_count = 1 + A × (2 + C + N + F)`. No slot of the versions before moves. In a year with 1,024 approvals per account, `F = 66` makes the table about 6% longer.

`posted_balance` stays at or above `−(65,535 + F) × MAX_AMOUNT`: 65,535 payments and `F` refunds are the most an account can receive. From above it is bounded as in version 8, below `2^58` (`interest-design.md` §5): a refund only lowers it.

## 4. The Record

| `category_code` | Kind | Addressed to | `primary_value` |
|---|---|---|---|
| 11 | `REFUND` (version 9) | REFUND | the amount of this refund alone, `1 ..= MAX_AMOUNT` |

| Payload off | Type | Field | Meaning |
|---|---|---|---|
| 0 | u32 | `account_slot` | the AUTH slot of the account |
| 4 | u32 | `approval_slot` | the approval of the purchase, or 0: unnamed. Slot 0 is WORLD, so 0 can mean nothing else |
| 8 | u32 | `merchant` | who sends the money; kept in the slot |
| 12 | u16 | `mcc` | carried, not interpreted |
| 14 | u16 | `issuer` | carried, not interpreted |
| 16 | 48 × u8 | — | zero |

A data record of kind 11 that passes the host checks is dead-lettered with reason 11 and `dlq_op_index = 0`, and changes nothing, when it is addressed to a slot that is no REFUND slot, when that slot does not belong to the account, when `approval_slot` is neither 0 nor an approval of the account, or when one of the last 48 bytes is not 0 (example RX1). Below version 9 kind 11 is as unknown as any other number that no version uses.

Everything else is accepted, and §6 and §7 say what it does: a refund above its purchase, one whose purchase was never charged, one for an account that is not open, and a second one with the same number. Two refunds of one purchase have two numbers. The record names an approval and none of its parts, and no rule compares its merchant with the purchase's; both stand in the table.

## 5. The Slots

### 5.1 REFUND

| Off | Type | Field | By | Meaning |
|---|---|---|---|---|
| 0 | u8 | `legs` | I | bit 0: a `REFUND` was received |
| 1 | 3 × u8 | — | | zero |
| 4 | u32 | `approval_slot` | I | as on the record |
| 8 | u32 | `refund_amount` | I | |
| 12 | u32 | `refund_s` | I | stored second of the record |
| 16 | u32 | `merchant` | I | as on the record |
| 20 | 28 × u8 | — | | zero |
| 48 | u8 | `state` | S | 0 not credited, 1 `CREDITED` |
| 49 | u8 | `marks` | S | bit 0 `OVER_REFUNDED`, bit 1 `NOT_POSTED`, bit 2 `AFTER_TEST` (§7.2) |
| 50 | u8 | `credited_cycle` | S | the cycle that was open when it was credited: the index of the statement it stands on |
| 51 | u8 | — | | zero |
| 52 | u32 | `credited_day` | S | the day in which its window ends |
| 56 | u32 | `new_part` | S | |
| 60 | 4 × u8 | — | | zero |

The fields of intake lie in the zone of bytes 0 to 31 that intake writes on every slot, those of settlement from byte 48 on (`rules-design.md` §4.1). Bytes 1 to 3, 20 to 47, 51 and 60 to 63 are free in versions 9 and 10. From version 11 on bytes 28 to 31 are `debit` (u32, written by settlement), what the refund gives back of the credits of ended disputes (`disputes-design.md` §13.1). A credited slot never changes again.

### 5.2 APPROVAL

| Off | Type | Field | By | In version 9 |
|---|---|---|---|---|
| 32 | u32 | `last_cycle_posted` | S | what was posted to the approval in the cycle `last_cycle` |
| 51 | u8 | `last_cycle` | S | the cycle that was open when something was last posted to it |

They tell a refund how much of its purchase is new. `posted` is a sum over all cycles and `settled_s` the time of one step, so neither does once a purchase is cleared in parts. One amount is enough, because only the current cycle matters: with another `last_cycle` than the current one, nothing was posted in it. A run has at most 121 cycles, and an approval at most 3,199,999,968 cents posted, so both fit.

## 6. Intake

A `REFUND` whose slot has bit 0 of `legs` clear sets the bit and writes the four fields. One whose slot has it set changes nothing, whatever its amount, its approval and its time, in the same window or a year later. Both are dropped: a refund has no egress.

It touches no other slot. The money and the credit it frees are there from the next settlement step on. A refund is no authorization request: it uses no place of a request limit and gives none back (example RF49).

## 7. Settlement

The step keeps the order of `interest-design.md` §6.1 and gains one item. For each account: window close, approvals, payments, **then the waiting refunds in ascending number**; then the closed days, each with the day's addition to the sum of daily balances, its due tests and its cycle closes; then open-to-buy. A purchase and its refund that arrive in one window are therefore posted and refunded in that order, whichever came first (example RF47).

### 7.1 What a posting remembers

When the post rule adds an amount `d` to an approval, `last_cycle_posted` rises by `d` if `last_cycle` is the current cycle, and becomes `d` if it is another. `last_cycle` becomes the current cycle. This holds whatever the state of the approval, also for a part posted after its end. No cut touches the two fields.

### 7.2 The credit

For each waiting refund with amount `x`:

- `posted_balance` falls by `x`, in full, below 0 if need be. The step's `open_to_buy` rises with it.
- `cycle_payments`, `cycle_purchases` and `cycle_purchase_count` stay. **A refund is not a payment and does not undo a purchase.**
- `state`, `credited_cycle` and `credited_day` are set, and `new_part` by §7.3.
- The approval is read and never written: its state, its hold and `posted` stay as they are.
- `marks`, set once and never changed:

| Mark | Set when, at this step |
|---|---|
| `OVER_REFUNDED` | something is posted for the named approval, and all credited refunds that name it, this one included, add up to more |
| `NOT_POSTED` | nothing is posted for the named approval: it is open, was declined, has expired, was reversed, or was never requested |
| `AFTER_TEST` | an earlier step has made the due test of the last statement |

An unnamed refund never has the first two. The marks speak of the step that credits. A part that is posted later can make the purchase larger than its refunds again, and the mark stays (example RF46).

### 7.3 The new part

Let the approval have `L` posted in the current cycle and `E` earlier. Let the refunds credited for it before this one give back `G` of `E` and `H` of `L`: `H` is the sum of their new parts of this cycle, `G` all the rest of their amounts. Then

    new_part = max(0, min(L − H, x − max(0, E − G)))

**A refund gives back the oldest money first.** It takes what was posted earlier and has not been given back, then what was posted in the current cycle, and what remains matches nothing. The middle portion is the new part, all else is old. An unnamed refund and one with `NOT_POSTED` have a new part of 0.

| Purchase | Refund | New part | Old part |
|---|---|---|---|
| posted before the cut | any | 0 | all |
| posted since the cut | up to its amount | all | 0 |
| posted since the cut, 60,000 | 61,000 | 60,000 | 1,000 |
| 12,000 before the cut and 18,000 since | 12,000 | 0 | 12,000 |
| the same | 30,000 | 18,000 | 12,000 |

The day that counts is that of the charge, not that of the sale (example RF14). The split is fixed by the step that credits. A refund that is credited one step before its purchase is posted is old for good (examples RF28, RF29).

### 7.4 The due test

`rules-design.md` §6.5 tests on the due day whether the payments since the cut reach the minimum. In version 9 **they have to reach what is required**: the lesser of the minimum and what is left of the statement.

- The test fails when `cycle_payments` is less than the required amount. `past_due` is then set and a late fee charged.
- The late fee is the lesser of the required amount and `LATE_FEE_FIRST` or `LATE_FEE_REPEAT`, chosen as before. As before, a part already paid does not lower that limit (example RF10).

**Does a refund count toward the minimum?** No. It is no payment, and a refund of 60,000 does not pay a minimum of 2,500. It can make the minimum smaller:

| | Counts as a payment | Lowers what is left | So the minimum is |
|---|---|---|---|
| The return of something the statement asks for, or asked for earlier | no | yes, by its amount | due in full while at least that much is left, else due up to what is left (RF3, RF38) |
| The return of something charged since the cut | no | no: the statement never asked for it | due in full (RF2) |
| A refund that matches no purchase, or gives none | no | yes, by its amount | as in the first row (RF5, RF8) |

**Does a refund count toward the full balance?** In the same way: no payment, and an old part lowers what has to be paid for the statement to be paid in full. The full-balance test of `interest-design.md` §6.3 therefore asks whether the payments since the cut reach what is left of the statement (§11).

**Which refunds.** Those that the step making the test, or an earlier one, has credited since the cut. So a refund in the last window of the due day is in time, and one in the next window is not (RF15, RF16). Behind missing TICKs a late step credits first and tests afterwards, as it does with payments (RF26). A refund after the test changes neither the mark nor the fee.

**What is required is never more than the account owes** before the payments made since the cut. That debt is what is left of the statement, or less than nothing, plus the purchases since the cut less their new parts. The new parts of an approval never exceed what was posted to it in the cycle, so the second sum is not below 0. Hence an account that owes nothing fails no test, and a late fee never uses up a credit balance.

### 7.5 Consequences

- **The first refund rule a cardholder meets:** 60,000 on the statement, all of it returned, nothing paid. No minimum is asked for (RF1).
- **Buying and returning does not replace a payment.** 60,000 on the statement and a new purchase of 60,000 returned: the minimum is due (RF2).
- **What was returned stays returned.** Everything on the statement comes back and a new purchase is kept: the account owes money, and nothing of it has been asked for yet (RF4).
- **A purchase long paid for still counts when it comes back.** Its money lowers the statement that is waiting (RF23).
- **A split order.** The first parcel is on the statement and the second is not. A refund for the amount of the first settles the first (RF17). A refund for the amount of the second does so too, because no message says which parcel it is; the account then passes one due day with money still owed on the statement (RF18).
- **The order of refunds** for one purchase decides which of them is new and not how much (RF19, RF48).
- **The merchant left out the link.** One new purchase and one unnamed refund of the same amount: either the new purchase came back, or something the statement asked for. The records are the same. The rule takes the second story (RF8). In the first one a minimum is passed over, and this can happen again in each cycle (RF45). The debt stays, and each statement shows it.
- **Return shipping.** The part above the purchase is old (RF6).
- **A charge that comes after its refund** is posted in full, and the two cancel out, also when the approval has expired and the clearing is flagged as late (RF31).
- **A refund sent where a reversal was meant** leaves the hold standing until its term ends (RF32).
- **A late fee stays.** It was right on its day. A refund that arrives a day later leaves an account that owes the fee alone, and the next statement asks for it (RF16, RF39).
- **Credit balances become common.** Who pays for a purchase and returns it is in credit (RF9). The credit is carried until purchases use it up. From version 14 on it is paid out, on request or after six statements (`credit-balance-design.md`).

### 7.6 On the statement

A statement does not change after its cut. It goes on showing the minimum it was cut with, and the new balance that is to be paid to avoid interest, also when less is enough, and nothing tells the cardholder so.

For the cycle that closes, `new_balance = previous_balance + purchases + late_fee + interest − payments − refunds`. `interest` is that of the cycle (`interest-design.md` §6.4), and `refunds` is no field: it is the sum over the account's REFUND slots whose `credited_cycle` is the index of the statement. `purchases` stays the sum of what was posted. A purchase that comes back in its own cycle stands on the statement in full, and its refund beside it (RF11).

A program that shows a statement as text lists each of its refunds as a credit with amount and `credited_day`, apart from the payments. A refund after the last close of the range has `credited_cycle = C` and stands on no statement.

### 7.7 What is left of a purchase

How much of a purchase has not come back is one figure, *left after refunds* (`NC-GYM-CARD-RULES-REFUND-083`):

    left after refunds = max(0, posted − T)

`T` is the sum of the amounts of the credited refunds that name the approval. `OVER_REFUNDED` compares the same sum with `posted`.

- **All of the amount counts,** new and old part, in whatever cycle it was credited, and shipping with it.
- **A refund that waits is not in it.** Its step has still to come.
- **An unnamed refund is not in it.** Nobody can say which purchase it gives back.
- **`posted` is that of today.** A part posted later raises the figure again.

| Example | After | Slot | Left after refunds | |
|---|---|---|---|---|
| RF3 | 10 Jan 11:00 | 9 | 2,000 | |
| RF6 | 10 Jan 11:00 | 10 | 0 | the 1,000 of shipping do not make it less than 0 |
| RF8 | 10 Jan 11:00 | 10 | 60,000 | the refund is unnamed |
| RF46 | 6 Jan 11:00 | 9 | 0 | 12,000 are posted and 20,000 given back |
| RF46 | 7 Jan 13:00 | 9 | 10,000 | the second part is posted |
| RF50 | 10 Jan 10:40 | 9 | 60,000 | the refund waits at the barrier |
| RF50 | 10 Jan 11:00 | 9 | 2,000 | it is credited |

No rule of version 9 reads the figure. It is for the areas that take money off a purchase in other ways (§11). Each takes its own sum off it and stops at 0. The order does not matter: the result is `posted` less all of them, and never below 0.

## 8. Invariants

`rules-design.md` §7 says what a barrier is and when it is clean. V1 to V30, VL1 to VL5, VS1 to VS6, VP1 to VP8 and VI1 to VI6 hold in version 9 as in version 8, nine of them in this form:

| Id | In version 9 |
|---|---|
| V2, V4 | the refunds credited, in all or in the current cycle, are subtracted |
| V3 | a statement adds up as §7.6 says |
| V13 | leaves out bytes 32 to 35 and 51 of APPROVAL as well, and covers the free bytes of REFUND |
| V20, V24, V25 | read the *tested amount* in place of `minimum_due`: the lesser of that and what is left of the statement after the old parts of the refunds of the next cycle that do not carry `AFTER_TEST`. V20 reads bit 0 of `flags`, as in version 8 |
| VI2 | reads the *tested balance* in place of `new_balance`: what is left of the statement after the same old parts (`NC-GYM-CARD-RULES-REFUND-094`) |
| VI5 | counts with the refunds of the ingress (§8.1, `NC-GYM-CARD-RULES-REFUND-095`) |

VI3 needs no other form. Who misses what is required has paid less than what is left, so a failed test of the minimum is a failed test of the full balance here too.

The tested amount can be read from a table long after the test, because `AFTER_TEST` says which refunds came too late. That is what the mark is for: behind missing TICKs a refund can be in time although `credited_day` lies after the due day.

Eight are new:

| Id | Read from | Holds at | Invariant |
|---|---|---|---|
| VR1 | one table | every barrier | A slot that was not received is zero. One that was has the form of §5.1, and is credited in a cycle and on a day that have been |
| VR2 | one table | every barrier | `cycle_purchases` is the sum of `last_cycle_posted` over the approvals whose `last_cycle` is the current cycle. For an earlier cycle that sum is at most the statement's `purchases` |
| VR3 | one table | every barrier | The new parts of one approval and cycle are at most what was posted in that cycle, where the approval still says it, and all its new parts at most `posted`. Unnamed refunds and those with `NOT_POSTED` have none |
| VR4 | one table | every barrier | The marks agree with the amounts, as far as the amounts of today can say |
| VR5 | one table | barriers behind the step that closes a due day alone | An account that was just charged a late fee owes more than the fee |
| VR6 | one table | clean | No refund waits |
| VR7 | two tables | every barrier | A received refund keeps what it received, a credited one all its bytes, and `last_cycle` does not fall |
| VR8 | one table and the ingress before the barrier | every barrier | Each slot holds what the first accepted record addressed to it says |

VR2 is a check that no version before had: it ties the purchases of an account's cycle to the approvals they came from.

In a run with `R <= 8` a checker neither evaluates nor names VR1 to VR8.

### 8.1 The recount with refunds

VI5 counts `interest_sum` from the records (`interest-design.md` §8.1). In version 9 the refunds are among them, and what a refund gives back is worked out from the ingress as well: no other invariant judges `new_part` from below, so the count does not take it from the slot.

- A refund counts from day `p / DAY_NS` on, `p` being the effective TICK before the one that credits it, as a payment does.
- What one step takes in and gives back at once is owed from that same day, so that the two cancel out on every day. The rest of what it takes in is owed from its posting day.
- `G(d)`, what the account owes on day `d`, has the refunds taken off, and `B(d)`, the new purchases, the new parts.
- What is left of the statement stands in place of its `new_balance`, in the test and in the unpaid part.

## 9. What No Check Can See

- **Whether the merchant named the right purchase.** A wrong link is taken at its word. If the old purchase came back and the merchant names the new one, the cardholder is charged for a minimum that a right link would have lowered.
- **Whether an unnamed refund belongs to a new purchase.** §7.5 says what follows.
- **Which part of a split order came back.**
- **When the goods went back.** `refund_s` is the time of the record. A merchant that waits three weeks costs the cardholder a late fee, and no field shows the wait.
- **One refund sent under two numbers.** Both are credited. Two equal refunds of two equal articles look the same.
- **A record whose number was used before.** It changes no byte and is not dead-lettered. If it was another refund, its money is lost to the account, and only the stream shows it.
- **Whether an amount above the purchase is shipping or a mistake.** `OVER_REFUNDED` says that it is above.
- **On which statements the parts of a purchase stand,** beyond the last cycle in which something was posted.

**Wrong programs that satisfy every invariant read from tables alone.** Among them are these. The comparison with the oracle finds them, and the examples named state the right values. A checker that has the ingress finds some of them as well: the recount (§8.1) works out the new parts by itself, so a wrong one shows where it changes a sum of daily balances.

| Wrong rule | Example | Right | Wrong |
|---|---|---|---|
| Newest first: a refund gives back what the current cycle posted before what earlier ones did | RF17 | `cycle_late_fee` 0 | 2,500 |
| Every refund counts as old | RF2 | `cycle_late_fee` 2,500 | 0 |
| A refund counts as a purchase in the number of them | RF11 | `cycle_purchase_count` 1 | 2 |
| Only the refunds of this cycle count as given back | RF44 | `new_part` 5,000 | 0 |
| Nothing earlier is seen as given back | RF19 | `new_part` 18,000 | 6,000 |
| `OVER_REFUNDED` at equality | RF1 | `marks` 0 | 1 |
| `AFTER_TEST` only when a minimum was missed | RF55 | `marks` 4 | 0 |
| A refund is credited before the approvals are settled | RF47 | `new_part` 10,000 | 0 |
| The last number is credited first | RF48 | `new_part` 6,000 | 18,000 |
| A refund raises the open-to-buy at intake | RF54 | `code` 2 | 1 |
| An unnamed refund also uses up what a purchase has left | RF57 | `cycle_late_fee` 2,000 | 2,500 |

The first row matters most. `new_part` decides about a fee, one program writes both, and what a table shows can only bound it from above.

## 10. Well-Formed Streams

A version 9 stream is well formed when it has the properties of `interest-design.md` §10, and its refunds these:

- Each `REFUND` stands after `ACCOUNT_OPEN` of its account. The refunds of an account take the numbers 0, 1, 2, … in stream order, each once, all below `F`.
- One that names an approval stands after a TICK whose step posted something to it.
- The refunds that name one approval add up to at most what is posted for it by then, except where the sender adds return shipping.

In such a stream no refund has `NOT_POSTED`, and none has `OVER_REFUNDED` but those with shipping. Unnamed refunds are well formed: a real merchant may leave out the link. Every CHECKPOINT follows a TICK, so no barrier of a well-formed stream holds a waiting refund; the streams that show a lost one are edited (`../proof/proof-design.md` §19).

## 11. How the Area Meets the Others

| Area | Meeting point |
|---|---|
| Reversal and clearing in parts (version 7) | A refund counts what is posted, not what was approved (RF33). After a reversal in full nothing is posted and the refund is marked `NOT_POSTED` (RF34). Between two parts it is split by what is posted by then (RF46). A part posted after the end of its approval counts like any other (RF31). Every step that posts writes the two fields of §5.2 |
| Request limit (version 5) | None: a refund is no request (RF49) |
| Stand-in (version 6) | An approval by the network is refunded like any other: what counts is what was posted, also when that was before the advice. A refund is no request, so the counters of the network stay as they are |
| Expiry of an approval (version 4) | None: a refund neither ends a hold nor renews one. An approval that expired with nothing posted is a purchase that was never charged |
| Payments out of turn (version 3) | A payment that comes late is credited by the step that finds it, before the refunds of that step. The due test sees both (RF25) |
| Late fee (version 3) | §7.4. The fee's limit is the required amount |

**Interest (version 8)** charges by the balance of each day and grants grace to an account that pays its statements in full. Its rules stand in version 9 as `interest-design.md` has them, but for what follows. The numbers in brackets are lines of `refunds-specs.md`.

1. *The balance of a day.* A refund lowers it from the day in which its window ends. When one step closes several days, the refund counts on all of them, as a payment does (087). A day of a charged cycle adds `max(0, posted_balance − u)`; the refunds are in the balance already (084).
2. *A cycle that is free of interest so far* sums up its new purchases only, less the new parts of the refunds credited in the cycle, and never less than 0: a day adds `max(0, cycle_purchases − n − u)`, `n` being the sum of those new parts (085). Old parts are not taken off there: they come off what is left of the statement.
3. *The test of the full balance* asks whether the payments since the cut reach what is left of the last statement, not its `new_balance` (088). It sees the refunds that the test of the minimum sees (090), and a refund that comes after it does not bring grace back (091).
4. *The unpaid part* that is charged for the days up to the due day when grace is lost is what is left less the payments (089).
5. *Nothing spills over.* An old part can be larger than what is left of the statement. The statement is then covered, grace is kept and the sum of the free cycle is dropped (085, 088).
6. *No interest is given back.* What was charged on a purchase before its refund stays, as a late fee does (092).
7. *Fresh money that came back at once is taken off once* (086). Behind missing TICKs a step closes days that lie before what it has just posted, and that fresh amount is left out of them. Items 1 and 2 have already taken off a refund of it, so of the fresh amount only what the refunds left is left out. For each purchase the new parts give back what earlier steps posted in the cycle first, and then the fresh amount. Of an amount `x` that the step posted there remain `x − max(0, h − (last_cycle_posted − x))`, which is `min(x, last_cycle_posted − h)`, `h` being the new parts of the refunds that name the purchase and were credited in the current cycle. `u` is the sum of these rests, and 0 on the day that ends with the step. With 30,000 owed and a purchase of 20,000 that comes back in the same late step, each closed day counts 30,000 and not 10,000 (RI11, RI12). When the step closes a cycle and further days, `u` stays the same on these: the balance has the purchase and its refund in it as before.

`refunds-interest-examples.md` works these through.

**A run that ends in the middle of a cycle** goes on from its table alone, as in version 8 (`interest-design.md` §8.2). What a cycle carries has two more places here: the two fields on an approval (§5.2) and the REFUND slots (093).

**Chargebacks** take money for a purchase back from the merchant's side, and a merchant can send a refund for the same purchase before or after (§12). They read what is left of the purchase after refunds (§7.7) and take their own amounts off it. A chargeback is no `REFUND` record. When one is taken in while a refund of the purchase waits, the refund is not in the figure yet: the step that credits it finds the chargeback made. Bytes `28..32` of the REFUND slot, `debit` from version 11 on, are the place where that area adds what a refund gives back of its credits.

**Disputes** (version 11) join a refund of a disputed purchase with what they do themselves. The rules are in `disputes-design.md` §13.1 and stand on these:

- A refund is no credit of a dispute. What an issuer credits by its own decision stands elsewhere and is no `REFUND` record.
- The same money must come off what a statement requires once. When a disputed amount and a refund concern one purchase, the refund goes first, and no more comes off beside it than what the statement still charges for the purchase (`DISP-139`, `DISP-162`). Of 150,000 with a purchase of 100,000, of which 40,000 were returned and 30,000 are in dispute, 80,000 are asked for and not 110,000 (RD3).
- `last_cycle` moves with each cycle that posts a part, so it does not name the first statement that shows a purchase.
- What can still be disputed of a purchase is what is left of it after refunds (§7.7), less what disputes have credited. An unnamed refund is not in it and cannot be matched with a dispute.

**A second rate** splits the balance in two, and this area does not say which of the two a refund lowers. For the money that a named refund gives back, its purchase says it. For what exceeds the purchase, for a refund with `NOT_POSTED` and for an unnamed one nothing in the records does, and the rule is that of the version that brings the second rate (`second-rate-design.md` §6.10). Two things bind it: the two balances fall by the whole amount together, and what is left of the statement falls by the old part alone, whichever balance that came from.

**A payout of credit balances, and a merchant's request to take a refund back,** are version 14 (`credit-balance-design.md`). They take bytes of the REFUND slot that are free here (§5.1), a slot kind of their own, and a term in V2 to V4. A refund that is taken back leaves `T` and `T_new` for the refunds credited after that and is no longer in what is left after refunds. The new parts of the refunds credited before it are not worked out again: a credited slot does not change, and due tests have been made with them.

**A payment that is returned after a refund.** Version 15 can return one (`payments-design.md`). The credit of a refund does not read the payments, so nothing in a REFUND slot changes when one is returned. What the due test makes of it is in `payments-design.md` §7 and §14.

**Money that the issuer gives back by itself,** a late fee or interest waived, is no refund. It comes from no merchant, no `REFUND` record stands for it, and the card year has no message for it. **An acquirer's number on a `REFUND`** has room in the payload bytes that are zero here.

## 12. House Rules and Sources

| Id | Rule | Value |
|---|---|---|
| HR-R1 | What a refund does to the minimum payment | it is no payment; its old part lowers what is left of the last statement, and no more than that is required |
| HR-R2 | Which part is new | what gives back money posted since the last cut; a purchase posted on both sides of it gives back the oldest money first |
| HR-R3 | A refund that names no purchase | credited, and old |
| HR-R4 | A refund above its purchase, or for a purchase never charged | credited in full, and marked |
| HR-R5 | A refund number used again | no effect; the first record holds |
| HR-R6 | The day of a refund | the day in which its window ends |
| HR-R7 | Refunds per account | a run parameter; a refund beyond it is dead-lettered |
| HR-R8 | A late fee charged before the refund arrived | stays |

**What the sources say.** The regulation is 12 CFR Part 1026 with Supplement I, in the issue that `../card-year-design.md` §8 names. The manual is Mastercard's Transaction Processing Rules, edition of 9 June 2026.

| Source | Substance | Grade |
|---|---|---|
| 1026.12(e)(1) | A merchant that accepts a return sends the issuer a credit statement within 7 business days | read as text |
| 1026.12(e)(2), comment 12(e)(2)-1 | The issuer credits the account with the amount of the refund within 3 business days of receiving the credit statement | read as text |
| 1026.11(a) | A credit balance above $1 is credited to the account, refunded within 7 business days of a written request, and refunded by a good-faith effort when it has stood for more than six months | read as text |
| 1026.7(b)(3), comments 7(b)(3)-1 to -3 | The statement shows each credit with amount and date. "Credit" is description enough, and no total is asked for | read as text |
| 1026.13(a)(4) | A billing error is, among others, a failure to credit properly a payment or other credit *issued* to the account. Read narrowly it covers a credit that was issued, not one that a merchant promised and never sent | read as text; the narrow reading is ours |
| 1026.52(b)(2)(i)(A), comment 52(b)(2)(i)-1 | A late fee is at most the required minimum payment that was missed. The examples speak of payments; none mentions a refund | read as text |
| Manual 2.11.1, 2.13 | A cleared refund can be taken back only for a documented clerical error, within one calendar day and with the issuer's agreement | read as text |
| Manual 2.13.1 | In the United States a refund is authorized online since 1 October 2025. Refunds of aggregated contactless transit fares are excepted from online authorization. A refund is cleared within five calendar days. An identifier of the purchase is recommended when possible, since 17 April 2026 also the link identifier in the request, the clearing or both | read as text |
| Manual 2.13.2 | The issuer is advised to approve when the account is open. It posts the refund or raises the open-to-buy within one day of its clearing, may hold it where circumstances warrant, shows the cardholder a pending refund, and is advised not to release the money before the clearing | read as text |
| Manual 3.3.1 | Merchants ask for an authorization for every transaction, with listed exceptions; for refunds these are certain travel merchants and commercial cards | read as text |
| Manual 3.14, 3.14.1 | A refund goes to the account of the purchase. It is not above the authorized amount, except through currency movements or return shipping. A table lets the refund of a purchase by chip, or by magnetic stripe in the dual message kind, be completed without an online authorization. After one by magnetic stripe in the single message kind the refund has to be authorized | read as text |
| Manual 3.15 | The merchant has three business days to hand the refund to its acquirer, and 15 days from the date of the refund receipt to avoid a chargeback for a credit not processed | read as text |
| Mastercard Switch Rules, edition of 16 December 2025, 5.4.14 | Since 17 October 2025 a refund carries in its authorization request, its clearing or both the link identifier that the purchase received. The section is one sentence without a verb, so whether it obliges is our reading | read as text |
| Mastercard, *Chargebacks Made Simple*, July 2025, 6.1 | A cardholder can be credited twice for one purchase: once by a chargeback and once by a merchant's refund after it | read as text; an overview, not the guide it introduces |
| Help pages of Discover and Capital One, one company | A refund does not count toward the minimum payment, which stays due while a balance is carried | read; help pages, not agreements |

**The manual contradicts itself.** 2.13.1 and 3.3.1 ask for an authorization of a refund in the United States; the table in 3.14.1 lets those do without that follow a purchase by chip or by magnetic stripe in the dual message kind. Version 9 has a clearing only, which departs from the first and not from the second. §12.1 names it as a departure either way, because the pending refund of 2.13.2 is missing in both.

**How often the link is missing** is stated nowhere. Manual 2.13.1 recommends it and the switch rules have a field for it, so a refund without one should be the exception. That is why §7.5 lets the missing link speak for the cardholder.

**No source decides HR-R1 and HR-R2.** No regulation and no network rule read here says whether a refund counts toward a minimum payment. The two help pages say the first half of HR-R1. The second half follows from their "while a balance is carried": without it an account that owes nothing would be charged. For a split into new and old no source was found at all. Its reason is example RF2: if every refund counted, buying and returning would replace every payment.

### 12.1 Where the card year departs from the sources

| Source | What the card year does |
|---|---|
| 1026.12(e)(2): the issuer credits the amount of the refund | **A refund beyond the last place of its account is dead-lettered and not credited** (§3). No stream of the generator holds one |
| 1026.11(a)(2), (3): a credit balance is paid out on written request, and after more than six months in good faith | **It is carried** until purchases use it up. Version 9 has no payout. Refunds make credit balances more common, so they make this gap larger; version 14 closes it (`../decisions/regulation-z-gaps.md`, gap 2) |
| 1026.12(e)(1), manual 2.13.1, 3.15: days within which the merchant acts | No clock for the merchant. A late refund is credited like any other, and the cardholder bears the wait |
| 1026.12(e)(2), manual 2.13.2: 3 business days, one day | A refund is credited by the next effective TICK. With one TICK or more a day that is within both |
| Manual 2.13.1, 3.3.1: the refund is authorized | No such request, no answer, and no pending refund for the cardholder to see |
| Manual 2.13.2: the issuer may hold the money or look into a refund | None is held. One that does not fit is credited in full and marked |
| Manual 3.14.1: not above the authorized amount, but for currency and shipping | Any amount is credited. What is above the posted amount is marked |
| Manual 2.11.1, 2.13: a refund sent by mistake can be taken back | No such message before version 14 (`credit-balance-design.md` §7.2). A duplicate under a second number stays credited |

## 13. Decisions & Alternatives

What was decided about the area as a whole, with its options, is in `../decisions/refunds.md`.

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Files** | A design, a specs and an examples file of the area's own, with a facet `REFUND` | More sections in `rules-design.md` | The area reads as one piece, and other documents keep their section numbers. |
| **A purchase posted on both sides of a cut** | The oldest money first | The newest first; the share of each | The newest first charges a late fee to somebody who has sent back all that the statement asked for (RF17). A share needs a division, and no message supports it. |
| **What the approval remembers** | The last cycle and the amount posted in it | The cycle alone; an amount that every cut sets to 0 | A cycle alone is wrong for a purchase in parts, in one direction or the other. An amount alone makes each cut visit every approval. |
| **Where the new part stands** | In the REFUND slot, fixed at the credit | Computed at the test | The approval remembers one cycle. A part posted after the credit would change the split. |
| **A mark for "too late"** | `AFTER_TEST`, set at the credit | Derived from `credited_day` | Behind missing TICKs the day says the opposite. |
| **A misfit** | Credited in full and marked | Capped; held; dead-lettered | §12: "the amount of the refund". A cap loses money without a trace, and a hold needs a queue that may never empty. |
| **More refunds than places** | Refused at the start when the manifest says so, else a dead letter | Overwriting an old refund; one sum per account | Overwriting loses what a statement shows. A sum cannot recognise a repeat. |
| **`F` in the manifest** | Always stated | Left out when it is 0 | The table's length depends on it. |
| **The refunds of a statement** | From the REFUND slots | A field; by subtraction | STATEMENT has no room to spare for the versions that follow. A difference would hide every wrong amount as a refund. |

## 14. Requirement Lines

The lines are in `refunds-specs.md`; the numbers stand for `NC-GYM-CARD-RULES-REFUND-…`.

| Section | Lines |
|---|---|
| §1, beside version 8, and a version for a whole run | 004, 005, 006, 007 |
| §3, the run parameter and the table | 001 to 003, 008, 009, 024 |
| §4, the record | 010 to 019 |
| §5, the slots | 020 to 023 |
| §6, intake | 025 to 029 |
| §7.1, what a posting remembers | 030 to 033 |
| §7, order, and §7.2, the credit | 034 to 038, 041 to 045 |
| §7.3, the new part | 039, 040 |
| §7.4, the due test | 046 to 053 |
| §7, what a step leaves alone | 054 to 056 |
| §7.6, statements | 057 to 061 |
| §8, V2, V3, V4, V13, V20, V24 and V25 | 062 to 067 |
| §8, VR1 to VR8 | 068 to 075 |
| §7.6, days of a statement | 076 |
| §11, interest | 084 to 093 |
| §8, VI2 and VI5, and §8.1 | 094, 095 |
| §7.7, what is left of a purchase | 083 |
| §10, streams without a mark | 077 |
| §8, the checker | 078 to 082 |

The last table of `refunds-specs.md` names the lines of the other files that end at version 8 because of version 9.

## 15. Open Questions

1. How often a refund arrives without a link to its purchase, and what issuers then do.
2. Whether issuers tell a returned purchase of the current cycle from an older one when they test the minimum payment.
3. What share of card purchases is refunded; the rate of §3 is invented.
