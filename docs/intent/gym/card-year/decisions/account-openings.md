---
node: card-year
---

# Decision: Accounts That Open During the Year

**Status: draft for decision. Nothing described here is built, and no option is chosen until Julian chooses it.**

## 1. Context

Every account of the card year is opened before the first day. The rules allow an opening at any time, but no stream has one during the year, and the day of an opening is stored nowhere. So the rules cannot tell a day on which an account existed from one on which it did not. When settlement has not run for some days and an account opens in that time, the account gets statements for days before it was opened.

This page proposes a small rules version: accounts open during the year, and each account knows its opening day.

Words are used as the leaves define them: *leg*, *intake*, *window*, *settlement step*, *due test* and *current cycle* in `../rules/rules-design.md` §1.1, *barrier* and *clean barrier* in its §7, *closed day* in its §6.4. Two more are used here:

| Word | Meaning |
|---|---|
| Opening day | The day from which an account counts as open |
| Finding step | The first settlement step that sees an account open |

**What published text says**

| Source | State | What it settles |
|---|---|---|
| 12 CFR 1026.2(a)(4); comment 2(a)(4)-3 | opened and read | Billing cycles are equal and no longer than a quarter of a year. The first cycle need not be equal to the others |
| 12 CFR 1026.5(b)(2)(ii)(A)(1), (2) | opened and read | The due date is at least 21 days after the statement is sent, and a payment within those 21 days is not late |
| 12 CFR 1026.7(b)(11)(i)(A) | opened and read | The due date is the same day of each month |
| 12 CFR 1026.51(a) | opened and read | Before it opens an account an issuer considers the cardholder's ability to make the required payments |

The text is the eCFR issue of 2026-12-22. No source was found for the day on which an issuer cuts the first statement of a new account. That is a house rule here.

## 2. Criteria

In the project's order; the first two are gates.

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier rules versions keep every byte.** What a new version claims is reserved and zero below it.
- **K1, no statement for a day on which the account did not exist,** and none left out that is owed for a day on which it is known to have existed.
- **K2, one outcome** for every stream, also where TICKs are missing.
- **K3, an attack that can fail lands with it.**
- **K4, an outcome can be checked from the table** at a barrier.
- **K5, room.** A record reaches one slot, and an operator writes only bytes it owns.

Two bytes are needed for a day. Of LEDGER, `28..32` is unused on the tree at rules version 5; `30..32` is held for this purpose. Of AUTH, the slot an opening is addressed to, the areas planned before this one leave `46..48`.

## 3. The Choices

### Choice A. From which day is an account open?

**A1. As today.** No day is stored. An account that the step finds open takes part in every day that the step closes, "also on days before the timestamp of its `ACCOUNT_OPEN` record" (`NC-GYM-CARD-RULES-STMT-008`).

**A2. The day the message states.** The opening writes it on the AUTH slot, into its last two bytes.

**A3. The day in which its window ends,** written on LEDGER by the finding step. It is the rule for the day of a payment.

**A4. A slot of its own** for each opening, with a second leg.

Cases in 2028, with a TICK every hour unless stated. In O1 to O5 the account buys for 10,000 cents right after its opening, and the purchase is posted by the finding step or the one after it.

| Case | A1 | A2 | A3 |
|---|---|---|---|
| **O1** Opened 10 Jan 14:00, cycle day 20 | first statement 20 Jan | the same | the same |
| **O2** Opened 10 Jan 14:00, cycle day 10 | statement on 10 Jan, for ten hours; minimum 2,500 due 5 Feb | the choice B below | the choice B below |
| **O3** Opened 10 Jan, cycle day 5; no TICK from 3 Jan 01:00 to 11 Jan 23:00, the next at 12 Jan 00:00 | **a statement for 5 Jan, five days before the account existed.** It is due 28 Feb, after the next close, so it is never tested | first statement 5 Feb, due 28 Feb | as A2; the opening day is 11 Jan |
| **O4** Opened 10 Jan, cycle day 1; no TICK from 2 Jan 01:00 to 1 Mar 23:00, the next at 2 Mar 00:00 | two statements, for 1 Feb and 1 Mar, both due 24 Mar | the same two | none; the opening day is 1 Mar. First statement 1 Apr, due 24 Apr |
| **O5** Opened on 31 December, the last day of the range | no statement | the same | the same |
| **O6** A purchase requested an hour before the opening | declined, and stays declined | the same | the same |
| **O7** A clearing of 10,000 on 3 Jan, a payment of 4,000 on 8 Jan, opened 10 Jan, cycle day 20 | both are booked; the statement of 20 Jan shows both | the same | the same |
| **O8** Opened 5 Jan 23:30, cycle day 5; the record stands before or after the TICK of 00:00 | a statement on 5 Jan, or none | the opening day is 5 Jan either way | the opening day is 5 or 6 Jan; first statement 5 Feb either way |
| **O9** Opened 31 Dec 2027, cycle day 3; no TICK before 5 Jan 00:00 | first statement 3 Jan | the same | the opening day is 4 Jan. **First statement 3 Feb; the one for January is left out** |

A1 is wrong in O3. A3 differs from A2 only where TICKs are missing for a day or more. There it leaves out statements that A2 would cut (O4, O9), which is in the cardholder's favour: a payment is asked for later, and nothing is lost, because the first statement contains everything booked before it.

A2 is exact, but it lets the date a message states decide what happens to an account, which nothing in the card year does, and it takes the last bytes of AUTH. A4 costs a slot for each account and a second record that can go missing.

**Recommended: A3.**

### Choice B. Can the first statement be cut on the opening day?

**B1. Yes,** when the opening day is the account's cycle day.

**B2. No.** The first cycle closes on a later day than the opening day.

| Case, 2028 | B1 | B2 |
|---|---|---|
| **S1** O2: opened 10 Jan 14:00, cycle day 10, buys 10,000 at once | statement on 10 Jan, 2,500 due 5 Feb | statement on 10 Feb, 31 days, 2,500 due 5 Mar |
| **S2** The same, buys nothing | an empty statement on 10 Jan | an empty statement on 10 Feb |
| **S3** Opened 9 Jan 14:00, cycle day 10 | statement on 10 Jan | the same |
| **S4** Opened 10 Jan, cycle day 10, no TICK until 12 Jan 00:00 | the opening day is 11 Jan: 10 Feb | the same |
| **S5** Opened 31 Dec 2027, cycle day 1 | statement on 1 Jan, as today | the same |

Both are lawful, and an issuer may well do either. With B2 the finding step never closes a cycle of the account it finds, because every day it closes is the opening day or an earlier one. That makes the rule one sentence.

**Recommended: B2.**

## 4. Recommended First Slice

One rules version, the next free one when it lands, made of A3 and B2.

**It claims** LEDGER `30..32`, written by settlement alone. It claims no record kind, slot kind, run parameter, response code or flag, and no byte of any other slot. **It needs no change to the engine and no new operator.** Which record kinds exist, and every check at intake, stay as they are.

**Field.** `LEDGER.opening_day`, a `u16`: 0 while no step has found the account open, else `D − START_DAY + 2` for the opening day `D`. So 1 is the day before the range and 2 its first day. The range has at most 3,660 days, so the field cannot overflow.

**Settlement.** The step at `S` keeps the order it has.

1. *Finding.* For every account with `AUTH.status = 1` and `opening_day = 0`, before the first closed day: the opening day is the day in which the window ends, `D = (S − 1) / DAY_NS`. A window that ends at 00:00 ends on the day before. The field is never written again.
2. *Cycle close.* A closed day `d` closes the cycle of an account when `d` lies after its opening day and the conditions of today hold: the day of the month is the cycle day, and `cycles_closed < C`. This takes the place of `NC-GYM-CARD-RULES-STMT-008` and of the sentence in `rules-design.md` §6.4 that says the same.
3. *Interest,* where the version has it. An account counts as open on a closed day `d` when `d` is its opening day or later. Earlier days add nothing. This takes the place of the rule that an account opened in a window that closes several days is open on all of them. No money follows from it, because a first cycle is free of interest.

A `TICK` that is ignored finds nothing. Everything else is as before the version, in particular:

- `ACCOUNT_OPEN` acts at intake as today. A purchase can be approved by the next record.
- A repeated opening changes nothing, whatever its values.
- Clearings, payments and refunds that arrive before the opening are booked as today. They count in the open-to-buy from the opening on and stand on the first statement.
- A payment before the opening meets no minimum, because there is no statement.
- An account that never opens has no opening day, no statement and no due test.

**What a statement shows.** Nothing new. The first statement has a previous balance of 0. A program that shows it as text can name the opening day as the first day of the period, which it cannot today.

**The first cycle** has 1 to 31 days. The first due day follows from the first closing day by the rule there is, 23 to 26 days after it.

**Change in mid-year.** None into this version. The layout would allow it, since `slot_count` stays the same. But accounts that are open already have 0 in the field, and the first step after the change would call that day their opening day.

**Comparison with the version before.** On a stream in which all accounts open before the first TICK and no TICK is missing, every statement, balance and answer is that of the version before. Only `opening_day` differs, and it is 1 for each account. That is a test.

**Generator.** A parameter gives the share of accounts that open during the range, by default one in ten; with 0 the stream is the one of today. The share is the card year's own number.

- The opening of such an account is stamped at a drawn time of the range, under a concern number of its own, so that no other draw moves. The accounts keep the cycle day and limit they would have had.
- At least one account opens on the first day, one on the last, one on its own cycle day, and one on the day before it, when there are ten such accounts or more.
- Its purchases, request limit and payments begin after the opening. Purchases drawn for earlier times are not written and are counted in the manifest.
- Its payments follow its statements, the first of which is that of its first cycle day after the opening day.
- The world's property W8, "none follows", becomes: exactly one opening for each account, those of the opening window in account order, and no record of an account before its opening. W13 stays. The rank of an opening among records with equal timestamps stays the first.

**Invariants**

- *Every barrier.* `opening_day` is 0 on an account that is not open. It is at most `days_closed + 2`.
- *Clean barriers.* An open account has an `opening_day` above 0.
- *Every barrier, exact.* `cycles_closed` is the number of closed days after the opening day whose day of the month is the cycle day, and the closing day of statement `c` is the one with index `c` among them. Today no invariant says how many statements an account must have. While the account is open and not yet found, the number is 0.
- *Two barriers.* An `opening_day` above 0 never changes.
- *With the ingress.* It is the day in which the window of the first accepted `ACCOUNT_OPEN` of the account ends.
- V13 leaves out LEDGER `30..32` from this version on. V6 stays.
- The recount of interest from the records takes the opening day into account.

**What is given up**

- Where TICKs are missing, an account can be found days after it was opened, and statements for those days are left out (O4, O9).
- The date the message states is used for nothing.
- No application, no refusal of one, no check of the ability to pay (1026.51(a)), and no table of terms at the opening. Nothing of this is shown for the accounts that open before the year either.
- No account that was opened long before the run, so no account of the year is older than its first year.
- No reopening, and no closing.

**What the neighbours need**

- *Interest:* rule 3 above. An account's first cycle can now begin on any day; it is free, as before.
- *Second rate:* an offer can arrive for an account that is not open yet. Its draft says what happens, and it can now happen in a well-formed year.
- *Disputes, credit balance:* nothing. Both read statements, and an account without one has nothing to dispute and no row of statements in credit.
- *Refunds, tokens, stand-in, request limit:* nothing. None of them reads whether or since when an account is open, except by the request decision, which stays.
- *Numbered changes to an account* (`account-changes.md`): neither page needs the other.

## 5. The Attack That Lands with It

| Edge | Cases |
|---|---|
| Day | on the first and the last day of the range; on the cycle day, the day before and the day after; on 29 February; in the last window of a day and the first of the next |
| Missing TICKs | the finding step closes several days, with the cycle day before the opening, between the opening and the step, and on the last closed day; two cycle days in one gap; the first TICK of the run missing |
| Order | a request, a clearing and a payment in the window before the opening, in the same window before it, in the same window after it |
| Repeat | the opening again in the same window, in a later one with another cycle day and limit, after a restart |
| Restart | killed after the opening and before the finding step; after the finding step; on the first cycle day |
| Never | an account whose opening is dropped, with clearings and payments |
| Table | the first and the last account |

It brings one failure that nothing before it has: **an account that comes into being between two barriers.** Every table so far has either no open account or all of them.

**How it could pass while the feature is wrong**

1. **The old fault never shows.** It needs missing TICKs around an opening. *Prevention:* streams that drop the TICKs around openings, and a floor that requires an opening whose finding step closes a cycle day.
2. **The opening day is right and nobody reads it.** *Prevention:* the exact count of statements above, checked from the table, and O2, O3, O4 and O9 as worked examples.
3. **No opening falls on a cycle day.** *Prevention:* the generator's rule above.

Planted defects to be caught: the field written by every step; the timestamp of the message used as the day; a close allowed on the opening day; closes counted from the account's first posting; the day computed as `S / DAY_NS`, which is one too late at midnight; a repeated opening that changes the cycle day; an account found only at midnight steps; a payment before the opening that is lost.

## 6. What Only Julian Can Decide

For a reader who does not know the project: the card year is a simulation of US credit card accounts with invented data and one set of rules. Messages are handled as they come, and once an hour a *settlement step* posts purchases and credits payments. At midnight it closes the day and, once a month for each account, cuts a statement. The day of the month on which that happens is the account's *cycle day*. Tests also run it with settlement steps missing for days, and two independent programs must then still agree. Rules are added in numbered versions and an old version never changes. "Reversing later" therefore always means a new version, and what is named below is its extra cost.

1. **Do accounts open during the year?** Recommended: yes, in a small version of its own.
   *Rests on:* the rules allow it already, and case O3, where the present rule cuts a statement for a day before the account existed. *Reversing later:* cheap. The generator opens all accounts before the first day again.
2. **Does an account count as open from the day in which the settlement hour of its opening ends, whatever date the message states?** Recommended: yes.
   *Rests on:* a house rule, the one that payments follow. The two differ only when settlement has not run for a day or more; the cardholder's first statement then comes later (cases O4 and O9). *Reversing later:* moderate. The date of the message needs two bytes that a message can write, and only two are left.
3. **Is the first statement cut on a later day than the opening, never on the opening day itself?** Recommended: yes.
   *Rests on:* a house rule; the regulation leaves the length of the first cycle open (comment 2(a)(4)-3). Some issuers may cut a very short first statement, which would be lawful too. *Reversing later:* cheap.
4. **Is the issuer's check of the cardholder's ability to pay left out, although accounts now open during the year?** Recommended: yes, stated as an omission.
   *Rests on:* 12 CFR 1026.51(a). The message is the issuer's decision, made before it is sent. *Reversing later:* cheap; it would be a record of a check that moves no money.
