---
parent: rules
prefix: NC-GYM-CARD-RULES-PAYOUT
---

# rules — Payout of a Credit Balance and Take-Back of a Refund (rules version 14)

Parent: `rules-design.md`, which this document extends and whose terms it uses
Stands on: `refunds-design.md` (rules version 9, merchant refunds), `disputes-design.md` (rules version 11), `approval-kinds-design.md` (rules version 13) and what those stand on
Specs: `credit-balance-specs.md` (`NC-GYM-CARD-RULES-PAYOUT`)
Examples: `credit-balance-examples.md`
Decision: `../decisions/credit-balance.md`

## 1. Context

An account is in credit when the cardholder paid more than was owed, or got money back for a purchase that was already paid. Up to version 13 such a credit stands until purchases use it up. Version 14 adds two things to version 13:

- **A payout.** The issuer pays the credit to the cardholder, on request (12 CFR 1026.11(a)(2)) or when it has stood on six statements in a row (1026.11(a)(3), HR-C4).
- **A take-back.** A merchant that sent a refund by mistake can withdraw it until the day after it was credited (HR-C9).

They stand in one version because they meet. A refund that was paid out and is then taken back leaves a debt that nobody may ever pay. §9 lists every such way that was found, and says which rule closes it or that it is open.

Version 14 adds two record kinds, one slot kind, two run parameters, bytes on the REFUND slot, a use of DISPUTE `36..40` (§14.1) and twelve invariants. It adds no response code, no reason code, no approval state, and nothing on WORLD, AUTH, LEDGER, STATEMENT or APPROVAL. "Version 14" as a mark means every run with `R >= 14`, as `rules-design.md` §1 says for the other versions.

**Beside version 13.** The table is longer. In a stream with no request and no take-back, in which no account is in credit on `PAYOUT_CYCLES` statements in a row and no record is addressed to a slot behind the disputes, every slot of version 13 has the same bytes at every barrier, and the outputs are the same (example CX4). With `PAYOUT_CYCLES = 0` the condition on statements falls away.

**A version for a whole run.** The new slots change `slot_count`, so no image of another version fits a table of version 14, and a program refuses to apply another version to its stream (`NC-GYM-CARD-RULES-SWITCH-037`, example CX5).

## 2. Terms

| Term | Meaning |
|---|---|
| In credit, credit | `posted_balance` is below 0; that amount without its sign |
| Payout | Money that the issuer sends the cardholder because the account is in credit. The regulation calls it a refund; here it never is |
| Asked payout | A payout on a cardholder's request |
| Aged payout | A payout that nobody asked for, made at a cycle close because the credit has stood long enough |
| Request | One `PAYOUT_REQUEST` record. It *waits* from the step that ends its window to the step that ends it |
| Take-back | One `REFUND_TAKE_BACK` record: the merchant's side withdraws a refund. Not a reversal, which concerns an approval |
| Room | Credit limit less posted balance less open holds, at a point of a settlement step. `open_to_buy` is the room at the end of the step |
| Day received | Of a request, a refund or a take-back: the day in which its window ends, `(S − 1) / DAY_NS`. The stamp of the record is kept and decides nothing |
| Pay day | Of a request: its day received plus `PAYOUT_DAYS` |

*Left*, *required*, *old part* and *new part* are those of `refunds-design.md` §2.

## 3. Run Parameters and Table

| Parameter | Range | Default | Meaning |
|---|---|---|---|
| `PAYOUT_DAYS` | `0 ..= 6` | 5 | days from a request to its payout |
| `PAYOUT_CYCLES` | 0, or `2 ..= 255` | 6 | statements in a row in credit that bring an aged payout; 0: there are none |

Where `R` is 13 or lower neither is read. The defaults are HR-C1 and HR-C4. A manifest of version 14 always states both.

**Places.** Each account has `Y = 1 + Y_asked + Y_aged` PAYOUT slots behind all DISPUTE slots:

| Place | Number | Holds |
|---|---|---|
| request place | 1 | the one request that may wait |
| asked places | `ceil(DAYS / (PAYOUT_DAYS + 1))` | the asked payout of the closed day `d` in place `floor((d − START_DAY) / (PAYOUT_DAYS + 1))` |
| aged places | `ceil(C / PAYOUT_CYCLES)`, or 0 | the aged payout at the close of cycle `c` in place `floor(c / PAYOUT_CYCLES)` |

`slot_count = 1 + A × (2 + C + N + F + D + Y)`. No slot of the versions before moves.

**Places cannot run out.** A request received on day `r` ends on `r + PAYOUT_DAYS` at the earliest, and the next can be received one day after that at the earliest. So two asked payouts of an account are at least `PAYOUT_DAYS + 1` days apart and never share a place. After an aged payout the statement shows 0, so the next needs `PAYOUT_CYCLES` more closes (example CB65). An account needs no more places than it has, whatever is sent to it, and no payout is dropped for want of one. Should a table that no stream produces have a payout in the place already, none is made: the request goes on waiting and VC4 reports it.

For a year of 366 days and 12 statements with the defaults that is `1 + 61 + 2 = 64` slots, 4,096 bytes for each account in each image. Beside 1,024 approvals, 66 refunds and 8 disputes the table grows by about 6%.

## 4. The Records

| `category_code` | Kind | Addressed to | `primary_value` |
|---|---|---|---|
| 14 | `PAYOUT_REQUEST` (version 14) | the request place of the account | 1. It says nothing; a data record cannot carry 0 |
| 15 | `REFUND_TAKE_BACK` (version 14) | the REFUND slot of the refund | the whole amount of the refund |

| Payload off | Type | `PAYOUT_REQUEST` | `REFUND_TAKE_BACK` |
|---|---|---|---|
| 0 | u32 | `account_slot` | `account_slot` |
| 4 | u8 | zero | `reason`: 1 wrong data, 2 duplicate, 3 transposition |
| 5 | 59 × u8 | zero | zero |

A record that is addressed to a slot of another kind or another account, a request with another amount than 1, and one with a byte that should be 0 are dead-lettered with reason 11 and `dlq_op_index = 0` (example CX2). Everything else about them is judged by the settlement step, and leaves a trace in a slot. That holds for a reason that is not known and for a take-back without its refund too: the merchant's side then sees a refusal, not a lost message.

**A request has no destination and no amount.** The money goes to the cardholder as the issuer knows them, and all of the credit is asked for. So a forged request can send money nowhere else. It can have a payout made that nobody wanted, which the issuer may do at any time anyway (comment 11(a)-1).

## 5. The Slots

### 5.1 PAYOUT, the request place

| Off | Type | Field | By | Meaning |
|---|---|---|---|---|
| 0 | u8 | `legs` | I, S | bit 0: a request is there. Cleared when it ends |
| 4 | u32 | `request_s` | I, S | stored second of the record; cleared with it |
| 48 | u8 | `state` | S | 1 `WAITING`, set by the step that ends the window |
| 52 | u32 | `received_day` | S | set with `state` |
| 56 | u32 | `ended` | S | how many requests have ended, paid or not |

`received_day` has to be stored, because only the step that ends the window knows it. `ended` is all that is left of a request that ended with nothing to pay.

### 5.2 PAYOUT, an asked or aged place

| Off | Type | Field | By | Meaning |
|---|---|---|---|---|
| 48 | u8 | `state` | S | 1 `PAID` |
| 49 | u8 | `marks` | S | bit 0 `HELD_BACK`: a part of the credit stays for open purchases |
| 50 | u8 | `cycle` | S | the cycle that was open: the index of the statement it stands on |
| 52 | u32 | `day` | S | the closed day for which it was made |
| 56 | u64 | `amount` | S | a credit can be larger than four bytes hold (example CB50) |

All are written once, by the step that pays. Every byte not named in the two tables is zero.

### 5.3 REFUND

| Off | Type | Field | By | In version 14 |
|---|---|---|---|---|
| 0 | u8 | `legs` | I, S | bit 1: a take-back waits or was accepted. A refusal clears it |
| 1 | u8 | `reason` | I | as on the take-back |
| 20 | u32 | `take_back_s` | I | stored second of the take-back |
| 24 | u32 | `take_back_amount` | I | |
| 32 | u32 | `raised` | S | by how much its credit raised `refunded` of an open dispute (§14.1) |
| 36 | u32 | `stays` | S | what stays of a refund that was taken back (§14.1) |
| 48 | u8 | `state` | S | 2 `TAKEN_BACK` |
| 49 | u8 | `marks` | S | bit 3 `TAKE_BACK_REFUSED`, bit 4 `PAID_SINCE` |
| 51 | u8 | `taken_back_cycle` | S | the cycle that was open |
| 60 | u32 | `taken_back_day` | S | its day received |

The two marks can be set after the credit, unlike those of version 9. Bytes 28 to 31 are the `debit` of version 11, 2 to 3 and 40 to 47 stay free. A slot can hold a refused take-back before its refund has come (example CB32).

## 6. Intake

- A request whose place has bit 0 of `legs` clear sets it and `request_s`. While it is set, another request changes nothing, before or after a restart (HR-C3).
- A take-back whose slot has bit 1 of `legs` clear sets it, the reason, the stamp and the amount, over those of an earlier one that was refused. While the bit is set, another one changes nothing: the first is judged, and an accepted one is the last word (HR-C11, examples CB30, CB34).

Both are dropped: neither has an egress. Neither moves money, frees credit or uses a place of a request limit before the next step.

## 7. Settlement

### 7.1 The order

For each account: window close, approvals, payments, a request that becomes `WAITING`, waiting refunds in ascending number, **waiting take-backs in ascending number**, claims and verdicts of disputes. Then for each closed day: the day's addition of interest, the due tests, the disputes that lapse, **the asked payout**, and the cycle close with the interest of the cycle and **the aged payout before the statement is written**. Then open-to-buy.

So a purchase, a payment, a take-back or the credit of a dispute that settles in the step that pays counts first (examples CB8, CB24, CD1). A step reads the room where a rule asks for it from limit, balance and holds as they then stand.

### 7.2 A take-back

It is accepted when all of these hold:

1. the refund is credited, at the latest by this step;
2. the amount is that of the refund;
3. the reason is 1, 2 or 3;
4. its day received is the refund's `credited_day` or the day after;
5. `PAID_SINCE` is clear: no payout has been made from the account since the credit;
6. the room is at 0 or above afterwards.

Then the balance rises by what the refund has taken off it, which is the amount less the `debit` of a dispute, and less what was found wrong meanwhile and only the refund has returned (§14.1), and `state`, `taken_back_cycle` and `taken_back_day` are set. Otherwise it is refused as a whole: `TAKE_BACK_REFUSED` is set, bit 1 of `legs` is cleared so that a corrected one can come, and no money moves. What the refused record said stays readable.

Conditions 2 to 4 are the manual's, narrowed (2.11.1, 2.13, HR-C9, §12.1). The card year's issuer agrees exactly when 1 to 6 hold (HR-C8). Conditions 5 and 6 can refuse a take-back in time and in order. The merchant's side then bears its mistake and settles it outside the network.

| Case | Result | Example |
|---|---|---|
| stamped before midnight, settled before midnight, one day after the credit | accepted | CB19 |
| the same record behind the TICK of midnight | refused, one day late | CB20 |
| a stamp of January on a record of February | refused | CB21 |
| one cent wrong, then corrected | refused, then accepted | CB29 |
| a wrong amount, a payout, then the right one | refused twice: a refusal does not shield the refund from the mark of a payout | CB71 |
| a window before its refund | refused; the refund is credited whenever it comes | CB32 |
| in one window with its refund, in either order | credited and taken back in one step | CB33 |
| on the other side of a cycle close | each stands on the statement of its own cycle | CB35 |

A take-back is a debit and no purchase: `cycle_purchases`, its count and `cycle_payments` stay, and no approval is touched.

### 7.3 What it gives back to which charge

A refund gives back the oldest money first (`refunds-design.md` §7.3). A take-back undoes that for the refunds that come **later**: the sums `T` and `T_new` count refunds in state 1 alone, so what the withdrawn one had used of its purchase is open again.

An order of 30,000 in two parcels, 12,000 charged before the statement date and 18,000 after it (example CB38):

| | Refund | Old part | New part |
|---|---|---|---|
| 10 January | 12,000, taken back on the 11th | 12,000: the parcel on the statement | 0 |
| 15 January | 12,000 | 12,000: the same parcel, open again | 0 |
| 16 January | 18,000 | 0 | 18,000: the second parcel |

**Refunds credited before it keep their parts** (HR-C13). Two refunds of 40,000 for one new purchase of 40,000: the first is new, the second old and `OVER_REFUNDED`. When the first is taken back the second stays old and goes on lowering the statement before it, in the cardholder's favour (example CB39). To split it again would change a due test that may have been made.

### 7.4 The due test

**A taken-back refund goes on counting in the minimum that is required** (HR-C10), and not always in the balance that keeps grace (§14.1). Its old part lowered what is left of the last statement, and stays off it.

A statement of 10,000 with a minimum of 2,500, due on 24 January; a refund of 8,000 leaves 2,000:

| Paid | Refund and take-back | Required | Result | Example |
|---|---|---|---|---|
| 2,000 | 22 and 23 January | 2,000 | passed; 8,000 are owed and stand on the next statement | CB36 |
| 1,999 | the same | 2,000 | failed, a fee of 2,000 | CB37 |
| nothing, 60,000 on the statement, all of it refunded | 24 and 25 January | 0 | passed; the debt stays | CB40 |

So the required amount of a statement can only fall after its cut, and whoever has once paid it is safe. An account that is charged a fee still owes more than 0 before it: the required amount is at most what the argument of `refunds-design.md` gives, and a take-back only adds to the debt.

### 7.5 An asked payout

A request received on day `r` ends on the first closed day `d` with `d >= r + PAYOUT_DAYS`. In an ordinary stream that is the pay day itself. It is a later one when the pay day lies before the range, which `PAYOUT_DAYS` 0 allows for a request in the window before the first TICK (example CB56).

    paid = max(0, min(credit, room))                (HR-C2)

From version 15 on the room is less by held money, and from version 17 on by what the network has approved in the open block (§14.1).

- **The credit is that of this step**, not that of the request (comment 11(a)-2, examples CB5 to CB9).
- **Open purchases are set against the unused credit limit first**, and only what goes beyond it is kept back. Put another way: the balance rises to 0, or to the limit less the holds when that is below 0.
- `HELD_BACK` says that a part stayed. The rest is in credit still, and can be asked for again (example CB12).
- The request ends in any case. When nothing is in credit, when the room is 0 or less, or when the account is not open (HR-C7), no place is written and only `ended` rises (examples CB6, CB15, CB48). One cent is paid like any other amount (HR-C6, example CB49).
- A hold keeps back what it takes from the room, whatever its size (example CB72).

| Limit 100,000; credit, holds on the pay day | Paid | Owed once the holds are charged | Example |
|---|---|---|---|
| 5,000,000; 5,000,000 | 100,000 | 100,000 | CB10 |
| 50,000; 20,000 | 50,000 | 20,000 | CB11 |
| 50,000; 100,000 | 50,000 | 100,000 | CB13 |
| 50,000; 100,001 | 49,999 | 100,000 | CB14 |
| 50,000; 140,000 | 10,000 | 100,000 | CB12 |
| 50,000; 150,000 | nothing | 100,000 | CB15 |

**Is it in time?** The regulation counts seven business days from receipt (1026.11(a)(2), 1026.2(a)(6)). They hold at least seven calendar days, whatever the holidays. The step that closes day `r + PAYOUT_DAYS` stands at 00:00 of the day after, so with a value of 6 the decision falls at the end of the sixth calendar day. It is in time for every calendar, as long as a TICK comes. **Three cases differ against the cardholder:**

1. *A credit that arises after the pay day and before the seventh business day.* Comment 11(a)-2 takes the amount at the time the refund has to be made. A request of Monday, 3 January 2028 is paid for 8 January. The seventh weekday after it is 12 January. A refund of 5,000 credited on 10 January is a credit on that day and is not paid; the cardholder has to ask again (example CB44).
2. *Missing TICKs* before the pay day make the payout late (example CB46), and before the day received they make that day itself later than the arrival.
3. *Open purchases beyond the limit*, as above.

### 7.6 An aged payout

At the close of cycle `c` the whole credit is paid when the account is open, in credit, and was in credit on each of the `PAYOUT_CYCLES − 1` statements before (1026.11(a)(3), HR-C4). The statement written after it shows a balance of 0.

**In full or not at all** (HR-C5). When the payout would take the room below 0, which is when the holds are larger than the limit, none is made. The next close tries again (examples CB62, CB63).

**Six statements and six months.** The sixth close falls 151 to 184 days after the day on which the credit arose, both days counted, for every such day of 2028 to 2031 and every closing day from 1 to 28. It is never later than the same day six calendar months on.

| | What happens | The payout is |
|---|---|---|
| a short first cycle | in credit from 10 January, closing on the 1st: closes 1 February to 1 July | 174 days after the start, before six months are over (CB68) |
| a dip between two statements | the account owed 2,000 for ten days in between | early: the count sees statements, not days (CB60) |
| a statement of exactly 0 | the count starts again | `PAYOUT_CYCLES` closes later (CB59) |
| money that came in last week | paid with the rest | early for that part |
| no TICK over the close | made by the next step, for the day of the close | late by the days without a TICK (CB66) |
| holds above the limit at the close | put off | late by one cycle for each such close (CB62) |

The first four are allowed: the issuer may pay before it must (comment 11(a)-1). The last two are departures (§12.1).

When a request ends on the closing day, it comes first. The close then finds what it left (examples CB61, CB64).

### 7.7 What every payout does

- The balance rises by the amount. `cycle_payments`, `cycle_purchases`, the count, `past_due` and the late fee stay: a payout is no purchase and undoes no payment.
- Its place is written, with the cycle that was open and the closed day it was made for.
- **Every refund of the account in state 1 gets `PAID_SINCE`**, old and fresh ones, however small the payout. The mark cannot be replaced by a comparison of days: behind missing TICKs one step credits a refund of 8 January and then pays for 6 January (example CB47).

**A payout causes no late fee.** It is made only to an account in credit and takes the balance to 0 at most. The payments of the cycle are then at least what is required of the last statement: the balance is what is left of that statement, plus charges, less payments, so below 0 the payments are the larger. The payout lowers neither side. No refund from before it can be taken back. Take-backs before it only make the required amount smaller than the debt. So the test passes afterwards as it would have before (example CB41).

### 7.8 On the statement

    new_balance = previous_balance + purchases + late_fee + interest + take-backs + payouts
                  − payments − refunds − credits of disputes

The sums of refunds, take-backs, payouts and disputes are read from the slots: refunds by `credited_cycle`, take-backs by `taken_back_cycle`, payouts by `cycle`, disputes by `closed_cycle`. A refund and its take-back count with what the refund took off. A refund that was taken back stands on the statement twice, once in each direction. A program that shows a statement lists each payout and each take-back with its date and amount, and says when a part was kept back. Nothing else tells the cardholder of a take-back. What happens after the last close of the range has the cycle `C` and stands on no statement.

## 8. Whoever Sends the Money

A payout in the table is the issuer's decision. The money is sent by a program behind the card year, the *payer*, which reads savepoint images. Two rules bind it.

**It pays only what stands in a committed image.** The payout and the balance it raised are written by one step and committed in one image. A process that is killed before the commit leaves neither, and the next life decides again. A payer that reads the live table can have sent money for a payout that no image will ever hold, when the run is not resumed.

**It pays each number once.** The number is `RUN_TAG` with the slot id (HR-C12). Every image after the payout holds it, so a payer meets it again at every barrier and after every restart. It keeps the numbers it has begun to pay where they outlast its own end, and writes a number down *before* it sends. A payer that is killed in between has then a number it began and does not know the end of: it asks its bank, and does not send again.

| Payer | What goes wrong |
|---|---|
| reads the live table | pays a decision that is lost with the process |
| forgets its numbers when it restarts | pays every payout of the image again |
| knows a payout by its slot alone | takes the payouts of the next run for repeats and leaves them unpaid |
| knows it by account and day | the same money, as long as an account has one payout for a day. An asked payout with `HELD_BACK` and an aged one cannot fall on one day, so this one is not wrong; the number is preferred because it is one thing to compare |

When a number is found with another amount, the payer sends nothing and reports it. No run of version 14 brings that about, so it shows a fault of the pipeline or two runs with one tag.

## 9. Ways to Draw Cash

Every way that was found in which a cardholder alone (C), a merchant alone (M) or the two together (CM) could get money that is later not there. The limit is 100,000, a refund or payment 5,000,000 where no other amount is named. *Owes* is what the account owes at the end, late fees left out.

| # | Who | What is tried | Closed by | Owes |
|---|---|---|---|---|
| 1 | CM | a refund is credited, paid out and taken back the next day | condition 5 of §7.2 (CB22) | 0 |
| 2 | CM | the same, and the process is stopped between payout and take-back | the mark stands in the image (CB23) | 0 |
| 3 | CM | the take-back arrives in the step that pays | take-backs come before closed days (CB24) | 0 |
| 4 | CM | missing TICKs, so that a payout "for the 6th" pays a refund of the 8th | the mark is not a comparison of days (CB47) | 0 |
| 5 | CM | purchases are approved on the refund, then it is taken back | condition 6, which counts holds (CB26) | 0 |
| 6 | CM | the purchases are charged first | condition 6 (CB25) | 0 |
| 7 | C | pays in, asks, and buys for the same amount before the pay day | the payout stops at a room of 0 (CB10) | 100,000 |
| 8 | C | the same against a payout nobody asked for | none is made (CB62) | 0 |
| 9 | C | **pays in, buys, waits until the hold has ended, is paid out, and then the purchase is charged** | **open** (CB16) | **5,000,000** |
| 10 | CM | **the merchant reverses the hold and charges all the same**, before or after a payout or a take-back | **open** (CB17, CB70) | **5,000,000**, and more with each further approval |
| 11 | M | **a charge above its approval, or without one** | **open**, and needs no payout and no take-back | **what the merchant charges** |
| 12 | C | two requests, or one a day | one waits at a time, and each pays what is there | 0 |
| 13 | C | a request and an aged payout in one step | the close finds what the request left (CB61) | 0 |
| 14 | C | the second record of an approval comes after the payout, or after an accepted take-back | **open in a broken stream only**: `WORLD.recon_breaks` counts it. An approval of 150,000 on a credit of 50,000 | 150,000 |
| 15 | any | a kill between the decision and the commit; the payout is decided again | the same slot and amount, and the payer's first rule (§8) | — |
| 16 | any | the payer meets one payout in many images, or after its own restart | the payer's second rule | — |
| 17 | any | the next run has the same slots | the number holds the run's tag | — |
| 18 | C | the payment behind the credit comes back from the cardholder's bank | up to version 14 no payment can come back. From version 15 on it can: the payout stands and the balance rises (`payments-design.md` §9.4) | PAY-192 |
| 22 | C | a dispute is credited and paid out, and then a refund of the same purchase comes | the refund takes off only what the dispute has not credited (`DISP-156`), so the balance does not rise (CD2) | 0 |
| 19 | CM | one refund under two numbers, both paid out; every refund place full of 99,999,999 | the merchant's side has paid for each, and none can be taken back any more | 0 |
| 20 | any | a request for an account that is not open | no payout (CB48) | 0 |
| 21 | CM | a refund on the due day, taken back the day after, every month | **open**: no minimum and no fee, within the limit (CB40) | at most 100,000 |

**Rows 9 to 11 are one hole.** Version 4 posts a charge in full, whatever hold there is. A hold that has ended, was reversed or is too small frees room that is then given twice: once to the payout, a take-back or another purchase, and once to the charge. The payout is not what opens it. With no payout at all, two purchases of 5,000,000 approved one after the other on one credit and both charged after their holds have ended leave the same 5,000,000 owed. Closing it belongs to the charge and not to the payout. This version does not close it, and which area does is open (§17).

What an account owes beyond its limit is therefore never more than what was charged to it without a hold that covered it, plus late fees. VC9 checks that at every barrier.

**How much in a year, on one account.** The figures hold for a limit of 100,000 and a credit of 5,000,000, and grow with either. *When holds run out.* A hold ends in a step that closes a day. With `HOLD_DAYS = 7` an approval made right after the last one expired therefore follows it by 8 days, and 46 fit into 366 days. Each can take the limit and the credit, 5,100,000. All 46 are charged at the end:

    46 × 5,100,000 − 5,000,000 = 229,600,000

A payout of the credit adds nothing to that. After it a purchase can take the bare limit only, so 45 purchases of 5,100,000, a payout of 5,000,000 in the step in which the 45th hold ends, and one purchase of 100,000 give `229,500,000 + 100,000 − 5,000,000 + 5,000,000 = 229,600,000`, the same. *When the merchant works with the cardholder* it reverses each hold at once and needs no days. Then the number of approvals is the bound. Without a payout the credit pays for a part of the charges:

    N × 5,100,000 − 5,000,000 = 5,217,400,000        with N = 1,024

A payout after the last reversal and before the first charge takes the credit away in cash, and all of the charges are owed (example CB70 with four approvals, 20,400,000 instead of 15,400,000). An accepted take-back in the same place does the same:

    N × 5,100,000 = 5,222,400,000                    with N = 1,024

More is not possible. An approval takes at most the limit and the credit, and what is paid out or taken back never exceeds what came in (VC12). *A merchant alone* is bounded by the 32 parts of an approval, `32 × N × 99,999,999`, as in version 7. The first and the third figure do not grow by a payout. The second grows by the credit that is paid out.

## 10. Invariants

Every invariant of version 13 holds as there, these in another form:

| Id | In version 14 |
|---|---|
| V2, V4, VI5 | `X(c)` has the take-backs and payouts of the cycle in it |
| V3 | a statement adds up as §7.8 says |
| V13 | leaves out bytes 1, 20 to 27, 51 and 60 to 63 of REFUND |
| V20, V24, V25 | the minimum that is required counts refunds that were taken back like credited ones |
| VR1, VR7, VR8 | allow for the fields and marks of a take-back |

Twelve are new:

| Id | Read from | Holds at | Invariant |
|---|---|---|---|
| VC1 | one table | every barrier | Every PAYOUT slot has the form of §5.1 or §5.2 |
| VC2 | one table | every barrier | A payout stands in the place that its day or cycle gives, on the right statement, and neighbours are far enough apart |
| VC3 | one table | every barrier | An aged payout has `PAYOUT_CYCLES − 1` statements in credit before it, and its own shows 0 |
| VC4 | one table | every barrier for the first sentence, a clean one for the second | No request waits beyond its pay day. At a clean barrier no request or take-back is unjudged |
| VC5 | one table | the barrier behind the step that pays, when that step ends at midnight | After an asked payout the balance is the lesser of 0 and the limit less the holds and, from version 15 on, less the held money. `HELD_BACK` says that the second was less. An account for which the network has answered is left out |
| VC6 | one table | the barrier behind a close at midnight | Where the last `PAYOUT_CYCLES` statements are all in credit, the holds and the held money are larger than the limit. An account for which the network has answered is left out |
| VC7 | one table | every barrier | A take-back that was accepted was whole, in time and with a reason, and its refund carries no `PAID_SINCE`. A refused one left its evidence |
| VC8 | one table | every barrier | A credited refund carries `PAID_SINCE` when a payout was made for its day or a later one, and not when there was none |
| VC9 | one table | every barrier with `recon_breaks` 0 | What an account owes and has on hold beyond its limit is at most what flagged and joined approvals posted, plus interest and late fees and, from version 15 on, its returned payments. An account for which the network has answered is left out |
| VC10 | two tables | every barrier | A payout and a taken-back refund never change, and `ended` never falls |
| VC11 | one table and the stream before it | every barrier | The request place holds what requests and TICKs give, and a refund's take-back fields one accepted record |
| VC12 | one table | every barrier | An account was never paid more than came in for it, what stays of a refund and the credits of disputes included |

In a run with `R <= 13` a checker neither evaluates nor names VC1 to VC12.

## 11. What No Check Can See

- **An asked payout of a wrong amount, one step later.** VC5 judges the amount from the balance and the holds directly behind the step. After the next purchase the figures fit again, and only the comparison with the oracle finds it.
- **Whether the money was sent**, to whom, and whether it arrived.
- **Who asked.** A forged request looks like a real one.
- **Whether a merchant's reason is true.** Any of the three is accepted.
- **Which record a take-back answers.** Between two duplicates the merchant chooses, and a take-back for the honest one of the two is accepted.
- **A take-back sent for a refund whose number was used before.** It meets the first refund. When the amounts agree and the day is right, it is accepted.
- **A request that ended with nothing to pay** leaves a count and no day.
- **How late a payout is behind missing TICKs.** `day` is the closed day it was made for. No field has the time of the step.
- **Why a take-back was refused.** The six conditions can be read again from the slot, except the sixth, whose room is gone.

**Wrong programs that satisfy every invariant on the example named.** The comparison with the oracle finds each there, and the example states the right value. On another stream an invariant can find some of them:

| Wrong rule | Example | Right | Wrong |
|---|---|---|---|
| The pay day is one day too early | CB46 | `day` 21,191 | 21,190 |
| The amount is the credit of the day of the request | CB22 | `amount` 30,000 | 0 |
| Every open purchase keeps its amount back | CB10 | `amount` 100,000 | 0 |
| A request is paid in full or not at all | CB10 | `amount` 100,000 | 0 |
| A payout below 100 cents is not made | CB49 | `amount` 1 | 0 |
| An account that is not open is paid | CB48 | `amount` 0 | 30,000 |
| A take-back may not end on the limit exactly | CB27 | `posted_balance` 100,000 | 70,000 |
| A refund that was taken back still uses up its purchase | CB38 | `new_part` 18,000 | 6,000 |

## 12. House Rules and Sources

| Id | Rule | Value |
|---|---|---|
| HR-C1 | Days from a request to its payout | 5 calendar days after the day received; a run parameter |
| HR-C2 | What is paid | the credit of the pay day, as far as the room stays at 0 or above |
| HR-C3 | How often a cardholder may ask | one request waits at a time, others change nothing; a request ends on its pay day, paid or not |
| HR-C4 | When a credit has stood for more than six months | six statements in a row in credit, the closing one included; a run parameter |
| HR-C5 | How an aged payout is made | the whole credit or nothing; put off to the next close when holds are larger than the limit |
| HR-C6 | The smallest payout | one cent |
| HR-C7 | An account that is not open | no payout; its request ends |
| HR-C8 | When the issuer agrees to a take-back | always when it is whole, in time and has one of three reasons, except after a payout or beyond the limit |
| HR-C9 | The day zero of a take-back | the refund's `credited_day` |
| HR-C10 | What a take-back does to the minimum | nothing: the lower amount stays required |
| HR-C11 | Several take-backs of one refund | the first of a window is judged; after a refusal another may come |
| HR-C12 | The number of a payout | `RUN_TAG` and slot id |
| HR-C13 | What a take-back does to refunds credited before it | nothing: old and new part and the marks stay |
| HR-C14 | Interest on money that a refund had lent for a day | none for that day; afterwards the money is owed like any other (§14.1) |
| HR-C15 | What a take-back does to a dispute about the purchase | the credit an open one can get rises again by what the refund had taken from it; of one that was won the cardholder keeps what was found wrong |

**What the sources say.** The regulation is 12 CFR Part 1026 with Supplement I in the issue that `../card-year-design.md` §8 names. The manual is Mastercard's Transaction Processing Rules, edition of 9 June 2026.

| Source | Substance | Grade |
|---|---|---|
| 1026.11(a) | When a credit balance above $1 is created, the issuer credits it, refunds "any part of the remaining credit balance" within seven business days of receiving a written request, and makes a good faith effort to refund by cash, check, money order or credit to a deposit account what remains for more than six months. No further step is needed when the consumer cannot be traced | read as text |
| Comment 11(a)-1 | The issuer may refund earlier than it must, and on a request that is not written | read as text |
| Comment 11(a)-2 | The amount is that of the time at which the refund has to be made. The issuer may take account of intervening purchases or other debits to the account that lower the credit, also when no statement shows them yet | read as text; that an approved purchase is no such debit is our reading |
| Comments 11(a)(2)-1, 11(a)(3)-1, -2 | A standing order need not be honoured. The effort includes tracing by address or telephone. Other law decides about money nobody can be found for | read as text |
| 1026.2(a)(6) | A business day is one on which the offices are open to the public for substantially all business | read as text |
| 1026.12(e)(2) | The issuer credits the amount of a merchant's refund within three business days of the credit statement | read as text |
| 1026.25(a) | A creditor keeps evidence of compliance for two years after an action is required | read as text |
| Comment 25(a)-1 | That evidence includes the proper refunding of credit balances | read as text |
| Manual 2.11.1 | A clearing record of a refund may be reversed only to correct a documented clerical error, upon agreement of the issuer, within one calendar day of its submission. Wrong data, a duplicate and a transposition are named as examples | read as text; its version for the United States concerns reversals at the terminal and changes nothing here |
| Manual 2.13 | The same within one day of the clearing system's date, that date being day zero; for the amount of the *purchase*, or adjusted to less than it | read as text |
| Manual 2.13.2 | An issuer may place a temporary hold on refunded money where the circumstances warrant it, as far as the law allows. The card year places none | read as text |
| Help page of U.S. Bank on refund checks, 30 December 2026 | The amount can change before the check is sent. Without a request a check comes after three statements in a row in credit, from $1 | read; a help page, not an agreement |

**No source decides HR-C2, HR-C8, HR-C10 and HR-C13 to HR-C15.** For the first the regulation is silent on approved purchases. For the second the manual asks for the issuer's agreement and does not say when to give it, so that the merchant bears a refused take-back is an inference. For the others no text was found at all.

### 12.1 Where the card year departs from the sources

| Source | What the card year does |
|---|---|
| 1026.11(a)(2): "any part of the remaining credit balance", within seven business days | **A part that approved purchases beyond the credit limit still claim is kept back** (§7.5). In CB10 100,000 of 5,000,000 are paid. The cardholder can ask again once they are charged or have expired |
| The same, comment 11(a)-2: the amount at the time the refund has to be made | **A credit that arises after the pay day and before the seventh business day** is not paid by that request (CB44) |
| 1026.11(a)(3): more than six months | An aged payout is put off by a cycle for each close at which holds are larger than the limit (CB62) |
| 1026.11(a)(2), (3) | Behind missing TICKs a payout is late by the days without one (CB46, CB66). An account that is not open is not paid |
| 1026.11(a)(3)(ii): tracing | None. The world has no addresses |
| Manual 2.11.1, 2.13: one day after submission, or after the clearing system's date | One day after the day in which the window with the refund ended. A refund that waits for a TICK can be taken back later than the manual allows |
| Manual 2.13: the amount of the purchase, or an adjustment to less | **The whole amount of the refund, and nothing else.** A refund for a part of a purchase is taken back whole, and one with return shipping too. A correction from a wrong amount to a right one takes a take-back and a new refund |
| Manual 2.11.1: upon agreement of the issuer | Given and refused by rule; no message says so |

## 13. Well-Formed Streams

A version 14 stream is well formed when it has the properties of `refunds-design.md` §10, and:

- Each `PAYOUT_REQUEST` stands after `ACCOUNT_OPEN` of its account.
- Each `REFUND_TAKE_BACK` stands behind its refund, has its amount and a reason of 1 to 3, and its window ends at the latest on the day after the refund's. A refund has at most one.

A take-back of a well-formed stream can still be refused, after a payout or for want of room. Every CHECKPOINT follows a TICK, so at no barrier of such a stream is a request or a take-back unjudged, but requests *wait* at many: `PAYOUT_DAYS` barriers for each.

## 14. How the Area Meets the Others

### 14.1 The versions under it

| Area | Meeting point |
|---|---|
| Payments out of turn (version 3) | A payment that comes late is credited before the payouts of the step that finds it |
| Late fee (version 3) | A payout brings none (§7.7), a take-back neither (§7.4). A fee can lie between a credit and a payout only when a purchase does |
| Expiry (version 4) | A hold that expires in the step that pays no longer keeps anything back. A charge after the expiry is row 9 of §9 |
| Request limit, and a change in mid-year (version 5) | A payout request is no authorization request (CB51). No run changes into version 14 |
| Reversal and clearing in parts (version 7) | A reversal before the pay day frees the credit (CB53). A part charged after the payout moves an amount from the hold to the balance (CB52) |
| Interest (version 8) | below |
| Disputes (version 11) | below |
| Virtual card numbers (version 12) | A refund gives a virtual card nothing back, so a take-back takes nothing from it |
| Kinds of authorization (version 13) | What an estimate holds, with everything that has joined it, counts in the room like any hold, for its thirty days (CD5). A charge beyond the estimate is row 11 of §9 |
| A late issuer (versions 6 and 17) | An approval of the network that no record has reported yet has no hold. From version 17 on `AUTH.standin_sum` has the sum of the open block, and a payout leaves room for it (`PAYOUT-145`, CD13 of `versions-together-examples.md`). One that was reported while the block is open counts twice for the days that the block lasts, and what is kept back can be asked for again. Under version 6 the room does not know of it |

**Interest.** A balance below 0 counts as 0 on each day, so a payout changes no day's addition. At a close the interest is added first, then the aged payout is made, and the statement shows 0. The running interest of a cycle does not lower a credit before its close.

*The days of a take-back.* The balance is higher from the day received on. In a step that closes several days, only the last of them can be that day, as with a purchase (`PAYOUT-135`).

*Two sums of old parts.* The one for the minimum counts a refund that was taken back. The one for the balance that keeps grace leaves it out when it was taken back on a day before the due day: the money is owed and no payment has covered it. Taken back on the due day or later it counts in both, so that everybody has a whole day.

*No day is charged for money that was not owed* (HR-C14). When grace is lost, the unpaid part is charged for each day from the cut to the due day. A refund that stood for a day lowered the debt of that day, and that day is taken off again. Statement cut on 1 March and due on 24 March, 100,000 on it, refunded on 5 March and taken back on 6 March, nothing paid, 24% a year:

| | Cent-days | Cents |
|---|---|---|
| 24 days | 2,400,000 | 1,578 |
| without the day on which nothing was owed | 2,300,000 | 1,512 |

The second is what is charged.

**Disputes.** A credit that the issuer gives can put an account in credit and be paid out like any other money. No rule takes it back from the account: a refund that comes later takes off less instead (`DISP-156`). An open claim keeps nothing back from a payout.

*A refund beside a dispute is taken back with what it took off.* A purchase of 60,000, disputed and credited with 30,000; then the merchant returns all 60,000. The refund takes 30,000 off, its `debit` is 30,000. Taken back, it puts 30,000 on again, and the 30,000 of the dispute stay with the cardholder.

*The cap of an open dispute rises again* (HR-C15). A refund lowers what an open dispute can still credit (`DISP-167`), and its slot keeps by how much, in `raised` (`PAYOUT-142`). Taken back, it gives that much back and no more (`PAYOUT-140`). 100,000 are in dispute; a refund of 60,000 returns 60,000 of them; a part of 200,000 is posted that nobody disputes; a second refund of 100,000 then returns nothing of the dispute, and when it goes, `refunded` stays 60,000 (CD12 of `versions-together-examples.md`). `raised` is one number for a refund. Where it raised `refunded` of several open disputes by different amounts it is the greatest, and each of them gets that much back, as far as the purchase still bears it. What a second refund returns as well as the first counts as raised by the second once the first is gone (`PAYOUT-150`). The other way round the slot says too little: where two refunds return the disputed part only together, the later one has raised `refunded`, and when the earlier one goes, the dispute does not get the part back (§17).

*A claim that was won stays won.* A dispute that ends while its purchase stands refunded credits only what the refund has not returned. When the refund is then taken back, the dispute is judged again: what was found wrong and only the refund has returned *stays* of it (`PAYOUT-146`, `PAYOUT-143`). The take-back puts on the rest. 60,000 claimed, refunded, found wrong and taken back leave 0 owed (CD7). With a refund of 30,000 the dispute credits the other 30,000, and the take-back again puts on nothing (CD10). `stays` is the merchant's loss, as the credit would have been had the dispute ended after the take-back. Everything that reads refunds reads such a slot as two, one that stands and one that went (`PAYOUT-144`), so the balance of a day, a statement and a later claim come out as if the merchant had refunded only what stays. Since nothing is owed, no later statement asks for a minimum and no late fee follows, and that the same claim cannot be made twice costs nothing.

A dispute that was refused because nothing was left stays refused (§17).

**The examples of version 9 that end in credit.** A request is received on 20 February, day 21,234, and paid for 25 February by the step of 26 February. In none of them is a hold open then, so each payout is the whole credit and leaves 0:

| Example of version 9 | Credit at its end | Paid out |
|---|---|---|
| RF7, a refund larger than the debt | 10,000 | 10,000 |
| RF9, paid in full, then refunded | 60,000 | 60,000 |
| RF20, the whole order and 1,000 more | 1,000 | 1,000 |
| RF52, one cent more than the purchase, in three refunds | 1 | 1 |

Without a request each stays as version 9 has it. None of the runs has six statements.

### 14.2 Areas that are not under it

**Payments completed** (rules version 15, `payments-design.md`), where the cardholder's bank can send a payment back. A credit made of such a payment can be paid out before the payment returns, and a return cannot be refused. So *held money*, the part of a payment beyond what was owed that can still come back, is taken off the room wherever §7.2 and §7.5 read it (`NC-GYM-CARD-RULES-PAY-192`). A payout stays within one credit limit of what is certain. 99,999,999 are paid to an account that owes nothing, a payout is asked for, and the payment returns: 50,000 are paid with a limit of 50,000, and 50,000 are owed afterwards. **Up to one limit is paid out of money that can come back**; whoever wants none of it paid has to take the held money off the credit, not off the room. One sentence of this document holds up to version 14 only: that a payout causes no late fee (§7.7), since a returned payment can make a due test fail after the payout it paid for. VC12 holds as it is stated, because the payments of a statement keep what came back.

**Chargebacks** and whatever treats late charges: rows 9 to 11 of §9 (§17). A take-back needs two conditions more there. The refund carries no debit of that area, or the same money is taken twice; and its purchase has no exchange that has ended, or a closed case is open again. They are a seventh and an eighth condition of §7.2. REFUND `28..32` is taken by version 11, `32..48` is free.

**An account that changes.** A lowered limit makes the room smaller, so a request can end with a part kept back, or with nothing, for holds that were within the old limit. 1026.11(a)(2) knows no such reason, so that area needs an allowance in the room of §7.5 for holds that were within the old limit. An account that is closed or blocked is not paid here (HR-C7), which that area has to decide again.

**A complete statement** shows each payout and each take-back with date and amount, the sentence for `HELD_BACK`, and that a credit can be asked for.

**Acquirers and settlement positions.** A take-back undoes the position of its refund: the merchant's bank gets the amount back on `taken_back_day`. A payout is no network money and stands in no position. A refused take-back changes none.

## 15. Decisions & Alternatives

What was decided about the area as a whole, with its options, is in `../decisions/credit-balance.md`.

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Files** | A design, a specs and an examples file of the area's own, with a facet `PAYOUT` | More sections in `refunds-design.md` | The area reads as one piece, and other documents keep their section numbers. |
| **The place of a payout** | From its day or its cycle | The next free place | The place then says something that VC2 can check, and a step finds it without reading the others. |
| **When a request ends** | On the first closed day at or after the pay day | On the pay day itself | With `PAYOUT_DAYS` 0 a request of the evening before the range has a pay day that no step closes, and would block its place for the whole run (CB56). |
| **What a request without a payout leaves** | A count | A slot with a day and a reason | Idle requests have no bound, and slots do. |
| **A take-back with a wrong reason or amount** | Accepted at intake, refused by the step, marked | Dead-lettered | The amount can only be compared with the slot. The merchant's side finds all refusals in one place. |
| **The evidence of a refused take-back** | Stays until the next one overwrites it | Cleared with bit 1 of `legs` | A refusal can then be judged again from the table. |
| **A claim that was won while the refund stood** | What was found wrong stays of the refund | The dispute credits it at the take-back, or the take-back is refused | A credit of an ended dispute would change a statement's story after its cut and need a day of its own. A refusal would leave the merchant without what nobody found wrong. |
| **How much of `refunded` goes back** | What the refund had raised, kept in its slot | All that it takes off | The second gives a dispute money that another refund has returned already: 100,000 credited in CD12, where 40,000 are right. |
| **How a take-back knows of a payout** | A mark that the payout sets | Comparing `credited_day` with the days of payouts | Behind missing TICKs the comparison is wrong (CB47). |
| **The names of the parameters** | `PAYOUT_DAYS`, `PAYOUT_CYCLES` | `N`, `k` | `N` is the number of approvals. |

## 16. Requirement Lines

The lines are in `credit-balance-specs.md`; the numbers stand for `NC-GYM-CARD-RULES-PAYOUT-…`.

| Section | Lines |
|---|---|
| §1, beside version 13, and a version for a whole run | 005 to 007 |
| §3, the run parameters and the table | 001 to 004, 008, 009 |
| §4, the records | 010 to 023 |
| §5, the slots | 024 to 028 |
| §6, intake | 029 to 035 |
| §7.1, the order | 036, 037 |
| §7.2, a take-back | 038 to 042, 045, 046, 099 to 106 |
| §7.3, what it gives back | 043, 107 |
| §7.4, the due test | 044 |
| §14.1, interest, disputes and the network's approvals | 135 to 138, 140, 142 to 147, 150 |
| §7.5, an asked payout | 047 to 053, 108 |
| §7.6, an aged payout | 054 to 056, 097, 098, 109 |
| §7.7, what every payout does | 057 to 060, 110 |
| §3, a place that is taken | 061 |
| §7, what a step leaves alone | 062 to 064 |
| §7.8, statements | 065 to 068, 111 to 114 |
| §8, whoever sends the money | 069 to 072, 115 |
| §10, V2, V3, V4, V13, V20, V24, V25, VI5, VR1, VR7 and VR8 | 073 to 080, 129, 130, 139, 141 |
| §10, VC1 to VC12 | 081 to 092, 116 to 128, 131 to 133, 148, 149 |
| §10, the checker | 093 to 096, 134 |

## 17. Open Questions

1. Whether issuers set approved purchases against a credit before they pay it out, and against the limit first.
2. How long a real issuer takes from the request to the check, and whether it works out the amount again on the last day.
3. Who bears a refund that was withdrawn in time when the money is gone. The working rule is condition 5 of §7.2, any payout since the credit. The other view keeps condition 6 alone:

   | Limit 100,000 | Refused after any payout | Refused only beyond the limit |
   |---|---|---|
   | a refund of 5,000,000, paid out, taken back | refused, 0 owed | refused, 0 owed |
   | a duplicate of 30,000, paid out, taken back | refused: the merchant is out 30,000 | accepted: the cardholder has 30,000 in hand and owes 30,000 |
   | 50,000 refunded to an account that owes 49,999, 1 paid out | refused: one cent costs the merchant 50,000 | accepted: 50,000 are owed again, 1 of it in hand |
   | who carries the risk | the merchant, for its own mistake | the issuer, up to one limit of new debt, and the cardholder, who has to pay it |

4. How often merchants withdraw a refund; every rate of the generator is invented.
5. Which area closes rows 9 to 11 of §9. The smallest case is CB16: 5,000,000 paid in, a purchase of 5,000,000 approved, its hold ended, 5,000,000 paid out, the purchase charged, 5,000,000 owed at a limit of 100,000. An honest one: 150,000 are paid in advance for an order that is charged on the fifteenth day. (A hotel that sends an estimate has its hold for thirty days.) With a payout in between the cardholder has 150,000 in hand and owes 150,000. This text pays what the holds leave free and cannot see a purchase whose hold has ended. The charge is posted in full by the rules of version 4.
6. Whether a cardholder may assert a take-back as a billing error (12 CFR 1026.13), which would open again what the merchant has just closed.
7. Whether a claim that was refused because a refund had returned everything is judged again when the refund is taken back. 60,000 refunded on 10 January, claimed on the 11th and taken back in the same window: the claim is refused (state 11), and 60,000 are owed and not in dispute. Judged again they would be in dispute.
8. Which comes first on a day on which a request ends and a dispute lapses. Here the dispute: its credit of 30,000 is paid out the same day (CD1). With the payout first nothing is paid, and the cardholder has to ask again.
9. A refund and its take-back in one window behind missing TICKs, whose days lie further apart than the day received shows. The step judges both by the day it knows (HR-C9) and accepts.
10. Which comes first in one step, a take-back or a claim. Here the take-back (`PAYOUT-036`), so the claim of the same window sees the purchase as it stands without the refund.
11. What a dispute gets back when two refunds have returned the disputed part only together and the earlier one is taken back. 200,000 posted, 50,000 of them in dispute, two refunds of 100,000: the second raises `refunded` to 50,000. When the first goes, 100,000 of the purchase stand, and the dispute can still credit nothing. Without the first refund it would credit 50,000. The slot says what a refund raised and not what it would have raised alone.
12. A part that is posted on the day on which a refund is taken back. The days between the cut and the due day count the refund on its day whole (`PAYOUT-136`), so that day is given back for the part too: a part of 100,000 costs 100,000 cent-days less, 200 cents at 73% a year, in the cardholder's favour.
