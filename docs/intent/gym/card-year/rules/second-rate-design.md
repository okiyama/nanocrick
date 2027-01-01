---
parent: rules
prefix: NC-GYM-CARD-RULES-OFFER
---

# rules — A Second Rate and the Division of Payments (rules version 16)

Parent: `rules-design.md`, which this document extends and whose terms it uses
Stands on: `payments-design.md` (rules version 15, whose table it extends), `interest-design.md` (version 8, interest at one rate), `refunds-design.md` (version 9), `credit-balance-design.md` (version 14, take-backs and payouts), `approval-kinds-design.md` (version 13, estimates), `approval-parts-design.md` (version 7)
Specs: `second-rate-specs.md` (`NC-GYM-CARD-RULES-OFFER`)
Examples: `second-rate-examples.md`
Decision: `../decisions/second-rate.md`

## 1. Context

Up to version 15 an account has one balance and one rate, and a payment lowers "the balance". This version gives an account a second balance at a rate of its own and says which of the two a payment repays:

- The issuer makes an account at most one **offer** in a run. Purchases of a stated window, from a stated amount on, belong to it until its last day, at least six cycles after the window.
- A **promotional** offer bears a lower rate. A **deferred-interest** offer bears nothing if its balance is paid in full by the last day, and otherwise the interest of its whole time at once.
- Each payment is **divided** between the two balances, the part above the minimum payment in the order of 12 CFR 1026.53.
- Each balance has its own sum of daily balances and its own grace period.

The version adds the record kind 16 `RATE_OFFER`, the slot kinds OFFER and OFFER_STATEMENT, bit 4 `IN_OFFER` of `APPROVAL.flags`, and the run parameter `OFFERS`. It adds no response code and no reason code, and no byte of an AUTH, a LEDGER or a STATEMENT slot.

**Beside version 15.** With `OFFERS = 0` a run at version 16 has no slot of the new kinds, dead-letters every offer, and gives for *every* stream the table, the egress and the dead letters of version 15, byte for byte. With `OFFERS = 1` it gives them for every stream without a record of kind 16 and without one whose `domain_id` lies at or above version 15's `slot_count`: the slots of version 15 are the same and those behind them are zero (T29).

**No run changes into it.** The new slots change `slot_count`, and a table of another size is no table of the run. A stream at version 16 is followed with version 16 from its first record to its last, and a stream of another version is never followed with it (§12).

## 2. Terms

| Term | Meaning |
|---|---|
| Standard rate | `AUTH.rate`, the rate the account was opened with |
| Running offer | An offer in state 1, `RUNNING`: from the step that takes it in to the close of its last day. Only then an account has two balances; before and after, the rules of version 15 hold for it as they stand |
| Offer balance | `OFFER.offer_balance`: what is owed at the rate of the offer. Never below 0 |
| Standard balance | `LEDGER.posted_balance − OFFER.offer_balance`: everything else, late fees included, or a credit when it is below 0 |
| Window of an offer | The days `first_day ..= last_day`. A purchase requested on one of them can belong to the offer. Not the settlement window of `rules-design.md` §1.1, which this document calls *step's window* |
| `S`, `O`, `m` | Of the last statement, before a refund lowers them (§6.10): its standard part `max(0, new_balance − offer_balance)`, its offer part, the `offer_balance` of the OFFER_STATEMENT beside it, and its `minimum_due`. All 0 when no statement is cut. `m` is never more than `S + O` |
| `P` | The payments credited since the last cut: `LEDGER.cycle_payments` |
| Excess | What of `P` is above `m`: the part that 1026.53 orders |
| Surplus | What of `P` is above `S + O` |
| The last two cycles | Of a running deferred-interest offer: the cycle that closes on `end_day` and the one before it. In them the order of the excess is *turned* |
| Accrued interest | Of a deferred-interest offer: `accrued_sum × standard rate / 3,650,000`. It is owed only when the offer ends with something left |

## 3. What It Takes from Regulation Z

The sections are those of 12 CFR Part 1026 (§14).

| The regulation | How this version meets it |
|---|---|
| The excess goes to the balance with the highest annual percentage rate first, then to the others in descending order (1026.53(a)) | §6.3. The offer's rate is below the standard rate, or the offer is refused (§6.1), so the order is: standard, offer |
| In the two billing cycles before a deferred-interest period ends, the excess goes to that balance first (1026.53(b)(1)(i)) | The turn of the last two cycles |
| How the minimum payment itself is applied is the issuer's choice, consistent with applicable law and regulatory guidance (comment 53-1) | It goes to the lower rate first (HR-A6) |
| The issuer may take the rates and balances of the day the preceding cycle ends, of the day of crediting, or of a day between, and keeps to its choice (comment 53-2) | Those of the last statement |
| What exceeds the statement goes to a new purchase that is there (comment 53-2.ii) | The surplus (§6.4) |
| Balances at one rate may be treated as one; a deferred-interest balance has the rate 0 while its period runs (comment 53-4) | After the last day the rest joins the standard balance |
| No interest on what was repaid before grace ended, and none on days of earlier cycles (1026.54(a)(1)) | For each balance as for one: only its unpaid part counts for the days before the due day (§6.6) |
| The conditions of a grace period are the issuer's, and it may be limited to types of transactions (comment 54(a)(1)-1) | Each balance is tested by itself |
| The order of 1026.53 is followed also where grace is lost by it (comment 54(a)(1)-3) | Grace follows the division, in the last two cycles too |
| A temporary rate lasts at least six months, its length and the rate that follows are disclosed before, and it does not rise above that rate (1026.55(b)(1)) | At least six whole cycles after the window; the record stands for the disclosure; the rate that follows is the standard rate |
| A statement shows each rate with its balance and its interest, and for deferred interest the last day (1026.7(b)(4) to (6), (14)) | §8 |

**What of 1026.55 this version exercises, and what not.** It exercises the general ban on a rising rate and one exception to it, the temporary rate of (b)(1). No rate changes by notice, none varies with an index and none is a penalty, so no *protected balance* (1026.55(c)) exists in any run, and nothing may claim that a run shows its rules. An increase by notice is unlawful in an account's first year (1026.55(b)(3)(iii)), which is all the time that the accounts of the named year have.

**The minimum to the lower rate is the least favourable order by rate that 1026.53 allows.** It leaves the dearer debt standing longest. A payment of exactly the standard part looks as if it covered it and does not: with 9,000 and 60,000 on the statement and a minimum of 2,500, a payment of 9,000 leaves 2,500 of the standard part unpaid and costs its grace (T3). The amount that is enough is on the statement (§7).

## 4. Parameter, Record and Slots

### 4.1 `OFFERS`

`OFFERS` is a run parameter of version 16 and higher, 0 or 1: the offers that an account can have in the run. Any other value refuses the run. Below version 16 it does not exist.

### 4.2 The id plan

`P` is the `slot_count` of version 15, `1 + A × (2 + C + N + F + D + Y) + A × (PLACES + 25)` (`payments-design.md` §4.2). The new slots stand behind all others:

| Slot | Id | Number |
|---|---|---|
| `offer(a)` | `P + a` | `OFFERS × A` |
| `offer_statement(a, c)` | `P + A + a × C + c` | `OFFERS × A × C` |

`slot_count = P + OFFERS × A × (1 + C)`, at most `2^32 − 1`. Every slot below `P` keeps its number and its kind.

### 4.3 `RATE_OFFER`

Kind 16, issuer to card year, addressed to the OFFER slot of its account.

| Bytes | Type | Field | Accepted |
|---|---|---|---|
| 24..32 | i64 | `primary_value`: least amount of a purchase | `1 ..= 99,999,999`; 1 means every purchase |
| 32..40 | i64 | `secondary_value` | 0 |
| 64..68 | u32 | `account_slot` | an AUTH slot; `domain_id` is the OFFER slot of the same account |
| 68 | u8 | `offer_kind` | 1 promotional, 2 deferred interest |
| 69 | u8 | `window_cycles` | `1 ..= 12` |
| 70..72 | u16 | `rate`, hundredths of a percent a year | `0 ..= 10,000`; 0 for deferred interest |
| 72 | u8 | `further_cycles` | `6 ..= 36` |
| 73..128 | | | zero |

Its timestamp lies in the range of the run and its CRC is present, as for every record. Anything else is a dead letter with reason 11 and `dlq_op_index` 0 (T32, T34). An accepted offer is written to its slot at once; its verdict is a drop, so it leaves no egress. **The first one counts.** Any later offer for the account, the same or another, changes nothing, whatever has become of the first (T31).

### 4.4 The slots

OFFER, one per account:

| Off | Type | Field | By | Meaning |
|---|---|---|---|---|
| 0 | u8 | `received` | I | 1 once an offer is accepted |
| 1 | u8 | `offer_kind` | I | as in the record |
| 2 | u16 | `rate` | I | as in the record |
| 4 | u32 | `least_amount` | I | the record's `primary_value` |
| 8 | u8 | `window_cycles` | I | as in the record |
| 9 | u8 | `further_cycles` | I | as in the record |
| 10 | u8 | `state` | S | 0 `RECEIVED` or no offer, 1 `RUNNING`, 2 `ENDED`, 3 `REFUSED_NOT_OPEN`, 4 `REFUSED_RATE` |
| 11 | u8 | `grace` | S | the two marks of `LEDGER.grace`, for the offer balance |
| 12 | u16 | `first_day` | S | first epoch day of the window |
| 14 | u16 | `last_day` | S | its last day, a closing day |
| 16 | u16 | `end_day` | S | the last day of the offer, a closing day |
| 24 | i64 | `offer_interest_sum` | S | cent-days of the current cycle; 0 for deferred interest |
| 40 | i64 | `offer_balance` | S | what is owed at the offer's rate |
| 48 | i64 | `offer_purchases` | S | of the current cycle: what was posted to the offer |
| 56 | i64 | `accrued_sum` | S | cent-days of the offer balance since the first purchase, for deferred interest; 0 for a promotional offer |

Bytes 18 to 23 and 32 to 39 stay reserved and zero. 32 to 39 is the zone of the network's operator. `offer_balance` lies in `40..48`, the zone of the operator `card.limit`, which writes AUTH slots only (`mid-year-rule-design.md`). An epoch day fits 16 bits: the latest day a run can reach is below 65,535.

OFFER_STATEMENT, one per account and cycle, written by settlement when it cuts `statement(a, c)`:

| Off | Type | Field | Meaning |
|---|---|---|---|
| 0 | i64 | `offer_balance` | the offer part of the statement; 0 on the one that ends the offer |
| 8 | i64 | `offer_purchases` | what was posted to the offer in the cycle |
| 16 | i64 | `offer_paid` | what payments, credit and refunds took off the offer balance in the cycle, less what take-backs put back on it; it can be below 0 |
| 24 | i64 | `offer_interest_sum` | the cent-days charged at the offer's rate; 0 in a free cycle |
| 32 | i64 | `accrued_sum` | that of OFFER at the cut, also on the one that ends the offer |
| 40 | u8 | `status` | 1 when written |
| 41 | u8 | `flags` | bit 0: the offer part of the statement before failed its full-balance test |

Bytes 42 to 63 stay zero. The slot is written for the statements whose `closing_day` lies in `first_day − 1 ..= end_day`, from the first one cut after the offer is taken in to the one that ends it, and for no other. Whether accrued interest was charged needs no field: it was if `closing_day = end_day`, the offer is of kind 2, and the statement before, the purchases and the offer's interest exceed `offer_paid`.

`APPROVAL.flags` bit 4 is `IN_OFFER`: what the approval posts belongs to the offer. Settlement writes it.

`LEDGER.interest_sum`, `LEDGER.grace`, `STATEMENT.interest_sum` and `NO_GRACE` keep their bytes and speak of the standard balance alone. `posted_balance`, `purchases`, `payments`, `new_balance` and `minimum_due` keep speaking of the whole account.

## 5. Arithmetic

**Two sums, two divisions.** Each balance has its own sum of cent-days, and each sum is divided once, at the close: `interest_sum × standard rate / 3,650,000` and `offer_interest_sum × offer rate / 3,650,000`, each truncated by itself. The accrued interest is a third division of that form. It happens once in the life of an offer, and there `offer_interest_sum` is 0, so a close never makes more than two divisions that are not of 0.

- The sums are exact, in whole cents and whole days. Nothing is dropped before a close and nothing is carried over it.
- The cardholder keeps less than one cent on each division, so less than two at a close. One division of both would charge the two parts of a cent together when they reach a whole one: 72.5 and 333.5 make 405 by two divisions and 406 by one (T3). A statement shows an interest for each balance, and these have to add up.
- **Where they live.** The running sums are `LEDGER.interest_sum`, `OFFER.offer_interest_sum` and `OFFER.accrued_sum`, the charged ones `STATEMENT.interest_sum`, `OFFER_STATEMENT.offer_interest_sum` and `OFFER_STATEMENT.accrued_sum`. §9.3 says what a restart brings back.

**Widths.** The bounds of `interest-design.md` §5 hold: the offer's rate is lower than the standard rate, and accrued interest is at most `6.6 × 10^12 × 1,488 / 365` cents, below `2.7 × 10^13`. `accrued_sum` runs over at most 48 cycles, 1,488 days, so it stays below `6.6 × 10^12 × 1,488`, about `9.9 × 10^15`. A product with a rate does not fit 64 bits and is formed in 128, or in the two steps of `interest-design.md` §5.

## 6. Settlement

### 6.1 Order

For each account a step does, in this order:

1. the window close and the rules for its approvals, as in version 15; what is posted is a debit of the offer or of the standard balance (§6.2);
2. the new debits use a credit, if there is one (§6.4);
3. payments, refunds and take-backs in the order of version 15; each payment is credited and divided (§6.3, §6.4), each refund and take-back finds its balance (§6.10);
4. an offer in state `RECEIVED` is **taken in**.

Then for each closed day in ascending order: the day's addition of both balances (§6.5), the due tests (§6.6), the cycle closes (§6.7), of which one can end the offer (§6.8). At last open-to-buy, as before.

**Taking in.** Let `w = (S − 1) / DAY_NS`, the day in which the step's window ends, and `k` the account's first closing day that is not before `w`. An account that is not open gives `REFUSED_NOT_OPEN`, an offer rate that is not below the standard rate `REFUSED_RATE`, both for good. Otherwise the state is `RUNNING`, `first_day = k + 1`, `last_day` the closing day `window_cycles` cycles after `k`, and `end_day` the closing day `further_cycles` cycles after `last_day` (T31). So the window begins with a whole cycle that lies ahead, no cycle has two rates for one balance, and the offer runs at least six calendar months after every purchase, also one made on the window's last day.

At a standard rate of 0 every offer is refused, deferred interest too. Two balances with equal rates never arise.

### 6.2 Which purchases belong to the offer

It is decided once, in the step that first posts something of an approval while the offer is `RUNNING`, and kept in `IN_OFFER`:

- With a confirmed approval the **request** decides. Confirmed is one whose request record came and that was approved: by the issuer, by the network once its report is there, and from version 17 on by the issuer's late answer: its day, `START_DAY − 1 + request_s / 86,400`, lies in `first_day ..= last_day`, and `request_amount` is at least `least_amount`.
- Otherwise the **clearing** decides in the same way, by `clearing_s` and `clearing_amount` as they stand in that step.

The bit never changes afterwards. What follows from it (T15, T16, T23, T26, T38):

| Case | Balance |
|---|---|
| Requested in the window, posted after it, in parts or whole | offer |
| Requested before the window, posted in it | standard |
| Requested for the least amount, cleared for less | offer |
| Requested for less, cleared for more | standard |
| A later part of a purchase of the offer, after the window | offer |
| The clearing of an expired hold that was requested in the window | offer |
| After a reversal of a part, the rest below the least amount | offer: the request was large enough |
| Declined, and cleared all the same | by the clearing alone, whatever was requested |
| No confirmed approval; a first part below the least amount, a second that reaches it | standard, both |
| No confirmed approval; the request turns up between two parts | as the first part was judged |
| A purchase with an estimate | by the day and the amount that its first approval has in the step that first posts, with every extension that joined it before |
| The network approved and its report is missing | by the clearing, and it stays so when the report comes |
| Anything posted after the offer has ended, `IN_OFFER` or not | standard. The bit of an approval first posted then is 0 |

### 6.3 The division of a payment

`P' = min(P, S + O)` is divided by the parts of the last statement:

1. the first `min(P', m)`, the minimum, goes to the offer part, and what that has no room for to the standard part;
2. the rest, the excess, goes to the standard part and then to the offer part; **in the last two cycles** to the offer part and then to the standard part.

A payment gets the difference between the division of the payments with it and without it. So the minimum is one amount for the cycle however many payments it takes (T6), and a payment credited out of turn, or two in one window, change nothing but the sum (T7). A payment counts by the cycle in which it is credited, as in every version before.

The turn is asked for at the start of the step: it is on when the first day that is not closed yet lies in one of the last two cycles.

T30 has the cases. One of them is worth its own sentence: with nothing standard on the statement, the whole payment goes to the offer although a dearer purchase may have been posted since (T8). Comment 53-2 allows it, for on the statement the dearer balance was 0.

### 6.4 Surplus and credit

What is above `S + O` meets the debits that no statement has: the late fee and the new purchases of the standard balance first, then the new purchases of the offer, in the last two cycles the other way round (T9). What still remains is a credit in the standard balance. Later debits use a credit as they post, in one step in the same order (T10, T35, T36).

The surplus is placed once and stays. A dearer purchase that is posted later does not draw it over. So the order of events counts here, and only here.

In a step the debits come before the payments, as they always did, so a surplus meets every purchase of its own window.

### 6.5 The day's addition

Let `u` and `v` be 0 when the step ends at the end of the day, and otherwise what the step itself posted to the standard balance and to the offer. For an open account with a running offer:

- `x` = standard balance `− u`, `y` = offer balance `− v`. What one of them is below 0 counts against the other, and then neither is below 0. So `x + y` is what version 15 would add for the whole balance (T25).
- `LEDGER.interest_sum` gets `x` in a cycle in which the standard balance is charged, and otherwise the standard purchases of the cycle less the new parts of their refunds and less `u`.
- `OFFER.offer_interest_sum` of a promotional offer gets `y` in a cycle in which the offer is charged, and otherwise `offer_purchases` less the new parts of its refunds and less `v`.
- `OFFER.accrued_sum` of a deferred-interest offer gets `y`, whether anything has grace or not.

The figures of the day in the HISTORY slots stay those of the whole account (`payments-design.md` §4.5).

### 6.6 Grace

On the due day of the last statement the minimum is tested once, on `P`, and the late fee that may follow joins the standard balance (T12). The full balance is tested **for each part by itself**: the standard part fails when the division of `P` leaves something of `S`, the offer part when it leaves something of `O`. A part of 0 cannot fail. A failed test does to its own sum and its own mark what `interest-design.md` §6.3 says: the unpaid part for the days from the cut to the due day, unless the cycle began charged, and the mark that the next cycle is charged.

- One balance can lose grace while the other keeps it, either way round (T1, T11).
- A deferred-interest offer is not tested, for it has no interest that grace could spare. It has no mark.
- The practice that the agency's bulletin of 2014 describes, under which purchases have no grace while a promotional balance is carried, is not followed.

### 6.7 The close

1. The standard interest `i1` is computed from the standard sum (0 in a free cycle) and joins the standard balance.
2. The offer's interest `i2` is computed in the same way and joins the **offer** balance. Where the standard balance is in credit, the credit takes `i1` first and then `i2` (T14).
3. When the closing day is `end_day`, the offer ends (§6.8), with the accrued interest `i3`, otherwise 0.
4. The statement is written as in version 15 with `new_balance` after all of this, and its minimum with `i = i1 + i2 + i3`: 0 when the balance is 0 or less, otherwise the least of the balance, 99,999,999 and the greater of 2,500 and `new_balance / 100 + late_fee + i`.
5. The OFFER_STATEMENT is written; `offer_paid` is the offer part of the statement before, plus `offer_purchases`, plus `i2`, less what is left.
6. The sums of the cycle and `offer_purchases` start at 0, and each `grace` moves its second mark to the first. `accrued_sum` goes on.

### 6.8 The end of an offer

On `end_day`, after `i2`, what is left of the offer balance joins the standard balance. If the offer is of kind 2 and at least one cent is left, `i3 = accrued_sum × standard rate / 3,650,000` joins it too: the interest on every day since the first purchase, also on what was repaid long before. With nothing left nothing is charged (T17, T18, T19). The state is `ENDED`, and all fields of the OFFER slot from byte 24 on and its `grace` are 0.

What has joined takes the grace that the standard balance has (T24). It stands on the statement of `end_day` like every standard debit, and paying that statement in full keeps it free from then on.

A step that closes several days counts as posted by `end_day` what it posted on a later day, and a purchase of the offer that posts so is left on it (T26). This is what a late cut does to every statement.

### 6.9 The accrued interest in the next minimum

`i3` is in the minimum in full. The small account shows what that means (T20): 30,000 bought, 2,500 paid every month, 15,000 left on the last day, and 4,817 accrued: `4,817,500 × 3,650 = 4,817 × 3,650,000 + 1,825,000`. The next minimum is 5,015. The 2,500 that were enough in every month before are short, the account is past due and is charged a late fee of 3,000. Without `i3` the minimum would be 2,500, and the same payment would be in time. No text of the regulation limits the minimum, and none keeps `i3` out of it: 1026.52(b)(2)(i)(A) caps the *fee* at the minimum that was missed. What it asks is that the last day stands on the front of the statement (1026.7(b)(14)). The two statements before the end say what will happen (§8).

### 6.10 Refunds and take-backs

A refund belongs to the balance of the purchase it names: to the offer where `IN_OFFER` is set and something had been posted when it came, otherwise, and where it names none, to the standard balance. Its old part speaks of the last statement and its new part of the running cycle, as in `refunds-design.md`.

- **The old part lowers its part of the statement.** `S'` and `O'` are `S` and `O` less the old parts of the cycle's refunds, each of its own; what one lacks comes off the other, and `m' = min(m, S' + O')`. Payments are divided anew by these. So a refund moves money between the balances that were paid: with 10,000 standard and 60,000 of the offer on the statement and the minimum of 2,500 paid, which went to the offer, a refund of 60,000 for the purchase of the offer lets these 2,500 pay for the standard part, and 7,500 are left.
- **The new part** comes off the cycle's purchases of its balance, then off the other balance; the rest is a credit.
- **The days of a free cycle** count the purchases of each balance less its new parts.
- **The full-balance tests** read the parts as the refunds of §6.6 left them: one credited after the due day does not help.
- **A take-back** undoes this in the cycle of the refund: what the refund had taken from the statement comes back on its parts, the rest is a new debit of the refund's balance. In a later cycle all of it is a new debit of that balance. A credit covers a new debit first. Days that the step closes late count as if it had not come, and a statement that is tested while the refund is gone costs nothing for the days on which it stood.
- **The accrued sum stays.** The days on which the goods were owed for have been counted, and no refund and no take-back changes the sum (§17).
- **After the offer has ended** every refund is one of the standard balance, as every purchase is.

An account has a credit only while it owes nothing on its offer. So a payout (`credit-balance-design.md` §7) never meets an offer balance above 0.

## 7. The Amount That Keeps Purchases Free of Interest

With `S > 0`, a standard rate above 0 and a standard balance that has its grace, this is the least amount that covers the standard part by the due day:

- `S + min(m, O)`, because the offer takes the minimum first;
- `S + O`, the whole statement, on the two statements answered in the last two cycles of a deferred-interest offer, because there the standard part is reached only behind the offer.

One cent less costs the grace (T1 and T2). In the last two cycles an account that pays what was enough before loses it: in T21 a payment of 22,500 is enough for a standard part of 20,000 until May, and in June all of it goes to the offer and the standard part costs 600. The regulation orders the payment so, and leaves the grace to the issuer.

## 8. The Statement as Text

A program that shows a cut statement with an OFFER_STATEMENT shows, beside what `interest-design.md` §7 asks and in this order (T33):

| Shown | From | Regulation Z |
|---|---|---|
| Rate, sum and interest of the standard balance | as in version 8 | 1026.7(b)(4) to (6) |
| Interest of the calendar year to date | the sum of `i1 + i2 + i3` over the statements of the year | 1026.7(b)(6)(ii) |
| The date to keep purchases free of interest, or that there is none | `due_day`; `NO_GRACE`; nothing when `S` is 0 or the standard rate is 0 | 1026.7(b)(8) |
| The amount for it | §7, beside a date only | |
| The kind of the offer | *promotional* or *deferred* | comment 7(b)-1 |
| The rate of a promotional offer | `OFFER.rate` | 1026.7(b)(4) |
| Offer balance, purchases, and what was paid on it | OFFER_STATEMENT | 1026.7(b)(5), comment 7(b)-1.ii |
| Promotional: its sum. Deferred: the interest accrued and not charged, under a name of its own | D1 of `accrued_sum`; 0 on the statement that ends the offer | comments 7(b)-1.ii, -1.iii |
| Promotional: its interest. Deferred: the accrued interest charged | `i2`; `i3` | 1026.7(b)(6)(ii) |
| Promotional: the due day, as the date by which paying the *whole* balance avoids the offer's interest, while it has grace, something is owed on it and its rate is above 0. Deferred: on the last two statements before the end with something owed, that anything left on the last day brings the accrued interest, and that it enters the next minimum in full | | |
| The last day of the offer | `end_day` | 1026.7(b)(14) |

The last two statements before the end are those answered in the last two cycles. They name the **whole** statement as the amount that keeps purchases free, and the offer balance as what has to be gone by the last day.

**What is not shown.** Comment 7(b)-1.ii has the balance on which interest is computed contain the deferred balance in the cycle in which its interest is charged. The statement that ends an offer shows the accrued interest that is charged (S7 of T17), and not that balance.

## 9. Invariants

The invariants of version 15 hold with `OFFERS = 1`, some in another form:

| Id | With an offer |
|---|---|
| V2, V3, V19 | the interest of a statement is `i1 + i2 + i3`, read from the pair of slots |
| V13 | leaves out the bytes that §4.4 claims, and has the reserved bytes of the two new slot kinds |
| V18 | also a written OFFER_STATEMENT never changes |
| VI1, VI6 | of the standard sum and mark; the same for those of the offer |
| V8, VP2, VP8 | with bit 4 of `flags` taken as 0 |
| VI2 | of the bits of both marks alone. VI3 is not asked: what it says is in VA4, for an account with nothing standard on its statement can be past due and keep the grace of its standard balance |
| VI5, VY9 | VA5 takes their place for an account whose offer runs or has ended |
| VY7 | with the interest of both balances |

Seven are new. `st(c)` and `os(c)` are the pair of statement slots of cycle `c`.

| Id | Read from | Invariant |
|---|---|---|
| VA1 | one table | **The division is in order**, for every cut cycle and the running one (§9.1) |
| VA2 | one table; the ingress for the rest | *Membership.* The bit of an approval is set only where something is posted and, without the flag `NO_APPROVAL`, only where its request lies in the window and reaches the least amount. With that flag the clearing decided, and a request that came later says nothing (T15). The offer purchases of the statements and of the cycle add up to what is posted under the bit, or to less once the offer has ended. The bit never changes. With the ingress: every bit is right |
| VA3 | one table | *The offer's own account.* `os(c − 1).offer_balance + offer_purchases + i2 − offer_paid` is what is left: `os(c).offer_balance`, and 0 or more where the offer ended, with 0 in the slot. No offer balance and no purchase stands where no offer runs |
| VA4 | one table | *Marks.* `PAST_DUE` or `past_due`, the mark of the standard balance and that of the offer all follow from **one** amount, what was credited by the due day: there is an amount between 0 and the payments of the cycle that is short of the minimum exactly if the first is set, leaves something of `S` exactly if the second is, and something of `O` exactly if the third is. Before the due day none is set. At the barrier right after it the amount is `cycle_payments` |
| VA5 | table and ingress | *The recount.* Both sums of daily balances, `accrued_sum`, both balances and `offer_paid`, for every cut statement and the running cycle (§9.2) |
| VA6 | one table | *Accrued interest.* `accrued_sum` never falls while the offer runs, and is charged on the statement of `end_day` alone, in full, exactly if something was left |
| VA7 | one table; the ingress for the start | *State.* The terms are in range; `state`, the three days and the closed days agree; every byte of a slot without an offer is 0; an OFFER_STATEMENT is written exactly for the closing days of §4.4 |

### 9.1 VA1: money on the wrong balance

A cent moved from one balance to the other changes no total. V2, V3 and V19 read sums and cannot see it. VA1 reads the pair. For a cycle let `S`, `O` and `m` be those of the statement before, `P` its payments, and `q` what the offer has got: `offer_paid`, or in the running cycle `O + offer_purchases − offer_balance`. VA1 asks:

- (a) `q >= min(P, m, O)` and `P − q >= min(P, m) − min(P, m, O)`: each part has its share of the minimum;
- (b) ordinary order: `q > min(P, m, O)` only if `P − q = S`. Last two cycles: `P − q` is above its share of the minimum only if `q = O`;
- (c) when `P <= S + O` and the cycle did not begin with a credit, `q <= O` and `P − q <= S`: no new debit is covered before the statement is. Otherwise both parts are covered, and `O <= q <= O + (P − S − O) +` the credit;
- (d) the offer balance is 0 or more, and the standard balance is 0 or more while the offer balance is above 0.

**While `P <= S + O` exactly one `q` satisfies this.** The rule of §6.3 does. Suppose two did, `q < q'`. In the ordinary order `q'` is above the offer's share of the minimum, so `P − q' = S` by (b), and then `P − q > S` against (c). In the last two cycles `P − q > P − q'`, which is at least the standard part's share, so `q = O` by (b), and then `q' > O` against (c). So one cent on the wrong balance is seen at the next barrier, from one table, whichever way it was moved.

**With refunds** the parts are `S'`, `O'` and `m'`, and `q` is read without what the refunds took off the offer part. One table decides it where no refund of the cycle has a new part, none was taken back, and payments and refunds together do not exceed the statement. For every other cycle with a refund VA5 decides.

**With a dispute or a payment that came back** no line says what the two balances are (§12), and a checker names the invariants of such an account as skipped.

When `P` is more, both parts are covered, and what is open is which *new* debits the surplus went to. That depends on the order of events, which no slot keeps. VA5 sees it.

### 9.2 VA5: the recount

The recount reads the records and keeps a list of debits: every posted part with its posting day, late fees and interest, each marked as standard or offer by its own judgement of the request or the clearing. It puts each payment on this list cent by cent in the words of 1026.53, and never looks at a balance of the table. From the list it takes the balance of every day, both sums, `accrued_sum` and what was paid on the offer. It takes refunds and take-backs by §6.10. It needs no well-formed stream. There is no tolerance.

An oracle must do the same for itself: the division from its own list, membership from the messages and not from the bit, both sums from its own days. One that reads the offer balance of the table it judges agrees with every error.

### 9.3 A restart in the middle of a cycle

What a restart must bring back and nothing else in the table gives again: `offer_balance`, because where a surplus went depends on the order of events; `offer_interest_sum`, `accrued_sum` and `grace`, because no slot keeps the day of every part; `offer_purchases`, because the amounts of the cycle are not kept for each approval. All are in the OFFER slot (T27, T28). `accrued_sum` lives longest: up to 48 cycles, on no bill, and a program that loses it at a restart leaves every balance right until the last day. The division itself needs no memory: it follows from `S`, `O`, `m` and `P`.

## 10. What No Check Can See

- **Where a surplus or a credit went, from tables alone.** When a cycle's payments exceed the statement, or the cycle began with a credit, and new debits of both balances stand, VA1 leaves a range (T9, T35, T36). The ingress decides it (VA5).
- **A cent that lies on the wrong balance only inside a step, from tables alone.** While the step adds a day it can be wrong and be right again before the barrier. Then every balance is right at every barrier, and a sum is wrong by one cent-day for each day. The ingress shows it (VA5).
- **Whether a purchase without a confirmed approval belongs.** Its slot keeps the sum and the last second of its clearings, not the first part. The ingress decides it (VA2).
- **An approval first posted before the offer was taken in, with a request time that lies ahead.** Its bit is 0, and its slot looks as if it should be 1. The one-table part of VA2 does not report it.
- **Whether the window began in the right cycle.** No slot keeps the step that took the offer in.
- **What of an approval was posted before and after the end of its offer,** where it was posted on both sides. The sum of the offer's purchases is then below what is posted under the bit, by an amount that only the ingress knows.
- **Whether the turn should have begun a cycle earlier.** The due day of a statement cut late can lie after `end_day`. Comment 53(b)-2 does not count such a cycle, and nobody can know it when the turn begins (§14.1).
- **Whether the cardholder was told.** No record says that an offer's terms or a statement's warning were read.
- **What stands on a statement shown as text.** The interest-free amount, the warning and the year's total are in no slot.

Some wrong programs pass every invariant with every barrier judged in a run that is not stopped. Among them, by the misreadings that were planted in a model of these rules:

| Wrong program | What finds it |
|---|---|
| The accrued sum is kept beside the table | A restart before the last day: T28, stopped; `T17-aimed` of the proof leaf |
| The offer's grace is kept beside the table | A restart in a charged cycle: T27, stopped |
| The text names the whole statement as the interest-free amount | The statement as text: T33 |
| The text warns on the last statement alone | The statement as text: T33 |
| The text gives the last notice though nothing is left | The statement as text: T33 |
| The text leaves the offer out of the year's total | The statement as text: T33 |
| The text counts the interest of a year by the day of the cut | The statement as text: T33 |

## 11. Well-Formed Streams

A stream at version 16 with `OFFERS = 1` is well formed when it has the properties of a stream of version 15 (`../world/world-design.md` §23.4), and each account has at most one offer, sent in range, after its opening, at a rate below its own. An account with an offer has in it no dispute and no payment that comes back (§12). In such a stream every step closes one day at most, so `u` and `v` are 0 wherever they are read, no cut is late, and the departures of §14.1 that need a missing TICK cannot arise.

## 12. How the Area Meets the Others

| Area | Meeting point |
|---|---|
| Late fee | One minimum, one test, one fee, whatever the division. The fee joins the standard balance. Its cap, the minimum that was missed, contains the interest of both balances and the accrued interest |
| Payments out of turn | A payment counts when it is credited, by its amount. The division needs the sum alone (T7). One that is credited after the cut is divided by the new statement |
| Life of an approval | An expired hold whose clearing comes late belongs by its request (T16). Expiry moves no money between balances |
| Reversal and parts | All parts go where the approval belongs. A reversal changes no membership |
| Request limit | Nothing. An offer changes neither the credit limit nor an authorization; interest of both balances lowers open-to-buy |
| Interest | Its rules hold for each balance with that balance's operands |
| Estimates and extending requests | The first approval of a purchase decides for all its parts, by what it has asked for when something is first posted |
| An issuer that is silent | An approval by the network decides like the issuer's once its report is there |
| Merchant refunds, and their take-backs | §6.10 |
| A payout of a credit balance | Nothing: a credit exists only while the offer balance is 0 |
| Payments with a place of their own | `held` and the figures of HISTORY speak of the whole account. The division needs the sum of the cycle's payments alone |
| A change of version inside a run | None, in either direction. `--apply-rules` with any version on a stream at version 16, and `--apply-rules 16` on a stream of another version, refuse the start (`SWITCH-037`). A manifest names the version in `rules_version` and `OFFERS` in `offers_per_account` |

**A dispute beside an offer, and a payment that comes back beside one.** The principles are there: a credit for a billing error gives back the interest that was charged on it, at the rate at which it was charged, and the division can go around a disputed amount (comment 53-3); a payment that came back has repaid nothing (`payments-design.md` §6). The lines are not. Both need the balances of days that are past, and the HISTORY slots keep those of the whole account. No line of version 16 says what such an account owes on which balance, the two models stop there, and a checker names what it cannot judge (`OFFER-134`). What the lines will need:

- **Disputes.** The disputed amount for each balance, so that the division can go around it and each full-balance test can leave it out; and the days of each balance, so that what is given back is given back at its own rate.
- **Payments that come back.** What a return puts back on each balance is the difference between the division with it and without it, in the cycle of its credit. *Not to be assumed:* that an account has one balance to which the amount is added; that it has one mark of grace; that a payment which completed an offer by its last day is beyond recall. `payments-design.md` §14 has the reading for an accrued interest that the return makes due; the last OFFER_STATEMENT keeps `accrued_sum` for it.

**What areas that are not built will need.** Nothing of it is written here.

- **A complete statement.** The deferred-interest balance and its accrued interest under names of their own, the last day on the front page, and the figures of §8 in the layout of 1026.7(b)(13).
- **An account that changes.** No rate change by notice exists, so no protected balance does. An account whose rate changes for new purchases needs a second balance without a window and without an end. The two slot kinds can hold it, and then an offer and an old balance exclude each other. The division counts on the offer's rate being the lower one, and the accrued interest on one standard rate for its whole time.

## 13. House Rules

| Id | Rule | Value |
|---|---|---|
| HR-A1 | Offers of an account | one in a run, by a record of the issuer; the first received counts |
| HR-A2 | Purchases it covers | of at least the least amount, by the day and amount of the request |
| HR-A3 | Without a confirmed approval | by the clearing as it stands in the step that first posts |
| HR-A4 | Window | 1 to 12 whole cycles, from the cycle after the offer is taken in |
| HR-A5 | Length | to a closing day 6 to 36 cycles after the window; it runs to its end even when the account is far past due |
| HR-A6 | Minimum payment | to the lower rate first |
| HR-A7 | Balances and rates that order the excess | those of the last statement |
| HR-A8 | Surplus | on the debits that are there, the dearer first; it stays |
| HR-A9 | Grace | for each balance by its part of the statement and the division |
| HR-A10 | Interest of the offer | joins the offer balance; a late fee joins the standard balance |
| HR-A11 | One cent left of deferred interest | charges the accrued interest of the whole time |
| HR-A12 | Accrued interest in the minimum | in full |
| HR-A13 | What is left at the end | takes the grace of the standard balance |
| HR-A14 | Rounding | each balance truncated by itself |
| HR-A15 | A refund | goes to the balance of its purchase, its old part on the statement and its new part on the cycle; one that names no purchase to the standard balance |
| HR-A16 | Interest accrued on goods that went back | stays |

## 14. Sources

Regulation Z was read at the eCFR's versioner service in the issue of 2026-12-22 (`../card-year-design.md` §8.2), section and official interpretations.

| Used for | Source | Grade |
|---|---|---|
| The order of payments, the last two cycles | 1026.53 with all comments | opened and verified |
| Limits when grace is lost; conditions of grace | 1026.54 with all comments | opened and verified |
| Temporary rates; the first year; protected balances | 1026.55(a), (b)(1), (b)(3), (c); comments 55(b)-1 to -5, 55(b)(1)-1 to -4, 55(c)(1)-1 to -3 | opened and verified |
| The minimum and the cap of the fee | 1026.52(b)(2)(i)(A) | opened and verified |
| What a statement shows of a deferred-interest balance | 1026.7(b)(4) to (6), (8), (14); comments 7(b)-1.i to -1.iv, 7(b)(4)-1 to -5, 7(b)(8)-1 to -3 | opened and verified |
| "Deferred interest", and that it is waived only by payment in full | 1026.16(h)(2) with its comments | opened and verified |
| No notice at the end of an offer whose end was disclosed | 1026.9(c)(2)(v)(B) | opened and verified |
| That purchases can lose grace while a promotional balance is carried | CFPB Bulletin 2014-02 | opened and verified |
| That deferred-interest offers generally leave the grace of other purchases alone, and some issuers do for other offers | CFPB, *The Consumer Credit Card Market*, 2017 | opened, the passages on grace and deferred interest |
| That the minimum goes to the lower rate first | agreements of five issuers, 2016 to 2019, in the CFPB's public collection | read for the decision, not again for this text; none is recent |

### 14.1 Where the card year departs from a source

| The source | What the card year does | Whom it disfavours |
|---|---|---|
| 1026.53(b)(1)(i): what is received in the last two cycles goes to the deferred-interest balance first | Where no TICK stands between the end of the third-last cycle and a payment on the first day of the last two, the step credits the payment before it closes the older cycle, and the older order holds: with 20,000 and 50,000 on the statement, 22,500 go 20,000 to the standard part instead of all to the offer (T30) | the cardholder. Never in a well-formed stream |
| Comment 53(b)-2: a cycle does not count as one of the two when its payment is due after the period ends | A statement cut some days late can be due after `end_day`; the turn still began two closings before the end, a cycle later than the comment would have it | the cardholder. Never in a well-formed stream |
| 1026.53(b)(1)(i), read by the balances of the day of crediting | A purchase of the offer that posts in the last two cycles is on no statement, and a payment reaches it only as surplus: in T23 10,000 of 40,000 go to the standard part while 8,000 of the offer are left. By the method of the last statement (comment 53-2) this is allowed. It can cost the accrued interest, also with a TICK at every midnight. At 24.00%, with 35,000 of the offer and 20,000 beside it on the statement of 1 July, 15,000 of the offer posting on 14 July and 50,000 paid on 20 July, 15,000 are left on the last day and 6,266 are charged; by the balances of the day of crediting it would be 0 | the cardholder; within the regulation, if comment 53-2 reaches such a purchase (§17) |
| Comment 55(b)-4: a transaction with an estimated hold is dated by the day the actual amount arrives | The day of the request counts. A purchase requested on the evening before the window whose amount arrives in it gets no offer | the cardholder at the window's start; at its end the rule is kinder |
| 1026.55(b)(1)(i): the length and the later rate are disclosed before | The record stands for the disclosure; no text is produced | |
| CFPB Bulletin 2014-02 describes grace lost by carrying a promotional balance | Each balance is tested by itself | nobody |

## 15. Decisions & Alternatives

What was decided about the area as a whole is in `../decisions/second-rate.md`.

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Where the offer's sums live** | A slot of the account and one of each statement, behind all others | Free bytes of LEDGER and STATEMENT | STATEMENT has none, LEDGER eight. A run without offers pays nothing |
| **The standard balance** | The difference of two fields | A field of its own | Every sum that reads `posted_balance` keeps its meaning, and there is no third number to disagree |
| **Days in the OFFER slot** | Epoch days, like `closing_day` | Days since the start of the run | They are compared with statements. They fit in 16 bits |
| **`offer_paid` on the statement** | Kept, although it follows from the other fields and the interest | Left out | It is shown on the statement, and VA1 reads it for a cycle that ended the offer, where the balance left is not in the slot |
| **Whether accrued interest was charged** | Derived | A flag | A flag that can disagree with the amounts is one more thing to check |
| **A day on which one balance is below 0** | It counts against the other | Each has its own floor at 0 | On days that a late step closes, the payment has already gone to a purchase that is not owed yet. With two floors the account would accrue interest on days on which it owes nothing (T25) |
| **A credit used by new debits in the last two cycles** | The offer's first | The dearer first, as before them | A credit is money of the cardholder that was not used, and the regulation wants such money on the deferred balance there. The order decides whether the accrued interest is owed (T36) |
| **The first OFFER_STATEMENT** | On the first statement cut after the offer is taken in | On the first whose cycle lies in the window | A step after midnight can post a purchase of `first_day` before it cuts the statement of the day before; that statement contains it, and its offer part must be told |
| **State of a refused offer** | Kept, and the account can have no other | A later offer gets another chance | One record decides; whether a second one counts would depend on when the first was judged |
| **VA4 as one amount** | One amount explains all three marks | Three invariants of the form of V20 | Each mark alone can be explained by a later payment. Together they cannot: a table that says the minimum was missed and the whole statement was covered is wrong |
| **A refund beside an offer** | The parts of the statement are lowered and the cycle's payments divided anew | The refund is divided like a payment | The goods of one balance went back. Divided like a payment, 60,000 for the purchase of the offer would pay the dearer debts first and leave the offer standing |
| **A take-back in the same cycle** | The statement's parts come back, the rest is a new debit | All of it a new debit | The take-back restores what the refund changed; a statement whose refund is undone in time is owed as it was cut |
| **Files** | A design, a specs and an examples file of its own | Sections in those of version 8 | The version reads as one piece |

## 16. Requirement Lines

The lines are in `second-rate-specs.md`; the numbers stand for `NC-GYM-CARD-RULES-OFFER-…`.

| Section | Lines |
|---|---|
| §1 | 001 to 007 |
| §4.2 | 008 to 011 |
| §4.3 | 012 to 026 |
| §4.4 | 027 to 031, 033 |
| §6 | 083 |
| §6.1 | 034 to 039 |
| §6.2 | 040 to 044 |
| §6.3 | 045 to 049 |
| §6.4 | 050 to 053 |
| §6.5 | 054 to 060, 125, 130 |
| §6.6 | 061 to 065, 126, 129 |
| §6.7 | 066 to 075 |
| §6.8 | 076 to 081 |
| §6.9 | 082 |
| §6.10 | 122 to 129, 131, 133 |
| §7 | 084 to 091 |
| §8 | 084 to 091, 121 |
| §9 | 093 to 120, 132, 134 to 136 |
| §9.1 | 100 to 116, 132 |
| §9.3 | 092 |

Lines of the other files that are bounded to runs without offers, or to an account without a running one, because of this version: `INTEREST-029` to `INTEREST-031`, `INTEREST-041` to `INTEREST-043`, `INTEREST-052`, `INTEREST-060` to `INTEREST-062`, `INTEREST-078`, `LIFE-099`, `LIFE-197`, `DISP-097`, `DISP-098`, `DISP-121`, `PAY-008`, `PAY-055`, `PAY-056`, `PAY-081`, `PAY-082`, `PAY-086`, `PAY-087`, `PAY-090`, `PAY-100`, `PAY-180`, `STANDIN-164`, `STANDIN-169` and `STANDIN-179`. `PAY-098` and `PAY-177` name the recount with an offer. `WIRE-013` and `WIRE-124` name the version, and `WIRE-072`, `WIRE-078` and `LIFE-048` give the last APPROVAL slot by its number. `SETTLE-042`, `SETTLE-044`, `LIFE-079`, `LIFE-152` and `STANDIN-116` leave bit 4 of `APPROVAL.flags` aside. `LIFE-162`, `STANDIN-138`, `ENTRY-039` and `PAY-047` name the new bytes.

## 17. Open Questions

1. Whether an account far past due loses its offer (1026.55(b)(4) allows it).
2. Whether a cardholder can direct a payment to the deferred-interest balance; an issuer need not accept it (comment 53(b)-3).
3. Whether three or more balances are wanted, which would need an order by rate.
4. Whether comment 53-2 reaches an offer purchase that posts in the last two cycles (§14.1). The comment does not speak of one. If it does not reach it, such a payment has to be divided by the balances of the day of crediting.
5. What a dispute, and a payment that comes back, do to an account with an offer (§12).
6. Whether the interest that a deferred purchase has accrued is given back when its goods are (§6.10). Regulation Z is silent. 60,000 for 151 days at 24.00% have accrued 5,957 when they are refunded in full; the lines leave the sum, and one cent of another purchase left on the last day charges it. The other reading takes the refunded amount times the days from posting to refund off `accrued_sum`, never below 0.
7. Whether the amount that an estimate has when it is asked for, or the one that it has come to, is held against the least amount. The lines read the field of the approval when something is first posted: an estimate of 5,000 that 8,000 extend belongs to an offer from 10,000 on, and one of 30,000 that expired with nothing held, whose field is 0, does not.
8. Whether a surplus that a refund leaves goes back where it came from when the refund is taken back. Slots do not say where it went. An unnamed refund of 100 whose surplus paid 100 of a new purchase of the offer is put back on the standard balance.
9. Whether a refund above what its purchase posted belongs to that purchase's balance in full. The lines say so.
