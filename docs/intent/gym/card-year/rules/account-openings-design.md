---
parent: rules
prefix: NC-GYM-CARD-RULES-OPEN
---

# rules — Accounts Opened During the Year (rules version 18)

Parent: `rules-design.md`, which this document extends and whose terms it uses
Stands on: `stand-in-complete-design.md` (rules version 17) and the versions before it
Specs: `account-openings-specs.md` (`NC-GYM-CARD-RULES-OPEN`)
Examples: `account-openings-examples.md`
Decision: `../decisions/account-openings.md`

## 1. Context

An `ACCOUNT_OPEN` is accepted at any time of the range, and versions 1 to 17 treat an account as open from the moment its record is read. No slot says since when. A settlement step that closes several days therefore cannot tell the days on which a new account existed from those on which it did not, and closes its cycle on all of them. An account opened on 11 January with cycle day 10, in a gap of the TICKs from the 9th to the 12th, gets a statement for the 10th. That statement contains a purchase of the 11th, asks for a minimum payment, and costs a late fee when it is not paid (example F1). A gap of two months cuts two statements at once (F3). A wrong close also sets the count of a request limit back (F5).

Version 18 is version 17 with two fields and two conditions:

- **The day of the message is kept.** The `ACCOUNT_OPEN` writes the day of its timestamp into the account's AUTH slot.
- **The opening day is stored.** The first settlement step that sees the account open writes it into the account's LEDGER slot. It is the day of the message, held inside the settlement window in which the message is read.
- **A cycle closes only after the opening day.** The first cycle runs from the opening day to the next cycle day, 1 to 31 days later.
- **Interest counts from the opening day.** A day before it that the same step closes adds nothing to a daily sum (§12).

It adds no record kind, no slot kind, no run parameter, no response code, no reason code and no flag. It claims two bytes of AUTH and two of LEDGER. "Version 18" as a mark means every run with `R >= 18`, as `rules-design.md` §1 says for the other versions. The bounds of the run parameters are those of version 17 (example X1).

**What stays as it is.** Versions 1 to 17 keep their outcome for every stream, that of F1, F3 and F5 included: the four bytes are reserved and zero there, and the close condition is the one of `rules-design.md` §6.4.

**Beside version 17.** Two runs of one stream with `R = 17` and `R = 18` differ in nothing but the two days when two things hold for every account: the step that finds it closes no day before its opening day, and no step closes that day as a cycle day of the account (`OPEN-015`). The step that finds the account need not be the one that closes such a day. With a TICK at every hour it usually closes none, and the opening day decides alone: an account opened at 14:00 on its own cycle day is cut that night by version 17 and not by version 18 (C3). The two agree for every stream whose accounts all open before a first TICK at `START_NS`: the opening day is then the one before the range. They agree as well for an account that is open before the range when the first TICKs are missing (C14, C15). Where a cycle day lies there, version 17 cuts a statement that version 18 does not. Where only an earlier day does, the statements are the same and the sums of daily balances can differ: what was posted before the opening bears interest at version 17 from the first closed day on.

## 2. Terms

| Term | Meaning |
|---|---|
| Window | Of a settlement step at `S`: the time from the last effective TICK before it up to `S`. The first window of a run has no such TICK and reaches back to the day before the range |
| Finding step | The first settlement step after an account's opening. It *finds* the account |
| Stated day | The day of the timestamp of the `ACCOUNT_OPEN` that opened the account |
| Opening day | The stated day, but no earlier than the first day of the window of the finding step and no later than its last. The finding step stores it |
| First cycle | The days after the opening day up to and including the first closing day |
| Not yet found | Of an account: open, with no settlement step since its opening |

## 3. The Fields

| Slot | Off | Type | Field | By | Meaning |
|---|---|---|---|---|---|
| AUTH | 46 | u16 | `AUTH.stated_day` | I | 0 while the account is not open, else `M − START_DAY + 2` for the stated day `M` |
| LEDGER | 30 | u16 | `LEDGER.opening_day` | S | 0 while no step has found the account open, else `D − START_DAY + 2` for the opening day `D` |

Both count alike: 1 stands for the day before the range, 2 for its first day and `DAYS + 1` for its last. An `ACCOUNT_OPEN` is accepted only with a timestamp from `OPEN_NS` on and before `END_NS`, so `M` has no other value. `DAYS` is at most 3,660, so the greatest value is 3,661 and fits.

An `opening_day` of 0 does not mean "opened before the year". An account that is open before the first day is found like any other, by the first step of the run, and has 1. If 0 stood for it, a step could not tell it from an account that was opened a minute ago.

There are two fields because no one has both facts at once. Intake sees the timestamp and does not know where the window ends, nor may it read where it began, since that stands in the WORLD slot. The step knows the window and does not see the message. A record reaches one slot, and that of the `ACCOUNT_OPEN` is AUTH. A difference between the two fields afterwards tells that the message was read outside the day it states.

## 4. Records Around an Opening

Intake does one thing that it does not do at version 17: the `ACCOUNT_OPEN` that opens an account also writes `stated_day`. Everything else is as it was.

| Record | For an account that is not open | Example |
|---|---|---|
| `AUTH_DECIDE` | answered with `DECLINED_NOT_OPEN` (3), or `DECLINED_ROUTE` (4) with a wrong issuer. Where the issuer is silent the network answers in its place (§12), and a wrong value, a token or a number that nobody has is refused before the question whether the account is open. The answer is final: the opening does not change it, and a repeated request gets none | R1 |
| `CLEARING`, `REVERSAL` | posted or kept as without an approval. A posting is in the balance and in the open-to-buy at once, and stands on the first statement | R2, R7 |
| `PAYMENT` | credited by the next step. There is no minimum it could meet, and it stands on the first statement. It can come back like any other (`payments-design.md` §6), before the first close as well | R2, OA3 |
| `REFUND` | credited by the next step, like a payment | — |
| `PAYOUT_REQUEST` | waits for its day, and pays nothing when the account is still not open then (`credit-balance-design.md` §5.1) | — |
| `RATE_OFFER` | refused by the next step: `REFUSED_NOT_OPEN` (`second-rate-design.md` §4.4) | — |
| `DISPUTE_CLAIM` | refused by the next step: `NOT_OPEN` (`disputes-design.md` §5) | — |
| `CREDENTIAL` | issued: a number of an account that is not open is kept, and a request with it is declined as above (`tokens-design.md` §4) | — |
| `LIMIT_SET` | sets the limit. From then on every request counts, also one that is declined because the account is not open | R9 |

`ACCOUNT_OPEN` itself acts at intake, so the next record can be an approved purchase (R1). It adds the credit limit to an `open_to_buy` that earlier postings have moved already (R2). A second one changes nothing, whatever limit, cycle day and timestamp it has: in the same window, after a purchase, after the first statement or after a restart (R3, R6). It renews neither the stated day nor the opening day, also when it comes before the account is found and states an earlier day (R12).

The order of an opening, a clearing and a payment inside one window makes no difference to the table after the step (R4). That of an opening and a request does, because a request is answered when it is read.

## 5. Settlement

The step at `S` keeps the order of `payments-design.md` §6.1 and, with an offer, of `second-rate-design.md` §6.1, with one rule more and two conditions more.

### 5.1 Finding

Before the first closed day, for every account with `AUTH.status = 1` and `LEDGER.opening_day = 0`:

`D = min(last, max(M, first))` and `opening_day = D − START_DAY + 2`,

with the stated day `M = START_DAY + stated_day − 2`, the last day of the window `last = (S − 1) / DAY_NS` and its first day `first = last_settle_ns / DAY_NS`, where `last_settle_ns` is the one before the step. The rule is HR-O2.

- **The last day.** A window that ends at 00:00 ends on the day before. This is the rule by which a payment has its day of receipt (`rules-design.md` §11, HR-26).
- **The first day.** A window that begins at 00:00 begins on the day that begins there. In the first window of a run `last_settle_ns` is 0, and so is `first`: nothing holds the message back, and the earliest stated day there is, the one before the range, can be the opening day (C14).
- **Between them the message decides.** This is the one place of the rules where the timestamp of a message decides about money. The bounds are what the stream itself shows of the time at which the message was read. In a well-formed stream the window lies within one day, and all three days are the same.

What follows for a message:

| The stated day lies | Opening day | Example |
|---|---|---|
| in the window | the stated day | C1, C16, F2 |
| before it: the message is read after a midnight TICK that it was stamped before | the first day of the window | C8, C17 |
| after it: the message is dated ahead | the last day of the window | C18 |

- A step that closes no day finds accounts as well. With an hourly TICK an account opened at 14:00 is found at 15:00.
- An ignored TICK ends no window and finds nothing (R8). It begins none either.
- A field that is not 0 is never written again. An account that is not open is not found, whatever was posted to it (R7).
- Between the opening and the finding step the table shows an open account with a `stated_day` and `opening_day = 0`. A barrier can stand there, and a run can resume from it (R5).

### 5.2 Cycle close

A closed day `d` closes a cycle of an account when the conditions of `rules-design.md` §6.4 hold and `d > D`.

**The step that finds an account can close its first cycle**, and a second one after a gap of more than a month (R8, C14, C20). It closes those that an account from before the gap has on the days after `D`, in the same order, with the same day of the cut and the same due day. As for every account, what was booked in the gap stands on the first statement that the step cuts, also a purchase from after its closing day, and a count of the request limit begins again with the step and not with the midnight (R13).

The test against `D` is also needed for the step after it: an account found at 15:00 has an opening day that the midnight step closes (C3).

The due test and the late fee need no condition. Both read the account's last statement, and there is none before the first close.

### 5.3 The first cycle

The first closing day is the earliest day after `D` whose day of the month is the cycle day. Everything else follows from the rules there are.

| Opening day | Cycle day | `opening_day` | First closing day | Days | Cut | Due | From cut to due |
|---|---|---|---|---|---|---|---|
| 31 Dec 2027 | 1 | 1 | 1 Jan | 1 | 2 Jan | 24 Jan | 22 |
| 1 Jan | 1 | 2 | 1 Feb | 31 | 2 Feb | 24 Feb | 22 |
| 9 Jan | 10 | 10 | 10 Jan | 1 | 11 Jan | 5 Feb | 25 |
| 10 Jan | 10 | 11 | 10 Feb | 31 | 11 Feb | 5 Mar | 23 |
| 10 Jan | 20 | 11 | 20 Jan | 10 | 21 Jan | 15 Feb | 25 |
| 31 Jan | 28 | 32 | 28 Feb | 28 | 29 Feb | 23 Mar | 23 |
| 28 Feb | 28 | 60 | 28 Mar | 29 | 29 Mar | 23 Apr | 25 |
| 29 Feb | 1 | 61 | 1 Mar | 1 | 2 Mar | 24 Mar | 22 |
| 30 Apr | 6 | 122 | 6 May | 6 | 7 May | 1 Jun | 25 |
| 31 Dec | 10 | 367 | 10 Jan 2029 | 10 | 11 Jan 2029 | 5 Feb 2029 | 25 |

The dates are those of 2028 where no year is given, with a TICK at every midnight.

- **Length.** 1 to 31 days. Over the 366 days of 2028 and the day before it, each with the 28 cycle days, there are 10,276 pairs. Each length from 1 to 28 occurs 337 times, 29 occurs 336 times, 30 occurs 308 times and 31 occurs 196 times.
- **An account opened on its own cycle day** waits for the next one: 29 to 31 days in 2028, and 28 from the February of a common year. An account opened the day before has a cycle of one day.
- **29 February** is no cycle day, because none is above 28. It can be an opening day (C10, C11).
- **An account opened late in the range** may have no statement at all. Its purchases stay in the current cycle (C10, C12).
- **The first due day** is at least 21 days after the cut, as for every statement. With a TICK at every midnight it is 22 to 25 days after it: in 1,835 of the pairs 22, in 713 of them 23, in 2,852 of them 24 and in 4,876 of them 25.
- **The first statement** has `cycle_index` 0 and a `previous_balance` of 0, whatever month it belongs to (C12). It contains everything booked since the start of the run, also from before the opening (R2).
- **The first minimum** is that of any statement. It is not lowered because the cycle was short, and it is the whole balance when that is small (C13).
- **The first late fee** is the first amount, capped by the missed minimum: nothing can have preceded it (C1, C4, C13). The six cycles that decide about the repeat amount are counted over the account's own statements.
- **An empty first cycle** has a statement too, as every cycle does (C5).

### 5.4 What a wrong or a late date costs

With a message whose date is right and which is read in its window, no statement is left out and none is cut that the account did not earn, however many TICKs are missing. A date that is not so does harm in two ways. The window bounds both.

**A statement is left out** when the message is read after a midnight TICK that its timestamp lies before, and that midnight begins the account's cycle day. No TICK need be missing. Stamped 9 January 23:59 and read at 00:01, an account with cycle day 10 has the 10th as its opening day and its first statement on 10 February (C17). The account could not be used before the 10th, which is the earliest day that the clause on the first year's fees would allow (§13.1).

**A statement is cut for a day before the account could be used** when TICKs are missing and the date is too early. Read on 11 January and stamped on the 9th, in a gap from the 9th to the 12th, an account with cycle day 10 gets the statement of F1 again, with a purchase of the 11th on it and a late fee when it is not paid (C19). It can reach back to the last TICK before the message and no further; before the first TICK of a run it can reach back to the first day of the range. Where a TICK comes at every hour it cannot happen at all.

A few hours are enough. Read on 10 January at 00:30 and stamped at 23:30 the evening before, with the TICK of 00:00 missing, an account with cycle day 10 gets a statement for the 10th, the very day of its opening. A second message with the right date does not correct it (R12).

How often, on random streams that are hostile on purpose, so that the counts are no rate of a real year (`openings_check.py price 1000`):

| Opening day | First statement left out, of 2,219 accounts | Of these owed, with a balance of more than $1 | Latest first closing day, in days after the stated day |
|---|---|---|---|
| **The stated day, held inside the window** | 5 | 5 | 32 |
| The last day of the window | 154 | 150 | 63 |
| The stated day, wherever the window lies | none, by definition; 256 whose message is dated ahead have their first statement later than by the first row | — | — |

A first statement counts as left out here when the stated day alone would give an earlier one. All 5 are of messages read after midnight. A second set of streams dates two openings of three wrong, by up to five days, by a month, or to the first or last day of the range, and in two streams of five no TICK comes for 45 days after an opening. Of its 479 accounts these have another first statement than the right date would give:

| Opening day | A statement that the right date does not give | A statement left out that the right date gives |
|---|---|---|
| **The stated day, held inside the window** | 32 | 6 |
| The last day of the window | 0 | 69 |
| The stated day, wherever the window lies | 65 | 30 |

The three rows are the readings between which the choice was made (`../decisions/account-openings.md`). By the last day of the window one missing TICK is enough to lose a statement that is owed. An account opened on 9 January at 23:20 with cycle day 10, with the TICK of 00:00 missing, would have its first statement on 10 February and not on 10 January (C16 has the right one). Take every minute of 2028 as the opening, with every cycle day, and let the hourly TICKs directly after it be missing: by that reading, with 1 of them 0.14 % of the accounts lose a statement, with 24 of them 3.28 %, with 72 of them 9.84 %. By the stated day held in the window none of them does.

What the 149 first statements cost that the held day gives and the last day of the window does not (`openings_check.py costs 1000`):

- **The day of the opening is billed.** 148 of them are in the mixed streams. By the place of the message in the stream, 16 of these are for the very day of the opening. The message is stamped up to three hours early there.
- **More late fees.** 12 of the 2,219 accounts pay more late fees than by the last day of the window and none pays fewer, because the first payment falls due a month or more earlier.
- **Little was owed on the closing day itself.** The first statement carries what was booked in the whole gap (§5.2). 145 of the 149 carry more than $1. On 3 of these 145 the purchases and payments dated up to the closing day come to $1 or less.

## 6. The Request Limit in the First Cycle

`cycle_requests` counts from the `LIMIT_SET` to the next close. Under version 18 a wrong close before the opening no longer sets it back (F5, F6), and with it the points for requests without a proof, which count the same cycle from version 20 on (`ENTRY-024`). Neither the opening nor the finding as such does; a cycle that the finding step closes does, as any close (R13). A limit that was set before the opening can be used up by requests that were declined because the account was not open; the first close then sets the count to 0 (R9).

## 7. Holds, Reversal and Parts

An approval of a new account lives as any other. Its term counts from the step that confirms it, which can be the finding step (P1). A purchase that is cleared in parts can stand on the first statement and the second, and one that is taken back before the first close leaves no trace on a statement (P2).

## 8. Invariants

`rules-design.md` §7 says what a barrier is and when it is clean. The invariants of version 17 hold in version 18 in the form they have there. V13 leaves out bytes 46 to 47 of AUTH and 30 to 31 of LEDGER. Seven are new:

| Id | Read from | Holds at | Invariant |
|---|---|---|---|
| VO1 | one table | every barrier | `opening_day <= days_closed + 2`, and `opening_day = 0` when `status = 0` |
| VO2 | one table | every barrier | With `opening_day` above 0, `cycles_closed` is the number of closed days after the opening day whose day of the month is the cycle day, and the `closing_day` of statement `c` is the one with index `c` among them. With `opening_day = 0`, `cycles_closed = 0` |
| VO3 | one table | clean | An open account has an `opening_day` above 0 |
| VO4 | two tables | every barrier | An `opening_day` above 0 never changes. One that was 0 at an earlier barrier is 0 or at least that barrier's `days_closed + 2`, or at least 1 when no effective TICK had come |
| VO5 | one table and the ingress before the barrier | every barrier | `opening_day` is the value that §5.1 gives for the account's first accepted `ACCOUNT_OPEN` and the first effective TICK after it, with `last_settle_ns` the timestamp of the last effective TICK before that one, or 0 where none stands before it. It is 0 where no effective TICK stands between the message and the barrier, or no message does |
| VO6 | one table | every barrier | `stated_day` is in `1 ..= DAYS + 1` when `status = 1`, and 0 when `status = 0` |
| VO7 | one table and the ingress before the barrier | every barrier | `stated_day` is the day of the timestamp of the account's first accepted `ACCOUNT_OPEN`, or 0 without one |

VO4 has the bound of a later barrier although an opening day can lie before the end of its window: no window begins before the step that the earlier barrier shows.

VO2 is the first invariant that says how many statements an account must have. Up to version 17 a program that skips a close and every later one leaves a table that no invariant rejects.

In a run with `R <= 17` a checker neither evaluates nor names VO1 to VO7. A checker that lacks the earlier table names VO4 as skipped beside those of the versions before, and one that lacks the ingress VO5 and VO7.

## 9. No Change Into This Version During a Run

No slot kind is added and `slot_count` stays the same, so a table of version 17 has the right size for version 18. The change is refused all the same (`NC-GYM-CARD-RULES-SWITCH-037`), and it is not one that waits for streams and a comparison to be offered: it is not possible. No change into or out of versions 7 to 17 is defined either (`year-change-design.md`), so a year that changes its version never has this one. An account that opens after the change from 4 to 5, or from 5 to 6, is one of version 5 or 6: it has no stored day, and the fault of F1 (§1) stays possible for it (P3). A year can go on under other rules only where each field that they add says something true when it is 0, for every account that can stand at the barrier, or where a rule of the change can fill it from what the slot holds. Here an `opening_day` of 0 says that no step has found the account yet. In a table of an earlier version it stands in every LEDGER slot, for an account that has been open for ten days as for one that is not open. The first step after the change would find all of them, with no stated day, and call the first day of its window their opening day.

Example X2 shows what that does. An account is open since 31 December with cycle day 10, and the version would change at the barrier of 10 January 00:00. The next step is that of 01:00. It gives the account the 10th as its opening day, so the 10th closes nothing and the January statement is lost. The run that has the version throughout cuts it (X3).

`stated_day` would tell the old accounts apart: an open account with 0 there was opened under an earlier version. It would not say since when, and VO2 needs the day. No rule of the change can fill the field from the table. An account that has a statement was open before its first closing day, but one without a statement can have been open for a month or for an hour. The ingress before the barrier would tell, and a change of version reads tables only.

## 10. Well-Formed Streams

A version 18 stream is well formed when it has the properties of `rules-design.md` §9, `mid-year-rule-design.md` §10.4, `approval-parts-design.md` §10 and the sections on it of the later versions, with this in place of the one on openings:

- **Openings.** Each account has one `ACCOUNT_OPEN`, before the first TICK or at any time of the range. No other data record of an account stands before it: no request, clearing, reversal, payment or limit, and none of the records that versions 8 to 17 add.

In such a stream no TICK is missing and each message stands in the window of its timestamp. So the opening day is the stated day, no request is declined because its account is not open, and from the first closing day on every month of the range that reaches the cycle day has its statement.

## 11. What No Check Can See

- **Whether the date of the message is right.** The slot keeps it and the stream has it, and neither shows another time at which the account opened. Inside its window a wrong date is believed.
- **Whether a statement was left out, or cut too early, because of the date.** Following from this, no table and no stream shows it. `stated_day` and `opening_day` that differ show only that the message was read in a window that does not hold its date.
- **Whether an account that was never found had postings on purpose.** A clearing for an account that never opens looks the same whether the opening was lost or the number was wrong.
- **Whether an opening was repeated with other values.** A second one leaves no trace.

**Wrong programs that satisfy every invariant.** Among them are these. The comparison with the oracle finds each, and the examples named state the right values:

| Wrong rule | Example | Right | Wrong |
|---|---|---|---|
| A second opening sets the credit limit anew | R6 | `open_to_buy` 50,000 | 90,000 |
| The opening sets `open_to_buy` to the limit instead of adding the limit to it | R2 | `open_to_buy` 0 | −1 |
| A request declined before the opening is decided again after it | R1 | `response` 3 | 1 |
| No request is approved until a step has found the account | R1 | `response` 1 | 3 |
| A request to the wrong issuer is answered like any other until a step has found the account | R10 | `response` 4 | 1 |
| Until a step has found the account a request may pass the credit limit | R2 | `open_to_buy` 0 | −44,001 |
| Until a step has found the account a request is judged by the full limit, whatever was posted before the opening | R2 | `open_to_buy` 0 | −1 |
| A second opening adds its limit to `open_to_buy` until the next step | R11 | `open_to_buy` 0 | −20,001 |
| A second opening gives back the holds of the window until the next step | R11 | `open_to_buy` 0 | −20,001 |

VO5 and VO7 need the ingress. A check of the table alone does not reject an opening day that is wrong from the start, as long as it is not in the future and the statements agree with it: a program that takes the last day of the window, for one, is then told apart only by VO5 and by the oracle.

## 12. How the Area Meets the Others

| Area | Meeting point |
|---|---|
| Payments, minimum payment, late fee | None of their rules changes. A due test needs a statement, and the first one lies after the opening day |
| Expiry, reversal, parts | None changes (§7) |
| Request limit | None changes (§6) |
| Stand-in | **An account that the network answers for may not be open, or may not be known to it yet.** The counters of the network start at 0 for it and are its own; neither the opening nor the finding step sets them. An advice for an account that is not open is confirmed like any other: the approval is `OPEN` with a hold of the requested amount, and the hold counts when the account opens. No rule of stand-in reads the opening day or the stated day |
| Interest | **An account counts as open on a closed day `d` when `d >= D`** (`OPEN-033`), and earlier days add nothing. Up to version 17 every day of the step counts (`INTEREST-030`, example E49 of `interest-examples.md`). Example OA1 of `versions-together-examples.md` has such a step here. An account found by a step of several days would otherwise be charged for days before it existed. With the stated day held in the window it is charged for the days since its opening, also those in a gap. The first cycle of an account opened in the range has 2 to 32 such days, one more than its length, because the opening day counts for interest and is no day on which a cycle can close. That of an account opened before the range has 1 to 31, since no step closes the day before the range. The rate is that of the `ACCOUNT_OPEN` that opened the account. A clearing from before the opening is owed from the opening day on |
| Payments that come back | A payment can come back before the first statement is cut. The figures of each day that the account was not open stand in HISTORY as those of a closed account (`PAY-050`, `PAY-134`), so what is formed anew begins with the opening day too (OA3) |
| Disputes | The last day on which the issuer may decide counts cycle days from the claim on (`DISP-055`), and a cycle day on which the account opened counts there although no cycle closes on it. Opened and claimed on 10 January with cycle day 10, a claim ends on 10 March and not on 9 April, the 90th day. Earlier than the regulation asks, never later |
| Estimates | Their two terms count from the step that confirms the request and read no opening day (OA2) |
| Merchant refunds, take-backs | A refund for an account that is not open is booked like a payment and stands on the first statement |
| Credit balance | **A number of statements is no number of months.** With a first cycle of one day, the sixth statement of an account opened on 9 January is cut for 10 June, five months and a day after the opening. An issuer may refund earlier than the six months of 12 CFR 1026.11(a)(3) (comment 11(a)-1), so a rule that counts six statements stays on the safe side. No statement is for the opening day or an earlier one. A payout that the customer asks for needs no statement: it can be made before the first one is cut, and stands on it (OA4). No payout is made for a day before the opening day, since a request waits from the last day of the window on |
| Second rate | An offer for an account that is not open has an outcome in that area. One that is taken in by the finding step meets an account whose current cycle can be a single day long. A window that begins with the next cycle then begins on the next day. **On an account that opens on its own cycle day the window begins one cycle sooner:** `OFFER-037` counts from the first epoch day that has the cycle day, which is the opening day itself, although no cycle closes on it. Opened and offered on 10 January with cycle day 10 and a window of one cycle, the offer runs from 11 January to 10 February, the whole first cycle but for the day of the opening; counted from the first close it would run from 11 February to 10 March |
| Limits by entry method, card numbers | The points of a cycle begin again with its close, never with the opening. From version 21 on the opening binds the card's number: a request that names it before is one with a number that nobody has (`card-numbers-design.md` §5), and not one for an account that is not open |
| Statement completeness | The first statement can name the opening day as the first day of its period. The disclosures at the opening are a stated omission (§13.2) |
| Numbered changes to an account | The cycle day of an open account does not change. An area that moved it would have to say what VO2 becomes |

## 13. House Rules and Sources

| Id | Rule | Value |
|---|---|---|
| HR-O1 | When an account may open | at any time from the day before the range to its last day |
| HR-O2 | From which day it counts as open | the day that its message states, but no earlier than the first day of the settlement window in which the message is read and no later than the last |
| HR-O3 | First closing day | the first cycle day after the opening day, never the opening day itself |
| HR-O4 | Least length of a first cycle | none; one day is enough for a statement |
| HR-O5 | Purchases and payments from before the opening | booked when they arrive, and on the first statement |
| HR-O6 | A request from before the opening | declined for good |
| HR-O7 | A repeated opening | no effect; the limit, the cycle day, the stated day and the opening day are those of the first |

### 13.1 What the sources say

Regulation Z is quoted from the eCFR issue of 2026-12-22 (`../card-year-design.md` §8.2), opened and verified.

| Clause | Substance |
|---|---|
| 12 CFR 1026.2(a)(4) | Billing cycles are equal and no longer than a quarter of a year |
| Comment 2(a)(4)-3 | The first cycle, from the opening of the account to its first periodic statement, need not be equal to the others |
| 1026.5(b)(2)(i) | A periodic statement is owed for each cycle at whose end the account has a debit or credit balance of more than $1, or on which a finance charge was imposed |
| 1026.5(b)(2)(ii)(A)(1), (2) | The issuer has reasonable procedures so that a statement is mailed or delivered at least 21 days before the due date, and so that a required minimum payment received within 21 days after that is not treated as late. No exception is made for a first statement |
| 1026.7(b)(11)(i)(A); comment 7(b)(11)-6 | The due date is the same day of the month in every cycle, the same number each time |
| 1026.5(b)(1)(i); comment 5(b)(1)(i)-1 | The disclosures of 1026.6 are given before the first transaction |
| 1026.6(b)(1) to (5) | What they are: a table with the rates, the fees, the grace period and the method by which the balance is computed, then the charges, the rates in full, and a statement of billing rights |
| 1026.51(a)(1)(i) | A card issuer opens no account unless it considers the consumer's ability to make the required minimum payments |
| 1026.52(a)(1); comment 52(a)(1)-4 | For the limit on the fees of the first year, an account is considered open no earlier than the date on which the consumer may first use it for transactions. The issuer may take the day of the first transaction, the day on which the card is activated, or the seventh day after the disclosures are sent |
| Comment 55(b)(3)-7 | The same days count for a rate that may not rise in the first year |

**When an account counts as open.** The regulation says it for two purposes, the fees and the rates of the first year (1026.52(a)(1), comment 55(b)(3)-7), and for neither statements nor billing cycles. What it says is a floor: not before the account can be used. In the card year that is the moment at which the `ACCOUNT_OPEN` is read. The stream shows of that moment only the window in which it lies. The opening day of HR-O2 is never earlier than this window (C17), and inside it only a wrong or late date in a gap of the TICKs puts it below the floor (C19). It is later than the floor only when the message is dated ahead, and then at most by the length of the window.

Neither the regulation nor the card-network manuals read for the card year say on which day an issuer cuts the first statement of a new account, or from which day a new account counts as open for its billing cycles. HR-O2 and HR-O3 are the card year's own.

### 13.2 Where the card year departs from the source

| Clause | What the card year does |
|---|---|
| 1026.5(b)(2)(i): a statement for each cycle with a balance | Where the message is read after a midnight TICK that its timestamp lies before, or is dated ahead in a gap of the TICKs, a cycle day on which the account was open can pass without a statement (§5.4). With every message dated right and read in its window it cannot, whatever TICKs are missing |
| 1026.52(a)(1), taken over for cycles: not open before the account can be used | A message dated too early in a gap of the TICKs can give a statement for a day before the account could be used, back to the last TICK before it (§5.4) |
| 1026.2(a)(4): no cycle longer than a quarter of a year | From the opening day to the first closing day there are at most 31 days in every stream. Where many TICKs are missing, the statement can be cut months after its closing day, as for every account |
| 1026.5(b)(1)(i) and 1026.6(b): disclosures at the opening | None is given or recorded. The card year has no text of an account's terms |
| 1026.52(a)(1): the fees of the first year | No rule limits them. The only fee of the card year is the late fee, which 1026.52(a)(2)(i) exempts |
| 1026.51(a)(1)(i): the ability to pay | Not modelled. The `ACCOUNT_OPEN` is the issuer's decision, made before the message is sent |
| Comment 5(b)(1)(i)-3: a closed account that is reopened | No account is closed, and so none is reopened |

## 14. Decisions & Alternatives

What was decided about the area as a whole is in `../decisions/account-openings.md`.

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **What 0 means** | Not yet found | Opened before the range | For `opening_day`: a step that sees `status = 1` and 0 could not tell an old account from one opened in its own window. |
| **Origin of the two fields** | `D − START_DAY + 2` | The epoch day in a `u16`; the stored second in a `u32` | An epoch day fits as well, since the last possible one is 63,659, but 1 for "before the range" can be read without the run parameters. Four bytes are not free. |
| **When the account is found** | Before the first closed day of the step | After the last one, with the close skipped while the field is 0 | Both give the same table. With the field set first, the close has one condition. |
| **The test on the close** | `d > D` | `d >= D`; a least number of days | A statement on the opening day would cover some hours. A least number would be one more value without a source. |
| **From which day an account counts** | The stated day, held inside the window | The last day of the window; the stated day wherever the window lies | By the last day one missing TICK leaves out a statement that is owed. By the stated day alone one wrong date does harm over months and not over one window. Given up: two bytes of AUTH, an intake that is no longer that of version 17, and a timestamp that decides (§5.4). |
| **Where the stated day waits for the step** | In the AUTH slot | In the memory of the program; in a slot of its own for each opening | A restart between the opening and the step loses the memory (R5). A slot of its own is a second leg that can go missing. |
| **The stated day after the account is found** | Kept | Set to 0 by the step | One more write by settlement would buy nothing. Kept, it lets VO7 judge it at every barrier. |
| **The count of a request limit at the opening** | Kept | Set to 0 | The limit test reads only its own bytes. One more writer of the count would buy nothing: a well-formed stream has no request before the opening. |
| **A request from before the opening** | Stays declined | Decided again at the opening | An answer has been given. The merchant can ask again under a new number. |
| **A change into the version during a run** | Refused | Offered at a barrier where every account has a statement; the day derived from the ingress | The first is a rule about tables that hardly any run reaches by itself. The second makes a change read what the run has long consumed. |
| **Interest before the opening day** | None | Every day of the step, as up to version 17 | A day on which the account did not exist would bear interest on what was posted to it. |
| **Which versions have the fix** | From 18 on | Versions 1 to 17 as well | A stream has one outcome under a version, for ever. The recorded digests rest on it. |

## 15. Requirement Lines

The lines are in `account-openings-specs.md`; the numbers stand for `NC-GYM-CARD-RULES-OPEN-…`.

| Section | Lines |
|---|---|
| §1, the run parameters | 001 |
| §1, equal to version 17 | 015 |
| §3, the fields | 002, 003, 026 |
| §4, what intake writes and leaves alone | 004, 027, 028 |
| §5.1, finding | 005 to 010, 029 |
| §5.2, cycle closes | 011 to 013 |
| §5.3, the first closing day | 014 |
| §12, the days that bear interest | 033 |
| §8, VO1 to VO7 | 016 to 020, 030, 031 |
| §8, the checker | 021 to 025, 032 |
