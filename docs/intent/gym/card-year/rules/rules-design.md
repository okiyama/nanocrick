---
parent: card-year
prefix: NC-GYM-CARD-RULES
---

# rules — Card Year Payment Rules (`NC-GYM-CARD-RULES`)

Parent: `docs/intent/gym/card-year/card-year-design.md`
Depends on: `NC-CORE-ABI` (envelope, control records, host validation, CRC; restated in §3 so that this document can be read alone)
Specs: `rules-specs.md`
Extended by: `approval-life-design.md` (rules version 4, the expiry of an approval), `mid-year-rule-design.md` (rules version 5, a request limit, and a version that changes during a run), `stand-in-design.md` (rules version 6, the network answers for a late issuer), `approval-parts-design.md` (rules version 7, reversal and clearing in parts), `interest-design.md` (rules version 8, interest), `refunds-design.md` (rules version 9, merchant refunds), `front-of-path-design.md` (rules version 10, how a card was presented), `disputes-design.md` (rules version 11, disputes), `tokens-design.md` (rules version 12, tokens and virtual card numbers), `approval-kinds-design.md` (rules version 13, estimates and extending requests), `credit-balance-design.md` (rules version 14, the payout of a credit balance and the take-back of a refund), `payments-design.md` (rules version 15, a place for each payment, and payments that come back), `second-rate-design.md` (rules version 16, a second rate and the division of payments), `stand-in-complete-design.md` (rules version 17, stand-in over days and with two answers), `account-openings-design.md` (rules version 18, accounts opened during the year), `entry-limits-design.md` (rules version 20, limits by entry method, and giving back to a virtual card), `card-numbers-design.md` (rules version 21, card numbers resolved in front of the engine)
Targets: `gym/card-year/src/wire/` (codecs, id plan, constants), `gym/card-year/oracle/` (independent model)

## 1. Context and Design Philosophy

This leaf says what the card year computes: which records exist, what every byte of every record and slot means, and what each record does to the state. It says nothing about how an engine finds the work or schedules it. Two programs are written from it, the nanocrick pipeline (`../engine/engine-design.md`) and an oracle that shares no code with it, and they must agree on every byte. The oracle's behaviour is this leaf's; its interface is fixed by `../proof/proof-design.md` §9.1.

- **Every stream has one outcome.** Any sequence of 128-byte records is a valid input. The rules state the outcome of malformed, repeated, late, orphaned and misaddressed records as exactly as that of ordinary ones. Nothing here assumes a well-formed stream (§9).
- **A record reaches one slot.** At intake a record reads and writes only the slot it is addressed to. Everything that joins two slots happens at settlement.
- **Provisional at intake, authoritative at settlement.** Intake keeps per-window figures so that a decision can be made at once. Settlement replaces them with figures derived from the approvals themselves.
- **Published source first, house rule otherwise.** A number that no published source fixes is a named value of §11, the card year's own.

The scope is authorization, one final presentment per approval or, from version 7 on, clearing in parts and reversal, in version 13 estimates and requests that extend them, a statement per cycle, cardholder payments with a minimum payment, a late fee, the expiry of an approval that is not cleared in time, an optional limit on the number of an account's requests in a cycle, an answer by the network when the issuer's is late, from version 8 on interest at one rate for each account, from version 9 on the money that a merchant sends back, from version 11 on disputes between a cardholder and the issuer, from version 15 on the return of a payment, and from version 16 on one offer of the issuer for each account, with a balance and a rate of its own. There is no other fee and no refund of a credit balance. §12 lists the areas that follow and the bytes held for them.

**Rules versions.** A run follows one version of these rules, given to it as the run parameter `R` (§2.1). Two exceptions are defined. A run whose `R` is 5 may apply version 4 up to a barrier and version 5 after it, with the same outcome (`mid-year-rule-design.md` §9). And a year with two manifests applies the older version up to a barrier and the next one after it, 4 and then 5 or 5 and then 6, where the outcome is not always the same (`year-change-design.md`). No change to or from version 7, 8 or 9 is defined.

| `R` | Contains |
|---|---|
| 1 | everything here that has no mark of a later version |
| 2 | version 1 and what is marked "version 2": the `PAYMENT` record, the fields it needs, the minimum payment and the past-due mark |
| 3 | version 2 and what is marked "version 3": two fee amounts as run parameters, the late fee, the fields it needs, and its place in the minimum payment; and the credit of an overtaken payment whose number is at most five below the highest |
| 4 | version 3 and `approval-life-design.md`: the term of a hold as a run parameter, the expiry of an approval, and the flag of a clearing that comes after it |
| 5 | version 4 and `mid-year-rule-design.md` §2 to §7: the `LIMIT_SET` record, the fields it needs, the limit test before the credit decision, one more response code, and the reset of the count at the cycle close |
| 6 | version 5 and `stand-in-design.md` §2 to §6: the answer time on the authorization legs, the `ADVICE` record, the network's answer to a late request within limits of its own, two more response codes, the hold that waits for the advice, and the reset of the network's counters when a day is closed |
| 7 | version 6 and `approval-parts-design.md`: the `REVERSAL` record, the part number and the mark `more` on a clearing, the fields and bits they need, one more state of an approval, and at most 2,047 approvals per account |
| 8 | version 7 and `interest-design.md`: a rate on the record that opens an account, the sum of daily balances and the marks of grace, interest at the cycle close and in the minimum payment, and what a statement says about it |
| 9 | version 8 and `refunds-design.md`: money that a merchant sends back, a slot for each refund, and a due test that asks for no more than what is left of the statement |
| 10 | version 9 and `front-of-path-design.md` §2 to §5: how the card was presented on the authorization legs, a keyed value on those that prove something, the refusal of a leg that ought to prove itself and does not, before anything reads the account, and one byte more of an approval |
| 11 | version 10 and `disputes-design.md`: a claim that a posting is wrong and the issuer's verdict on it, a slot kind for disputes and the run parameter for their number, what need not be paid meanwhile, and the credit with the fees and the interest it brings back |
| 12 | version 10 and `tokens-design.md` §2 to §6: numbers that stand for the account on the authorization legs, the `CREDENTIAL` record that issues and ends them, the fields it needs, their test by the network and by the issuer, two more response codes, and their end when their last month is over |
| 13 | version 12 and `approval-kinds-design.md`: a mark on a request that says whether its amount is an estimate or final, a request that extends an earlier one, two run parameters, the fields and bits they need, and one more state of an approval |
| 14 | version 13 and `credit-balance-design.md`: a credit balance paid out on request or after six statements, and a refund that a merchant takes back |
| 15 | version 14 and `payments-design.md`: a slot for each payment in place of the window of payment numbers, the `PAYMENT_RETURN` record, interest and minimum payment made again when a payment comes back, and room that money beyond what was owed does not raise |
| 16 | version 15 and `second-rate-design.md`: the `RATE_OFFER` record, two slot kinds behind the others and the run parameter that turns them on, one more flag of an approval, a second balance with its own rate and grace, the division of each payment, and deferred interest |
| 17 | version 16 and `stand-in-complete-design.md` §2 to §6: limits of the network that add up over a block of up to four days in place of the daily reset, the `LATE_ANSWER` record, one more response code, a report whose amount is compared, and the comparison when a block ends |
| 18 | version 17 and `account-openings-design.md`: the day that an `ACCOUNT_OPEN` states as a field of the AUTH slot, the opening day of the account as a field of its LEDGER slot, cycle closes on days after it alone, and interest from that day on |
| 20 | version 18 and `entry-limits-design.md` §2 to §5: a ceiling and points for requests that prove nothing, one more response code, one byte more of an account and one bit more of an approval, a bound on the numbers that a request without a proof may carry, and an amount left on a virtual card that follows the use of its approvals |
| 21 | version 20 and `card-numbers-design.md` §3 to §6: drawn numbers, one for the card itself too, requests that name a number and no account, the list that leads from the one to the other, and its file |

Each version contains the ones before it. "Version 2" as a mark, or "in version 2" in a rule, therefore means every run with `R >= 2`, "version 3" every run with `R >= 3`, "version 4" every run with `R >= 4`, "version 5" every run with `R >= 5`, "version 6" every run with `R >= 6`, "version 7" every run with `R >= 7`, "version 8" every run with `R >= 8`, "version 9" every run with `R >= 9`, "version 10" every run with `R >= 10`, "version 11" every run with `R >= 11`, "version 12" every run with `R >= 12`, "version 13" every run with `R >= 13`, "version 14" every run with `R >= 14`, "version 15" every run with `R >= 15`, "version 16" every run with `R >= 16`, "version 17" every run with `R >= 17`, "version 18" every run with `R >= 18`, "version 20" every run with `R >= 20`, and "version 21" every run with `R >= 21`. What a section says of the window of payment numbers, §5.6 above all, ends before version 15, and each such place says so. A number that the table leaves out is no version, and a run that names it is refused. Where one version alone is meant, the text gives `R` with an equals sign, such as `R = 2`.

In version 3, a statement whose minimum payment is missed costs the account a late fee. The fee keeps to two rules of 12 CFR 1026.52(b)(2): it is never more than the minimum payment that was missed, and there is one for each missed minimum. Its two amounts are the card year's own, by default $30 and $41. The amounts printed today in 1026.52(b)(1)(ii) belong to a rule that a court has vacated, and none of the sources read says which amounts have been in force since (§13). The fee is added to the posted balance by the settlement step that closes the due day, and stands on the statement of the cycle in which it is charged. The first or the repeat amount applies, depending on the six cycles before (§6.6).

Version 3 also credits a payment that arrives after one with a higher payment number, as long as its number is at most five below the highest (§5.6). In a run with `R = 2` such a payment is lost.

Version 4 gives every hold an end. An approval that has not been cleared when its term has run out, by default seven days after it was confirmed, expires: the hold is released, and a clearing that still comes is posted in full and flagged. All of its rules are in `approval-life-design.md`; the sections here name them where they join.

Version 5 lets an account have a limit on the number of authorization requests it can make in one statement cycle. A record sets it, on any day. All of its rules are in `mid-year-rule-design.md`, with what holds when a year that began under version 4 goes on under version 5.

Version 6 lets the network answer a request whose issuer does not answer in time, within limits of its own, and tells the issuer afterwards by an advice. All of its rules are in `stand-in-design.md`.

Version 7 lets a merchant clear one approval in up to 32 parts and take back all or part of it. All of its rules are in `approval-parts-design.md`; they stand in place of the post rule of §6.3 and of the rows for a clearing in §3.2 and §5.5.

Version 8 charges interest on the daily balances of an account that did not pay its last statement in full by the due day. All of its rules are in `interest-design.md`; the sections here name them where they join.

Version 9 takes in the money that a merchant sends back for a purchase. All of its rules are in `refunds-design.md`, with the form that some rules of interest take beside them.

Version 10 lets a request say how the card was presented, and refuses one that ought to prove itself and does not. All of its rules are in `front-of-path-design.md`.

Version 12 gives an account up to two tokens and one virtual card beside its card, each with a number of its own. A number is checked against the account that the record names; it never takes the account's place. All of its rules are in `tokens-design.md`.

Version 17 lets those limits add up over the days of an outage, takes in the issuer's answer when it comes too late, and compares both parties' figures when a block of days ends. All of its rules are in `stand-in-complete-design.md`.

Version 18 stores the day on which an account opened and closes no cycle on that day or an earlier one. Below it, an account that opens while settlement steps are missing can get a statement for a day before its opening (§6.4). All of its rules are in `account-openings-design.md`.

Version 20 bounds what a request that proves nothing can take, by its entry method and by points for each cycle, and gives a virtual card back what an approval did not use. A request without a proof that leaps over sixteen numbers changes nothing, so §5.2 and §5.3 hold for the others. All of its rules are in `entry-limits-design.md`.

Version 21 takes the account out of a request. The request carries a number, and a list that the stream has built up says whose it is, before any other rule looks at the record. What §3 to §8 say of an authorization leg they then say of the leg with the account written in (`card-numbers-design.md` §5). Requests alone are resolved: every other record names its account as before.

Version 11 lets a cardholder dispute a posting. Its rules are in `disputes-design.md`. Of the rules of this document they change the due test, the late fee and the slot plan; the sections here name them where they join.

Version 13 lets a request say that its amount is an estimate, gives an estimate a term of its own, and lets a later request extend it. All of its rules are in `approval-kinds-design.md`; they stand in place of what §6.3 and `approval-parts-design.md` §7 say for each approval by itself.

Version 15 gives each payment a slot. A payment is then credited or counted as refused, and none is lost. The bank can say within 60 days that it was not honoured; the account then owes what it would have owed without it. All of its rules are in `payments-design.md`, which says what takes the place of which rule here.

Version 16 lets an issuer make an account an offer: a lower rate on the purchases of some cycles, or no interest on them if they are paid in full by a last day. The account then has two balances, and each payment is divided between them as 12 CFR 1026.53 asks. All of its rules are in `second-rate-design.md`. With the run parameter `OFFERS` at 0 its runs are those of version 8.

In a version 1 run a `PAYMENT` record is an unknown kind and is rejected. In a run whose `R` is below the version of a field's mark, the bytes of that field are reserved: zero at all times. The outcome of a stream under a given version never changes. A layout, constant or rule that would change it takes a new version, and a program that follows several versions gives each its own outcome.

For a stream without `PAYMENT` records, with the same `RUN_TAG`, a run with `R = 1` and one with `R = 2` differ only in three fields: `STATEMENT.minimum_due`, `STATEMENT.flags` and `LEDGER.past_due` (§4.4, §4.5). For any stream, with the same `RUN_TAG`, a run with `R = 2` and one with `R = 3` do not differ at all when two things hold. No statement fails its due test, or both fee amounts are 0. And no accepted `PAYMENT` has, when it is applied, a `payment_number` above the `payment_next` of its account: each account's payment numbers come in ascending order from 0 with none left out, repeats allowed, as in a well-formed stream (§9). A run with `R = 3` and one with `R = 4` do not differ, under the same condition on `RUN_TAG`, when no approval expires (`approval-life-design.md` §1). Nor do one with `R = 4` and one with `R = 5` when the second accepts no `LIMIT_SET` (`mid-year-rule-design.md` §1). One with `R = 5` and one with `R = 6` differ in `AUTH.network_next` alone when no authorization leg has an answer time other than 0 and the stream has no `ADVICE` (`stand-in-design.md` §1). One with `R = 6` and one with `R = 7` differ in `APPROVAL.parts` and bit 3 of `APPROVAL.legs` alone when the second accepts no `REVERSAL` and only clearings whose two new bytes are 0 (`approval-parts-design.md` §1). One with `R = 7` and one with `R = 8` differ in `LEDGER.interest_sum`, `LEDGER.grace`, `STATEMENT.interest_sum` and bit 1 of `STATEMENT.flags` alone when every opening has a rate of 0 (`interest-design.md` §1). One with `R = 8` and one with `R = 9` and `F = 0` differ in `APPROVAL.last_cycle_posted` and `APPROVAL.last_cycle` alone (`refunds-design.md` §1). One with `R = 9` and one with `R = 10` need streams that differ, since each refuses the authorization legs of the other. When no leg is refused for its presentation, they differ in `APPROVAL.presentation` alone (`front-of-path-design.md` §10). One with `R = 10` and one with `R = 11` do not differ in a slot that both have, when no record is a claim or a verdict or names a DISPUTE slot (`disputes-design.md` §1). One with `R = 7` and one with `R = 13` do not differ when no request carries a mark (`approval-kinds-design.md` §1). A stream with `R = 15` addresses its payments to other slots, so none has both versions; `payments-design.md` §1 compares the two. One with `R = 15` and one with `R = 16` and `OFFERS = 0` do not differ at all when no record is of the kind 16 (`second-rate-design.md` §1). For one with `R = 17` and one with `R = 18` see `account-openings-design.md` §1.

### 1.1 Terms

| Term | Meaning |
|---|---|
| Message | One business event: an account opening, an authorization request, a clearing, a payment |
| Leg | One 128-byte data record of a message, addressed to one slot. An authorization request has two legs, the others one |
| Intake | What happens to a leg when it is read, in stream order, using its own slot only |
| Effective TICK | A TICK record that passes the test of §6.1. Any other accepted TICK is *ignored* |
| Settlement step | The work done at an effective TICK, over the whole table (§6) |
| Accepted | Of a control record: it passes §3.3. Of a data record: it passes §3.3 and §3.4, whether or not it then changes a slot |
| Window | The accepted data records between two consecutive effective TICKs, before the first one, or after the last one. Position in the stream decides a record's window, never its timestamp |
| Approval | The slot that follows one authorization request from request to end, whether it was approved or declined |
| Hold | The amount an open approval reserves on its account |
| Expire | Of an open approval: to end because its term has run out (version 4, `approval-life-design.md`) |
| Open-to-buy | Credit limit minus posted balance minus holds. Above the credit limit while the posted balance is negative |
| Payment | Money the cardholder sends to reduce what the account owes (version 2) |
| Overtaken | Of a payment: an accepted `PAYMENT` of the account with a higher number stands before it in the stream, and none with its own number (version 2) |
| Taken | Of a payment: added to the sum of its window, at intake (§5.6) |
| Taken out of turn | Taken although it was overtaken (version 3, §5.6) |
| Owed number | Of an account: one of the five payment numbers from `payment_next − 2` down to `payment_next − 6`, at least 0, with which the account has had no accepted `PAYMENT` (version 3, §4.4) |
| Credited | Of a payment: subtracted from the posted balance, by the settlement step that ends its window |
| Due test | The check, on a statement's due day, that its minimum payment has been credited (§6.5). It *fails* when less has been credited |
| Current cycle | Of an account: the cycle whose statement is cut next. Its index is `cycles_closed` |
| Late fee | The charge for a failed due test (version 3, §6.6) |
| Year-to-date total of fees | Of a cut statement: the late fees of the account's statements up to it that close in the same calendar year (version 3, §6.6) |
| Decision log | Sixteen 4-bit entries on the account: the response codes given in the current window |

"Slot `x`.`field`" names a field of §4. All integers are little-endian. `i64`, `u32` and so on give width and signedness. Bit 0 is the least significant. The range `a ..= b` includes `b`; the byte range `a..b` of a slot or payload excludes `b`.

## 2. Run Parameters, Time, Money, Identifiers

### 2.1 Run parameters

A run has these parameters. They are fixed for its life, but for the exception of §1, and both programs receive them beside the stream. A program given a value outside the accepted range *refuses the run*: it applies no record, and writes or changes no byte of egress, of the dead letters or of any table. Exit statuses are the engine leaf's.

| Name | Meaning | Accepted | Slice default |
|---|---|---|---|
| `A` | number of accounts, numbered `0 ..= A − 1` | from 1, bounded by the id plan | 1,000 |
| `START_DAY` | first day of the range, in days since 1970-01-01 | `1 ..= 60,000` | 21,184 (2028-01-01) |
| `DAYS` | days in the range | `1 ..= 3,660` | 31 |
| `N` | approvals per account: how many authorization requests an account can make in the run | `1 ..= 65,535`, in version 7 `1 ..= 2,047` (`approval-parts-design.md` §3) | 256 |
| `I` | number of issuers, numbered `1 ..= I` | `1 ..= 65,535` | 4 |
| `R` | rules version the run follows (§1) | 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21 | 1 |
| `RUN_TAG` | identifies the run; derived from its manifest (`../engine/engine-design.md` §5.2) | any `u64` but 0 | — |
| `LATE_FEE_FIRST` | version 3: cents charged for a failed due test when no late fee was charged in the six cycles before (§6.6) | `0 ..= 65,535` | none; 3,000 for a version 3 run |
| `LATE_FEE_REPEAT` | version 3: cents charged when one was | `0 ..= 65,535` | none; 4,100 for a version 3 run |
| `HOLD_DAYS` | version 4: days a hold may last (`approval-life-design.md` §3), in version 13 that of a final request | `1 ..= 3,660` | none; 7 for a version 4 run |
| `PRIOR_R`, `CHANGE_EPOCH`, `PRIOR_TAG` | only in a year that changes its version: the version of the first part, the CHECKPOINT at which it ends, and its `RUN_TAG` (`year-change-design.md` §4) | as there | none; no other run has them |
| `D` | version 11: places for disputes per account (`disputes-design.md` §4.1) | `0 ..= 65,535`, bounded by the id plan | none; 8 for a version 11 run |
| `ESTIMATE_DAYS` | version 13: days the hold of an estimate may last (`approval-kinds-design.md` §3) | `1 ..= 3,660` | none; 30 for a version 13 run |
| `ESTIMATE_LIFE_DAYS` | version 13: days an estimate may last, however often it is extended | `1 ..= 3,660` | none; 90 for a version 13 run |
| `PLACES` | Version 15: payment numbers of each account that have a slot (`payments-design.md` §4.1) | `2 × C + 51 ..= 65,535` | none; `2 × C + 51` for a run at version 15 |
| `OFFERS` | version 16: offers an account can have (`second-rate-design.md` §4.1) | 0 or 1 | none; 1 for a run at version 16 |

`C`, the statement slots per account, is derived: the number of calendar months that contain at least one day of the range (1 for the slice, 12 for a calendar year).

`RUN_TAG` has no default: it is given for every run, and a run without one is refused. It is copied into the WORLD slot (§6.1) and influences nothing else.

`R` is the line `rules_version` of the stream's manifest; it has no line of its own. The manifest of a version 1 stream says nothing about payments, that of a version 1 or 2 stream nothing about fees, and that of a version 1, 2 or 3 stream nothing about the term of a hold, so its text, the `RUN_TAG` derived from it and the digest of its run are the same whether or not the program also follows a later version. The oracle receives `R` as the field `rules_version: u32` of its `Params`.

The two fee amounts belong to a version 3 run. They reach it through the manifest of its stream, which always states both. The defaults belong to whoever makes the manifest: when flags or a named set give no value for an amount, the manifest states its default, 3,000 or 4,100. A version 3 manifest without one of the two lines is refused like one that lacks any other line. The oracle always receives both, as the fields `late_fee_first: u32` and `late_fee_repeat: u32` of its `Params`. The rules set no order between them: the repeat amount may be the smaller. In a run with `R <= 2` they are not parameters. A program that is handed values for them all the same, other than by a manifest, reads neither, refuses no run because of them, and gives the outcome it would give without them; the oracle's `Params` is such a case. What the reader of a version 1 or 2 manifest does with a line that states a fee amount is the world leaf's to say, as it is for a payment line in a version 1 manifest.

`HOLD_DAYS` belongs to a version 4 run and reaches it in the same way (`approval-life-design.md` §3).

`PLACES` belongs to a run at version 15 or higher and reaches it in the same way, by the line `payment_places`; the oracle receives it as the field `places: u32` of its `Params`.

`OFFERS` belongs to a run at version 16 or higher and reaches it in the same way, by the line `offers_per_account`; the oracle receives it as the field `offers: u32` of its `Params`.

Version 5 has no run parameter of its own. A request limit is a fact about an account and comes as a record. Version 6 has four, the timer and the three limits of the network (`stand-in-design.md` §2); they reach a run as `HOLD_DAYS` does. Version 7 has none of its own, nor has version 8, whose rate is a fact about an account too. Version 9 has one, `F`, the refunds per account (`refunds-design.md` §3), and version 14 two, `PAYOUT_DAYS` and `PAYOUT_CYCLES` (`credit-balance-design.md` §3). Version 17 has six more, the limits of days 2, 3 and 4 (`stand-in-complete-design.md` §2), and version 20 five, four ceilings and the points of a cycle (`entry-limits-design.md` §2.1). Version 13 has two, which reach it as `HOLD_DAYS` does (`approval-kinds-design.md` §3).

`D` belongs to a version 11 run and is the line `disputes_per_account` of its manifest (`disputes-design.md` §4.1).

The defaults of the two amounts are the card year's own (HR-33). They are no statement of what the regulation allows today (§13).

### 2.2 Time

- A **timestamp** is a `u64` count of nanoseconds since 1970-01-01T00:00:00Z. All time is virtual and is read from records. Every day has 86,400 seconds. There are no time zones and no leap seconds.
- `DAY_NS = 86,400,000,000,000`. The **day** of a timestamp is `ts / DAY_NS`, an *epoch day*. Calendar dates are proleptic Gregorian; `dom(d)` is the day of the month, 1 to 31, of epoch day `d`.
- `START_NS = START_DAY × DAY_NS`, `END_NS = (START_DAY + DAYS) × DAY_NS`, and `OPEN_NS = START_NS − DAY_NS`. The day before the range exists so that accounts can be opened before the first purchase.
- A **stored second** (fields named `…_s`) is `(ts − OPEN_NS) / 1,000,000,000`, truncated, as a `u32`.
- At **intake**, "now" is the leg's own timestamp. It is recorded and never compared with another record's. The one exception is the day of an `ACCOUNT_OPEN` in version 18, which the step holds between the TICKs around the message (`account-openings-design.md` §5.1).
- At **settlement**, "now" is the timestamp `S` of the effective TICK. No rule reads the TICK's `sequence_id`.

### 2.3 Money

- Money is a whole number of cents of one currency, the US dollar.
- `MAX_AMOUNT = 99,999,999` cents. Every amount and credit limit on a data record lies in `1 ..= MAX_AMOUNT`, or the leg is rejected before it changes anything (§3.4).
- Arithmetic wraps in two's complement and division truncates toward zero, as everywhere in the repository, but no sum of money and no count kept for an account can reach a wrap. An account posts at most `N` clearings, in version 7 at most `32 × N` with `N <= 2,047`, so its holds and the clearings it owes for stay below `65,535 × 10^8 < 2^43`. It is credited with at most 65,535 payments, one per payment number (§5.6), so their sum is at most `65,535 × MAX_AMOUNT` = 6,553,499,934,465 and stays below `2^43` = 8,796,093,022,208 as well, in every field that holds a part of it, and the posted balance lies between `−65,535 × MAX_AMOUNT` and `N × MAX_AMOUNT`. In version 3 the upper bound is `N × MAX_AMOUNT + C × 65,535`, in version 7 with `32 × N` for `N`: an account is charged at most one late fee for each of its at most 121 statements, and none above 65,535 cents. The bounds of version 8, in which interest is added to the balance, are in `interest-design.md` §5, that of version 9 in `refunds-design.md` §3, and that of version 11, in which credits are taken from it as well, in `disputes-design.md` §7. At most 16 requests are approved per account and window, so a window's holds stay below `1.6 × 10^9 < 2^32`. The two counts of TICKs in the WORLD slot are the exception: a stream has no greatest number of TICKs, so they count modulo `2^32` (§4.2). Wrapping applies to what is stored in a field. Comparisons and range bounds are exact, with every sum and difference in them, such as `window_base + 16` and `open_to_buy − holds_window`: they are computed in a width that cannot overflow.

### 2.4 Identifiers and the id plan

One table of `slot_count` slots holds every entity. The kind of a slot follows from its id alone; no slot stores its kind.

| Kind | Slot ids | Slot of |
|---|---|---|
| WORLD | `0` | the run |
| AUTH | `auth(a) = 1 + a` | account `a`, real-time side |
| LEDGER | `ledger(a) = 1 + A + a` | account `a`, books |
| STATEMENT | `statement(a, c) = 1 + 2A + a × C + c` | account `a`, cycle `c` in `0 ..= C − 1` |
| APPROVAL | `approval(a, n) = 1 + 2A + A × C + a × N + n` | account `a`, request number `n` in `0 ..= N − 1` |
| DISPUTE (version 11) | `dispute(a, k) = 1 + A × (2 + C + N + F) + a × D + k` | account `a`, dispute number `k` in `0 ..= D − 1` |
| PAYMENT (version 15) | `payment(a, m) = BASE + a × (PLACES + 1) + m`, with `BASE = 1 + A × (2 + C + N + F + D + Y)` and `Y` the PAYOUT slots of an account (`payments-design.md` §4.2) | account `a`, payment number `m`, and for `m = PLACES` every number from there on |
| HISTORY (version 15) | `history(a, k) = BASE + A × (PLACES + 1) + 24 × a + k` | account `a`: its last 92 days and four statements, for `k` in `0 ..= 23` |
| OFFER (version 16, `OFFERS = 1`) | `offer(a) = P + a`, with `P = BASE + A × (PLACES + 25)` | account `a`, its offer |
| OFFER_STATEMENT (version 16, `OFFERS = 1`) | `offer_statement(a, c) = P + A + a × C + c` | account `a`, cycle `c`, the offer's part of the statement |

In version 9 `A × F` REFUND slots stand after the approvals (`refunds-design.md` §3), in version 11 the DISPUTE slots after these, and in version 14 `A × Y` PAYOUT slots after those (`credit-balance-design.md` §3).

`slot_count = 1 + A × (2 + C + N)`, in versions 9 and 10 `1 + A × (2 + C + N + F)`, in versions 11 to 13 `1 + A × (2 + C + N + F + D)`, in version 14 `1 + A × (2 + C + N + F + D + Y)`, from version 15 on more by `A × (PLACES + 25)`, with `OFFERS = 1` more by `A × (1 + C)`, computed without overflow, must be at most `2^32 − 1`. Parameters that exceed it are refused like a value out of range.

An approval's slot id therefore names its account and its place among that account's requests: for an APPROVAL slot `h`, `a = (h − approval(0,0)) / N` and `n = (h − approval(0,0)) mod N`.

Account `a` is held by issuer `1 + (a mod I)`.

## 3. Records

### 3.1 Envelope

Every record is 128 bytes.

| Off | Type | Field | Data record | Control record |
|---|---|---|---|---|
| 0 | u64 | `sequence_id` | message number; no rule reads it | TICK: tick number; CHECKPOINT: epoch; END_OF_STREAM: 0 |
| 8 | u64 | `timestamp_ns` | event time | virtual time |
| 16 | u32 | `domain_id` | the addressed slot | 0 |
| 20 | u16 | `category_code` | record kind (§3.2) | 0 |
| 22 | u8 | `status_flag` | `0x01` | TICK `0xFC`, END_OF_STREAM `0xFE`, CHECKPOINT `0xFF` |
| 23 | u8 | `layout_id` | `0xA0` | 0 |
| 24 | i64 | `primary_value` | amount or credit limit | 0 |
| 32 | u64 | `secondary_value` | 0 | 0 |
| 40 | u32 | `record_crc32` | CRC | CRC |
| 44 | u8 | `record_flags` | `0x01` (`CRC_PRESENT`) | `0x01` |
| 45 | u8 | `dlq_op_index` | 0 | 0 |
| 46 | u16 | `dlq_reason` | 0 | 0 |
| 48 | 16 × u8 | `op_scratch` | 0 | 0 |
| 64 | 64 × u8 | `payload` | §3.2 | 0 |

`record_crc32` is CRC-32/ISO-HDLC (polynomial `0x04C11DB7` processed bit-reflected, that is, with the reflected constant `0xEDB88320`; initial value and final XOR `0xFFFFFFFF`; `0xCBF43926` for the nine ASCII bytes `123456789`; the CRC of zlib) over all 128 bytes with bytes 40 to 43 taken as zero.

The two right-hand columns of the table are what a producer writes. §3.3 and §3.4 alone decide acceptance: they check neither the `timestamp_ns` of a control record, nor the `sequence_id` of a TICK, an END_OF_STREAM or a data record.

### 3.2 Data records

| `category_code` | Kind | Addressed to | `primary_value` | Corresponds to |
|---|---|---|---|---|
| 1 | `ACCOUNT_OPEN` | AUTH | credit limit | the issuer's own event |
| 2 | `AUTH_DECIDE` | AUTH | requested amount | the account's part of an ATICA `AuthorisationInitiation` (cain.001) |
| 3 | `AUTH_RECORD` | APPROVAL | requested amount | the approval's part of the same message |
| 4 | `CLEARING` | APPROVAL | final amount | ATICA `FinancialInitiation` (cain.003) |
| 5 | `PAYMENT` (version 2) | LEDGER; at version 15 PAYMENT | amount paid | the issuer's own event |
| 6 | `LIMIT_SET` (version 5) | AUTH | the request limit, a number of requests | the issuer's own event |
| 7 | `ADVICE` (version 6) | APPROVAL | the advised amount, not used after the check; in version 17 compared with the recorded one | the network's message about an approval it gave for the issuer; no published message was read for it |
| 8 | `REVERSAL` (version 7) | APPROVAL | the total reversed of the approval so far (`approval-parts-design.md` §4) | the merchant's cancellation; no ATICA message is claimed for it |
| 11 | `REFUND` (version 9) | REFUND | the amount given back (`refunds-design.md` §4) | the merchant's refund; no ATICA message is claimed for it |
| 12 | `CREDENTIAL` (version 12) | AUTH | the limit of a virtual card, else 99,999,999 | the issuer's own event |
| 17 | `LATE_ANSWER` (version 17) | AUTH | the amount the issuer names | the issuer's answer after the network has answered (`stand-in-complete-design.md` §3); no published message was read for it |
| 9 | `DISPUTE_CLAIM` (version 11) | DISPUTE | the claimed amount (`disputes-design.md` §4.2) | the cardholder's billing error notice |
| 10 | `DISPUTE_VERDICT` (version 11) | DISPUTE | the amount found in error | the issuer's own event |
| 14 | `PAYOUT_REQUEST` (version 14) | PAYOUT, the account's request place | 1 (`credit-balance-design.md` §4) | the cardholder's request to the issuer |
| 15 | `REFUND_TAKE_BACK` (version 14) | REFUND | the amount of the refund (`credit-balance-design.md` §4) | the merchant's correction of a refund; no ATICA message is claimed for it |
| 20 | `PAYMENT_RETURN` (version 15) | PAYMENT | amount of the payment that came back | the issuer's own event |
| 16 | `RATE_OFFER` (version 16) | OFFER | the least amount of a purchase that belongs to the offer | the issuer's own event |

An authorization request is one `AUTH_DECIDE` leg and one `AUTH_RECORD` leg, in that order. The message names are correspondences, not claims of conformance (§13).

**Payload of `ACCOUNT_OPEN`.** Byte 0: `cycle_day`, `u8`. Bytes 1 to 63: zero; in version 8 bytes 2 and 3 are `rate`, `u16` (`interest-design.md` §4).

**Payload of `LIMIT_SET`** (version 5). 64 zero bytes.

**Payload of `ADVICE`** (version 6) **and of `REVERSAL`** (version 7). The first five fields of the next table, then 48 zero bytes.

**Payload of `CREDENTIAL`** (version 12). Action, kind, last good month and merchant (`tokens-design.md` §3.2).

**Payload of `AUTH_DECIDE`, `AUTH_RECORD` and `CLEARING`.**

| Payload off | Type | Field | Meaning |
|---|---|---|---|
| 0 | u32 | `account_slot` | `auth(a)` of the account |
| 4 | u32 | `approval_slot` | `approval(a, n)` of the request |
| 8 | u32 | `merchant` | merchant number; carried, not interpreted |
| 12 | u16 | `mcc` | merchant category code; carried, not interpreted |
| 14 | u16 | `issuer` | issuer the message is routed to; read only on `AUTH_DECIDE` and, in version 17, on `LATE_ANSWER` |
| 16 | 48 × u8 | — | zero; in version 6, on `AUTH_DECIDE` and `AUTH_RECORD`, a `u32` `answer_ms` at 16 and 44 zero bytes from 20 (`stand-in-design.md` §3); in version 7 the first two bytes of a `CLEARING` are `part` and `more` (`approval-parts-design.md` §4); in version 10, on `AUTH_DECIDE` and `AUTH_RECORD`, the presentation at 20 to 31 and 32 zero bytes from 32 (`front-of-path-design.md` §2); in version 13, on the same two, `kind` at 33 and `first` at 34 and 35 (`approval-kinds-design.md` §4); in version 17, on `LATE_ANSWER`, `answer_ms` at 16 and 44 zero bytes from 20 (`stand-in-complete-design.md` §3) |

That of a `REFUND` (version 9) is in `refunds-design.md` §4, those of a `PAYOUT_REQUEST` and a `REFUND_TAKE_BACK` (version 14) are in `credit-balance-design.md` §4. That of a `RATE_OFFER` (version 16) is in `second-rate-design.md` §4.3, with what is tested of it.

**Payload of `PAYMENT`** (version 2; at version 15, with that of `PAYMENT_RETURN`, `payments-design.md` §4.3).

| Payload off | Type | Field | Meaning |
|---|---|---|---|
| 0 | u32 | `account_slot` | `auth(a)` of the account that is paid |
| 4 | u16 | `payment_number` | `0 ..= 65,534`; tells the account's payments apart (§5.6) |
| 6 | 58 × u8 | — | zero |

### 3.3 Acceptance: host checks

Records are read in stream order. For each, the first failing check below sends it to the dead letters with that reason and `dlq_op_index = 0xFF`, and it has no other effect: a rejected CHECKPOINT is no barrier and does not count as the last accepted one, and a rejected TICK is neither effective nor ignored. These are the checks of `abi-design.md` §5.

| Order | Check fails when | Reason |
|---|---|---|
| 1 | `record_flags` bit 0 is set and the CRC does not match | 4 |
| 2 | `status_flag` is `0x02` / is `0xEE` / is none of `0x01`, `0x02`, `0xEE`, `0xFC`, `0xFE`, `0xFF` | 3 / 1 / 2 |
| 3 | `record_flags` bits 1 to 7, `dlq_op_index`, `dlq_reason` or any `op_scratch` byte is not zero | 5 |
| 4 (control) | `layout_id`, `domain_id`, `category_code`, `primary_value`, `secondary_value` or a payload byte is not zero | 10 |
| 5 (CHECKPOINT) | `sequence_id` is not greater than that of the last accepted CHECKPOINT (0 before the first) | 9 |
| 6 (data) | `layout_id` is neither `1 ..= 5` nor `0xA0` | 6 |
| 7 (data) | `layout_id` is not `0xA0` | 7 |
| 8 (data) | `domain_id >= slot_count` | 8 |

A control record that passes is accepted: a TICK acts as §6 says, a CHECKPOINT commits the table as it stands and changes no slot, and END_OF_STREAM ends the run. Only an accepted CHECKPOINT commits a table; neither END_OF_STREAM nor the end of the input does. Nothing after an accepted END_OF_STREAM is applied. A stream without one ends at its last complete record. When 1 to 127 bytes follow that record, they are not a record: every complete record is applied, no byte of the partial one affects egress, the dead letters or a slot, and the run does not end as complete, because the program that reads the input fails. A program that knows the length of its input may refuse it before the first record instead. A control record without `CRC_PRESENT` passes check 1.

### 3.4 Acceptance: application checks

A data record that passes §3.3 is dead-lettered with reason 11 and `dlq_op_index = 0`, before any slot changes, unless all of these hold:

1. `CRC_PRESENT` is set.
2. `OPEN_NS <= timestamp_ns < END_NS`.
3. `category_code` is 1, 2, 3 or 4, or, in version 2, 5, or, in version 5, 6, or, in version 6, 7, or, in version 7, 8, or, in version 9, 11, or, in version 11, 9 or 10, or, in version 12, 12, or, in version 14, 14 or 15, or, in version 15, 20, or, in a run with `OFFERS = 1`, 16, or, in version 17, 17.
4. `domain_id` is a slot of the kind §3.2 names for that record kind.
5. `1 <= primary_value <= MAX_AMOUNT`, in version 13 from 0 on for a request that extends another, for a `LIMIT_SET` `1 <= primary_value <= 65,535`, and `secondary_value = 0`. In version 12 an authorization leg may carry one of the numbers of its account there, and a `CREDENTIAL` has to (`tokens-design.md` §3). In version 21 an `ACCOUNT_OPEN` and every authorization leg have to as well (`card-numbers-design.md` §3, §5).
6. For `ACCOUNT_OPEN`: `1 <= cycle_day <= 28` and, in version 8, `rate <= 10,000`.
7. For `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING`, `ADVICE` and `REVERSAL`: `account_slot` is an AUTH slot, `approval_slot` is an APPROVAL slot, and both name the same account `a`.
8. For `AUTH_DECIDE`: `domain_id = account_slot`. For `AUTH_RECORD`, `CLEARING`, `ADVICE` and `REVERSAL`: `domain_id = approval_slot`.
9. For `PAYMENT`, up to version 14 (then `payments-design.md` §4.3, also for `PAYMENT_RETURN`): `account_slot + A = domain_id`, computed exactly, so that both name the same account `a`, and `payment_number <= 65,534`.
10. Every payload byte §3.2 lists as zero is zero, and in version 7 the `part` of a `CLEARING` is at most 31 and its `more` 0 or 1. In version 10 the presentation of an authorization leg has the form of `front-of-path-design.md` §2. In version 13 the `kind` and `first` of a request are as `approval-kinds-design.md` §4 says.

What a `REFUND` (version 9) has to satisfy is in `refunds-design.md` §4, and what the two kinds of version 14 have to is in `credit-balance-design.md` §4.
11. In version 10 an authorization leg proves or claims what its presentation asks for; one that is refused by `front-of-path-design.md` §3 fails here, after every other check.
11. For `DISPUTE_CLAIM` and `DISPUTE_VERDICT`: what `disputes-design.md` §4.2 asks.

All failures share reason 11, so their order cannot be observed. A leg that passes is *well addressed*: its account and slot agree, and its request number where it has one. Amounts such as 0 and `2^64 − 1`, which reads as −1, fail test 5, so a payment never raises what an account owes.

### 3.5 Output records

- **Dead letters.** The input record byte for byte, except byte 45 (`dlq_op_index`) and bytes 46 to 47 (`dlq_reason`). The CRC is not recomputed. In version 21 the dead letter of an authorization leg repeats the resolved record (`card-numbers-design.md` §5.4).
- **Egress.** An approved `AUTH_DECIDE` leg (§5.2), byte for byte, except `status_flag = 0x02` and `record_crc32` recomputed over the changed record. In version 21 the leg is the resolved one, which names the account (`card-numbers-design.md` §5.4).

Each of the two outputs is a sequence of 128-byte records in stream order, with nothing before, between or after them. No other record is written anywhere. A table is `slot_count × 64` bytes in slot order; how a table is kept in files is the engine's affair.

### 3.6 Known-answer record

`A = 1,000`, `C = 1`, `N = 256`, `I = 4`. `AUTH_DECIDE` for account 41, request number 7, 12,345 cents, message 1,008, at 2028-01-01T09:30:00Z (`1,830,331,800,000,000,000`), merchant 77, category 5411, issuer 2. Account slot 42, approval slot 13,504.

```
f00300000000000000f0191813a56619
2a000000020001a03930000000000000
000000000000000068c01b9801000000
00000000000000000000000000000000
2a000000c03400004d00000023150200
00000000000000000000000000000000   (three times)
```

`record_crc32 = 0x981BC068`. As an egress record its status is `0x02` and its CRC `0x09C70499`.

**A payment** (version 2). `A = 2`: `PAYMENT` of 10,000 cents to account 0, payment number 0, message 9, at 2028-01-24T18:30:00Z (`1,832,351,400,000,000,000`). Ledger slot 3, account slot 1. It is the payment of §10.2.

```
09000000000000000090b0dce3d16d19
03000000050001a01027000000000000
0000000000000000efcdb29701000000
00000000000000000000000000000000
01000000000000000000000000000000
00000000000000000000000000000000   (three times)
```

`record_crc32 = 0x97B2CDEF`.

## 4. Slots

Every slot is 64 bytes and starts as zeros. **Reserved bytes are zero at all times.** The column "By" says when a field is written: *I* at intake, *S* at settlement. No other bit of `legs` and `flags` than those named is ever set. In a run whose `R` is below the version of a field's mark, the field is reserved.

### 4.1 Zones

AUTH, APPROVAL, in version 2 LEDGER and in version 11 DISPUTE are the kinds a record can address; in version 9 REFUND is one more (`refunds-design.md` §5.1). They share one zoning, so that a writer at intake owns the same bytes in all of them:

| Bytes | Zone | Written at intake by |
|---|---|---|
| `0..32` | issuer | the issuer's decision and record keeping, on AUTH and APPROVAL; claims and verdicts, on DISPUTE (version 11, `0..27`) |
| `32..40` | network | the intake of payments, on LEDGER (version 2); the counters of stand-in, on AUTH (version 6); nothing on APPROVAL, where settlement writes the first four bytes from version 9 on; on DISPUTE two numbers and an amount that settlement writes (version 11, `32..40`) |
| `40..48` | slack | the request limit, on AUTH (version 5) and in bytes 44 and 45 of APPROVAL (version 13); nothing in the other bytes of APPROVAL, of which 40 to 43 are held for a rule added to a running year; nothing on LEDGER, where settlement keeps the sum of daily balances (version 8) |
| `48..64` | settlement; on AUTH in version 12 network and issuer, at intake (`tokens-design.md` §4.1) | nothing |

PAYMENT (version 15) is a kind that a record addresses too: the issuer writes its bytes `0..32`, and settlement the rest, some of it in the zone `40..48` (`payments-design.md` §4.4). HISTORY (version 15) is written at settlement only.

OFFER (version 16) is a kind that a record can address too: the issuer writes its bytes `0..10`, and settlement the others that are used, two of its fields in the zones `0..32` and `40..48` among them (`second-rate-design.md` §4.4). OFFER_STATEMENT is written like STATEMENT.

WORLD and STATEMENT are written at settlement only, in any byte. In version 13 settlement also writes `request_amount`, `first_day` and bit 6 of `legs` of an approval (`approval-kinds-design.md` §5). LEDGER is written at settlement in any byte but `38..40`, and at intake in `32..40` only. In version 3 settlement also leaves the five highest bits of byte 37 as they are (§4.4). At version 15 no record addresses a LEDGER slot, and `32..40` is settlement's.

### 4.2 WORLD

| Off | Type | Field | By | Meaning |
|---|---|---|---|---|
| 0 | u64 | `run_tag` | S | `RUN_TAG`, from the first accepted TICK on |
| 8 | u64 | `last_settle_ns` | S | timestamp of the last effective TICK; 0 before the first |
| 16 | u32 | `windows_settled` | S | effective TICKs so far, modulo `2^32` |
| 20 | u32 | `days_closed` | S | days closed so far |
| 24 | u32 | `ticks_ignored` | S | accepted TICKs that were not effective, modulo `2^32` |
| 28 | u32 | `recon_breaks` | S | account windows whose provisional holds did not match the approvals (§6.2) |
| 32 | 32 × u8 | reserved | — | in version 17 `standin_breaks`, a u32, at 32 (`stand-in-complete-design.md` §4) |

### 4.3 AUTH

| Off | Type | Field | By | Meaning |
|---|---|---|---|---|
| 0 | u8 | `status` | I | 0 not open, 1 open |
| 1 | u8 | `cycle_day` | I | day of the month on which the cycle closes, 1 to 28 |
| 2 | u16 | `window_base` | S | request number of decision log entry 0; every lower number is decided for good |
| 4 | u16 | `window_next` | I | one more than the highest request number offered, never below `window_base` |
| 6 | u16 | `rate` | I | version 8: the annual percentage rate in hundredths of a percent (`interest-design.md` §4) |
| 8 | i64 | `open_to_buy` | I, S | credit limit minus posted balance minus confirmed holds, as each settlement step leaves it; an opening adds the limit (§5.1) |
| 16 | u64 | `decision_log` | I, S | entry `i` in bits `4i ..= 4i + 3`: 0 or the response code of request `window_base + i` |
| 24 | u32 | `credit_limit` | I | cents |
| 28 | u32 | `holds_window` | I, S | sum of the amounts the issuer approved in this window |
| 32 | u32 | `standin_sum` | I, S | version 6: cents approved by the network since the last step that closed a day (`stand-in-design.md` §4) |
| 36 | u16 | `network_next` | I | version 6: one more than the highest request number the network has seen |
| 38 | u8 | `standin_count` | I, S | version 6: number of approvals in `standin_sum`; in version 17 in bits 0 to 4, with the day of the block in bits 5 to 7 (`stand-in-complete-design.md` §4) |
| 39 | u8 | `entry_points` | I, S | version 20: points that requests without proof have used since the last cycle close (`entry-limits-design.md` §2.2) |
| 40 | u16 | `request_limit` | I | version 5: the request limit; 0 when there is none (`mid-year-rule-design.md` §3) |
| 42 | u16 | `cycle_requests` | I, S | version 5: requests taken as within the limit since the last cycle close, or since the limit was set |
| 44 | u16 | `limit_next` | I | version 5: one more than the highest request number tested against the limit |
| 46 | u16 | `stated_day` | I | version 18: the day of the timestamp of the `ACCOUNT_OPEN`, 1 for the day before the range; 0 while the account is not open (`account-openings-design.md` §3). Reserved below |
| 48 | 16 × u8 | reserved | — | |

### 4.4 LEDGER

| Off | Type | Field | By | Meaning |
|---|---|---|---|---|
| 0 | i64 | `posted_balance` | S | what the account owes; negative when the account is in credit |
| 8 | i64 | `confirmed_holds` | S | sum of the holds of the account's open approvals |
| 16 | i64 | `cycle_purchases` | S | purchases posted since the last cycle close |
| 24 | u16 | `cycles_closed` | S | statements cut so far; index of the current cycle |
| 26 | u16 | `cycle_purchase_count` | S | number of postings in `cycle_purchases` |
| 28 | 4 × u8 | reserved | — | in version 17 `block_first`, a u16, at 28 (`stand-in-complete-design.md` §4); in version 18 `opening_day`, a u16, at 30: the day from which the account counts as open, 1 for the day before the range, and 0 while no step has found it open (`account-openings-design.md` §3) |
| 32 | u48 | `payments_window` | I, S | version 2, up to version 14 like the two fields after it: sum of the payments taken in this window; six bytes, little-endian, unsigned. In version 3 it is bits 0 to 42 of these six bytes |
| 32 | 5 bits | `payments_owed` | I | version 3: bits 43 to 47 of the same six bytes; which of the five numbers from `payment_next − 2` down are owed |
| 38 | u16 | `payment_next` | I | version 2: one more than the highest payment number taken; 0 before the first |
| 32 | i64 | `returned_interest` | S | Version 15, in place of the three fields above: interest added in the running cycle because payments came back (`payments-design.md` §4.6) |
| 40 | i64 | `interest_sum` | S | version 8: sum of the daily balances of the running cycle, in cent-days (`interest-design.md` §4) |
| 48 | i64 | `cycle_payments` | S | version 2: payments credited since the last cycle close |
| 56 | u8 | `past_due` | S | version 2: 1 when the last statement failed its due test |
| 57 | u8 | `grace` | S | version 8: bit 0 the running cycle is charged from its first day; bit 1 the last statement was not paid in full by its due day |
| 58 | u16 | `cycle_late_fee` | S | version 3: late fee charged since the last cycle close, in cents; 0 when none |
| 60 | 4 × u8 | reserved | — | |

**The six bytes at 32 in version 3.** They are one little-endian unsigned integer of 48 bits, `payments_window + payments_owed × 2^43`. Byte 37 holds a part of both: its bits 0 to 2 are the three highest of `payments_window`, its bits 3 to 7 are the bits 0 to 4 of `payments_owed`.

Bit `k` of `payments_owed`, for `k` from 0 to 4, stands for the payment number `payment_next − 2 − k`. It is 1 exactly when that number is at least 0 and the account has had no accepted `PAYMENT` with it. So bit 0 stands for the number directly below the highest one taken, and bit 4 for the number five below it. The highest number taken, `payment_next − 1`, is never owed and has no bit. Before the first payment, and while `payment_next` is 1, all five bits are 0.

With `R = 2` the same five bits are the highest of `payments_window`, and 0 because no sum reaches them (§2.3). They are then no reserved field, and there is no `payments_owed`.

A LEDGER slot of version 3 in which a bit stands for a number below 0 is damaged and outside these rules: no stream leaves one, and §5.6 defines no outcome for a payment that meets it. The invariants do judge it (V22).

### 4.5 STATEMENT

Written once, when the cycle closes, and never changed.

| Off | Type | Field | By | Meaning |
|---|---|---|---|---|
| 0 | i64 | `previous_balance` | S | new balance of the cycle before; 0 for the first |
| 8 | i64 | `purchases` | S | purchases posted in the cycle |
| 16 | i64 | `new_balance` | S | balance at the close |
| 24 | u32 | `closing_day` | S | epoch day, the last day of the cycle |
| 28 | u32 | `cut_day` | S | epoch day of the settlement step that cut the statement; the statement counts as delivered on it |
| 32 | u32 | `due_day` | S | epoch day on which payment is due |
| 36 | u16 | `purchase_count` | S | postings in `purchases` |
| 38 | u16 | `cycle_index` | S | `c` |
| 40 | u8 | `status` | S | 1 once cut |
| 41 | u8 | `flags` | S | version 2: bit 0 `PAST_DUE`: the statement before this one failed its due test; version 8: bit 1 `NO_GRACE`: the statement before this one was not paid in full by its due day; version 11: bit 2 `IN_DISPUTE`: a dispute of the account was open at the close |
| 42 | u16 | `late_fee` | S | version 3: late fee charged in the cycle, in cents; 0 when none |
| 44 | u32 | `minimum_due` | S | version 2: the least amount to be credited after the cut and by `due_day` |
| 48 | i64 | `payments` | S | version 2: payments credited in the cycle |
| 56 | i64 | `interest_sum` | S | version 8: sum of the daily balances of the cycle, in cent-days; 0 for a cycle that was free of interest (`interest-design.md` §4) |

### 4.6 APPROVAL

| Off | Type | Field | By | Meaning |
|---|---|---|---|---|
| 0 | u8 | `legs` | I | bit 0: `AUTH_RECORD` received; bit 1: `CLEARING` received; version 6, bit 2: `ADVICE` received; in version 7 bits 3 to 5 (`approval-parts-design.md` §5); in version 13 bits 6 and 7 (`approval-kinds-design.md` §5) |
| 1 | u8 | `presentation` | I | version 10: how the card was presented and what that proved, from `AUTH_RECORD` (`front-of-path-design.md` §5.3) |
| 2 | u16 | `mcc` | I | from `AUTH_RECORD` |
| 4 | u32 | `request_amount` | I | from `AUTH_RECORD`; in version 13 also moved at settlement |
| 8 | u32 | `request_s` | I | stored second of `AUTH_RECORD` |
| 12 | u32 | `merchant` | I | from `AUTH_RECORD` |
| 16 | u32 | `clearing_amount` | I | from `CLEARING` |
| 20 | u32 | `clearing_s` | I | stored second of `CLEARING` |
| 24 | u32 | `parts` | I | version 7: which parts were taken (`approval-parts-design.md` §5) |
| 28 | u32 | `reversed_amount` | I | version 7: the total reversed so far |
| 32 | u32 | `last_cycle_posted` | S | version 9: what was posted in the cycle `last_cycle` (`refunds-design.md` §5.2) |
| 36 | 4 × u8 | reserved (network) | — | |
| 40 | 4 × u8 | reserved (slack) | — | |
| 44 | u16 | `first_number` | I | version 13: the number that an extending request names, plus 1 (`approval-kinds-design.md` §5); reserved below |
| 46 | u16 | `first_day` | S | version 13: the day from which the longest life of an estimate counts; reserved below |
| 48 | u8 | `state` | S | below |
| 49 | u8 | `response` | S | response code (§5.3); 0 until the request's window closes |
| 50 | u8 | `flags` | S | bit 0 `NO_APPROVAL`: posted without a confirmed approval; bit 1 `OVER_CLEARED`: posted above the approved amount; in version 4 bit 2 `AFTER_END` (`approval-life-design.md` §4); in version 13 bit 3 `UNMATCHED` (`approval-kinds-design.md` §5); with `OFFERS = 1` bit 4 `IN_OFFER` (`second-rate-design.md` §6.2) |
| 51 | u8 | `last_cycle` | S | version 9: the cycle of the last posting |
| 52 | u32 | `hold` | S | cents held; not zero only while `OPEN` |
| 56 | u32 | `posted` | S | cents posted to the ledger; 0 means not posted |
| 60 | u32 | `settled_s` | S | stored second of the step that last changed `state` or `posted` |

| `state` | Name | Meaning |
|---|---|---|
| 0 | `PENDING` | no outcome yet: a leg or the decision is missing |
| 1 | `OPEN` | approved, holding `request_amount`; from version 7 on what is left of it to clear |
| 2 | `CLEARED` | posted; final |
| 3 | `DECLINED` | declined; final |
| 4 | `EXPIRED` | version 4: the hold ended because its term ran out; final |
| 5 | `REVERSED` | version 7: the hold ended with nothing posted and nothing left to claim; final |
| 6 | `SERVED` | version 13: finished because of another number of the same purchase; final |

The only transitions are `PENDING` to `OPEN`, `CLEARED` and `DECLINED`, `OPEN` to `CLEARED`, in version 4 `OPEN` to `EXPIRED`, in version 7 `OPEN` to `REVERSED`, and in version 13 `OPEN` to `SERVED`. Between two barriers an approval can take two of them. What `clearing_amount`, `clearing_s`, `flags`, `hold`, `posted` and `settled_s` mean in version 7 is in `approval-parts-design.md` §5, and what version 13 adds in `approval-kinds-design.md` §5.

The REFUND slot of version 9 is in `refunds-design.md` §5.1. What version 14 adds to it, and the PAYOUT slot, are in `credit-balance-design.md` §5.

## 5. Intake

Each accepted data record is applied to its slot at once, in stream order. The outcome of a leg is *emitted* (written to egress) or *dropped* (no output). A dropped leg may still have changed its slot. Each table covers every state of the slot.

### 5.1 `ACCOUNT_OPEN` on AUTH slot of account `a`

| Slot | Written | Outcome |
|---|---|---|
| `status = 0` | `status = 1`, `cycle_day`, `credit_limit = primary_value`, `open_to_buy = open_to_buy + primary_value`. No other field changes | dropped |
| `status = 1` (repeated opening, whatever its values) | nothing | dropped |

Before an opening, `open_to_buy` is what the account has been credited with (§6.5) minus the clearings already posted to it (§6.3), 0 when there is neither. Adding the limit keeps them, so the first decision after an opening already takes them into account.

### 5.2 `AUTH_DECIDE` on AUTH slot of account `a`

In version 6 the network's part comes with this one: `stand-in-design.md` §5 has the whole order, and the bytes 32 to 38 that it writes. In version 5 the limit test of `mid-year-rule-design.md` §5.2 comes first, on every accepted `AUTH_DECIDE`. It writes bytes 42 to 45 of the slot and nothing else, and "nothing" in the table below leaves these bytes to it.

Let `n` be the request number of `approval_slot`, `x` the amount, and `i = n − window_base`. The first row that applies decides:

| Case | Written | Outcome |
|---|---|---|
| `n < window_base`: its window has closed, or it is repeated in a later window | nothing | dropped |
| `i >= 16`: beyond the decision log | `window_next = max(window_next, n + 1)` | dropped |
| log entry `i` is not 0: repeated within the window | nothing | dropped |
| otherwise | log entry `i` = code of §5.3; `window_next = max(window_next, n + 1)`; when the code is `APPROVED`, `holds_window += x` | emitted when `APPROVED` or, in version 6, `STANDIN_APPROVED`, else dropped |

The cases apply to an account that is not open as well.

At most one leg is ever emitted per approval: a second one finds its log entry taken or its number below `window_base`.

### 5.3 The credit decision and the response codes

The first test that fails gives the code:

| Order | Test | Code if it fails |
|---|---|---|
| 1 | `issuer = 1 + (a mod I)` | 4 `DECLINED_NO_ROUTE` |
| 2 | `status = 1` | 3 `DECLINED_NOT_OPEN` |
| 3 | version 5: the request is within the limit (`mid-year-rule-design.md` §5.2) | 5 `DECLINED_LIMIT` |
| 4 | `x <= open_to_buy − holds_window`, computed exactly (§2.3) | 2 `DECLINED_FUNDS` |
| — | all pass | 1 `APPROVED` |

In version 6 the issuer takes this decision only on a request that it answers in time. A late request with the right issuer gets the network's answer instead (`stand-in-design.md` §5.1).

In version 10 a request that is refused for its presentation comes to none of these tests. It is a dead letter and has no response code (`front-of-path-design.md` §5.1).

In version 12 a number is tested directly after the route: a token by the network, whether or not the issuer is late, and a virtual card by the issuer. One that is not good gets code 9, `DECLINED_CREDENTIAL`. The merchant and the amount of a virtual card are tested after the request limit and before the credit, and a refusal is code 10, `DECLINED_CONTROL` (`tokens-design.md` §5.2).

In version 20 the network tests a request in time that is only claimed against a ceiling and against the points of the cycle. The refusal is code 11, `DECLINED_ENTRY`, and stands behind the request limit and before the controls of a virtual card (`entry-limits-design.md` §4).

`open_to_buy` may be negative. An amount equal to what is left is approved. There is no over-limit tolerance and no partial approval. In version 13 a request for 0 passes the fourth test whatever is open to buy (`approval-kinds-design.md` §6).

Code 15, `UNLOGGED`, is never written to the log. Settlement gives it to a request that its window passed over without a log entry (§6.2): the request was beyond the log's sixteen entries, or its `AUTH_DECIDE` leg had not arrived. It counts as declined. Codes 6 and 7 are the answers of the network in version 6 (`stand-in-design.md` §5.1). Code 12 is an approval by the network that the issuer's late yes confirms, in version 17 (`stand-in-complete-design.md` §4). Code 11 is a refusal by the limits of the entry method, in version 20 (`entry-limits-design.md` §4). Codes 8, 13 and 14 are reserved, below version 20 code 11 is too, below version 17 code 12 is too, below version 12 codes 9 and 10, below version 6 codes 6 and 7, and below version 5 code 5.

### 5.4 `AUTH_RECORD` on APPROVAL slot

| Slot | Written | Outcome |
|---|---|---|
| `legs` bit 0 clear, whatever `state`, `response` and bit 1 | `legs` bit 0 set, `mcc`, `request_amount`, `request_s`, `merchant`; in version 13 also bits 6 and 7 of `legs` and `first_number` (`approval-kinds-design.md` §6) | dropped |
| `legs` bit 0 set | nothing; in version 13 `first_number` while it is 0 | dropped |

### 5.5 `CLEARING` on APPROVAL slot

In version 7 `approval-parts-design.md` §6 stands in place of this table. It also has the intake of a `REVERSAL`. That of a `REFUND` (version 9) is in `refunds-design.md` §6, those of version 14 are in `credit-balance-design.md` §6.

| Slot | Written | Outcome |
|---|---|---|
| `legs` bit 1 clear, whatever `state`, `response` and bit 0 | `legs` bit 1 set, `clearing_amount`, `clearing_s` | dropped |
| `legs` bit 1 set (a second presentment, whatever its amount) | nothing | dropped |

A clearing is never judged at intake. Settlement decides what it means.

### 5.6 `PAYMENT` on LEDGER slot of account `a` (version 2, up to version 14)

At version 15 a payment has a slot of its own, and `payments-design.md` §5 takes the place of this section.

Let `m` be the `payment_number` and `x` the amount.

| Slot | Written | Outcome |
|---|---|---|
| `m >= payment_next`: *taken* | `payments_window += x`, `payment_next = m + 1`; in version 3 also `payments_owed` | dropped |
| version 3, `m < payment_next` and `m` is an owed number: *taken out of turn* | `payments_window += x`; the bit of `m` in `payments_owed` is set to 0. `payment_next` stays | dropped |
| `m < payment_next` otherwise: repeated, or overtaken and lost | nothing | dropped |

- A payment that is taken counts in full, in turn or out of turn. Any number of payments may be taken in one window, also with equal timestamps, and numbers may be left out. Of the numbers 5, 3, 4 in one window only 5 is taken with `R = 2`, and all three in version 3.
- **What a taken payment does to `payments_owed`** (version 3) follows from the meaning of the bits (§4.4) and the new `payment_next`. Among the five numbers below `m`, those that `m` has just passed over are owed. Those that were owed before stay owed. Those that the account has had are not owed, the one that was the highest until now included, and neither is a number below 0. A number that was owed and is now more than five below the highest has no bit any more, and is never owed again. The LEDGER slot before the payment and the payment itself decide all of this.
- **Five is a count of numbers**, not of payments. Payment 10 is lost once payment 16 has been taken, even if no payment 11 to 15 ever comes. Once payment 15 has been taken and none with a higher number, payment 10 is still owed.
- **A lost payment** changes no slot. It is accepted, so it is not dead-lettered either: only the stream shows that it was there.
- **One credit per number.** A payment with a number that the account has had is a repeat, whatever its amount, also when that number was taken out of turn. The number `payment_next − 1` is always one.
- A payment that was taken out of turn belongs to the window in which its own record stands. Settlement credits it like any other payment of that window (§6.5).
- A payment is never judged at intake: the LEDGER slot does not say whether the account is open, nor what a statement asks for.

## 6. Settlement

### 6.1 What a TICK does

At an accepted TICK with timestamp `S`:

1. `WORLD.run_tag = RUN_TAG`.
2. The TICK is **effective** when `START_NS <= S <= END_NS` and `S > WORLD.last_settle_ns`. Otherwise `WORLD.ticks_ignored += 1` and nothing else happens: the window stays open. (The first TICK after a change from version 5 to 6 also levels `AUTH.network_next`, effective or not: `year-change-design.md` §5.)
3. An effective TICK performs, in this order and over the whole table:
   1. for every account in ascending order, the window close (§6.2), then the approvals (§6.3), then, in version 2, the payments (§6.5);
   2. for every closed day in ascending order, in version 2 the day's due tests (§6.5), in version 3 each with the late fee it brings (§6.6), then its cycle closes (§6.4);
   3. for every account, `AUTH.open_to_buy = credit_limit − posted_balance − confirmed_holds`, at version 15 less the held money of its payments (`payments-design.md` §9);
   4. on WORLD, `last_settle_ns = S` and `windows_settled += 1`.

An effect of a leg on any slot but its own is therefore seen from the settlement step that ends its window, not before. In particular a hold is released and a clearing is posted up to one window after the clearing arrives, and a payment frees open-to-buy up to one window after it arrives.

### 6.2 Window close of account `a`

With `B = window_base` and `X = window_next`:

1. For each request number `n` from `B` to `X − 1`: `approval(a, n).response` becomes log entry `n − B` when `n − B < 16` and that entry is not 0, else 15 `UNLOGGED`. This happens whether or not the approval's `AUTH_RECORD` leg has arrived.
2. Let `T` be the sum of `request_amount` over the approvals `approval(a, B + i)`, for all 16 log entries `i` in `0 ..= 15`, whose entry `i` is `APPROVED` and whose `legs` bit 0 is set. An entry counts also when `B + i` is not below `X`. An entry with `B + i >= N` is skipped, and the slot it would name is neither read nor written. If `T` differs from `holds_window`, `WORLD.recon_breaks += 1` (once per account and step).
3. `decision_log = 0`, `holds_window = 0`, `window_base = X`.

A break in step 2 means the two legs of some request disagree about the amount, or an `AUTH_RECORD` leg is missing. The converse does not hold: disagreements that cancel within one account and window are not counted. The amount of record is always that of the `AUTH_RECORD` leg.

### 6.3 Approvals of account `a`

For each approval of the account, in ascending request number, two rules in this order, and in version 4 after them the expiry rule of `approval-life-design.md` §5. Each applies at most once per step, and each takes its conditions and operands from the slot as it stands when the rule begins: the post rule sees what the confirm rule left, and none of its own effects. The post rule has a fourth case in version 4, for a clearing that comes after the expiry (the same section). In version 7 the confirm rule and the expiry rule stay, and three rules of `approval-parts-design.md` §7 stand in place of the post rule and of what this section says of it. In version 13 the eight rules of `approval-kinds-design.md` §7 are each applied to all approvals of the account before the next one.

**Confirm.** When `state = PENDING`, `legs` bit 0 is set and `response` is not 0:

- `response = APPROVED`: `state = OPEN`, `hold = request_amount`, `LEDGER.confirmed_holds += hold`;
- any other code, 2 to 15: `state = DECLINED`. The codes 5 to 14 are treated like 2, 3, 4 and 15; no stream produces 6 to 14 below version 6, nor 5 below version 5. In version 6 code 6 is an approval by the network: it opens a hold when it is advised and else stays `PENDING` (`stand-in-design.md` §6); code 7 is a decline, and no stream produces 8 to 14. In version 12 codes 9 and 10 are declines as well, and no stream produces 8 or 11 to 14. In version 17 code 12 opens a hold like 1 (`stand-in-complete-design.md` §6), and no stream produces 8, 11, 13 or 14. In version 20 code 11 is a decline as well, and no stream produces 8, 13 or 14.

**Post.** When `legs` bit 1 is set and `posted = 0`, with `k = clearing_amount`:

| `state` after the confirm rule | Holds | Flags | New `state` |
|---|---|---|---|
| `OPEN` | `confirmed_holds −= hold`, then `hold = 0` | `OVER_CLEARED` when `k > request_amount` | `CLEARED` |
| `PENDING` | — | `NO_APPROVAL` | `CLEARED` |
| `DECLINED` | — | `NO_APPROVAL` | `DECLINED` |

and in every case `posted = k`, `LEDGER.posted_balance += k`, `LEDGER.cycle_purchases += k`, `LEDGER.cycle_purchase_count += 1`.

Up to version 6 `settled_s` becomes the stored second of `S` whenever a rule applied, and `flags` is written once, by the step that posts, and no later step changes it, but for `UNMATCHED`, which a later step can add from version 13 on (`approval-kinds-design.md` §7), and `UNREPORTED` of version 17 (`stand-in-complete-design.md` §10); no step clears a mark. A settlement step changes only bytes that §6 names, and those that `approval-life-design.md` §5 names in version 4, `mid-year-rule-design.md` §6 in version 5, `stand-in-design.md` §6 in version 6, `approval-parts-design.md` §7 in version 7, `interest-design.md` §6 in version 8, `refunds-design.md` §7 in version 9, `disputes-design.md` §5 to §10 in version 11, `approval-kinds-design.md` §7 in version 13, `credit-balance-design.md` §7 in version 14, `payments-design.md` §6 in version 15 and `second-rate-design.md` §6 with `OFFERS = 1`. A leg changes only bytes that §5 names, those that `mid-year-rule-design.md` §4 and §5.2 name in version 5, those that `stand-in-design.md` §5 names in version 6, those that `approval-parts-design.md` §6 names in version 7, `AUTH.rate` in version 8, those that `refunds-design.md` §6 names in version 9, in version 10 the byte of `front-of-path-design.md` §5.3, in version 11 bytes `0..27` of a DISPUTE slot, in version 12 those that `tokens-design.md` §4.2 and §5.4 name, in version 13 those that `approval-kinds-design.md` §6 names, in version 14 those that `credit-balance-design.md` §6 names, in version 15 those that `payments-design.md` §5 names, and with `OFFERS = 1` the first ten bytes of an OFFER slot. A settlement step of version 12 also ends numbers (`tokens-design.md` §4.3), and one of version 20 sets `entry_points` and `card_left` (`entry-limits-design.md` §2.3 and §5.2).

Consequences:

- A clearing is posted in full at the first settlement step after it arrives, whatever the approval's state, also above the approved amount and also when the account is not open. It is flagged, never lost.
- The presentment is final: a clearing below the approved amount releases the whole hold.
- A request and its clearing that arrive in one window are confirmed and cleared in the same step.
- An approval cleared without a confirmed approval stays `CLEARED` when the missing leg or decision arrives later, and no hold is created. It keeps the flag `NO_APPROVAL`.
- An approved request whose `AUTH_RECORD` leg arrives in a later window is confirmed, and its hold created, at the step that ends that later window.

### 6.4 Day boundary: cycle close and statement

**Closed days.** Let `p = WORLD.last_settle_ns`, or `START_NS` when that is 0. The step closes every epoch day `d` with `p / DAY_NS <= d < S / DAY_NS`. `WORLD.days_closed` rises by their number. An ordinary step closes none, a step at 00:00 UTC closes one, and a step after missing TICKs may close several. The first effective TICK at `START_NS` closes none.

In version 8 each closed day adds to `LEDGER.interest_sum` before its due tests, and a second test, of the full balance, follows that of the minimum payment (`interest-design.md` §6). With `OFFERS = 1` there are two sums and a test for each balance, and a cycle close can end an offer (`second-rate-design.md` §6).

In version 11 both tests, the fee and the day's addition leave out what is in dispute, and a dispute whose last day closes ends after the day's tests and before its cycle closes (`disputes-design.md` §6 to §9).

**Cycle close.** For each closed day `d` in ascending order, and each account in ascending order with `AUTH.status = 1`, `AUTH.cycle_day = dom(d)` and `LEDGER.cycles_closed < C`, with `c = LEDGER.cycles_closed`:

| Field of `statement(a, c)` | Value |
|---|---|
| `previous_balance` | `statement(a, c − 1).new_balance`, or 0 when `c = 0` |
| `purchases`, `purchase_count` | `LEDGER.cycle_purchases`, `LEDGER.cycle_purchase_count` |
| `new_balance` | `LEDGER.posted_balance` |
| `closing_day` | `d` |
| `cut_day` | `S / DAY_NS` |
| `due_day` | below |
| `cycle_index`, `status` | `c`, 1 |
| `payments` (version 2) | `LEDGER.cycle_payments` |
| `minimum_due` (version 2) | the minimum payment for `new_balance` and, in version 3, `late_fee` (§6.5) |
| `flags` (version 2) | `PAST_DUE` when `LEDGER.past_due = 1`, else 0 |
| `late_fee` (version 3) | `LEDGER.cycle_late_fee` |
| `interest_sum`, bit 1 of `flags` (version 8) | `interest-design.md` §6.4, which also adds the interest of the cycle to the balance before `new_balance` is taken |

then `LEDGER.cycle_purchases = 0`, `LEDGER.cycle_purchase_count = 0`, `LEDGER.cycles_closed = c + 1`, in version 2 `LEDGER.cycle_payments = 0` and `LEDGER.past_due = 0`, in version 3 `LEDGER.cycle_late_fee = 0`, in version 5 `AUTH.cycle_requests = 0`, and in version 8 `LEDGER.interest_sum` and `LEDGER.grace` as `interest-design.md` §6.4 says.

- No stream brings an account past `C` closes: it closes at most once per calendar month, and `C` counts the months of the range. In a table whose `cycles_closed` already equals `C`, a closed day that is the account's cycle day closes nothing: the step skips the close and writes no statement. A table in which `cycles_closed` of any account exceeds `C` is damaged and outside these rules: §6 defines no outcome for a TICK that finds it, and a program may stop there. The invariants do judge it (V3).
- In version 2 a `LEDGER.past_due` other than 0 and 1 at a cycle close is outside these rules too: no stream leaves one, and §6 defines no `flags` for the statement that is cut from it. The invariants do judge it (V20).
- Everything in the window that ends at midnight is posted before the day closes, so it is on that day's statement. When one step closes several cycles of an account, all its postings are among the purchases of the first and of no other, and all the payments it credits among the payments of the first and of no other; `new_balance` includes them on each. A late fee that the step charges before its first close of the account is on the first of these statements in the same way.
- A statement is cut for every open account in every cycle, also with a zero balance.
- The first cycle runs from the opening to the first cycle day, and may be short. Up to version 17 an account opened in a window that closes several days takes part in all of them, also in those before its opening: `status` is read at the step, and no slot stores when an account was opened. In version 18 a closed day closes a cycle only when it lies after the account's opening day (`account-openings-design.md` §5.2).
- Purchases posted, payments credited and a late fee charged after an account's last cycle close of the range stay in `cycle_purchases`, `cycle_payments` and `cycle_late_fee` and are on no statement of the run.

**Due date.** Let `e` be the account's due day of the month: `cycle_day + 23` when `cycle_day <= 5`, else `cycle_day − 5`. `due_day` is the earliest epoch day that is at least `cut_day + 21` and whose `dom` is `e`.

`e` lies between 1 and 28, so it exists in every month and is the same for every cycle of the account, as 12 CFR 1026.7(b)(11)(i)(A) requires. The bound of 21 days after delivery is that of 12 CFR 1026.5(b)(2)(ii)(A)(1), with the statement delivered on `cut_day`. When the statement is cut on the day after `closing_day`, the due date is 23 to 26 days after closing.

**Content.** The statement carries a part of what 12 CFR 1026.7(b) asks for: the previous balance ((b)(1)), the closing date and new balance ((b)(10)), the due date ((b)(11)(i)(A)) and, in version 2, the minimum payment ((b)(13)). In version 2 it also carries the payments of the cycle as one sum. The new balance is that of the closing date when the day is closed by the step at its end; a later step includes everything it has posted itself. The purchases that belong to it are the account's approvals posted by the settlement steps after the one that cut the previous statement, up to and including the one that cut this statement; for the first statement, all approvals posted so far; for a statement cut by the same step as the one before it, none. In version 3 it carries the late fee of the cycle, which is also the total of fees for the statement period because there is no other fee; the total for the calendar year to date follows from the account's statements (§6.6) ((b)(6)(iii)). In version 8 it carries the interest of the cycle as well, by the sum it is computed from (`interest-design.md` §7). Other fees have no counterpart until the rest of the account is specified (§12).

**What it leaves out.** The card year does not claim a complete Regulation Z statement. Four things that 12 CFR 1026.7(b) asks for are left out on purpose (`../decisions/regulation-z-gaps.md`):

- *The seller's name and the place of each purchase*, (b)(2) with 12 CFR 1026.8(a)(1)(ii). The place may be omitted for some purchases, such as an internet or telephone order; the name may not. An approval gives the amount and the time of a purchase and the merchant's number.
- *Each single payment* of version 2, (b)(3). The clause wants the amount of each credit, and comment 7(b)(3)-3 says that a total is not required; the statement has only the total. The single payments are in the stream and not in the table. The clause also wants the date of each credit, unless a delay in crediting causes no charge. With `R = 2` nothing is ever charged, so the dates may be left out. With `R = 3` a payment credited one step later, across the end of the due day, can cost a late fee, so the clause asks for the dates and the statement lacks them. In version 8 a day later can also cost a day of interest.
- *An address for notices of billing errors*, (b)(9). The clause also allows it on a billing rights statement, which the card year does not have either.
- *The repayment warnings and estimates*, (b)(12), at every version. The clause does not make them depend on interest being charged; it exempts, among others, a cycle whose minimum payment pays the whole balance.

**The late fee that may be imposed (version 3).** 12 CFR 1026.7(b)(11)(i)(B) asks each statement for the amount of the late fee that a late payment may bring, and lets an issuer whose fee varies state the highest one with an indication that it could be lower. In version 3 a program that shows a cut statement as text names the greater of `LATE_FEE_FIRST` and `LATE_FEE_REPEAT`, in words that say it is the most the fee can be, on every cut statement: also on one that asks for no minimum payment, and also when both amounts are 0. In the card year's own text form these words are `late fee up to` with the amount in cents behind them (`../proof/proof-design.md` §2).

The figure is that of the run, not of the account: which of the two amounts would apply, and whether the minimum caps it, depends on the account's statements (§6.6), and the text does not say it. It follows from the run parameters alone, so it stands in no slot, and no digest and no comparison of tables depends on it. The place beside the due date that (b)(13) asks for is not claimed. Versions 1 and 2 have no late fee and name none.

### 6.5 Payments and the minimum payment (version 2)

**Credit.** For each account, with `k = LEDGER.payments_window`: `posted_balance −= k`, `cycle_payments += k`, `payments_window = 0`. In version 3 `k` is the value of bits 0 to 42 alone, and `payments_owed` stays as it is: a number that is owed before the step is owed after it. At version 15 the payments that are credited are those whose slots say that they are not credited yet, after those that came back are taken back (`payments-design.md` §6). With `OFFERS = 1` the credited amount is divided between two balances whose sum is `posted_balance` (`second-rate-design.md` §6.3). This happens whether or not the account is open, whatever it owes, and whether or not a statement has been cut.

**Minimum payment.** For a balance `b` and a late fee `f`, with division truncating:

- 0 when `b <= 0`;
- else the least of `b`, `MAX_AMOUNT` and the greater of 2,500 cents and `b / 100 + f`.

Here `f` is the `late_fee` of the same statement in version 3, and 0 in a run with `R = 2`. The fee is also part of `b`, since it was posted to the balance. In version 8 the interest of the cycle joins it, `b / 100 + f + i` (`interest-design.md` §6.5), with `OFFERS = 1` that of both balances (`second-rate-design.md` §6.7), and at version 15 the interest that returned payments added in it (`payments-design.md` §8.5).

So without a fee a balance up to $25.00 is due in full, $300.00 asks for $25.00, and 250,100 cents ask for 2,501. A balance of 603,000 cents that contains a late fee of 3,000 asks for 6,030 + 3,000 = 9,030. Without a fee the bound `MAX_AMOUNT` is reached from a balance of 9,999,999,900 cents, a hundred times the greatest credit limit; with it, one payment can always pay the minimum.

**Due test.** For each closed day `d` in ascending order, and each account with `cycles_closed >= 1`, let `z` be the account's last statement, `statement(a, cycles_closed − 1)`, with `cycles_closed` as it stands when the day is processed. When `z.due_day = d` and `LEDGER.cycle_payments < z.minimum_due`, at version 15 without the payments of the cycle that came back, the test fails: `LEDGER.past_due = 1`, and in version 3 the late fee is charged (§6.6). Otherwise nothing is written.

In version 9 the test asks for less than `z.minimum_due` when refunds have lowered what is left of the statement (`refunds-design.md` §7.4).

The due test of a day comes before that day's cycle close, so it reads the payments of the cycle in which the statement was due, and the close finds the mark it copies. No stream shows the order, because an account's due day of the month is never its cycle day; a table that no stream produces can.

- **What counts.** `cycle_payments` holds exactly the payments credited after the step that cut `z`. A payment credited by that step or an earlier one is on `z` and has already lowered the balance its minimum is computed from; it does not count again.
- **Day of receipt.** A payment is received on the day in which its window ends, or, when the window ends at 00:00 UTC, on the day that this ends. It counts for due day `d` when it is credited by the step that closes `d` or by an earlier one. In a well-formed stream these are the payments stamped before 00:00 UTC of the day after `d`: the cut-off is the end of the UTC day. The payment's own timestamp decides nothing (§2.2): a payment that stands after the TICK ending a day reached the issuer after that day, whatever its stamp says. No payment that is credited is therefore credited late. The same holds for a payment taken out of turn: it is received when its own record stands in the stream, not when the payment that overtook it did, and it counts for the due days from its own window on. In a stream with missing TICKs everything the late step credits is in time, which never harms the cardholder.
- **One test per statement.** A statement whose due day comes after the next cycle close, or after the range, is never tested. The first happens only when a statement is cut late. The next statement then asks for a minimum on the whole balance.
- **What the mark does.** `past_due` stays 1 until the next cycle close, also when a payment follows, and moves onto that statement as `PAST_DUE`. The mark itself changes no decision, no balance and no later minimum; in version 3 the late fee that comes with it does (§6.6). The amount missed is not added to the next minimum; it is part of the balance that minimum is computed from.
- **Credit balance.** A payment above what is owed is credited in full. 12 CFR 1026.11(a)(1) requires that for a credit balance above $1; here it holds for every amount. The refunds that (a)(2) and (a)(3) ask for, on the cardholder's written request and after more than six months, exist from version 14 on, where they are called payouts (`credit-balance-design.md`). Below it the balance is carried until purchases use it up. An ordinary stream reaches the second case. In the named set `year` with its default seed, 225 of the 1,000 accounts are in credit by more than $1 at some time, and account 75 stays so for 186 days from 19 April 2028. Nothing is lost by it, since the balance stands on the ledger and on every statement cut meanwhile. `posted_balance` turns negative, later purchases use it up, `open_to_buy` exceeds the credit limit by it, at version 15 once no payment behind it can come back any more, and a statement that shows it asks for no payment.
- **An account that is not open** keeps the credit, as it keeps a posted clearing. No request is approved from it before the opening, because the decision tests `status` first.

A payment credited at the step that ends its window is credited as of the day it is received whenever a step stands at the end of each day. A later step credits it without a charge to the cardholder, which 12 CFR 1026.10(a) permits. The clause is not kept for a payment that is lost because it was overtaken (§5.6): with `R = 2` that is every overtaken payment, in version 3 one whose number is more than five below the highest, and at version 15 one whose number was used before or has no slot, which is counted on the account. It is never credited, so the account keeps owing the amount, can be marked past due for it and, in version 3, can be charged a late fee, even when the payment came within the 21 days of 12 CFR 1026.5(b)(2)(ii)(A)(2). A well-formed stream has no such payment (§9).

### 6.6 Late fee (version 3)

**When.** A late fee is charged when a due test fails, by the same step and directly after the mark is set, so before any cycle close of that day. Up to version 14 nothing else charges one; at version 15 the return of a payment can (`payments-design.md` §7). In a well-formed stream this is the TICK at 00:00 UTC of the day after the due day, the first day on which the payment is late.

**How much.** Let `v = cycles_closed`, the index of the current cycle, and let `z = statement(a, v − 1)` be the statement that failed.

- The *amount* is `LATE_FEE_REPEAT` when `statement(a, j).late_fee` is not 0 for at least one `j` with `max(0, v − 6) <= j <= v − 1`, else `LATE_FEE_FIRST`.
- The *late fee* is the lesser of the amount and `z.minimum_due`.

**What it changes.** `LEDGER.cycle_late_fee` is set to the late fee, and `LEDGER.posted_balance` rises by it. No other field of LEDGER changes on its behalf. In particular a fee is no purchase: `cycle_purchases` and `cycle_purchase_count` stay as they are, no approval slot stands for it, and it writes nothing to egress.

**What follows from it.**

- **The balance.** The fee is owed like a purchase. `open_to_buy`, which the step computes at its end from `posted_balance`, is lower by it, also when that takes it below 0. Decisions of the next window see that figure.
- **The statement.** The next cycle close copies `cycle_late_fee` to that statement's `late_fee`, includes it in `new_balance` and in the minimum payment (§6.5), and sets `cycle_late_fee` to 0.
- **Which cycles count.** A late payment belongs to the billing cycle in which it may first be treated as late. That is the day after the due day, which always lies in the current cycle `v`: an account's next cycle day comes at least five days after its due day. A fee charged in cycle `w` stands on `statement(a, w)`, so the range of `j` holds the six cycles before `v`, and the repeat amount applies in the cycles `w + 1` to `w + 6`. It does not matter whether the earlier fee was itself a first or a repeat one, or was capped. In cycle `w + 7`, with no fee between, the first amount applies again. The same cycle cannot hold two fees, because a cycle contains at most one due test, and at version 15 because a second one is not charged.
- **The cap** is the whole minimum payment that was missed, not the part of it still unpaid. It is the minimum of `z`, never that of the next statement; for a fee that a return brings at version 15 it can be the lesser of the two (`payments-design.md` §7.2). In version 9 it is what refunds have left of that minimum (`refunds-design.md` §7.4).
- **One fee per failed statement.** `z` is tested once, at version 15 once more when a payment for it comes back, and fails at most once. However long its minimum stays unpaid, it brings no second fee. The next statement asks for a minimum of its own; missing that one is another event with its own fee.
- **No fee without a minimum.** A statement with a balance of 0 or less asks for 0, and a test against 0 cannot fail. An account that is charged owes something before the fee: its purchases since the cut only add to the balance of `z`, and it was credited with less than the minimum, which is at most that balance. A fee therefore never uses up a credit balance. At version 15 that holds for the fee of a due test; one that a return brings can meet an account in credit.
- **A late payment does not undo the fee.** A payment credited after the failed test lowers the balance and leaves `cycle_late_fee` alone. There is no waiver and no reversal. That holds for a payment taken out of turn as well: the fee and the mark stand even when the payment would have met the minimum had its record come before the one that overtook it. 12 CFR 1026.10(c) asks for a reversal where an issuer credits a payment too late to avoid a charge. By the day of receipt of §6.5 that happens to no payment that is credited at all, so only a payment that is lost (§5.6) leaves the clause unmet.
- **An amount of 0.** When the amount that applies is 0, the late fee is 0: the mark is set, nothing is charged, and the cycle does not count as one in which a fee was charged. With `LATE_FEE_FIRST = 0` no fee is ever charged, whatever the repeat amount.

**Statements tested late or not at all.** The rules of §6.5 decide this alone. A step after missing TICKs credits its payments before it tests, so they avoid the fee. A statement that is never tested brings none. One step never makes two due tests of one account: a statement that the step cuts is due at least 21 days after it.

**Year-to-date total of fees.** For a cut `statement(a, c)` it is the sum of `late_fee` over `statement(a, j)` for all `j <= c` whose `closing_day` lies in the same calendar year as the `closing_day` of `statement(a, c)`. The statement on which a fee stands decides its year, not the day on which it was charged: a fee for a due day in late December stands on a statement that closes in January and counts for the new year. A full calendar year then holds the 12 cycles that begin in December to November, one of the three ways comment 7(b)(6)-3.i names; the others are the cycles that begin in January to December and the calendar year to the day. The total is derived, not stored: it stands in no slot, and a program that shows a statement computes it from the account's STATEMENT slots.

## 7. Invariants

A *barrier* is an accepted CHECKPOINT of any stream, and the table as it stands there. A barrier is *clean* when no accepted data record stands between it and the last effective TICK before it, or between it and the start of the stream when there is no effective TICK before it. An accepted leg that changed nothing counts as well.

- **V1 to V13, V19, V20 and V24 to V28** need one table and the run parameters, nothing else. They hold at every barrier of every stream.
- **V14 to V16 and V21** are read from the same bytes but are claimed only at clean barriers. Whether a barrier is clean is a fact about the stream that the table does not record, so whoever checks a table alone must be told. At any other barrier they may be false without an error. A checker may evaluate them at fewer barriers than the clean ones, never at more.
- **V17** needs one table and the egress records written before the barrier. **V18**, **V23**, **V29** and **V30** need the tables of two barriers. **V22** needs one table and the accepted `PAYMENT` records of the ingress before the barrier. All of these hold at every barrier of every stream.
- **V21 and V22** read `payments_window`, which in version 3 is 43 bits wide. The five bits of `payments_owed` beside it are judged by V22 alone: a table does not show which numbers an account has had, so without the stream nothing can be said about them.
- **V19 to V23** belong to version 2. In a run with `R = 1` they are neither evaluated nor named, and V2 to V4 take `payments` and `cycle_payments` as 0 without reading them. A byte other than 0 in a version 2 field of a LEDGER slot or of a cut statement then violates V13 alone, as long as no earlier image is judged with the table. In a statement that is not cut it violates V5 as well, and against an earlier image in which the statement was cut and the byte was another it violates V18 as well.
- **V24 and V25** belong to version 3. In a run with `R <= 2` they are neither evaluated nor named, and V2 to V4 and V19 take `late_fee` and `cycle_late_fee` as 0 without reading them. A byte other than 0 in one of these two fields then violates V13 alone, with the same two exceptions, V5 and V18, as above.
- **V26 to V30** belong to version 4 and are stated in `approval-life-design.md` §6. In a run with `R <= 3` they are neither evaluated nor named.
- **VS1 to VS6** belong to version 6 and are stated in `stand-in-design.md` §9, with what version 6 changes in V8, V10, V11, V13, V16, V17 and V28; of these V8 and V11 have a further form in version 7, and V13 has one in version 8, one in version 9 and one in version 10. In a run with `R <= 5` they are neither evaluated nor named.
- **VF1 to VF4** belong to version 10 and are stated in `front-of-path-design.md` §7, with what version 10 changes in V13. In a run with `R <= 9` they are neither evaluated nor named.
- **VT1 to VT7** belong to version 12 and are stated in `tokens-design.md` §8, with what version 12 changes in V13 and VS5. In a run with `R <= 11` they are neither evaluated nor named.
- **VS7 to VS15** belong to version 17 and take the place of VS2, VS3, VS4 and VS6 there (`stand-in-complete-design.md` §13). In a run with `R <= 16` they are neither evaluated nor named.
- **VE1 to VE9** belong to version 20 and are stated in `entry-limits-design.md` §8, with what version 20 changes in V13, VF1, VF3, VT1, VT3 and VT6. In a run with `R <= 19` they are neither evaluated nor named.
- **VN1 to VN6** belong to version 21 and are stated in `card-numbers-design.md` §8. They need the list's file beside the table. In a run with `R <= 20` they are neither evaluated nor named.
- **VL1 to VL5** belong to version 5 and are stated in `mid-year-rule-design.md` §7. In a run with `R <= 4` they are neither evaluated nor named.
- **VR1 to VR8** belong to version 9 and are stated in `refunds-design.md` §8, with V2, V3, V4, V13, V20, V24, V25, VI2 and VI5 in the form of that version. In a run with `R <= 8` they are neither evaluated nor named.
- **VC1 to VC12** belong to version 14 and are stated in `credit-balance-design.md` §10, with ten invariants of lower versions in the form of that version. In a run with `R <= 13` they are neither evaluated nor named.
- **VP1 to VP8** belong to version 7 and are stated in `approval-parts-design.md` §8, with V8, V9, V11, V18 and V27 in the form of that version. In a run with `R <= 6` they are neither evaluated nor named.
- **VI1 to VI6** belong to version 8 and are stated in `interest-design.md` §8, with V2, V3, V13, V19 and V20 in the form of that version. VI5 needs the ingress before the barrier, VI6 an earlier table. In a run with `R <= 7` they are neither evaluated nor named.
- **DV1 to DV11** belong to version 11 and are stated in `disputes-design.md` §12, with the invariants above that have another form in that version. DV7 needs the ingress before the barrier, DV8 an earlier table, DV9 a clean barrier, DV10 and DV11 the table one step earlier and the ingress. In a run with `R <= 10` they are neither evaluated nor named.
- **VK1 to VK10** belong to version 13 and are stated in `approval-kinds-design.md` §10, with V11, V18, V26, V27, V29, V30, VS2, VS4, VP2 and VP6 in the form of that version. In a run with `R <= 12` they are neither evaluated nor named.
- **VY1 to VY10** belong to version 15 and are stated in `payments-design.md` §12, with V2, V3, V4, V13, V19, VI1 and VI2 in the form of that version. VY3 to VY5 and VY9 take the place of V14, V20 to V22, V24, V25 and VI5, which are not evaluated there. VY1, VY7, VY8 and VY9 need the ingress before the barrier, VY10 an earlier table. In every other run they are neither evaluated nor named.
- **VO1 to VO7** belong to version 18 and are stated in `account-openings-design.md` §8. In a run with `R <= 17` they are neither evaluated nor named.
- **VA1 to VA7** belong to version 16 with `OFFERS = 1` and are stated in `second-rate-design.md` §9, with V2, V3, V13, V18, V19 and VI2 in the form they have there. VA5 takes the place of VI5, and needs the ingress before the barrier. In every other run they are neither evaluated nor named.

The invariants do not cover the choice among the decline codes: a table with a wrong one of 2, 3, 4 and 15 satisfies them all, and one with a wrong 5 violates VL3 only where the account could not have had it. Apart from that only a replay of the stream can check the code. Nor do they show a payment that was credited after the cycle close of its own step: it stands on the next statement, every sum is right, and again only a replay tells. The same holds for a wrong mark where V20 is silent (below): V24 and V25 tie the late fee to the mark, so a wrong mark and the fee that belongs to it pass together.

| Id | Invariant | Holds at |
|---|---|---|
| V1 | For each account, `confirmed_holds` = sum of `hold` over its approvals | every barrier |
| V2 | For each account, `posted_balance` = sum of `posted` over its approvals − `cycle_payments` + `cycle_late_fee` (version 3) − sum of `payments` + sum of `late_fee` (version 3), the last two sums over its statements with `c` below both `cycles_closed` and `C` | every barrier |
| V3 | For each account, `cycles_closed <= C`; a greater value violates V3, and no other invariant, at the LEDGER slot. For each `c` below both `cycles_closed` and `C`: `statement(a, c)` has `status = 1` and `cycle_index = c`; its `previous_balance` is the `new_balance` of `c − 1`, or 0; `new_balance = previous_balance + purchases − payments + late_fee`, the last term in version 3 | every barrier |
| V4 | For each account, `posted_balance = L + cycle_purchases − cycle_payments + cycle_late_fee`, the last term in version 3, with `L` the `new_balance` of its last statement, that of the greatest `c` below both `cycles_closed` and `C`, or 0 | every barrier |
| V5 | A statement slot with `c >= cycles_closed` is all zero | every barrier |
| V6 | On each statement with `c` below both `cycles_closed` and `C`: `dom(closing_day) = cycle_day`, `closing_day < cut_day`, `due_day >= cut_day + 21`, `dom(due_day) = e` | every barrier |
| V7 | `approval(a, n).response` is not 0 exactly when `n < window_base` | every barrier |
| V8 | `hold` is not 0 exactly when `state = OPEN`; then `legs` bit 0 is set, `response = APPROVED` and `hold = request_amount` | every barrier |
| V9 | `posted` is 0 or equals `clearing_amount`; it is not 0 in state `CLEARED` and 0 in `PENDING` and `OPEN` | every barrier |
| V10 | `state = DECLINED` implies `legs` bit 0 set and `response` neither 0 nor `APPROVED`; there `posted` is not 0 exactly when `NO_APPROVAL` is set | every barrier |
| V11 | `OVER_CLEARED` implies `CLEARED` (in version 4 `CLEARED` or `EXPIRED`), `response = APPROVED`, `posted > request_amount` and `NO_APPROVAL` clear | every barrier |
| V12 | `days_closed = p / DAY_NS − START_DAY`, with `p` as in §6.4 | every barrier |
| V13 | Every reserved byte is zero, and so is every byte of a field whose mark names a version above `R` | every barrier |
| V14 | `open_to_buy = credit_limit − posted_balance − confirmed_holds` | clean |
| V15 | `decision_log = 0`, `holds_window = 0`, `window_base = window_next` | clean |
| V16 | `posted` is not 0 exactly when `legs` bit 1 is set; no approval is `PENDING` with `legs` bit 0 set and `response` not 0 | clean |
| V19 | Each statement with `c` below both `cycles_closed` and `C` has the `minimum_due` that §6.5 gives for its `new_balance` and, in version 3, its `late_fee` | every barrier |
| V20 | `past_due` is 0 or 1 and no bit of a statement's `flags` but `PAST_DUE` is set. For each statement `z = statement(a, c)` with `c` below both `cycles_closed` and `C`, let the mark be `PAST_DUE` of `statement(a, c + 1)`, the credits its `payments`, and *tested* mean `z.due_day < closing_day` of it, when `c + 1` is also below both; else let the mark be `past_due`, the credits `cycle_payments`, and *tested* mean `z.due_day < START_DAY + days_closed`. The mark is 1 only when `z` is tested and `z.minimum_due > 0`; it is 1 whenever `z` is tested and the credits are less than `z.minimum_due`. `PAST_DUE` of `statement(a, 0)` is 0, and so is `past_due` while `cycles_closed = 0`. For the last of these statements `z`, when `last_settle_ns = (z.due_day + 1) × DAY_NS`, `past_due` is 1 exactly when `cycle_payments < z.minimum_due` | every barrier |
| V21 | `payments_window = 0` | clean |
| V24 | For each statement with `c` below both `cycles_closed` and `C`: `late_fee` is 0 when its `PAST_DUE` is 0 or `c = 0`; else it is the lesser of `statement(a, c − 1).minimum_due` and the amount, which is `LATE_FEE_REPEAT` when `statement(a, j).late_fee` is not 0 for some `j` with `max(0, c − 6) <= j <= c − 1`, else `LATE_FEE_FIRST` | every barrier |
| V25 | For each account: `cycle_late_fee` is 0 when `past_due` is not 1 or `cycles_closed` is 0; else, with `c` the lesser of `cycles_closed` and `C`, it is what V24 gives for the `late_fee` of a statement `c` whose `PAST_DUE` is 1 | every barrier |

With V2, V3 and V4, money is conserved per account: what it owes is what was posted and charged minus what was credited, on the statements and since. V24 and V25 contain that a late fee never exceeds the minimum it was charged for, and that there is at most one for each statement that failed its due test. V20 decides the mark in full at the barriers that follow the step at the end of a due day; a well-formed stream has one after every due day in the range. At later barriers it is silent on one case, a tested statement whose credits reached the minimum: whether they did so in time is no longer in the table.

Four relations need more than one table and the run parameters:

| Id | Relation |
|---|---|
| V17 | At every barrier, the number of egress records written equals the number of approvals with `response = APPROVED` plus the number of `APPROVED` entries in all decision logs, and each approval so counted has exactly one egress record. An `APPROVED` entry `i` with `window_base + i >= N` violates V17 at the AUTH slot; it never stands for another account's approval |
| V18 | From any barrier to any later one, `state` moves only along the transitions of §4.6, and a cut statement does not change |
| V22 | At every barrier, for each account: call an accepted `PAYMENT` record *taken* when its `payment_number` is greater than that of every accepted `PAYMENT` of the account before it; in version 3 also when no accepted `PAYMENT` of the account before it has its number and the highest number among them is at most 5 above it. `payment_next` is 1 more than the highest number taken, or 0; `payments_window` + `cycle_payments` + the sum of `payments` over the account's statements with `c` below both `cycles_closed` and `C` is the sum of the amounts of those taken; and in version 3 bit `k` of `payments_owed`, for `k` from 0 to 4, is 1 exactly when `payment_next − 2 − k` is at least 0 and no accepted `PAYMENT` of the account before the barrier has that number |
| V23 | From any barrier to any later one at which an account has the same `cycles_closed`, its `past_due` does not go from 1 to 0 |

For a well-formed stream (§9), `recon_breaks` and `ticks_ignored` are also 0 at every barrier. In versions 1 to 5 no approval has a flag set there. In version 6 an approval by stand-in may have `NO_APPROVAL`, because its clearing can come before its advice, and no approval has any other flag (`stand-in-design.md` §9). In version 7 such an approval may have `AFTER_END` beside it, when a further part follows (`approval-parts-design.md` §8).

## 8. Determinism

Every byte of every slot at every barrier, and every egress and dead-letter record, is a function of the run parameters and the records before that point. It does not depend on how many records are handled at a time, on how the work is divided between threads, on queue sizes, on how an implementation finds the approvals and accounts that need work, or on whether the run was stopped and resumed: the table at every barrier after the point of resumption, and the whole of both outputs, are then those of a run that was never stopped. An implementation may skip a slot that §6 would leave unchanged, and may treat accounts in any order within a sub-step of §6.1, because accounts share no slot but WORLD and add to it only by summation.

## 9. Well-Formed Streams

The generator (`../world/world-design.md`) produces streams with these properties. No rule above relies on them.

- **Windows.** TICK records stand at `START_NS + k × P` for `k = 0, 1, …` up to `END_NS`, with `sequence_id = k + 1`. `P` is the settlement period, a generator parameter that divides a day. A leg stands after every TICK stamped at or before its own timestamp and before the next TICK.
- **Openings.** Each account has one `ACCOUNT_OPEN`, before the first TICK. For version 18 `account-openings-design.md` §10 stands in place of this item.
- **Barriers.** A CHECKPOINT follows directly after each TICK at 00:00 UTC, with the TICK's timestamp and `sequence_id` 1, 2, 3, …. Every such barrier is clean.
- **End.** The stream ends with the TICK at `END_NS`, its CHECKPOINT, and END_OF_STREAM. The end of input commits nothing, so records after the last CHECKPOINT would reach egress and no savepoint.
- **Requests.** An account's requests take the numbers 0, 1, 2, … in stream order. The two legs of a request are adjacent, `AUTH_DECIDE` first, and agree in timestamp, amount and payload.
- **Clearings.** Each stands after both legs of the approved request it names, once, for its amount, and in version 4 before any TICK that expires the approval. An approval may stay without a clearing. For version 7 `approval-parts-design.md` §10 stands in place of this item, for version 13 with the changes of `approval-kinds-design.md` §12.
- **Payments.** A version 1 stream has none. From version 2 on an account's payments take the numbers 0, 1, 2, … in stream order, and each stands after the account's opening. So no payment of a well-formed stream is overtaken, and in version 3 `payments_owed` is 0 in every table of one. At version 15 each number has a slot, and a `PAYMENT_RETURN` names an earlier payment, each payment at most once.
- **Limits.** A stream below version 5 has no `LIMIT_SET`, and one of version 5 or higher has at most one for each account, after its opening (`mid-year-rule-design.md` §10.4).
- **Advices.** A stream below version 6 has no `ADVICE`. From version 6 on each stands after both legs of the approval by the network that it names, once at most, with its amount; an approval may stay without one. A clearing may name an approval by the network that is not advised (`stand-in-design.md` §11).
- **Refunds.** Only a stream of version 9 or higher has a `REFUND`; its properties are in `refunds-design.md` §10.
- **Presentations.** In version 10 both legs of a request carry the same presentation, none is malformed, and a refused request has no clearing and no advice. Both legs of a refused request are dead letters, the only ones that a well-formed stream has (`front-of-path-design.md` §9).
- **Numbers.** In version 12 each number is issued at most once and ended at most once, after its issue, and both legs of a request carry the same number (`tokens-design.md` §10). In version 21 every account is opened with a number, no number is given twice, and a request may carry one that nobody has (`card-numbers-design.md` §10).
- **Late answers.** Only a stream of version 17 or higher has them, and there an advice may name a refusal by the network as well (`stand-in-complete-design.md` §15).
- **Requests for a payout and take-backs.** Only a version 14 stream has them; their properties are in `credit-balance-design.md` §13.
- **CRC.** Every record, control records included, has `CRC_PRESENT` set and a valid CRC.

## 10. Worked Example

The examples of version 4 are in `approval-life-examples.md`, those of version 5 and of a year that changes its version in `mid-year-rule-examples.md`, those of version 6 in `stand-in-examples.md`, those of version 7 in `approval-parts-examples.md`, those of version 8 in `interest-examples.md`, those of version 9 in `refunds-examples.md` and `refunds-interest-examples.md`, those of version 10 in `front-of-path-examples.md`, those of version 11 in `disputes-examples.md` and `disputes-refunds-examples.md`, those of version 12 in `tokens-examples.md`, those of version 13 in `approval-kinds-examples.md`, those of version 14 in `credit-balance-examples.md`, those of version 15 in `payments-examples.md`, those of version 16 in `second-rate-examples.md`, those of version 17 in `stand-in-complete-examples.md`, those of version 18 in `account-openings-examples.md`, those of version 20 in `entry-limits-examples.md`, those of version 21 in `card-numbers-examples.md`. Examples that need the rules of more than one version are in `versions-together-examples.md`.

### 10.1 A request, its clearing and a statement

`R = 1`, `A = 2`, `START_DAY = 21,184`, `DAYS = 31`, `C = 1`, `N = 4`, `I = 4`. Slots: WORLD 0; AUTH 1, 2; LEDGER 3, 4; STATEMENT 5, 6; APPROVAL 7 to 10 for account 0 and 11 to 14 for account 1. `slot_count = 15`. TICKs are hourly; those not shown change only WORLD.

| Record | Effect |
|---|---|
| `ACCOUNT_OPEN` slot 1, limit 50,000, cycle day 1, 31 Dec 23:00 | AUTH 1: `status` 1, `cycle_day` 1, `credit_limit` and `open_to_buy` 50,000. Dropped |
| TICK 1 Jan 00:00 | effective; closes no day. WORLD: `windows_settled` 1 |
| CHECKPOINT 1 | commits |
| `AUTH_DECIDE` slot 1, approval 7, 30,000, issuer 1, 09:30 | `n = 0`, `i = 0`. 30,000 <= 50,000: `APPROVED`. Log `0x1`, `window_next` 1, `holds_window` 30,000. **Emitted** |
| `AUTH_RECORD` slot 7, 30,000 | `legs` 1, `request_amount` 30,000. Dropped |
| `AUTH_DECIDE` slot 1, approval 8, 25,000, issuer 1, 09:40 | `i = 1`. 25,000 > 50,000 − 30,000: `DECLINED_FUNDS`. Log `0x21`, `window_next` 2. Dropped |
| `AUTH_RECORD` slot 8, 25,000 | `legs` 1, `request_amount` 25,000. Dropped |
| TICK 10:00 | slot 7: `response` 1, `OPEN`, `hold` 30,000. Slot 8: `response` 2, `DECLINED`. LEDGER 3: `confirmed_holds` 30,000. AUTH 1: log 0, `holds_window` 0, `window_base` 2, `open_to_buy` 20,000 |
| `CLEARING` slot 7, 30,000, 15:15 | `legs` 3, `clearing_amount` 30,000. Dropped |
| TICK 16:00 | slot 7: `CLEARED`, `hold` 0, `posted` 30,000. LEDGER 3: `posted_balance` 30,000, `confirmed_holds` 0, `cycle_purchases` 30,000, `cycle_purchase_count` 1. AUTH 1: `open_to_buy` 20,000 |
| TICK 2 Jan 00:00 | closes day 21,184, whose `dom` is 1. STATEMENT 5: `previous_balance` 0, `purchases` 30,000, `new_balance` 30,000, `closing_day` 21,184, `cut_day` 21,185, `due_day` 21,207 (24 January), `purchase_count` 1, `cycle_index` 0, `status` 1. LEDGER 3: `cycle_purchases` 0, `cycle_purchase_count` 0, `cycles_closed` 1. WORLD: `days_closed` 1, `windows_settled` 25 |
| CHECKPOINT 2 | commits |

### 10.2 A payment and the next cycle

The same records in a run with `R = 2` and `DAYS = 60`, January and February 2028. Then `C = 2`, and the slots are WORLD 0; AUTH 1, 2; LEDGER 3, 4; STATEMENT 5, 6 for account 0 and 7, 8 for account 1; APPROVAL 9 to 12 and 13 to 16. `slot_count = 17`. The two requests use approval slots 9 and 10. TICKs are hourly, with a CHECKPOINT after each one at 00:00.

| Record | Effect |
|---|---|
| TICK 2 Jan 00:00 | STATEMENT 5 as in §10.1, and `minimum_due` 2,500 (1% of 30,000 is 300, below 2,500), `payments` 0, `flags` 0. LEDGER 3: `posted_balance` 30,000, `cycles_closed` 1 |
| `PAYMENT` slot 3, 10,000, number 0, 24 Jan 18:30 | LEDGER 3: `payments_window` 10,000, `payment_next` 1. Dropped |
| TICK 24 Jan 19:00 | LEDGER 3: `posted_balance` 20,000, `cycle_payments` 10,000, `payments_window` 0. AUTH 1: `open_to_buy` 30,000 |
| the same `PAYMENT` again, 24 Jan 20:30 | 0 < 1: nothing. Dropped |
| TICK 25 Jan 00:00 | closes day 21,207, the due day of STATEMENT 5: 10,000 >= 2,500, so `past_due` stays 0 |
| TICK 2 Feb 00:00 | closes day 21,215 (1 February). STATEMENT 6: `previous_balance` 30,000, `purchases` 0, `payments` 10,000, `new_balance` 20,000, `minimum_due` 2,500, `closing_day` 21,215, `cut_day` 21,216, `due_day` 21,238 (24 February), `purchase_count` 0, `cycle_index` 1, `status` 1, `flags` 0. LEDGER 3: `cycle_payments` 0, `cycles_closed` 2 |
| TICK 25 Feb 00:00 | closes day 21,238, the due day of STATEMENT 6: 0 < 2,500, so `past_due` 1. Nothing else changes for the account |

### 10.3 Late fees

Every case below is a run of its own with `R = 3`, `A = 2`, `N = 4`, `I = 4`, `LATE_FEE_FIRST = 3,000` and `LATE_FEE_REPEAT = 4,100`. Unless a case says otherwise:

- `START_DAY = 21,184` (1 January 2028). TICKs are hourly from `START_NS` to `END_NS`, with a CHECKPOINT after each one at 00:00.
- `ACCOUNT_OPEN` for account 0, limit 1,000,000, stands at 23:00 on the day before the range. The cycle day is 1, so the due day of the month is 24.
- On the first day of the range account 0 makes one request at 09:30 (`AUTH_DECIDE`, `AUTH_RECORD`, issuer 1, request number 0) and its `CLEARING` follows at 15:15, both for the *purchase* the case names.
- Payments go to account 0 and take the numbers 0, 1, 2, … in stream order.
- S0 closes on 21,184 (1 January) and is due on 21,207 (24 January); S1 closes on 21,215 (1 February) and is due on 21,238 (24 February). `cut_day` is `closing_day + 1`. The runs of F10, F11, F17, F18, F19 and F21 have other days, which the table below gives as `closing_day` / `cut_day` / `due_day`.
- On S0 `purchases` is the purchase and `purchase_count` 1, but in F7 both are 0; on every later statement both are 0, except S1 of F15 with `purchases` 600,000 and `purchase_count` 1. `previous_balance` is the `new_balance` of the statement before, 0 on S0. S0 has `late_fee` 0 and `flags` 0, and `payments` 0 except in F7, where it is 10,000.

| Case | S0 | S1 | Why |
|---|---|---|---|
| F10 from 1 February 2027 | 20,854 / 20,855 / 20,877 | 20,882 / 20,883 / 20,905 | cycle day 5 |
| F10 from 1 February 2028 | 21,219 / 21,220 / 21,242 | 21,248 / 21,249 / 21,271 | cycle day 5 |
| F11, F21 | 21,458 / 21,459 / 21,481 | 21,489 / 21,490 / 21,512 | the range begins on 1 October 2028 |
| F17 | 21,184 / 21,185 / 21,207 | 21,215 / 21,245 / 21,267 | S1 is cut in a step that comes late |
| F18 | 21,184 / 21,198 / 21,238 | 21,215 / 21,240 / 21,267 | both are cut in steps that come late |
| F19 | 21,485 / 21,486 / 21,511 | 21,516 / 21,517 / 21,541 | cycle day 28 |

Where a run has more statements than two, the later ones follow the same rule: `cut_day` is `closing_day + 1`, and `due_day` is that of §6.4. For F17 it gives S2 the days 21,244 / 21,245 / 21,267.

A run of the pipeline needs an END_OF_STREAM record behind the last CHECKPOINT (§3.3). It changes no slot and commits nothing, so every value below holds with it and without it.

Account 0 has LEDGER slot 3 and `statement(0, c)` in slot `5 + c`; its first approval slot is `5 + 2C`. Account 1 is opened in F16 only. "S`c`" is `statement(0, c)`; amounts are cents. `open_to_buy` is 1,000,000 − `posted_balance` after every step from the TICK at 16:00 on the first day on, except in F15 from the TICK at 10:00 to that at 15:00 on 3 January. In the steps from 10:00 to 15:00 on the day of a request it is lower by the hold, which is not posted yet.

**F0, first fee.** `DAYS = 91` (`C = 3`), purchase 600,000, no payment.

| Record | Effect |
|---|---|
| TICK 2 Jan 00:00 | S0: `new_balance` 600,000, `late_fee` 0, `minimum_due` 6,000, `due_day` 21,207 (24 January), `flags` 0 |
| TICK 25 Jan 00:00 | closes the due day of S0: 0 < 6,000. No earlier statement has a fee: the lesser of 3,000 and 6,000. LEDGER 3: `past_due` 1, `cycle_late_fee` 3,000, `posted_balance` 603,000, `cycle_purchases` 0. AUTH 1: `open_to_buy` 397,000 |
| TICK 2 Feb 00:00 | S1: `previous_balance` 600,000, `purchases` 0, `payments` 0, `late_fee` 3,000, `new_balance` 603,000, `minimum_due` 9,030, `closing_day` 21,215 (1 February), `due_day` 21,238 (24 February), `purchase_count` 0, `flags` 1. LEDGER 3: `past_due` 0, `cycle_late_fee` 0. Year-to-date total of S1: 3,000 |

**F1, repeat fee in the next cycle.** The run of F0, continued.

| Record | Effect |
|---|---|
| TICK 25 Feb 00:00 | closes the due day of S1: 0 < 9,030. S1 has a fee: the lesser of 4,100 and 9,030. LEDGER 3: `past_due` 1, `cycle_late_fee` 4,100, `posted_balance` 607,100 |
| TICK 2 Mar 00:00 | S2: `previous_balance` 603,000, `purchases` 0, `payments` 0, `late_fee` 4,100, `new_balance` 607,100, `minimum_due` 10,171, `closing_day` 21,244 (1 March), `due_day` 21,267 (24 March), `flags` 1. Year-to-date total of S2: 7,100 |
| TICK 25 Mar 00:00 | closes the due day of S2: `cycle_late_fee` 4,100, `posted_balance` 611,200. The range ends before the next close, so this fee stands on no statement |

**F2, repeat fee six cycles later, and again after it.** `DAYS = 274` (`C = 9`), purchase 600,000, payments of 10,000 at 12:00 on 20 February, 20 March, 20 April, 20 May and 20 June. The fee for S0 is that of F0 and stands on S1.

| Statement | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|
| S1 (closes 1 Feb) | 0 | 3,000 | 603,000 | 9,030 | 1 |
| S2 (1 Mar) | 10,000 | 0 | 593,000 | 5,930 | 0 |
| S3 (1 Apr) | 10,000 | 0 | 583,000 | 5,830 | 0 |
| S4 (1 May) | 10,000 | 0 | 573,000 | 5,730 | 0 |
| S5 (1 Jun) | 10,000 | 0 | 563,000 | 5,630 | 0 |
| S6 (1 Jul) | 10,000 | 0 | 553,000 | 5,530 | 0 |
| S7 (1 Aug) | 0 | 4,100 | 557,100 | 9,671 | 1 |

The TICK at 25 Jul 00:00 closes the due day of S6: 0 < 5,530. The current cycle is 7 and `j` runs from 1 to 6. S1 is in the range: 4,100. The year-to-date total of S7 is 7,100.

**F3, first fee again in the seventh cycle.** As F2, with a sixth payment of 10,000 at 12:00 on 20 July. S1 to S6 are those of F2. S7 has `payments` 10,000, `late_fee` 0, `new_balance` 543,000, `minimum_due` 5,430, `flags` 0. The TICK at 25 Aug 00:00 closes the due day of S7: 0 < 5,430. The current cycle is 8 and `j` runs from 2 to 7. S1 is out of the range: 3,000. S8 has `late_fee` 3,000, `new_balance` 546,000, `minimum_due` 8,460, `flags` 1, and a year-to-date total of 6,000.

**The cases of two cycles.** `DAYS = 60` (`C = 2`). The due day of S0 is 24 January; "after the test" means after the TICK at 25 Jan 00:00.

| Case | Purchase, payments | S0: `new_balance`, `minimum_due` | After the test: `past_due`, `cycle_late_fee`, `posted_balance` | S1: `payments`, `late_fee`, `new_balance`, `minimum_due`, `flags` |
|---|---|---|---|---|
| **F4**, capped by the minimum | 30,000; none | 30,000, 2,500 | 1, 2,500, 32,500 | 0, 2,500, 32,500, 2,825, 1 |
| **F5**, capped by a small balance | 1,500; none | 1,500, 1,500 | 1, 1,500, 3,000 | 0, 1,500, 3,000, 2,500, 1 |
| **F6**, one cent short | 30,000; 2,499 on 20 Jan 12:00 | 30,000, 2,500 | 1, 2,500, 30,001 | 2,499, 2,500, 30,001, 2,800, 1 |
| **F7**, no minimum | no request and no clearing; 10,000 on 1 Jan 15:15 | −10,000, 0 | 0, 0, −10,000 | 0, 0, −10,000, 0, 0 |
| **F8**, one second before the cut-off | 30,000; 30,000 on 24 Jan 23:59:59 | 30,000, 2,500 | 0, 0, 0 | 30,000, 0, 0, 0, 0 |
| **F9**, one second after it | 30,000; 30,000 on 25 Jan 00:00:01 | 30,000, 2,500 | 1, 2,500, 32,500 | 30,000, 2,500, 2,500, 2,500, 1 |

- F4 and F5 continue to the due day of S1, 24 February. The repeat amount is capped too: after the TICK at 25 Feb 00:00 `cycle_late_fee` is 2,825 in F4 and 2,500 in F5, and `posted_balance` 35,325 and 5,500.
- F6: the cap is the whole minimum of 2,500, not the missing cent.
- F7: the same run without the payment has `new_balance` 0 and `minimum_due` 0 on both statements, and no fee either.
- F9: the payment stands after the TICK at 00:00 and is credited by the one at 01:00, which leaves `past_due` 1, `cycle_late_fee` 2,500 and `posted_balance` 2,500. A payment stamped 25 Jan 00:00:00 also stands after that TICK and has the same result.

**F10, due day at the end of a month.** Cycle day 5, so the due day of the month is 28. Purchase 600,000, no payment. S0 closes on 5 February with `new_balance` 600,000, `minimum_due` 6,000 and a due day of 28 February. S1 closes on 5 March with `late_fee` 3,000, `new_balance` 603,000, `minimum_due` 9,030 and `flags` 1. The fee is charged at 00:00 on the next day of the calendar:

| Range | `due_day` of S0 | The step that charges 3,000 | `closing_day` of S1 |
|---|---|---|---|
| `START_DAY = 20,850` (1 February 2027), `DAYS = 59` | 20,877 | TICK 1 Mar 2027 00:00 | 20,882 |
| `START_DAY = 21,215` (1 February 2028), `DAYS = 60` | 21,242 | TICK 29 Feb 2028 00:00 | 21,248 |

No due day is later than the 28th, so 29, 30 and 31 are never due days.

**F11, the end of the year.** `START_DAY = 21,458` (1 October 2028), `DAYS = 123` (`C = 4`), purchase 600,000, no payment.

| Statement | `closing_day` | Fee charged at TICK | `late_fee` | `new_balance` | `minimum_due` | Year-to-date total |
|---|---|---|---|---|---|---|
| S0 | 21,458 (1 Oct 2028) | — | 0 | 600,000 | 6,000 | 0 |
| S1 | 21,489 (1 Nov 2028) | 25 Oct 00:00 | 3,000 | 603,000 | 9,030 | 3,000 |
| S2 | 21,519 (1 Dec 2028) | 25 Nov 00:00 | 4,100 | 607,100 | 10,171 | 7,100 |
| S3 | 21,550 (1 Jan 2029) | 25 Dec 00:00 | 4,100 | 611,200 | 10,212 | 4,100 |

The fee charged on 25 December 2028 counts for 2029, because S3 closes in 2029. That S1 and S2 closed in the year before changes the total of S3 and not the amount of its fee: the look back over six cycles does not stop at a year's end. The TICK at 25 Jan 2029 00:00 charges 4,100 for S3, which stands on no statement of the run.

**F12, due day and cycle close in one step.** `DAYS = 60`, purchase 600,000, no payment, and no TICK or CHECKPOINT after the TICK at 24 Jan 23:00 and before the TICK at 2 Feb 00:00. That TICK closes the days 21,207 to 21,215. It tests S0 on day 21,207, charges 3,000, and cuts S1 on day 21,215 with the same bytes as in F0. LEDGER 3 holds `past_due` 0 and `cycle_late_fee` 0 after it, `posted_balance` 603,000.

**F13, a payment in a window that spans the due day.** As F12, with a payment of 6,000 on 26 Jan 12:00. The same TICK credits it before it tests S0: 6,000 >= 6,000, so there is no fee. S1 has `payments` 6,000, `late_fee` 0, `new_balance` 594,000, `minimum_due` 5,940 and `flags` 0.

**F14, no fee when the first amount is 0.** `DAYS = 60`, `LATE_FEE_FIRST = 0`, `LATE_FEE_REPEAT = 4,100`, purchase 600,000, no payment. The TICK at 25 Jan 00:00 sets `past_due` 1 and charges 0. S1 has `flags` 1, `late_fee` 0, `new_balance` 600,000 and `minimum_due` 6,000. The TICK at 25 Feb 00:00 finds a mark on S1 and no fee, so the first amount applies again: `past_due` 1, `cycle_late_fee` 0, `posted_balance` 600,000. A program that decides the repeat amount from the marks charges 4,100.

**F15, a capped fee counts.** `DAYS = 60`, purchase 30,000, no payment, and a second request (request number 1) at 09:30 on 3 January with its `CLEARING` at 15:15, both for 600,000. The fee for S0 is capped at 2,500. S1 has `purchases` 600,000, `purchase_count` 1, `late_fee` 2,500, `new_balance` 632,500 and `minimum_due` 8,825. The TICK at 25 Feb 00:00 charges the whole repeat amount: `cycle_late_fee` 4,100, `posted_balance` 636,600. A program that counts only an uncapped fee, or only one equal to the first amount, charges 3,000.

**F16, two accounts.** `DAYS = 60`, purchase 600,000, no payment to account 0. Account 1 (AUTH slot 2, LEDGER slot 4, statements in slots 7 and 8, approval slot 13, issuer 2) is opened with the same limit, cycle day and time, and makes the same request with its `CLEARING` at the same times. It pays 10,000 at 12:00 on 20 January. Account 0 is charged 3,000 on 25 January and 4,100 on 25 February. Account 1 is charged nothing on 25 January; its second statement has `payments` 10,000, `late_fee` 0, `new_balance` 590,000 and `minimum_due` 5,900. At 25 Feb 00:00 its current cycle is 2 and `j` runs from 0 to 1: LEDGER 4 gets `cycle_late_fee` 3,000 and `posted_balance` 593,000. A program that looks back six slots without the bound at 0 reads the fee of account 0 and charges 4,100.

**F17, two cycle closes in one step.** `DAYS = 61` (`C = 3`), purchase 600,000, no payment, and no TICK or CHECKPOINT after the TICK at 24 Jan 23:00 and before the TICK at 2 Mar 00:00, the last of the run. That TICK charges 3,000 for S0 and cuts two statements, both with `cut_day` 21,245 and `due_day` 21,267. S1 has `late_fee` 3,000, `new_balance` 603,000, `minimum_due` 9,030 and `flags` 1; S2 has `late_fee` 0, `new_balance` 603,000, `minimum_due` 6,030 and `flags` 0. A program that clears `cycle_late_fee` at the end of the step and not at each close shows the fee on both.

**F18, a close before a due day in one step.** `DAYS = 60`, purchase 600,000, no payment, and no TICK or CHECKPOINT after the TICK at 1 Jan 23:00 and before that at 15 Jan 00:00, nor after the TICK at 31 Jan 23:00 and before that at 26 Feb 00:00. S0 is cut on 21,198 (15 January) and so is due on 21,238 (24 February). The TICK at 26 Feb 00:00 closes 1 February first and cuts S1 (`cut_day` 21,240, `due_day` 21,267). On 24 February the last statement is S1, so S0 is never tested: no mark, no fee, `posted_balance` 600,000. A program that makes all due tests of a step before its closes charges 3,000.

**F19, the year of a fee is that of the closing day.** As F11 with cycle day 28, so the due day of the month is 23. The statements close on 21,485 (28 October), 21,516 (28 November), 21,546 (28 December 2028) and 21,577 (28 January 2029), with the fees 0, 3,000, 4,100 and 4,100 and the year-to-date totals 0, 3,000, 7,100 and 4,100. S2 closes in 2028 and is due in 2029. A program that takes the year of the due day shows 0, 3,000, 4,100 and 8,200.

**F20, a repeat amount of 0.** `DAYS = 274` (`C = 9`), `LATE_FEE_FIRST = 3,000`, `LATE_FEE_REPEAT = 0`, purchase 600,000, no payment. Every due test fails. S1 has `late_fee` 3,000 and `new_balance` 603,000. S2 to S7 have `late_fee` 0, `new_balance` 603,000, `minimum_due` 6,030 and `flags` 1. At 25 Aug 00:00 the current cycle is 8 and no statement from S2 to S7 has a fee, so the first amount applies: S8 has `late_fee` 3,000, `new_balance` 606,000, `minimum_due` 9,060 and `flags` 1.

**F21, a repeat fee for a fee of the year before.** As F11, with payments of 10,000 on 20 November and on 20 December 2028 at 12:00, numbers 0 and 1. The fee of 25 October stands on S1, and no other due test of 2028 fails:

| Statement | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | Year-to-date total |
|---|---|---|---|---|---|---|
| S1 (1 Nov 2028) | 0 | 3,000 | 603,000 | 9,030 | 1 | 3,000 |
| S2 (1 Dec 2028) | 10,000 | 0 | 593,000 | 5,930 | 0 | 3,000 |
| S3 (1 Jan 2029) | 10,000 | 0 | 583,000 | 5,830 | 0 | 0 |

S3 is due on 21,573 (24 January 2029). The TICK at 25 Jan 2029 00:00 tests it with the current cycle 4: S1 is one of the statements 0 to 3 and has a fee, so the repeat amount applies: `cycle_late_fee` 4,100, `posted_balance` 587,100. A program that looks back only over statements that close in the same calendar year finds no fee and charges 3,000.

**F22, the late fee that a statement names.** `DAYS = 60`, `LATE_FEE_FIRST = 4,100`, `LATE_FEE_REPEAT = 3,000`, purchase 600,000, no payment. The TICK at 25 Jan 00:00 charges 4,100. S1 has `late_fee` 4,100, `new_balance` 604,100 and `minimum_due` 10,141. The TICK at 25 Feb 00:00 charges the repeat amount: `cycle_late_fee` 3,000, `posted_balance` 607,100. In the card year's text form (`../proof/proof-design.md` §2) the two statements are these lines, whose last amount is the greater of the two amounts and not the one that comes next:

```
statement account 0 cycle 0 closed 2028-01-01 due 2028-01-24 previous 0 purchases 600000 in 1 postings, new balance 600000, payments 0, minimum due 6000, late fee 0, fees this year 0, late fee up to 4100
statement account 0 cycle 1 closed 2028-02-01 due 2028-02-24 previous 600000 purchases 0 in 0 postings, new balance 604100, payments 0, minimum due 10141, late fee 4100, fees this year 4100, late fee up to 4100 PAST_DUE
```

With both amounts 0 and everything else the same, no fee is charged, S1 has `late_fee` 0, `new_balance` 600,000, `minimum_due` 6,000 and `flags` 1, and the lines are:

```
statement account 0 cycle 0 closed 2028-01-01 due 2028-01-24 previous 0 purchases 600000 in 1 postings, new balance 600000, payments 0, minimum due 6000, late fee 0, fees this year 0, late fee up to 0
statement account 0 cycle 1 closed 2028-02-01 due 2028-02-24 previous 600000 purchases 0 in 0 postings, new balance 600000, payments 0, minimum due 6000, late fee 0, fees this year 0, late fee up to 0 PAST_DUE
```

In F0, where the repeat amount is the greater, the line of S0 ends with `late fee 0, fees this year 0, late fee up to 4100`, and that of S1 with `late fee 3000, fees this year 3000, late fee up to 4100 PAST_DUE`.

**The end of each run.** Every case but F7, F8, F17, F18 and F19 ends after a failed due test of its last statement. LEDGER of the account after the TICK at `END_NS`, with `cycle_purchases`, `cycle_payments` and `payments_window` 0 in every case:

| Case | `past_due` | `cycle_late_fee` | `posted_balance` |
|---|---|---|---|
| F0, F1 | 1 | 4,100 | 611,200 |
| F2 | 1 | 4,100 | 565,300 |
| F3 | 1 | 4,100 | 550,100 |
| F4 | 1 | 2,825 | 35,325 |
| F5 | 1 | 2,500 | 5,500 |
| F6 | 1 | 2,800 | 32,801 |
| F7 | 0 | 0 | −10,000 |
| F8 | 0 | 0 | 0 |
| F9 | 1 | 2,500 | 5,000 |
| F10, both ranges | 1 | 4,100 | 607,100 |
| F11 | 1 | 4,100 | 615,300 |
| F12 | 1 | 4,100 | 607,100 |
| F13 | 1 | 3,000 | 597,000 |
| F14 | 1 | 0 | 600,000 |
| F15 | 1 | 4,100 | 636,600 |
| F16, account 0 | 1 | 4,100 | 607,100 |
| F16, account 1 | 1 | 3,000 | 593,000 |
| F17 | 0 | 0 | 603,000 |
| F18 | 0 | 0 | 600,000 |
| F19 | 0 | 0 | 611,200 |
| F20 | 1 | 0 | 606,000 |
| F21 | 1 | 4,100 | 587,100 |
| F22 | 1 | 3,000 | 607,100 |
| F22, both amounts 0 | 1 | 0 | 600,000 |

In F2 the due test of S7 fails too. The fee of S1 is out of the range, but that of S7, itself a repeat fee, is in it, so S8 has `late_fee` 4,100, `new_balance` 561,200, `minimum_due` 9,712 and `flags` 1. A program that counts only fees at the first amount charges 3,000 here.

### 10.4 Overtaken payments

Every case below is a run of its own at version 3, with the parameters and records of §10.3 and `DAYS = 60`: the default fee amounts, a purchase of 600,000 (30,000 in T12), and payments to account 0 as listed. S0 is cut on 2 January with `minimum_due` 6,000 (2,500 in T12), due on 24 January. A payment stands in the stream after every TICK and CHECKPOINT with a timestamp at or before its own, unless the case says otherwise. LEDGER slot 3 directly after each payment, all in January 2028; the column `payments_owed` gives the value and in parentheses the numbers whose bits are 1:

| Case | Time | Number | Amount | Outcome | `payments_window` | `payments_owed` | `payment_next` |
|---|---|---|---|---|---|---|---|
| T1 | 10 Jan 12:10 | 1 | 1,000 | taken | 1,000 | 1 (0) | 2 |
|  | 10 Jan 12:20 | 0 | 6,000 | taken out of turn | 7,000 | 0 | 2 |
| T2 | 10 Jan 12:10 | 6 | 1,000 | taken | 1,000 | 31 (5, 4, 3, 2, 1) | 7 |
|  | 10 Jan 12:20 | 5 | 2,000 | taken out of turn | 3,000 | 30 (4, 3, 2, 1) | 7 |
|  | 10 Jan 12:30 | 1 | 4,000 | taken out of turn | 7,000 | 14 (4, 3, 2) | 7 |
|  | 10 Jan 12:40 | 0 | 8,000 | lost | 7,000 | 14 (4, 3, 2) | 7 |
| T3a | 10 Jan 12:10 | 9 | 1,000 | taken | 1,000 | 31 (8, 7, 6, 5, 4) | 10 |
|  | 10 Jan 12:20 | 15 | 2,000 | taken | 3,000 | 31 (14, 13, 12, 11, 10) | 16 |
|  | 10 Jan 12:30 | 10 | 4,000 | taken out of turn | 7,000 | 15 (14, 13, 12, 11) | 16 |
| T3b | 10 Jan 12:10 | 9 | 1,000 | taken | 1,000 | 31 (8, 7, 6, 5, 4) | 10 |
|  | 10 Jan 12:20 | 16 | 2,000 | taken | 3,000 | 31 (15, 14, 13, 12, 11) | 17 |
|  | 10 Jan 12:30 | 10 | 4,000 | lost | 3,000 | 31 (15, 14, 13, 12, 11) | 17 |
| T4 | 10 Jan 12:10 | 0 | 1,000 | taken | 1,000 | 0 | 1 |
|  | 11 Jan 12:10 | 2 | 1,000 | taken | 1,000 | 1 (1) | 3 |
|  | 12 Jan 12:10 | 3 | 1,000 | taken | 1,000 | 2 (1) | 4 |
|  | 13 Jan 12:10 | 4 | 1,000 | taken | 1,000 | 4 (1) | 5 |
|  | 14 Jan 12:10 | 5 | 1,000 | taken | 1,000 | 8 (1) | 6 |
|  | 15 Jan 12:10 | 6 | 1,000 | taken | 1,000 | 16 (1) | 7 |
|  | 16 Jan 12:10 | 7 | 1,000 | taken | 1,000 | 0 | 8 |
| T5 | 10 Jan 12:10 | 0 | 1,000 | taken | 1,000 | 0 | 1 |
|  | 10 Jan 12:11 | 2 | 2,000 | taken | 3,000 | 1 (1) | 3 |
|  | 10 Jan 12:12 | 5 | 4,000 | taken | 7,000 | 11 (4, 3, 1) | 6 |
|  | 10 Jan 12:13 | 1 | 8,000 | taken out of turn | 15,000 | 3 (4, 3) | 6 |
|  | 10 Jan 12:14 | 4 | 16,000 | taken out of turn | 31,000 | 2 (3) | 6 |
|  | 10 Jan 12:15 | 3 | 32,000 | taken out of turn | 63,000 | 0 | 6 |
| T6a | 10 Jan 12:10 | 1 | 1,000 | taken | 1,000 | 1 (0) | 2 |
|  | 24 Jan 23:59:59 | 0 | 6,000 | taken out of turn | 6,000 | 0 | 2 |
| T6b | 10 Jan 12:10 | 1 | 1,000 | taken | 1,000 | 1 (0) | 2 |
|  | 25 Jan 00:00:01 | 0 | 6,000 | taken out of turn | 6,000 | 0 | 2 |
| T7 | 10 Jan 12:10 | 1 | 1,000 | taken | 1,000 | 1 (0) | 2 |
|  | 11 Jan 09:10 | 0 | 6,000 | taken out of turn | 6,000 | 0 | 2 |
| T8 | 11 Jan 00:00 | 1 | 1,000 | taken | 1,000 | 1 (0) | 2 |
|  | 11 Jan 00:30 | 0 | 6,000 | taken out of turn | 7,000 | 0 | 2 |
| T9a | 10 Jan 12:10 | 2 | 1,000 | taken | 1,000 | 3 (1, 0) | 3 |
|  | 10 Jan 12:20 | 0 | 2,000 | taken out of turn | 3,000 | 1 (1) | 3 |
|  | 10 Jan 12:30 | 1 | 3,000 | taken out of turn | 6,000 | 0 | 3 |
| T9b | 10 Jan 12:10 | 2 | 1,000 | taken | 1,000 | 3 (1, 0) | 3 |
|  | 10 Jan 12:20 | 1 | 3,000 | taken out of turn | 4,000 | 2 (0) | 3 |
|  | 10 Jan 12:30 | 0 | 2,000 | taken out of turn | 6,000 | 0 | 3 |
| T10 | 10 Jan 12:10 | 1 | 1,000 | taken | 1,000 | 1 (0) | 2 |
|  | 10 Jan 12:20 | 0 | 6,000 | taken out of turn | 7,000 | 0 | 2 |
|  | 10 Jan 12:30 | 0 | 6,000 | repeat, nothing | 7,000 | 0 | 2 |
|  | 10 Jan 12:40 | 0 | 9,000 | repeat, nothing | 7,000 | 0 | 2 |
|  | 10 Jan 12:50 | 1 | 1,000 | repeat, nothing | 7,000 | 0 | 2 |
| T11 | 10 Jan 12:10 | 65,534 | 1,000 | taken | 1,000 | 31 (65,533, 65,532, 65,531, 65,530, 65,529) | 65,535 |
|  | 10 Jan 12:20 | 65,533 | 2,000 | taken out of turn | 3,000 | 30 (65,532, 65,531, 65,530, 65,529) | 65,535 |
|  | 10 Jan 12:30 | 65,529 | 4,000 | taken out of turn | 7,000 | 14 (65,532, 65,531, 65,530) | 65,535 |
|  | 10 Jan 12:40 | 65,528 | 8,000 | lost | 7,000 | 14 (65,532, 65,531, 65,530) | 65,535 |
| T12 | 10 Jan 12:10 | 5 | 2,500 | taken | 2,500 | 31 (4, 3, 2, 1, 0) | 6 |
|  | 10 Jan 12:20 | 3 | 1,000 | taken out of turn | 3,500 | 29 (4, 2, 1, 0) | 6 |
|  | 10 Jan 12:30 | 4 | 1,000 | taken out of turn | 4,500 | 28 (2, 1, 0) | 6 |

**T1, one place behind.** Both payments are credited, and the minimum of 6,000 is met. In a run with `R = 2` payment 0 has no effect: 1,000 is credited, and the due test of 24 January fails.

**T2, the reach of five numbers.** After payment 6 the numbers 5 to 1 are owed. 5 is the nearest and 1 the farthest that can still be taken. 0 is six below 6 and is lost.

**T3a and T3b, numbers and not payments.** No payment 11 to 14 comes, nor 15 in T3b. After 15 payment 10 is still taken; after 16 it is lost. In T3b this leaves the minimum missed.

**T4, a number that never comes.** Number 1 is left out. It is owed until payment 7 is taken, one place further with each payment, and then has no bit any more.

**T5, gaps of different age.** Payment 5 passes over 3 and 4 while 1 is still owed from before. The three then come in the order 1, 4, 3.

**T6a and T6b, on both sides of the due day.** In T6a payment 0 is credited by the step that closes the due day: 7,000 >= 6,000, no fee. In T6b it stands one second after that step, which has found 1,000, set the mark and charged 3,000. The payment is credited in full by the next step, and the mark and the fee stay. They would not have come about had payment 0 stood before payment 1.

**T7, across settlement steps.** Payment 1 is credited at 13:00 on 10 January. Number 0 stays owed through that step, through every later one up to that of 11 January 09:00, and through the CHECKPOINT between them.

**T8, a restart between the two.** Payment 1 stands directly after the TICK at 11 Jan 00:00 and before its CHECKPOINT. The savepoint of that CHECKPOINT therefore holds `payments_window` 1,000 and `payments_owed` 1 together. As one integer of 48 bits the six bytes from 32 on are 2^43 + 1,000 = 8,796,093,023,208, that is `e8 03 00 00 00 08`; the bytes 38 and 39 are `02 00`. A run that is stopped there and resumed takes payment 0 at 00:30 as the uninterrupted one does.

**T9a and T9b, two owed numbers in either order.** The end is the same.

**T10, repeats.** Neither the number that was taken out of turn nor the highest one is taken again, with whatever amount.

**T11, the last numbers.** 65,534 is the greatest payment number, so `payment_next` ends at 65,535. The five below it are owed; 65,528 is six below.

**T12, the numbers 5, 3 and 4** in one window: all three are taken, 4,500 in total, and 2, 1 and 0 stay owed. With `R = 2` only 5 is taken, 2,500.

LEDGER slot 3 after the TICKs that credit these payments, and after those that close a due day in T6, with `payments_window` 0 each time:

| Case | TICK | `cycle_payments` | `posted_balance` | `payments_owed` | `past_due` | `cycle_late_fee` |
|---|---|---|---|---|---|---|
| T1 | 10 Jan 13:00 | 7,000 | 593,000 | 0 | 0 | 0 |
| T2 | 10 Jan 13:00 | 7,000 | 593,000 | 14 | 0 | 0 |
| T3a | 10 Jan 13:00 | 7,000 | 593,000 | 15 | 0 | 0 |
| T3b | 10 Jan 13:00 | 3,000 | 597,000 | 31 | 0 | 0 |
| T4 | 16 Jan 13:00 | 7,000 | 593,000 | 0 | 0 | 0 |
| T5 | 10 Jan 13:00 | 63,000 | 537,000 | 0 | 0 | 0 |
| T6a | 10 Jan 13:00 | 1,000 | 599,000 | 1 | 0 | 0 |
| T6a | 25 Jan 00:00 | 7,000 | 593,000 | 0 | 0 | 0 |
| T6b | 10 Jan 13:00 | 1,000 | 599,000 | 1 | 0 | 0 |
| T6b | 25 Jan 00:00 | 1,000 | 602,000 | 1 | 1 | 3,000 |
| T6b | 25 Jan 01:00 | 7,000 | 596,000 | 0 | 1 | 3,000 |
| T7 | 10 Jan 13:00 | 1,000 | 599,000 | 1 | 0 | 0 |
| T7 | 11 Jan 10:00 | 7,000 | 593,000 | 0 | 0 | 0 |
| T8 | 11 Jan 01:00 | 7,000 | 593,000 | 0 | 0 | 0 |
| T9a | 10 Jan 13:00 | 6,000 | 594,000 | 0 | 0 | 0 |
| T9b | 10 Jan 13:00 | 6,000 | 594,000 | 0 | 0 | 0 |
| T10 | 10 Jan 13:00 | 7,000 | 593,000 | 0 | 0 | 0 |
| T11 | 10 Jan 13:00 | 7,000 | 593,000 | 14 | 0 | 0 |
| T12 | 10 Jan 13:00 | 4,500 | 25,500 | 28 | 0 | 0 |

In T4 the table gives the last of seven such steps; each credits 1,000. S1 as it is cut on 2 February, and LEDGER slot 3 after the TICK at `END_NS`, with `payments_window` and `cycle_payments` 0:

| Case | S1 `payments` | S1 `late_fee` | S1 `new_balance` | S1 `minimum_due` | S1 `flags` | `payments_owed` | `payment_next` | `past_due` | `cycle_late_fee` | `posted_balance` |
|---|---|---|---|---|---|---|---|---|---|---|
| T1 | 7,000 | 0 | 593,000 | 5,930 | 0 | 0 | 2 | 1 | 3,000 | 596,000 |
| T2 | 7,000 | 0 | 593,000 | 5,930 | 0 | 14 | 7 | 1 | 3,000 | 596,000 |
| T3a | 7,000 | 0 | 593,000 | 5,930 | 0 | 15 | 16 | 1 | 3,000 | 596,000 |
| T3b | 3,000 | 3,000 | 600,000 | 9,000 | 1 | 31 | 17 | 1 | 4,100 | 604,100 |
| T4 | 7,000 | 0 | 593,000 | 5,930 | 0 | 0 | 8 | 1 | 3,000 | 596,000 |
| T5 | 63,000 | 0 | 537,000 | 5,370 | 0 | 0 | 6 | 1 | 3,000 | 540,000 |
| T6a | 7,000 | 0 | 593,000 | 5,930 | 0 | 0 | 2 | 1 | 3,000 | 596,000 |
| T6b | 7,000 | 3,000 | 596,000 | 8,960 | 1 | 0 | 2 | 1 | 4,100 | 600,100 |
| T7 | 7,000 | 0 | 593,000 | 5,930 | 0 | 0 | 2 | 1 | 3,000 | 596,000 |
| T8 | 7,000 | 0 | 593,000 | 5,930 | 0 | 0 | 2 | 1 | 3,000 | 596,000 |
| T9a | 6,000 | 0 | 594,000 | 5,940 | 0 | 0 | 3 | 1 | 3,000 | 597,000 |
| T9b | 6,000 | 0 | 594,000 | 5,940 | 0 | 0 | 3 | 1 | 3,000 | 597,000 |
| T10 | 7,000 | 0 | 593,000 | 5,930 | 0 | 0 | 2 | 1 | 3,000 | 596,000 |
| T11 | 7,000 | 0 | 593,000 | 5,930 | 0 | 14 | 65,535 | 1 | 3,000 | 596,000 |
| T12 | 4,500 | 0 | 25,500 | 2,500 | 0 | 28 | 6 | 1 | 2,500 | 28,000 |

The fee at the end of each run is that for S1, which nobody pays. Only T3b and T6b have an earlier fee on S1, so only they are charged the repeat amount.

## 11. House Rules

Values and choices the card year makes itself. Most of them no published source settles. Where one speaks to the same matter, the rule names it, and says so when the card year departs from it. What was decided about each departure from Regulation Z is in `../decisions/regulation-z-gaps.md`. The network of the card year is fictional and bound by no real network's rules. Each value that the slice uses is a named constant or parameter in code. The rules of the expiry are HR-L1 to HR-L3 in `approval-life-design.md` §8, those of the request limit HR-M1 to HR-M9 in `mid-year-rule-design.md` §11, those of stand-in HR-S1 to HR-S16 in `stand-in-design.md` §13, those of reversal and clearing in parts HR-L4 to HR-L12 in `approval-parts-design.md` §12, those of interest HR-I1 to HR-I8 in `interest-design.md` §12, those of the presentation HR-F1 to HR-F13 in `front-of-path-design.md` §12, those of disputes HR-D1 to HR-D15 in `disputes-design.md` §14, those of tokens and virtual card numbers HR-T1 to HR-T15 in `tokens-design.md` §13, those of estimates and extending requests HR-K1 to HR-K10 in `approval-kinds-design.md` §14, those of payments that come back HR-Y1 to HR-Y10 in `payments-design.md` §15, those of a second rate HR-A1 to HR-A16 in `second-rate-design.md` §13, those of openings during the year HR-O1 to HR-O7 in `account-openings-design.md` §13, those of the limits by entry method HR-E1 to HR-E12 in `entry-limits-design.md` §13, those of the card numbers HR-N1 to HR-N8 in `card-numbers-design.md` §15.

| Id | Rule | Value |
|---|---|---|
| HR-1 | Virtual time only; days are UTC | — |
| HR-2 | Range | January 2028 for the slice; the calendar year 2028, which contains 29 February, for the full run |
| HR-3 | One currency, whole cents | US dollar |
| HR-4 | `MAX_AMOUNT` | 99,999,999 cents |
| HR-5 | Accounts may be opened from one day before the range, on any day of it (HR-O1) | `OPEN_NS` |
| HR-6 | Number of issuers, and which holds an account | `I = 4`; `1 + (a mod I)` |
| HR-7 | Decisions per account and window | 16 (`LOG_ENTRIES`) |
| HR-8 | Credit decision | open account, correct route, in version 5 a request within the limit, amount within open-to-buy; no tolerance, no partial approval |
| HR-9 | Response codes | the list of §5.3 |
| HR-10 | Clearing without a confirmed approval, or above the approved amount | posted in full and flagged. The Mastercard rules require equal amounts for a final authorization (rule 2.7) |
| HR-11 | Presentments per approval | one, final; a second has no effect. The Mastercard rules allow several (rule 2.10.1.1), and so does version 7 (HR-L7) |
| HR-12 | Repeated legs of a request or a clearing | recognised by approval slot and leg kind, in version 7 a clearing by its part number as well; no second effect and no second answer |
| HR-13 | Cycle day | 1 to 28, fixed per account |
| HR-14 | Due day of the month | `cycle_day + 23` up to cycle day 5, else `cycle_day − 5` |
| HR-15 | Statement delivery | electronic, on the UTC day of the step that cuts it |
| HR-16 | Hold release and posting | at the settlement step that ends the window of the clearing |
| HR-17 | Accounts, and approvals per account, in the slice | `A = 1,000`, `N = 256` |
| HR-18 | Accepted run parameters | `START_DAY` 1 to 60,000; `DAYS` 1 to 3,660; `N` and `I` 1 to 65,535, in version 7 `N` 1 to 2,047; `A` from 1, bounded by `slot_count <= 2^32 − 1`; `R` 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21; `RUN_TAG` not 0; `LATE_FEE_FIRST` and `LATE_FEE_REPEAT` 0 to 65,535; `HOLD_DAYS`, `ESTIMATE_DAYS` and `ESTIMATE_LIFE_DAYS` 1 to 3,660; the four of stand-in as in `stand-in-design.md` §2, the six limits of its days as in `stand-in-complete-design.md` §2; the five of the entry limits as in `entry-limits-design.md` §2.1; in version 9 `F` 0 to 65,535; in version 14 `PAYOUT_DAYS` 0 to 6 and `PAYOUT_CYCLES` 0 or 2 to 255; in version 15 `PLACES` `2 × C + 51` to 65,535; in version 16 `OFFERS` 0 or 1 |
| HR-19 | Record kinds | 1 `ACCOUNT_OPEN`, 2 `AUTH_DECIDE`, 3 `AUTH_RECORD`, 4 `CLEARING`, 5 `PAYMENT`, 6 `LIMIT_SET`, 7 `ADVICE`, 8 `REVERSAL`, 11 `REFUND`, in version 12 also 12 `CREDENTIAL`, in version 14 also 14 `PAYOUT_REQUEST` and 15 `REFUND_TAKE_BACK`, in version 15 also 20 `PAYMENT_RETURN`, in version 16 also 16 `RATE_OFFER`, in version 17 also 17 `LATE_ANSWER` |
| HR-20 | Application layout | `0xA0` |
| HR-21 | Codes in slots | approval states 0 to 3, in version 4 also 4, in version 7 also 5 and in version 13 also 6, and the bits of `legs` and `flags` (§4.6); `status` 1 for an open account and for a cut statement; `past_due` 1 and bit 0 of a statement's `flags` for a missed minimum payment; the bits of `grace` and bit 1 of `flags` in version 8 (`interest-design.md` §4); the codes of a DISPUTE slot and bit 2 of `flags` in version 11 (`disputes-design.md` §4) |
| HR-22 | Resolution of stored times | whole seconds from `OPEN_NS` |
| HR-23 | First digit of the numbers, from version 12 on (`tokens-design.md` §2) | 9 |
| HR-24 | Rules versions | 1, without payments, for the slice; 2, with payments, for the full run; 3, with payments and the late fee; 4, with these and the expiry of approvals; 5, with these and the request limit; 6, with these and stand-in; 7, with these, clearing in parts and reversal; 8, with these and interest; 9, with these and merchant refunds; 10, with these and the presentation of the card; 11, with these and disputes; 12, with these and tokens and virtual card numbers; 13, with these, estimates and extending requests; 14, with these, the payout of a credit balance and the take-back of a refund; 15, with these, a place for each payment and the return of one; 16, with these and a second rate; 17, with these and stand-in completed; 18, with these and accounts opened during the year; 20, with these, limits by entry method and giving back to a virtual card; 21, with these and card numbers resolved in front of the engine |
| HR-25 | Settlement period | 3,600 virtual seconds by default. It is a parameter of the generator (`settlement_period_s` in `../world/world-design.md` §2.1, 60 to 86,400 and a divisor of 86,400). The rules never read it; they see only the TICKs |
| HR-26 | Day of receipt of a payment, and its cut-off | the day in which its window ends, a window that ends at 00:00 UTC ending the day before; so the cut-off is the end of the UTC day; every day of the year is a payment day. 12 CFR 1026.10(b)(2)(ii) allows a cut-off no earlier than 17:00 on the due date at the place the issuer specifies for receiving payments. The issuers of the card year receive payments at a place that keeps UTC, so the cut-off is seven hours later than the earliest one allowed. The place is an invention, like the issuers. The rule of 1026.10(d)(1) for days without mail does not arise, because the simulation has no mail |
| HR-27 | Minimum payment | the greater of 2,500 cents and 1% of the statement balance, truncated, plus in version 3 the late fee on the statement and in version 8 the interest of its cycle, of both balances and with accrued interest that falls due where there is an offer, in version 11 without a late fee that has come back (`disputes-design.md` §10), and in version 15 with the interest that returned payments have added in the cycle (`payments-design.md` §8); never above the balance or `MAX_AMOUNT`; 0 for a balance of 0 or less. Comment 53-1 says that 1026.53 does not limit how an issuer sets it |
| HR-28 | Payment above what is owed | credited in full, whatever its size, carried as a negative balance, raises open-to-buy above the credit limit, at version 15 after 60 days, not refunded below version 14. Departs there from 12 CFR 1026.11(a)(2) and (3), which ask for refunds; version 14 pays the balance out (`credit-balance-design.md` §12). In version 9 a merchant's refund brings credit balances as well (`refunds-design.md` §12.1) |
| HR-29 | When a payment frees open-to-buy | at the settlement step that ends its window, with no hold on the funds up to version 14, and from there on with one on what was not owed (HR-Y10) |
| HR-30 | Repeated payments | recognised by the account's ascending payment number, 0 to 65,534; a number that the account has had has no effect. With `R = 2` nor has any other below the highest one taken; in version 3 one that is at most five below it is taken (HR-37). For a payment that is never taken because it was overtaken this departs from 12 CFR 1026.10(a), which asks that it be credited |
| HR-31 | Payment below the minimum by the due day | marks the account until the next statement, and that statement; in version 3 it also costs the late fee; no other consequence |
| HR-32 | Payment to an account that is not open, or before any statement | credited like any other |
| HR-33 | Late fee amounts | run parameters; by default 3,000 cents for a first and 4,100 for a repeat late payment; chosen for the card year, not presented as the regulation's current figures (§13). No rule here holds them to a limit of 12 CFR 1026.52(b)(1) |
| HR-34 | When the late fee is charged | at the settlement step that closes the due day, with no days of courtesy, on every failed due test, without waiver or reversal. Days of courtesy and waivers are the issuer's to give; for the reversal of 12 CFR 1026.10(c) see §6.6 |
| HR-35 | Rounding of the late fee | none; a capped fee is the missed minimum to the cent. Comment 52(b)-2 allows rounding to the nearest dollar and does not ask for it |
| HR-36 | Calendar year of a fee | that of the closing day of the statement on which it stands; one of the forms comment 7(b)(6)-3.i allows |
| HR-37 | Reach of an overtaken payment | in version 3 five payment numbers, up to version 14, below the highest one taken, whether or not the numbers between have come; a payment further below is lost and not dead-lettered |

## 12. Planned Areas

These areas are not designed here. The bytes listed are held for them and stay zero until the area that claims them is specified.

| Area | Bytes held |
|---|---|
| The rest of the account under Regulation Z (other fees) | LEDGER `60..64`; bits 2 to 7 of `grace`, and bits 3 to 7 of `flags` on a statement |
| Clearing and settlement positions | WORLD `32..64`; payload `16..64` of a `REFUND`, for the acquirer |
| A further rule added to a running year | APPROVAL `40..44`. AUTH `46..48` holds `stated_day` from version 18 on (`account-openings-design.md` §3) |
| The other side of a dispute, between the issuer and the merchant's bank | DISPUTE: bits 1 to 7 of `marks` (`disputes-design.md` §13) |
| Chargebacks | REFUND `28..32` holds what a refund gave back of a dispute's credit (`disputes-design.md` §13.1), and that area adds its own credits to it |
| An account that changes its number | payload `32` and `36..64` of the authorization legs. AUTH `48..64` and `secondary_value` are used by version 12 (`tokens-design.md` §4.1), and version 21 never replaces a number (`card-numbers-design.md` §14) |

**Another kind of fee** needs more bytes than are left. LEDGER has eight free (`28..32`, `60..64`), in two halves that hold no `i64`, and STATEMENT has none. A minimum charge in place of interest would be a fee of its own (comment 7(b)(6)-4), and cannot share `late_fee`, because the repeat amount is decided from that field. The area that brings one sizes a slot kind of its own (§16), as the second rate does (`second-rate-design.md` §4.4).

A new record kind or a new use of held bytes makes a new rules version (§1), which contains the ones before it. A new slot kind changes `slot_count`, and so belongs to a new run.

## 13. Sources

Grades and full references are in the registry of `card-year-design.md` §8. Unless a row says otherwise, a clause is that of the eCFR issue of 2026-12-22. A row says what the source says; where the card year does less, the row or the section it serves says so.

| Used for | Source | Grade |
|---|---|---|
| Due date at least 21 days after delivery | 12 CFR 1026.5(b)(2)(ii)(A)(1) | opened and verified |
| Same due day of the month every cycle | 12 CFR 1026.7(b)(11)(i)(A) | opened and verified |
| Statement contents, met: previous balance; closing date and new balance | 12 CFR 1026.7(b)(1), (10) | opened and verified |
| Statement contents, met in part: each purchase with its amount, date, seller's name and, unless it may be omitted, place; each credit with its amount and, where a delay in crediting can cause a charge, its date; the minimum payment, which version 2 has without the grouping the clause asks for | 12 CFR 1026.7(b)(2) with 1026.8(a)(1)(ii); 1026.7(b)(3) and comment 7(b)(3)-3; 1026.7(b)(13) | opened and verified |
| Statement contents, missing: an address for notices of billing errors; repayment warnings and estimates | 12 CFR 1026.7(b)(9), (12) | opened and verified |
| A payment is credited as of the date of receipt, unless a delay causes no charge. Not kept for a payment lost because it was overtaken (§6.5) | 12 CFR 1026.10(a) and comments 10(a)-1 and -2 | opened and verified |
| A charge caused by crediting a payment too late is credited back in the next billing cycle. Not modelled (§6.6) | 12 CFR 1026.10(c) | opened and verified |
| A cut-off time no earlier than 5 p.m. on the due date, at the location the creditor specifies for receiving payments. The card year's keeps UTC, by a house rule (HR-26) | 12 CFR 1026.10(b)(2)(ii) | opened and verified |
| A minimum payment received within 21 days after delivery of the statement is not treated as late. Not kept for a payment lost because it was overtaken (§6.5) | 12 CFR 1026.5(b)(2)(ii)(A)(2) | opened and verified |
| An overpayment of more than $1 is credited to the account. The refund duties of (a)(2) and (a)(3) are modelled from version 14 on | 12 CFR 1026.11(a)(1) | opened and verified |
| A statement is required for a cycle that ends with "a debit or credit balance of more than $1 or on which a finance charge has been imposed"; here one is cut regardless | 12 CFR 1026.5(b)(2)(i) | opened and verified |
| Monthly cycles on a fixed date count as equal; the first cycle is exempt | 12 CFR 1026.2(a)(4) and comment 2(a)(4)-3 | opened and verified |
| A late fee has one limit for a first violation and a higher one after a fee for a violation of the same type in the same or one of the six billing cycles before | 12 CFR 1026.52(b)(1)(ii)(A) and (B), in the text of 2024-05-01, before the amendment of 89 FR 19128 | opened and verified |
| A late payment occurs in the billing cycle in which it may first be treated as late | comment 52(b)(1)(ii)-1.i.A | opened and verified |
| The higher limit applies until six consecutive complete billing cycles have passed without that type of violation. The issue of 2026-12-22 says so of penalty fees other than late fees, and by way of (b)(1)(ii)(E) of the late fees of smaller issuers; that of 2024-05-01 says it of every penalty fee. The card year applies it to its late fee | comments 52(b)(1)(ii)-1.i and -4 | opened and verified |
| A late fee is at most the required minimum payment due immediately before it is assessed, in full even when part of it was paid, and not the next minimum | 12 CFR 1026.52(b)(2)(i)(A) and comment 52(b)(2)(i)-1.i to iii | opened and verified |
| One fee for one missed minimum, however long unpaid; a new fee when the next minimum is missed | 12 CFR 1026.52(b)(2)(ii) and comment 52(b)(2)(ii)-1.i | opened and verified |
| Late fees do not count toward the limit on fees in the first year | 12 CFR 1026.52(a)(2)(i) | opened and verified |
| Totals of fees for the statement period and the calendar year to date | 12 CFR 1026.7(b)(6)(iii) | opened and verified |
| The calendar year may be the 12 monthly cycles that begin in December to November | comment 7(b)(6)-3.i.B | opened and verified |
| The statement names the late fee that may be imposed; where it can vary, the highest with an indication that it could be lower will do, such as "up to". The text form of version 3 does this (§6.4) | 12 CFR 1026.7(b)(11)(i)(B) and comment 7(b)(11)-4 | opened and verified |
| Names of the authorization and financial messages | ISO 20022 ATICA, cain.001 and cain.003 | reported, not opened |

None of these fixes how large a minimum payment is. 1026.7(b)(13) only says where the statement shows it, and comment 53-1 says that 1026.53 does not limit the issuer's ability to determine it, consistent with other law and guidance. Comment 52(b)(2)(ii)-1.i takes both cases as lawful, a next minimum that includes the missed one and the fee, and one that includes neither.

**The late fee amounts.** 1026.52(b)(1) allows a late fee on either of two grounds. Under (b)(1)(i) the issuer determines that the fee is a reasonable proportion of its costs from late payments; no amount is named. Under (b)(1)(ii), the safe harbors, the fee stays within a printed amount and no determination is needed. The printed amounts are therefore limits of the safe harbor and not of every late fee. Either way the two rules of (b)(2) hold.

| Text | Safe harbor for a late fee |
|---|---|
| eCFR, issue of 2026-12-22 | $8, with no higher amount for a repeat. For a smaller issuer $32, and $43 for a repeat within the same billing cycle or the next six ((b)(1)(ii)(E)). An issuer is smaller when it and its affiliates had fewer than one million open credit card accounts for the entire preceding calendar year ((b)(3)) |
| eCFR, 2024-05-01 | $30, and $41 for a repeat within the same billing cycle or the next six, for every issuer |

- *Established.* The figures of $8, $32 and $43 and the exemption of smaller issuers were written into the section by the rule published at 89 FR 19128, with an effective date of 14 May 2024. A federal court stayed that rule on 10 May 2024, refused on 6 December 2024 to lift the stay, and vacated the rule, without excepting any part, on 15 April 2025. The three orders say so, and for the vacatur the CFPB's page on the rule as well (`card-year-design.md` §8). By these orders the rule's amounts never applied. The eCFR still prints the rule's amendments.
- *Not established.* Which amounts are in force since the vacatur. The order that vacated the rule and the CFPB's page name none. That $30 and $41 apply is an inference, though a strong one: they are the text that the rule would have replaced, and the opinion of 6 December 2024 calls them "the current safe harbor". That was said in passing, while the rule was stayed and before it was vacated. Comment 52(b)(1)(ii)-2.i.J, which gives $30 and $41 as the limits through 13 May 2024, does not settle it: it speaks of the time before, and the vacated rule itself added it.
- *What the card year does.* Its defaults equal the older pair, and its two amounts and six cycles follow the structure of the older text, which the issue of 2026-12-22 keeps for smaller issuers. They are above the printed $8 and below the printed $32 and $43. How many accounts its issuers hold beyond the simulated ones is not said, so neither printed limit is claimed as theirs. With both parameters at 800 a run charges at most what the printed safe harbor allows any issuer; 3,200 and 4,300 are its amounts for a smaller one.

No element path, field length or code value of ISO 20022 is used or claimed.

## 14. Specification Facets

| Facet | Owns |
|---|---|
| `WIRE` | §2 to §4: parameters, time, money, id plan, records, acceptance, output forms, slot layouts |
| `AUTH` | §5: intake |
| `SETTLE` | §6.1 to §6.3, the credit of payments in §6.5 and the charge of the late fee in §6.6: effective TICK, window close, approvals, payments, late fee, open-to-buy, WORLD |
| `STMT` | §6.4 and the rest of §6.5 and §6.6: day boundary, cycle close, statement, minimum payment, due test, year-to-date total |
| `INV` | §7, §8: invariants, determinism. `INV-001` to `INV-018` are V1 to V18, `INV-030` to `INV-034` are V19 to V23, `INV-036` and `INV-037` are V24 and V25 |
| `LIFE` | `approval-life-design.md`: the version 4 run parameter, state, flag, expiry rule and post case, V11 and V18 in their version 4 form, V26 to V30; its lines are in `approval-life-specs.md`. From 038 on `approval-parts-design.md`: all of version 7, with V8, V9, V11, V18 and V27 in the form of that version, VP1 to VP8, and a part or a reversal that comes before an advice; its lines are in `approval-parts-specs.md`. From 131 on `approval-kinds-design.md`: all of version 13, with V11, V18, V26, V27, V29, V30, VP2 and VP6 in the form of that version and VK1 to VK10; its lines are in `approval-kinds-specs.md` |
| `INTEREST` | `interest-design.md`: all of version 8, with V2, V3, V13, V19 and V20 in the form of that version and VI1 to VI6; its lines are in `interest-specs.md` |
| `REFUND` | `refunds-design.md`: all of version 9, with the form that the lines of interest take beside refunds, V2, V3, V4, V13, V20, V24, V25, VI2 and VI5 in the form of that version, and VR1 to VR8; its lines are in `refunds-specs.md` |
| `DISP` | `disputes-design.md`: all of version 11, with V2, V3, V4, V13, V19, V20, V24, V25, VI2, VI3, VI5 and VI6 in the form of that version and DV1 to DV11; its lines are in `disputes-specs.md` |
| `PAYOUT` | `credit-balance-design.md`: all of version 14, with V2, V3, V4, V13, V20, V24, V25, VR1, VR7 and VR8 in the form of that version and VC1 to VC12; its lines are in `credit-balance-specs.md` |
| `PAY` | `payments-design.md`: all of version 15, with V2, V3, V4, V13, V19, VI1 and VI2 in the form of that version and VY1 to VY10; its lines are in `payments-specs.md` |
| `OFFER` | `second-rate-design.md`: all of version 16, with V2, V3, V13, V18, V19, VI2 and VY7 in the form of that version and VA1 to VA7; its lines are in `second-rate-specs.md` |
| `LIMIT` | `mid-year-rule-design.md` §1 to §7: the version 5 record, fields, response code, limit test, order of the credit decision and reset, V13 in its version 5 form, VL1 to VL5. Its lines are in `mid-year-rule-specs.md` |
| `SWITCH` | `mid-year-rule-design.md` §9 and §10: a run whose version changes from 4 to 5 at a barrier, when a program refuses the change, and what a comparison of such runs must show. From 054 on, `year-change-design.md`: a year in two parts, each with a manifest of its own, which versions it may change between, and how the network's number begins. Its lines are in `mid-year-rule-specs.md` |
| `STANDIN` | `stand-in-design.md`: the version 6 parameters, answer time, advice, fields, codes, the network's answer, the confirm rule for an approval of the network, the reset, VS1 to VS6 and the version 6 forms of V8, V10, V11, V16, V17 and V28. Its lines are in `stand-in-specs.md`. From 092 on: `stand-in-complete-design.md`, the version 17 parameters, the late answer, the block, the comparison, VS7 to VS15 and the version 17 forms of older invariants, with its lines in `stand-in-complete-specs.md` |
| `FRONT` | `front-of-path-design.md`: the presentation on the authorization legs, the evidence value and its key, what a leg proves, the refusal of a leg before anything reads the account, `APPROVAL.presentation`, VF1 to VF4 and the version 10 form of V13. Its lines are in `front-of-path-specs.md` |
| `TOKEN` | `tokens-design.md`: the numbers, the `CREDENTIAL` record, `AUTH.token_1` to `AUTH.card_word`, when a number is good, the refusal by the network and by the issuer, the money of a virtual card, the end with the last month, codes 9 and 10, VT1 to VT7 and the version 12 forms of V13 and VS5. Its lines are in `tokens-specs.md` |
| `OPEN` | `account-openings-design.md`: the two fields of version 18, the step that finds an account, the condition on a cycle close, the days on which interest counts, VO1 to VO7 and the version 18 form of V13. Its lines are in `account-openings-specs.md` |
| `ENTRY` | `entry-limits-design.md`: the ceilings and the points, the entry test and its place, code 11, `AUTH.entry_points`, the mark on an approval, the amount that a virtual card gets back, numbers out of reach, VE1 to VE9 and the version 20 forms of V13, VF1, VF3, VT1, VT3 and VT6. Its lines are in `entry-limits-specs.md` |
| `NUMBER` | `card-numbers-design.md`: the drawn number, creation, the list, the resolved record, the file and its restart, VN1 to VN6. Its lines are in `card-numbers-specs.md` |

The properties of §9 are requirements on the generator and belong to `../world/`. The state after the worked example of §10 is specified in `SETTLE` and `STMT`.

## 15. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Approval slot ids** | A block of `N` slots per account; the slot id gives account and request number | One dense range in stream order, with a window ordinal on both legs | A 4-bit log entry has no room to say which approval it belongs to. With dense ids, two requests that carry one ordinal, or a leg that arrives a window late, attach an approval to another request's decision. With blocks the entry's position names the approval exactly, and a leg whose account and approval disagree is rejected from its own bytes. Given up: slots an account does not use are still stored. |
| **Size of the blocks** | One size `N` for all accounts | A directory of exact block sizes | One number is the smaller interface. Every use goes through `approval(a, n)`, so a directory can replace it if unused slots cost too much at scale. |
| **Decision log** | 16 entries of a code each, addressed from `window_base` | 8 entries holding approval id and code; a separate log slot per account | Eight full entries fill half the account's slot and leave no room for stand-in counters, tokens or slack. A record can reach only one slot, so the log must be in the slot the decision reads. |
| **Window close writes every response** | Every request number below `window_next` gets a code, `UNLOGGED` where the log has none | Leaving such requests without a code | A number below `window_base` can never be decided again. Giving it a code makes that visible and makes V7 exact. |
| **Decision before record** | `AUTH_DECIDE` first, then `AUTH_RECORD` | The reverse | The answer does not wait for the record keeping. The rules accept either order. |
| **What decides a leg's window** | Its position between effective TICKs | Its timestamp | An account's slot cannot tell which window is current without a rewrite at each TICK, and a late leg must have an outcome in any case. |
| **TICKs that go back, repeat or leave the range** | Ignored and counted | Dead-lettered; treated as a settlement step | An accepted TICK has already passed the host checks. A step at an earlier time would close days twice. The range also bounds the number of days a step can close. |
| **Clearing against a declined request** | Posted, flagged, `state` stays `DECLINED` | Moved to `CLEARED`; not posted | A final state stays final, and the merchant's claim is not lost. The dispute area decides what follows. |
| **Clearing for an account that is not open** | Posted and flagged | Held until the account opens | Holding it would need a queue and could last for ever. The balance is on the ledger, and the account's first statement shows it. |
| **Opening an account that has postings** | The limit is added to `open_to_buy` | Setting `open_to_buy` to the limit and letting the next settlement step correct it | The clearings posted earlier would be forgotten until that step, and the account could be approved for more than its limit within one window. An ordinary opening gives the same result either way. |
| **Two legs that disagree on the amount** | The recorded leg's amount holds; a net difference per account and window is counted in `recon_breaks` | Storing amounts in the log | There is no room for sixteen amounts. The counter makes a net disagreement visible. |
| **Answer to a repeated request** | None | A second copy of the first answer | Egress holds each approval once, so its count can be checked against the table (V17). |
| **Routing** | An issuer number on the leg, checked against the account's issuer | A 16-digit card number with a check digit | The slice needs one routing decision, not card numbers. They arrive with tokens and virtual numbers, and `secondary_value` is held for them. |
| **CRC on data records** | Required; a record without it is rejected | Accepting it, as the host does | Otherwise one flipped flag bit switches off the check that would have caught it. |
| **Due date** | Earliest fixed day of the month at least 21 days after the cut | A fixed number of days after closing; an offset from `closing_day` | The first moves the day of the month. The second breaks the 21-day bound when a statement is cut late. |
| **Delivery day** | The day of the cutting step | A mailing lag of some days | The simulation has no mail. A lag can be added to `cut_day + 21`. |
| **Statement for a zero balance** | Always cut | Only when 12 CFR 1026.5(b)(2)(i) requires one | The regulation permits it, and the statement chain has no gaps. |
| **Confirmed holds** | On LEDGER, with `open_to_buy` as the one derived figure on AUTH | On AUTH beside the limit | The decision needs only the difference. AUTH keeps sixteen more bytes for tokens. |
| **Clean barrier before any effective TICK** | Clean when no accepted data record stands before it | Clean in every case, there being no TICK to count from | `AUTH_DECIDE, CHECKPOINT` at the start of a stream leaves a log entry in the table. Under the other reading that ordinary table would violate V15. |
| **A leg without effect and the clean barrier** | Any accepted data record makes the barrier not clean | Only one that changed a slot | Acceptance is decided from the record alone. Whether a leg changed its slot is known only to a program that follows the state. Given up: V14 to V16 are not claimed at some barriers where they hold. |
| **Clearings of a well-formed stream** | Each stands after both legs of the approved request it names | Anywhere in the stream | A clearing that settles a window before its request is posted with `NO_APPROVAL`, so a stream described as well formed would contain an approval that is flagged for the order of its records alone. |
| **Parameters out of range** | The run is refused before the first record | Clamping them to the range | A clamped run would answer a question nobody asked, and two programs could clamp differently. |
| **Flags of a posted approval** | Written by the step that posts, then frozen | Deriving them again at each step from response, legs and amounts | The flag records how the clearing was posted. An approval that arrives later does not change that, and nobody would see that it had been irregular. |
| **Partial record at the end** | The complete records are applied and the program fails | Ending as complete with a message | A cut file would pass for a whole one. |
| **Default `RUN_TAG`** | None; it must be given | A fixed value such as 1 | A default would bind unrelated runs to one another. |
| **Counts of TICKs** | Modulo `2^32` | Stopping at the greatest value; `u64` fields | Every stream has an outcome without a special case, and no realistic run comes near the bound. |
| **Stored times** | Whole seconds in a `u32` | Nanoseconds in a `u64` | Two times per approval leave room for the reversal fields. |
| **Switching payments on** | A rules version per run, given as `R` | A yes-or-no parameter beside one version; one version for all runs, with a minimum on every statement | A run is already bound to a version by its manifest, and versions stay a single line where switches would multiply. With one version, every statement of a run without payments would carry a minimum nobody could pay. Given up: a program keeps the older rules. |
| **Where a run says its version** | The manifest line `rules_version` | A line of its own for payments | The line exists and binds every run already. Another line before the last would change the stream identity, and with it the `RUN_TAG`, of runs without payments. |
| **Invariants of a version 1 run** | V1 to V18, with the fields of later versions read by V13 alone | All invariants at every version | The fields are reserved there. One wrong byte in them is one finding, a reserved byte that is not zero. |
| **A payment byte in a statement not yet cut, at version 1** | A violation of V5 and of V13 | Of V13 alone, as in a cut statement | V5 asks for 64 zero bytes in such a slot, whatever the field. An exception for some bytes would make it weaker at version 1 than at version 2. |
| **A `past_due` other than 0 and 1** | Outside the rules at a cycle close; V20 judges it | Defining it as past due, or as not | No stream leaves such a byte. A definition would be a rule for damage that no stream can test, and a damaged mark would pass as an ordinary one. |
| **Address of a payment** | The LEDGER slot | The AUTH slot; the STATEMENT slot it pays; a slot kind of its own | The eight bytes of AUTH that an operator could use are those of stand-in. A statement never changes once cut, and there is none before the first close. A new kind would store every payment and enlarge every table. |
| **Bytes a payment writes** | `32..40` of LEDGER, the network zone | `28..32`, in the issuer zone; a fourth zone | Four bytes hold a sum of at most 42 greatest payments and no payment number. A new zone would take the bytes held for a rule added later, or those where only settlement writes. |
| **Width of the window's sum** | `u48` | `u32` with a greatest number of payments per window | The sum of all payments an account can make fits in 43 bits, so no payment is refused for want of room, and version 3 has the other five for the numbers owed. |
| **Telling payments apart** | An ascending number per account | No identity, every accepted record counts; a bit per recent number | Without identity a repeated record pays twice. Given up with `R = 2`: of two payments whose order is reversed, the lower number has no effect, and only the stream shows it. |
| **A payment that was overtaken** | In version 3 credited when its number is at most five below the highest; one bit for each of the five beside the sum of the window | Losing every one of them, as with `R = 2`; a wider memory in LEDGER `40..48`; a payment refused as a dead letter | The cardholder is not to owe, and pay a fee on, money that reached the issuer. Five bits are what the eight bytes of payments leave free, and interest claims the other field. A dead letter would show the loss and not repair it. Given up: a payment overtaken by more than five numbers is lost in silence. |
| **What the five are counted in** | Payment numbers | Payments that have come | The slot knows the numbers it has passed, not how many records will still come. A number left out for good uses one of the five until it is out of reach. |
| **A fee charged before a payment taken out of turn** | Stands, and so does the mark | Taking the fee back when the payment would have met the minimum | The payment is received when its record stands in the stream, so it was late. The rule is that of every payment after the due day, and it needs no memory of when the overtaking payment came. |
| **Greatest payment number** | 65,534; 65,535 is rejected | Taking it and letting `payment_next` wrap to 0 | After the wrap every old payment would count again. |
| **When a payment counts** | Credited at the step that ends its window; position decides | Its own timestamp | As for every leg: a slot cannot tell a late stamp from a wrong one, so the mark, and in version 3 the late fee, would depend on a stamp that nothing can check. A well-formed stream gives the same day either way. |
| **Cut-off** | End of the UTC day | 17:00 | It is a day boundary that settlement already has. It lies after the regulation's bound of 17:00, because the place where payments are received keeps UTC (HR-26). |
| **Minimum payment formula** | 2,500 cents or 1%, whichever is greater, up to the balance | A percentage alone; a fixed amount alone; adding the amount missed before | Small balances are paid off and large ones fall. The missed amount is still in the balance. Adding it would let the minimum of an account that stops paying grow toward its whole balance, and with it the cap on the next late fee. |
| **Bound on the minimum** | `MAX_AMOUNT` | None, in an `i64` | One payment can always pay it, and four bytes hold it. Only balances built from unapproved clearings come near. |
| **Payment above the balance** | Credited in full; open-to-buy exceeds the limit | Rejecting it; capping open-to-buy at the limit | 12 CFR 1026.11(a)(1) asks for the credit when it exceeds $1. The cap would be a second formula for one figure, and purchases use the credit up either way. |
| **Past-due mark** | On LEDGER from the due test to the next cut, then on the next statement | On the statement that was missed; none | A cut statement never changes (V18). Without a mark the table would not show who missed. |
| **A payment after the due day** | Leaves the mark | Clears it | The mark states what was true on the due day; a late payment is not a timely one. |
| **Payments counted for a minimum** | Those credited after the cut | Those of the whole cycle month; those stamped after the closing day | They are the ones not yet in the balance the minimum was computed from, and `cycle_payments` is exactly their sum. |
| **Late fee in the minimum payment** | Added to the 1% part, `b / 100 + f` | Left in the balance only; added on top of the greater of the two parts | A fee is paid with the next minimum instead of over years at 1%. On a small balance the 2,500 cents already cover it. In version 8 the interest joins in the same place. |
| **Late fee amounts** | Two run parameters with defaults of the card year's own, 3,000 and 4,100 | The $8, or $32 and $43 for a smaller issuer, printed in the current eCFR; constants in the rules; amounts based on an issuer's costs | The printed figures belong to a vacated rule, and none of the sources read says which amounts have been in force since the vacatur. As parameters either reading can be run. The card year has no costs to base an amount on. |
| **Range of the amounts** | `0 ..= 65,535` cents | Up to `MAX_AMOUNT` in four bytes; at least 1 cent | Two bytes in each slot leave whole eight-byte fields for interest. The range holds every amount the sources name more than ten times over. An amount of 0 switches the fee off, and with payment numbers in order and none left out a run of version 3 then equals one of version 2 (§1). |
| **What makes a fee a repeat** | A `late_fee` that is not 0 on one of the six statements before the current cycle | `PAST_DUE` marks; a counter or a cycle index on LEDGER | The higher amount needs an earlier fee that was imposed (comment 52(b)(1)(ii)-1.i), and a mark without a fee is none. The same comment ends the span after six cycles without a late payment, not without a fee; the two differ only when the repeat amount is 0, and there the first amount returns while the comment would still permit the higher one. It permits that amount and never requires it. The statements already hold the fees and never change; a counter would be a second record of the same fact and take bytes that interest needs. |
| **After a repeat fee** | It starts a new span of six cycles, like a first one | Counting only from a fee at the first amount | Comment 52(b)(1)(ii)-1.i keeps the higher amount until six consecutive complete cycles pass without a violation of the same type. |
| **Cap of the fee** | The whole minimum that was missed | The unpaid part of it | Comment 52(b)(2)(i)-1.ii. |
| **When the fee is charged** | At the due test, by the step that closes the due day | At the next cycle close; some days after the due day | The fee is part of the balance as soon as it is owed, and its statement is that of the cycle in which it was charged. Regulation Z leaves days of courtesy to the issuer and to State law (comments 7(b)(11)-1 and -2), and the card year models neither. |
| **Current fee on LEDGER** | Stored in `cycle_late_fee` | Derived from `past_due` and the statements at the cycle close | It costs two bytes, and a checker can compare it with the derived value (V25) and account for the balance term by term (V4). |
| **Fee apart from purchases** | A field of its own on LEDGER and STATEMENT | Adding it to `cycle_purchases` | The statement shows fees apart from transactions (12 CFR 1026.7(b)(6), comment 7(b)(2)-1), and `purchases` stays the sum of the posted approvals. |
| **One field for late fees only** | `late_fee` | `fees`, a sum of all kinds | The repeat amount is decided from this field. A sum would make another kind of fee count as a late payment. |
| **Year-to-date total** | Derived from the account's statements | Stored on STATEMENT; a running total on LEDGER | It is a sum over at most 12 slots that never change, so a stored copy could only disagree with them. A stored total would need four bytes, and one for interest eight; version 8 leaves none on STATEMENT. |
| **The late fee that may be imposed** | Named in the text form of a statement, as the greater of the two amounts | Two bytes of STATEMENT; the amount that would apply to this account | It is the same on every statement of a run, so a slot field would repeat a run parameter. The amount for one account would need the look back and the cap of §6.6 a second time, in every program that shows a statement; the clause accepts the highest. |
| **Calendar year of a fee** | That of the statement's closing day | That of the day on which it was charged | Comment 7(b)(6)-3.i.B allows it, and the statements alone give the total. By the other rule one statement could hold fees of two years. |
| **Number of payments on a statement** | Not stored | A count beside the sum, as for purchases | No source asks for a count; 12 CFR 1026.7(b)(3) asks for each payment, which a count would not give. A window has no room to count. |

## 16. Open Questions & Future Decisions

1. Whether unused approval slots cost enough at full-year scale to replace the uniform block size with a directory.
2. Whether a retransmitted request should receive its first answer again. That needs an output record that is not an approval.
3. Whether a second rate or another kind of fee changes when a credit balance is paid out (`credit-balance-design.md` §14.2).
4. Whether the default fee amounts should change once an official text states the ones in force (§13).
5. Whether the default first fee should lie below the smallest usual minimum payment. With 3,000 against a minimum of 2,500, the cap decides the first fee on every balance under 300,000 cents that carries no other fee.
6. Where an area that adds another kind of fee keeps it. LEDGER has no free eight-byte field and STATEMENT no free byte (§12). A slot kind of its own, one per account or per statement, would hold it, at the price of a larger table.

## 17. References

- `docs/intent/gym/card-year/card-year-design.md`: architecture, landing order, source registry
- `docs/intent/core/abi/abi-design.md` §3 to §6: envelope, status codes, validation order, output forms
- `approval-life-design.md`: the expiry of an approval
- `mid-year-rule-design.md`: the request limit, and a change of version during a run
- `stand-in-design.md`: the answer of the network for a late issuer, and the advice
- `year-change-design.md`: a year in two parts with a manifest and a rules version each
- `approval-parts-design.md`: reversal and clearing in parts
- `interest-design.md`: interest
- `refunds-design.md`: merchant refunds
- `front-of-path-design.md`: how a card was presented, and the refusal of a request that does not prove itself
- `tokens-design.md`: tokens and virtual card numbers, and the refusal of a number where it is not good
- `stand-in-complete-design.md`: its limits over days, the issuer's late answer, and the comparison of both parties' figures
- `account-openings-design.md`: accounts opened during the year
- `entry-limits-design.md`: limits by entry method, and what a virtual card gets back
- `card-numbers-design.md`: requests that name a card number, and the list that finds the account
- `disputes-design.md`: disputes, the issuer's side
- `approval-kinds-design.md`: estimates and extending requests
- `credit-balance-design.md`: payout of a credit balance and take-back of a refund
- `payments-design.md`: a place for each payment, and payments that come back
- `second-rate-design.md`: a second rate and the division of payments
- `../engine/engine-design.md`, `../world/world-design.md`, `../proof/proof-design.md`
