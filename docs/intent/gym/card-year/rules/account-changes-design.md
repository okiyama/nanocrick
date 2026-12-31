---
parent: rules
prefix: NC-GYM-CARD-RULES-CHANGE
---

# rules — An Account That Changes During the Year (rules version 24)

Parent: `rules-design.md`, which this document extends and whose terms it uses
Stands on: `approval-life-design.md` (rules version 4), `mid-year-rule-design.md` (rules version 5), `approval-parts-design.md` (rules version 7)
Specs: `account-changes-specs.md` (`NC-GYM-CARD-RULES-CHANGE`)
Examples: `account-changes-examples.md`
Decision: `../decisions/account-changes.md`

## 1. Context

Below version 24 an account keeps the credit limit of its opening to the last day, and a limit on its requests, once set, is neither changed nor removed. In version 24 the issuer changes both by messages: it raises or lowers the credit limit, and raises, lowers or removes the request limit.

Such a message replaces a value. Every other message is added to a sum, where order does not matter, or moves something forward once. Two changes in the wrong order would leave the wrong limit for good, and every later approval would depend on it. The issuer therefore numbers the changes of an account, and each number has a slot of its own:

- **The highest number holds** (HR-G1, HR-G2). A change that arrives behind a higher one of its kind is overtaken and has no effect (example N2).
- **A repeated change has no effect** (N5), and one number with two contents keeps the first and a mark (HR-G4; N6, N22).
- **A change that runs too far ahead is refused.** Otherwise one wrong high number would end the changes of the account for the year (HR-G3; N14).

Version 24 is version 7 with one record kind, `ACCOUNT_CHANGE`, one slot kind, CHANGE, one run parameter, `Q`, and one more case in the test of the request limit. It adds no response code, no reason code, no approval state and no flag, and claims no byte of an existing slot. "Version 24" as a mark means every run with `R >= 24`, as `rules-design.md` §1 says for the other versions. The numbers 6 and 8 to 23 name no rules here, and a run that asks for one of them is refused (X1).

**What stays as it is.** Versions 1, 2, 3, 4, 5 and 7 keep their outcome for every stream. For them kind 21 is an unknown kind, and 65,535 is a request limit like any other (R7).

**Beside version 7.** Two runs of one stream with `R = 7` and `R = 24` have the same egress, the same dead letters and the same slots, the CHANGE slots of the second all zero, when two things hold (`CHANGE-044`). No data record names a slot in the range of the CHANGE slots, which version 7 does not have: there the record is a dead letter with reason 8. And the run with `R = 24` accepts no `LIMIT_SET` of 65,535. A run with `Q = 0` has no CHANGE slot and meets the first condition with every stream; its table has the size of version 7's.

## 2. Terms

| Term | Meaning |
|---|---|
| Change | What one `ACCOUNT_CHANGE` record asks for: a new value of one term of one account |
| Kind | Which term it is: 1 the credit limit, 2 the request limit |
| Number | The position of a change among the changes of its account, from 0, given by the issuer. The two kinds share one series |
| Place | The CHANGE slot for one number of one account. It is *empty* until a change arrives |
| Waiting | Of a change: received, and not yet judged by a settlement step |
| Taken | Of a change: judged and not refused. It is then *applied* or *overtaken* |
| Overtaken | Of a taken change: one of the same kind with a higher number is applied, by the same step or an earlier one |
| Refused | Of a change: judged while more than two places before it were empty. It never has an effect |
| Cut | A change that lowers the credit limit |
| Removed | Of a request limit: set to 65,535 by a change |

## 3. The Run Parameter and the Slot Ids

`Q` is the number of changes an account can have in a run, `0 ..= 255`, by default 8 (HR-G10). The slots stand behind the approvals:

`change(a, j) = 1 + 2A + A × C + A × N + a × Q + j` for `j` in `0 ..= Q − 1`, and `slot_count = 1 + A × (2 + C + N + Q)`.

With `C = 12`, `N = 1,024` and `Q = 8` an account has 1,046 slots instead of 1,038. `N` keeps the bound of version 7, 2,047.

**Eight is a guess.** No source was found that says how often an issuer changes a limit. It is a setting, so another number costs nothing but slots. An issuer that moves both limits of an account every quarter uses all eight in a year; whoever models one has to set `Q` higher for a ninth.

**The places never run out in silence.** An account that has used all its numbers gets no further change. The issuer's next record names a place that belongs to the next account or, for the last account, a slot behind the table. It is a dead letter, with reason 11 in the first case and 8 in the second (N18). A generator refuses a `Q` below the greatest number of changes that it plans for one account (§10).

## 4. The Record

Kind 21, `ACCOUNT_CHANGE`, from the issuer, addressed to the place. `primary_value` is the new value: cents for kind 1, a number of requests for kind 2.

| Payload off | Type | Field | Meaning |
|---|---|---|---|
| 0 | u32 | `account_slot` | `auth(a)` of the account |
| 4 | u8 | `kind` | 1 credit limit, 2 request limit |
| 5 | 59 × u8 | — | zero |

An `ACCOUNT_CHANGE` is accepted when the tests of `rules-design.md` §3.4 that concern every data record hold (CRC present, time in range, `secondary_value` 0) and these as well:

- `domain_id` is a CHANGE slot, and `account_slot` is the AUTH slot of the account to which it belongs.
- `kind` is 1 or 2.
- The value is in `0 ..= 99,999,999` for kind 1 and in `1 ..= 65,535` for kind 2. A credit limit of 0 is allowed (HR-G7; L12). The rule that an amount is at least 1 does not hold for this record kind.
- The other 59 bytes of the payload are zero.

Otherwise it is a dead letter with reason 11 and leaves its place empty, so that the number can be used again (L20, R14). A request limit of 0 is refused because 0 is the value of an account that never had one (§7).

**`LIMIT_SET` stays beside it.** The record kind of version 5 exists in version 24 and does what it did: it sets a request limit when it is read, also on an account that is not open, and only where `request_limit` is 0. After the first applied change of the request limit it has no effect, whatever the limit is then, 65,535 included (R3, R5). So it can never undo a numbered change. Before a numbered change is applied it can still set a limit, in the same window too, and the change then replaces it (R6, O3).

## 5. The CHANGE Slot and Intake

| Off | Type | Field | By | Meaning |
|---|---|---|---|---|
| 0 | u8 | `legs` | I | bit 0: a change was received; bit 1: a later record for this place had another kind or another value |
| 1 | u8 | `kind` | I | 1 or 2 |
| 2 | 2 × u8 | reserved | — | |
| 4 | u32 | `value` | I | the new value |
| 8 | 4 × u8 | reserved | — | |
| 12 | u32 | `change_s` | I | second of the record, from `OPEN_NS`; decides nothing |
| 16 | 24 × u8 | reserved | — | |
| 40 | i64 | `held_before` | S | the account's open holds when a change of kind 1 was applied |
| 48 | u8 | `state` | S | 0 `WAITING`, 1 `APPLIED`, 2 `OVERTAKEN`, 3 `REFUSED` |
| 49 | 3 × u8 | reserved | — | |
| 52 | u32 | `day` | S | epoch day in which the window of the judging step ends |
| 56 | u32 | `old_value` | S | the value that an applied change replaced |
| 60 | u16 | `next_request` | S | when a change of kind 1 was applied: one more than the highest number of a request of the account until then |
| 62 | 2 × u8 | reserved | — | |

Intake writes in the issuer zone alone, bytes `0..16`. Bytes `40..48` are written at settlement, which owns no zone and writes any byte.

A record finds its place in one of three conditions:

| The place | What the record does |
|---|---|
| Empty | It is stored: bit 0, kind, value, second |
| Has the same kind and the same value | Nothing. The stored second stays |
| Has another kind or another value | Sets bit 1. The first content holds, whether it is waiting, applied, overtaken or refused |

Which of two contents is the right one, nothing in the stream says. The mark makes the contradiction visible, and the issuer corrects it with the next number. A malformed record sets no mark (N6).

Nothing else happens at intake. The record reaches one slot, and neither the limit nor the other places of the account are in it. A request that follows in the same window is therefore decided under the old limits (L9, L11, R12).

## 6. Settlement

An effective TICK does its work in the order of `rules-design.md` §6.1 and `approval-parts-design.md` §7. The changes come after everything it does for its closed days and before it writes `open_to_buy`. For every account that is open:

1. **The waiting changes are judged in ascending number.** `top` is the greatest number taken so far, by this step or an earlier one, or −1. Change `j` is refused when more than 2 places between `top` and `j` are empty (HR-G3). Otherwise it is taken, and `top` becomes the greater of `top` and `j`.
2. **For each kind the highest of the changes taken by this step is applied** when its number is above every applied one of its kind. The others are overtaken.

Every judged change gets its `state` and its `day`, `(S − 1) / DAY_NS`: the day in which the window ends, by the rule that gives a payment its day of receipt. An applied one also gets `old_value` and, for kind 1, `held_before`, the `confirmed_holds` that the approvals of the same step have left, and `next_request`, the `window_next` of the account. A request in the window of the change is from before it, since it was decided under the old limit (L9, L10).

- **A place counts as empty when nothing was received for it.** That of a refused change is not empty, but a refused change does not raise `top` either (N9).
- **A change behind `top` is never refused.** It is overtaken, or applied when no higher one of its own kind is (N13). One step applies the highest of each kind (N21).
- **A judgement is final** (HR-G3). A refused change is not applied when its gap is filled later, nor when it is sent again. A change that waited for the gap to fill would act long after it was sent. The issuer sends the value again under its next number.
- **An account that is not open** has its changes wait, however many steps pass (HR-G11). The first step that finds it open judges all of them at once, and an applied one replaces the limit of the opening (O1 to O3).
- **A repeated `ACCOUNT_OPEN`** has no effect, so it does not bring the old limit back (O1).
- **The value that is in force already** can be set by a change. It is applied and uses its number (N16).
- **Of two changes of one kind in one step** only the higher is ever in force. `old_value` of the applied one is the value before both (N3).
- **An ignored TICK** judges nothing (L23).
- **Restarts.** Which changes wait and which was the last is read from the slots at every step (N7, L9). No list exists that a restart could lose.

### 6.1 Gaps, by hand

`Q = 8`, an open account, each change in a window of its own unless it says otherwise. All are changes of the credit limit.

| Numbers in the order of arrival | Outcome | Example |
|---|---|---|
| 0, 1 | 1 holds | N1 |
| 1, 0 | 1 holds, 0 is overtaken | N2 |
| 1 alone; 2 alone | taken: one place empty, two places empty | N4, N12 |
| 3 alone | refused: three places empty | N11 |
| 0, 4, 1 | 4 is refused; 1 holds, and 4 stays refused | N9 |
| 0, then 4 and 1 in one window | both are taken, 4 holds | N10 |
| 0, 4, 5, 6 | 4, 5 and 6 are refused, one after the other. After 1 has come, 7 is taken | N20 |

The last line is the price of the bound. When three changes in a row are lost, every later one is refused until the issuer repeats one of the three. The refused ones stand in the table, and the issuer sends the value it wants under the next number.

Within the bound the order of arrival does not matter: two streams that differ only in where their changes stand, and of which neither has a change refused, leave the same limits (`CHANGE-045`). N9 and N10 show that this ends at the bound. They have the same three records and differ by a TICK between two of them.

**The two is a guess**, like the eight. It is fixed by the version and no run parameter: it says when a message is believed, not how large a table is, and a run with another number would follow other rules under the same version number.

### 6.2 What a hostile stream can still do

Whoever sends changes in the issuer's name can change limits. No numbering prevents that. With `Q = 8`:

- **To set a limit for as long as the issuer is silent, one record** (N17). The highest credit limit is 99,999,999 cents, so one account can be made to borrow 999,999.99 dollars. When the issuer's next number is applied, what was approved stays approved.
- **To pin a limit for the rest of the run, three records**, the numbers 2, 5 and 7, in one window if need be (N15). The lowest pinned credit limit is 0 and the highest 99,999,999 cents. For any `Q` above 0 it takes `Q / 3` records, rounded up, since each can leave two places empty. The issuer's later changes of that kind are overtaken or find no place, and nothing in the rules gives the account another number.
- **To silence one change to come, one record** in its place (N16). The mark in the place is the only trace.

All of it stays within one account, and every record of it stands in the table. Without the bound the second takes one record, and a slip of the issuer's own does it as well as an attacker (N14).

## 7. The Request Limit

The limit test of `mid-year-rule-design.md` §5.2 reads in version 24:

| `AUTH` before the request | Result | Written |
|---|---|---|
| `request_limit` is 0 or 65,535 | within the limit | nothing |
| `n < limit_next` | refused by the limit | nothing |
| `n >= limit_next`, `cycle_requests < request_limit` | within the limit | `cycle_requests + 1`, `limit_next = n + 1` |
| `n >= limit_next`, `cycle_requests >= request_limit` | refused by the limit | `limit_next = n + 1` |

Two cells are new.

**65,535 means "no limit"** (HR-G8). Below version 24 it is a limit that nobody can use up, but it is a limit: a request that a later one has overtaken is refused with code 5, so that reordering cannot evade a limit (R7). A cardholder whose limit was removed is not to be told "over the limit" because two requests changed places. From version 24 on such a request is decided on its amount (R8, R9). This holds for a 65,535 that a `LIMIT_SET` wrote too, since the slot does not say who wrote it.

**The count can be above the limit** (HR-G9). Below version 24 the count stops at the limit, and "equal to" would do in the fourth row. After a limit is lowered below the count it does not (R1): a program that tests for equality lets every further request through.

A change sets `request_limit` and nothing else. `cycle_requests` and `limit_next` stay:

- **Lowered below the count.** Requests are refused until the cycle closes, and then the new limit is free (R1). Raised again in the same cycle, the difference is free (R2).
- **Removed, and set again in the same cycle.** The requests in between were not counted, so the count of before continues (R10). If the leg of one of them is repeated under the new limit, it counts then, as a leg from before a first limit does in version 5, and it gets no second answer (R11).
- **Not removed with 0.** A repeated `LIMIT_SET` would then bring the old limit back (R3).
- **In the step of a cycle close** the close comes first and sets the count to 0 (R13).

## 8. A Lower Credit Limit

A cut writes the limit, and `held_before` and `next_request` in the change's slot. Approvals, holds, balance, minimum payment and statements stay as they are. The step then computes `open_to_buy` from the new limit, and it can be negative. The limit decides about new requests alone.

What each event does after a cut, for an account that owes 60,000 and holds 20,000 under a limit of 100,000:

| Event | What happens | Example |
|---|---|---|
| A new request | Approved up to what is left under the new limit, to the cent; with nothing left, not for 1 cent | L1, L2, L14 |
| The held purchase clears | Posted in full. Nothing changes in what is left: cut to 70,000, −10,000 before and after | L3 |
| It clears for more than was approved | Posted in full and flagged, as at every limit. Cut to 70,000 and cleared for 25,000: owes 85,000, left −15,000 | L4 |
| It clears after its hold has ended | The hold's credit is free when it ends and can be spent again. The clearing is posted all the same: owes 80,000, holds 10,000, left −20,000 | L5 |
| It clears in parts | Each part moves its amount from hold to debt. The final one gives back what the merchant did not use, first to the excess over the limit | L6 |
| It is reversed in part or in full | The credit comes back against **the limit in force**, not the one under which it was approved. Of 15,000 taken back under 70,000, 5,000 can be spent; of 20,000 under 50,000, nothing | L7, L8 |
| A payment | Lowers the debt. It frees something once debt and holds are below the new limit | L2, L18 |
| A declined purchase clears | Posted and flagged, as at every limit | L19 |
| The cycle closes | The statement is that of an account whose limit never changed. The minimum follows from the balance | L16, L17 |
| The limit is raised again | The approvals of before were never touched, so nothing has to be restored | L15 |

**No fee is charged for being above the limit** (HR-G6), and there is no penalty rate. An issuer may pay such a transaction without the cardholder's consent when it charges no fee for it (12 CFR 1026.56(b)(2)). A cut therefore needs no notice under Regulation Z (1026.9(c)(2)(v) and (vi), comment 9(c)(2)(v)-1.i; §13.1).

**A limit of 0** stops all new credit without closing the account. A cardholder with a credit balance can still spend it (L12, L13).

**When a cut begins to hold** (HR-G5). From the settlement step that ends its window, whether the change stands before or after a request in that window (L9, L10). With an hourly TICK that is at most an hour after it arrives; where TICKs are missing it is later. Until then the account can borrow what was left under the old limit and no more. A raise is late in the same way, and a purchase declined in the window stays declined (L11).

**What a statement shows of a change.** Nothing. A text form of the table can list the applied changes by their `day`.

**`held_before`, `next_request` and `old_value`** decide nothing about a purchase or a statement. The payout limit reads them (§12.1), and at that time the table no longer has the answer: which holds were approved under the old limit, and what it was.

## 9. Invariants, and No Change Into This Version During a Run

`rules-design.md` §7 says what a barrier is and when it is clean. V1 to V30, VL1, VL3 and VP1 to VP8 hold in version 24 in the form of version 7; V14 reads the limit in force. V13 covers the reserved bytes of the CHANGE slots.

| Id | Read from | Holds at | Invariant |
|---|---|---|---|
| VG1 | one table | every barrier | An empty place is 64 zero bytes. Kind, value, state and day are in their ranges, `old_value`, `held_before` and `next_request` are 0 except in an applied change, the last two also where it is of the request limit, and every change of an account that is not open is waiting |
| VG2 | one table | clean | No change of an open account is waiting |
| VG3 | one table | every barrier | The term on AUTH is the value of the highest applied change of its kind. Each applied change replaced the value of the applied one of its kind before it, on the same day or a later one. Each overtaken one has an applied one of its kind above it. `next_request` never falls from one applied change of the credit limit to the next |
| VG4 | one table | every barrier | Before each taken change at most two places are empty, counted from the next lower taken one |
| VG5 | two tables | every barrier | A received change keeps its content, a judged one its judgement, and a bit of `legs` stays set |
| VG6 | two tables | every barrier | A term changes only by a change that was applied since, and the lowest of these replaced the earlier value |
| VG7 | one table and the ingress before the barrier | every barrier | Every place is what a replay of the records and TICKs gives, `held_before` left out |

Three invariants of version 5 have another form, because a limit can change:

| Id | In version 24 |
|---|---|
| VL2 | The count is at most the greatest request limit that the account has had, and at most `limit_next` |
| VL4 | A request limit that is not 0 never becomes 0; `limit_next` never falls, and the count falls only at a cycle close |
| VL5 | The replay takes the changes in at the steps that applied them and leaves requests under 0 and 65,535 out |

In a run with `R <= 23` a checker neither evaluates nor names VG1 to VG7. One that has a single table names VG5 and VG6 as skipped, one that lacks the ingress VG7, and one that does not know that the barrier is clean VG2.

**No run changes into version 24.** The CHANGE slots enlarge the table, so a savepoint of another version does not have its size; with `Q = 0` it has, and a stored request limit of 65,535 would change its meaning in the middle of the run. The change is refused like every other but that from 4 to 5 (`NC-GYM-CARD-RULES-SWITCH-037`). A run that changes from 4 to 5 has no CHANGE slots on either side, and numbered changes in its stream are dead letters throughout (X2).

## 10. Well-Formed Streams

A version 24 stream is well formed when it has the properties of `rules-design.md` §9, `mid-year-rule-design.md` §10.4 and `approval-parts-design.md` §10 and these:

- **Numbers.** The changes of an account have the numbers 0, 1, 2 and so on, in ascending order in the stream, each once, behind the `ACCOUNT_OPEN`. There are at most `Q`.
- **Values.** Each names another value than the change of its kind before it, or, as the first one of the credit limit, than the opening.
- **The old record first.** A `LIMIT_SET` of an account stands before its first change of the request limit, or there is none.

In such a stream no change is refused, none has bit 1 of `legs`, and none is overtaken but by another in its own window.

## 11. What No Check Can See

- **When the issuer sent a change.** `change_s` is a claim of the message and decides nothing.
- **Which of two contents was meant.** The mark says that there were two, not what the second one was.
- **Whether a payout limit is right.** It stands in no table. The examples L21, L22 and L24 to L29 state it, and a wrong one passes every invariant.
- **Whether a missing number was ever sent.** An empty place looks the same after a loss and after a slip of the issuer's counting.
- **Whether a change was authorised.** §6.2.
- **Whether `held_before` is right,** in part. VG1 bounds it. That it was the sum of the open holds at that step no invariant of §9 says; the comparison with a second program shows it. A checker with two images could say it when exactly one step stands between them and the later barrier is clean: `held_before` of a change of kind 1 that was applied since equals `LEDGER.confirmed_holds` of the later image. It would see both programs of the table below in some streams, and neither in the examples named there.

**Wrong programs that satisfy every invariant.** The comparison with the oracle finds these, and the examples named state the right values:

| Wrong rule | Example | Field | Right | Wrong |
|---|---|---|---|---|
| The holds stored are those before the step | L17 | `held_before`, slot 15 | 10,000 | 0 |
| The holds are stored for a cut only | L15 | `held_before`, slot 16 | 20,000 | 0 |

## 12. How the Area Meets the Others

| Area | Meeting point |
|---|---|
| Payments, minimum payment, late fee | None of their rules reads a limit. Where a payment can be taken back, a bound on debt and holds that is a multiple of the limit has to take the greatest limit the account has had, and what was owed and held at a cut: L3 owes 80,000 under a limit of 70,000 without any payment |
| Late charges of a merchant | A charge that is allowed only while it fits into `open_to_buy` can stop fitting because the issuer cut the limit, and the merchant then bears it. That area says whether an account above its limit is one that cannot pay |
| Expiry, reversal, parts | None changes (§8) |
| Stand-in | **The limits of the network are not those of the account.** A change that arrives during an outage is stored and applied like any other, and the network goes on answering by its own limits until the issuer is back. An advice of an approval above the new limit is booked, as a purchase that was approved is; `open_to_buy` is then lower. The limit test runs for a request that the issuer answers. Whether an advice counts is that area's to say. The count can stand above the limit (R1: 7 under a limit of 5), so an answer that comes late is refused where the count is at or above the limit; a test for equality confirms it |
| Kinds of authorization | **A request that raises an earlier approval asks for new credit** and is decided on `open_to_buy`, by the new limit after a cut. In L3, with −10,000 left, an extension of the held 20,000 by 10,000 is declined and the 20,000 stay approved. One that asks for no new credit is not decided by the credit limit |
| Merchant refunds | A refund lowers the debt before it frees anything, like the payment in L2. A rule that measures a corrected refund by the limit meets a lower one after a cut, and more corrections fail |
| Credit balance | A cut is not to keep a cardholder from the cardholder's own money. A payout reads the payout limit of §12.1 where it would read the limit in force. A merchant that takes a mistaken refund back does not: that raises the debt, and the limit in force decides |
| Accounts opened during the year | A change for an account that is not open waits (§6). The step that finds the account judges it, so the first limit of the table after the opening can be the changed one. The first statement is not affected |
| Interest, second rate, disputes | None of their rules reads a limit |
| Limits by entry method | They are terms of their own. Removing the request limit removes none of them. A change of one of them is a further `kind`, and its numbers are those of the account's one series |
| Tokens and virtual cards | None is suspended or resumed (§13.3) |
| Statement completeness | No clause read for this version asks a statement to show a credit limit or a change of one |

An area that adds a fee of any other kind has to look at a cut in the first year of an account (comment 52(a)(1)-3.ii, §13.1).

### 12.1 What a payout reads after a cut

An issuer pays a credit balance back on a written request within seven business days (12 CFR 1026.11(a)(2)), and tries in good faith to pay back what has stood for more than six months (1026.11(a)(3)). No version up to 7 has a payout. The version that has one lends nothing by it: open purchases use the unused limit first, and what goes beyond it stays until they are charged. After a cut that alone would be wrong. In L21 the cardholder has 5,000 in credit, and the 20,000 on hold fitted the limit when they were approved. Under the new limit nothing would be paid, by the issuer's own act.

**A hold counts under the limits that the account has had since its purchase was requested** (HR-G12). The *payout limit* of an account is the least of (`CHANGE-070`)

- the greatest limit the account has had, and,
- for each applied change of the credit limit: the greatest limit since that change, plus what is still held of the requests from before it, at most `held_before`.

A payout is the lesser of the credit and the *room*, which is the payout limit less the balance less the open holds, and never less than 0. With one cut from `old` to `new`:

    payout limit = min(old, new + min(held_before, holds now of requests numbered below next_request))

| Limit 100,000, then cut | At the cut | Now | Payout limit | Paid | Example |
|---|---|---|---|---|---|
| to 10,000 | held 20,000, credit 5,000 | the same | 30,000 | 5,000 | L21 |
| to 0 | held 5,000,000, credit 5,000,000 | the same | 100,000 | 100,000 | L22 |
| to 10,000 | held 60,000 | that hold reversed; credit 50,000, a new hold of 60,000 | 10,000 | 0 | L24 |
| to 10,000 | held 20,000, credit 40,000 | and a new hold of 30,000 | 30,000 | 20,000 | L25 |

- **A cut never lowers what a payout would be.** All holds of the moment are from before it, so the room is at least the credit, or what it was. The limit that decides about purchases falls at once all the same.
- **A new purchase has to fit the new limit,** together with the credit. In L24 the credit of 50,000 and the limit of 10,000 are what it was approved on, so nothing of the credit is free until it is charged, given back or expired. An account whose limit always was 10,000 waits in the same way, and for either the wait can be longer than seven business days.
- **Several changes** are not judged one by one (L27, L28). After two cuts the purchases between them count under the limit of their time.
- **Never beyond the greatest limit.** After a payout, balance and holds together are at most the payout limit. That is the price of the rule: in L22 100,000 are paid and later owed, although the limit is 0 by then.
- **A payout and a cut in one step.** Changes are applied after the closed days (§6), so a payout of that step still finds the limit and the changes of the step before.
- **It ends by itself.** A hold that is charged, given back or expired no longer counts, so no age of a cut is tested.

**Why two amounts and a number.** `next_request` says which holds are from before the change. `held_before` bounds them: a request whose record comes only after the cut held nothing at the cut and does not count (L29), nor does more than was held then. Without the number a new hold passes for an old one that is gone. In L24 the sums allow 60,000 again, and 60,000 would be owed under a limit of 10,000.

**Where it still errs.** A version in which a later request can extend an approval puts the extension into the hold of the first request. The number of that request is old, so the extension counts as old as well, up to `held_before`. Limit 100,000; requests 0 and 1 hold 20,000 and 60,000; cut to 10,000; request 1 is reversed, 100,000 are paid in, and request 0 is extended by 60,000. The payout limit is `10,000 + 80,000 = 90,000` and the credit of 100,000 is paid in full. With the extension taken as new it would be `10,000 + 20,000 = 30,000`, and 50,000 would be paid. The error is in the cardholder's favour and never leads beyond the greatest limit.

**What changes in the rules of a payout.** Read the payout limit for the limit in force: the amount of a payout on request, the test whether a credit that has stood for long is paid in full, and the invariants that repeat either. An invariant that repeats a payout from the table alone cannot do so for a day on which a change of the credit limit was applied. A bound on what is owed and held beyond the limit takes the greatest limit the account has had. The room of a merchant's take-back keeps the limit in force.

A refund is measured when it is due, and debits that have arrived by then count (comment 11(a)-2). An open hold is not yet a debit. That a hold can keep back a part of the credit at all is the rule of the version that pays, not of this one.

## 13. House Rules, Sources and What Is Left Out

| Id | Rule | Value |
|---|---|---|
| HR-G1 | Numbering of changes | by the issuer, 0, 1, 2 and so on for each account; one series for both kinds |
| HR-G2 | Which change holds | the highest number of its kind, whatever the order of arrival |
| HR-G3 | Places that may be empty before a change | 2. **A guess without a source**, fixed by the version. A change refused for it stays refused |
| HR-G4 | One number with two contents | the first to arrive holds; the slot is marked |
| HR-G5 | When a change takes effect | at the settlement step that ends its window |
| HR-G6 | A credit limit below debt and holds | approvals stand, new requests are declined, no fee |
| HR-G7 | Range of a credit limit set by a change | 0 to `MAX_AMOUNT` |
| HR-G8 | Removing a request limit | the value 65,535, which then means "no limit" |
| HR-G9 | A request limit below the count | the count stays; requests are refused until the cycle closes |
| HR-G10 | Changes per account and run, `Q` | 0 to 255, by default 8. **A guess without a source** |
| HR-G11 | A change for an account that is not open | waits for the opening |
| HR-G12 | What a hold counts for in a payout after a change of the limit | under the greatest limit since its purchase was requested; one from before a cut stands beside the new limit |

No source was found that says how often an issuer changes a limit, how fast a change takes effect, or what an issuer does when its own messages arrive out of order.

### 13.1 What the sources say

Regulation Z and Regulation B are read in the eCFR issue of 2026-12-22 (`../card-year-design.md` §8), opened and verified.

| Clause | Substance |
|---|---|
| 12 CFR 1026.9(c)(2)(v); comment 9(c)(2)(v)-1.i | A change of the credit limit is not among the changes that need 45 days' advance notice |
| 1026.9(c)(2)(vi), (g)(4) | When an issuer lowers a limit and an over-the-limit fee or a penalty rate would be charged only for exceeding the new limit, it gives 45 days' notice before it charges either |
| 1026.56(b)(2); comment 56(b)(2)-1 | An issuer may pay a transaction above the limit without the cardholder's consent if it charges no fee for it |
| 1026.51(a)(1)(i) | Before it raises a limit an issuer considers the consumer's ability to make the required minimum payments |
| 1026.52(a)(1), (a)(2)(i); comment 52(a)(1)-3.ii | In the first year of an account the fees it has to pay are limited to 25% of the credit limit in effect when it is opened. When the limit is lowered within that year, fees above 25% of the lower one are waived or credited. Late fees do not count |
| 1026.11(a)(2), (a)(3); comment 11(a)-2 | A credit balance is refunded within seven business days of a written request, in the amount that stands when the refund is due. For what remains for more than six months the issuer makes a good faith effort to refund it |
| 1026.55(b)(2), (b)(4) | An issuer may raise a rate that follows a public index, and the rate of an account more than 60 days late. Neither paragraph obliges it to |
| Regulation B, 12 CFR 1002.2(c), 1002.9(a) | An unfavorable change of the terms of one account is an adverse action, with exceptions. The issuer tells the applicant within 30 days after it, with the reasons or the right to ask for them |

### 13.2 Where the card year departs from a source

| Clause | What the card year does |
|---|---|
| 1026.9(c)(2)(vi): a notice before an over-the-limit fee or a penalty rate | Nothing is left to do: it has neither. It is stated here and no rule is needed |
| 1026.52(a): fees in the first year measured by the lower limit | Nothing is left to do: the late fee is the only fee and is exempt |
| 1026.51(a)(1)(i): the ability to pay, before a raise | Not modelled. The record is the issuer's decision, made before it is sent |
| 1002.9(a): the notice after a cut | None is written or recorded. It moves no money. The card year writes no letters, and a change carries no reason |

### 13.3 What is left out

| Left out | Reason |
|---|---|
| **Moving the cycle day** | An account keeps its cycle day for the whole run. No published rule asks an issuer to move one; a comment allows it (7(b)(11)-7). It would bring one new failure and reopen what interest, credit balance, a second rate, disputes, limits for a cycle and statement completeness have settled, all of which count on cycles from one day of the month to the same day. The appendix of `../decisions/account-changes.md` has a worked rule, if it were ever added |
| **Changing a rate** | The issuer uses fixed rates and never changes one. An issuer may raise a rate in some cases, two of them open in the first year of an account (1026.55(b)(2) and (b)(4)), and never has to. So there is no variable rate, no penalty rate with its cure, no rise by notice, and no protected balance is shown anywhere |
| **Suspending a token or virtual card, and resuming it** | Two such messages in the wrong order are the case of N2 again, and a lost card is ended at once by the message that exists for it. Issuers do let cardholders lock a card, so the omission is stated |
| **Closing an account** | Outside the card year. A limit of 0 stops new credit |
| **A limit that ends by itself** | It is two changes |

## 14. Decisions & Alternatives

What was decided about the area as a whole is in `../decisions/account-changes.md`.

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Where the number is** | In the slot id, and so in `domain_id` | A field of the payload beside a slot shared by several numbers | One slot is one number, so a repeat is recognised from the addressed slot alone, which is all an operator sees. |
| **What "more than 2 empty" counts from** | The greatest number taken | The greatest number received | A refused change would otherwise widen the reach of the next one, and two wrong numbers would do what one cannot. |
| **The place of a refused change** | Not empty | Empty | Something arrived for it, and nothing further is missing there. Counted as empty, three refused changes in a row would block the account for good. |
| **Changes of an account that is not open** | Judged at the opening | Judged by the next step, with the terms written before the opening | `ACCOUNT_OPEN` writes the credit limit, so an applied change would be lost. |
| **The bound of two** | Fixed by the version | A second run parameter | It decides which messages are believed. A run parameter is for the size of a table or an amount. |
| **The number of places** | A run parameter | Fixed | It is the size of a table. |
| **The day** | That in which the window ends | `S / DAY_NS`; the day of the message | It is the day rule of payments. A step at midnight closes the day before. |
| **What a payout reads after a cut** | A hold counts under the limits since its request | The limit in force; the sums of the holds at the cut and now; every cut is ignored; of several changes the one that allows most | §12.1. The limit in force keeps back the cardholder's money by the issuer's own act (L21). The sums let a new purchase use a limit that has ended (L24). The change that allows most pays 40,000 in L27, where 50,000 were free before the second cut. |
| **Which holds are from before a change** | The number of the next request, two bytes in the slot | A mark in each approval; the age of the cut | Requests are numbered in the order in which the account makes them, so one number divides all of them. A mark would be written into every open approval at every change. The age says how long an old hold can live, not which one it is. |
| **`held_before` for a raise** | Stored | Only for a cut | The step need not compare the values, and a raise can be followed by a cut whose reader wants the chain whole. |
| **An applied change that is replaced later** | Stays `APPLIED` | Becomes `OVERTAKEN` | A settled change never changes (VG5), and the chain of old values stays readable. |
| **What 65,535 means when `LIMIT_SET` wrote it** | No limit, from version 24 on | A limit still | The slot has one field and does not say who wrote it. A second meaning would need the CHANGE slots of the account, which no operator at a request can read. |
| **A contradiction** | A bit | A dead letter; a count | The record is well formed, and no application check reads a slot. One bit says all that a reader can act on. |

## 15. Requirement Lines

The lines are in `account-changes-specs.md`; the numbers stand for `NC-GYM-CARD-RULES-CHANGE-…`.

| Section | Lines |
|---|---|
| §1, equal to version 7 | 044 |
| §3, the run parameter and the slot ids | 001 to 008 |
| §4, the record | 009 to 019 |
| §5, the slot | 020 to 023 |
| §5, intake | 024 to 028, 061 |
| §6, settlement | 029 to 041, 062, 063, 068, 069 |
| §6.1, the order of arrival | 045 |
| §7, the request limit | 042, 043 |
| §9, VG1 to VG7 | 046, 064 to 066, 071 (VG1), 047 to 052, 072 (VG3) |
| §9, VL2, VL4 and VL5 | 053 to 055 |
| §9, the checker | 056 to 060, 067 |
| §12.1, the payout limit | 070 |
