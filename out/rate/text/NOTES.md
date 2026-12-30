# Second rate, design text: working notes

Base `0b46ff5a`, branch `cc/rate-text`. Outside sources read as text: see FOR-INSPECTOR.md.

## 1. Accounts worked by hand, before any model

Standard / offer. `S`, `O` are the parts of the last statement, `m` its minimum, `P` the payments since the cut. "53" is 12 CFR 1026.53.
What the section fixes: the part of a payment above the minimum goes to the highest rate first (53(a)); in the last two cycles of a
deferred offer to that balance first (53(b)(1)(i)). What it leaves open: the minimum itself (53-1), the day of the balances (53-2).

| No. | Account | By the rule | Against the section |
|---|---|---|---|
| 1 | S 20,000, O 50,000, m 2,500, P 2,500 | 0 / 2,500 | no excess: 53 says nothing |
| 2 | the same, P 2,501 | 1 / 2,500 | excess 1, dearer first: kept |
| 3 | the same, P 22,501 | 20,000 / 2,501 | excess 20,001: 20,000 dearer, then 1: kept |
| 4 | the same, deferred, last two cycles, P 22,501 | 0 / 22,501 | excess 20,001 all to the deferred balance: 53(b)(1)(i) kept |
| 5 | O 1,500 below m 2,500, S 20,000, P 2,500 | 1,000 / 1,500 | no excess |
| 6 | *not on the statement*: S 0, O 80,000, m 2,500; a new standard purchase 30,000, then P 10,000 | 0 / 10,000 | excess 7,500 to the offer although a dearer debit stands there. 53-2 lets the issuer take rates and balances of the end of the preceding cycle, and there the dearer balance was 0: kept, by the issuer's choice of the day |
| 7 | *more than the statement*: S 20,000, O 50,000, m 2,500, new 10,000 standard and 4,000 offer, P 75,000 | statement 20,000 / 50,000; 5,000 over: to the new standard purchase, so 25,000 / 50,000 | 53-2.ii puts it on the new purchase: kept |
| 8 | as 7, P 90,000 | 30,000 / 54,000 and a credit of 6,000 in the standard balance | nothing left to order |
| 9 | as 7, last two cycles of deferred, P 75,000 | 20,000 / 54,000 = 74,000, then 1,000: 21,000 / 54,000 | the deferred balance first, its new debit included: kept |
| 10 | *two payments, the first below the minimum*: S 20,000, O 50,000, m 2,500; 1,000 then 24,000 | first 0 / 1,000. Both: P 25,000: 2,500 to the offer, 20,000 standard, 2,500 offer: 20,000 / 5,000; the second alone 20,000 / 4,000 | "required minimum periodic payment" is one for a cycle, so the excess is 25,000 - 2,500 and not twice reduced: kept. A program that takes 2,500 off each payment gives 1,000 + 2,500 + ...: 20,000 / 5,000 here too, but with 1,000 and 10,000 it gives 7,500 / 3,500 against 8,500 / 2,500 |
| 11 | *out of turn*: payments 0 (10,000) and 1 (12,500); 1 comes in the first window, 0 in the next | after the first 10,000 / 2,500; after both, P 22,500: 20,000 / 2,500 | the same end as in turn. If 0 comes after the cut it counts in the next cycle, with that statement's parts |
| 12 | *before its statement*: no statement yet; offer purchase 60,000 on 10 Feb, 60,000 paid on 1 Mar, the closing day | the step of 2 Mar 00:00 ends the window of 1 Mar, credits before it closes: nothing on a statement, 60,000 over, to the new offer purchase. Statement 0 / 0 | 53-2 speaks of a payment in the cycle: excess, one balance there: kept |
| 13 | as 12, paid on 2 Mar | statement of 1 Mar 0 / 60,000, m 2,500; P 60,000: 0 / 60,000 | kept |
| 14 | *equal rates*: standard 24%, offer named at 24% | the offer is refused; one balance | 53-4 would treat them as one: no order is lost |
| 15 | *standard rate 0* | every offer is refused, since no rate lies below 0 | as 14 |
| 16 | *offer rate 0*, promotional, S 20,000, O 50,000, m 2,500, P 22,500 | 20,000 / 2,500 | dearer first: kept; the offer costs nothing for 47,500 left |
| 17 | *credit*: a statement of -4,000; new offer purchase 10,000 | the credit covers 4,000 of it as it posts: 0 / 6,000 | no payment is made, 53 does not apply |
| 18 | *surplus before the dearer purchase*: no statement; offer purchase 60,000 on 5 Feb, 60,000 paid on the 8th, standard purchase 30,000 on the 12th | 0 / 60,000 placed on the 8th and left there: 30,000 / 0 on 1 Mar | 53-2.ii describes a purchase that is there at the crediting. Dearer than moving it for a promotional offer, cheaper for a deferred one. No comment asks for a move |
| 19 | *the same in one step* (both purchases and the payment in one window) | the payment meets both new debits: 30,000 standard, then 30,000 offer: 0 / 30,000 | kept; the order inside a window is not known to the table |
| 20 | *last two cycles, a purchase of the offer that posts then*: deferred, S 20,000, O 30,000, m 2,500, new offer part 8,000, P 40,000 | 30,000 to O, 10,000 to S: 10,000 / 30,000; the 8,000 stay | by the last statement kept (53-2). By the balances of the day of crediting it would be 38,000 to the offer. The house reading can cost the cardholder the whole accrued interest. Named at the top of the inspector's page |
| 21 | *a missing TICK over the start of the last two cycles*: the end is 1 Sep; the turn begins on 2 Jul. No TICK from 1 Jul to 3 Jul 01:00; 22,500 paid on 2 Jul; S 20,000, O 50,000 of 1 Jun | the step of 3 Jul credits before it closes 1 Jul: the payment counts in the cycle of June, 20,000 / 2,500 | received in the last two cycles, so 53(b)(1)(i) wants 22,500 to the offer: **departs, against the cardholder**, only where a TICK is missing over a cut |
| 22 | *a late cut*: closing day 1 Aug, no TICK until 4 Aug: cut 4 Aug, due 24 Sep (4 Aug + 21 is 25 Aug, and the first 24th from there is 24 Sep) | the turn stands in the cycles that close on 1 Aug and 1 Sep | 53(b)-2 does not count a cycle whose due day lies after the end, so the turn should have begun a cycle earlier; nobody can know it then. **Departs**, only where a TICK is missing |

## 2. Money worked by hand

Closing day the 1st, cut on the 2nd, due on the 24th. Standard rate 24%: interest is q x 2,400 / 3,650,000.
Offer taken in on 5 Jan: window 2 Feb to 1 Mar, end 1 Sep.

**A full cycle, 6% promotional.** 60,000 on 10 Feb, 20,000 on 20 Feb. 1 Mar: 0 / 80,000, m = max(2,500, 800) = 2,500. 30,000 standard
on 12 Mar; 10,000 paid on 20 Mar: all to the offer. 24 Mar: standard part 0, covered; offer part lacks 70,000. 70,000 x 23 = 1,610,000;
25 Mar to 1 Apr 70,000 x 8 = 560,000; 2,170,000 x 600 / 3,650,000 = 356.7: 356. 1 Apr: 30,000 / 70,356; b/100 + 356 = 1,359, so m = 2,500.
40,000 on 20 Apr: 2,500 offer, 30,000 standard, 7,500 offer: 0 / 60,356. April: 70,356 x 18 = 1,266,408, 60,356 x 12 = 724,272,
together 1,990,680: 327.2: 327. 1 May: 0 / 60,683.

**One cent of a deferred offer.** 120,000 on 10 Feb; 20,000 on the 20th of March to July, 19,999 on 20 Aug.
39 x 120,000 = 4,680,000; 31 x 100,000 = 3,100,000; 30 x 80,000 = 2,400,000; 31 x 60,000 = 1,860,000; 30 x 40,000 = 1,200,000;
31 x 20,000 = 620,000; 13 x 1 = 13. Sum 13,860,013; x 2,400 / 3,650,000 = 9,113.4: 9,113. Statement of 1 Sep: 9,114; the minimum is
min(9,114, 91 + 9,113 = 9,204) = 9,114. With 20,000 on 20 Aug: the sum is 13,860,000, nothing is left and nothing is charged. The other
side of the cent, 20,001 on 20 Aug: a credit of 1 in the standard balance, nothing charged.

**The small account: is the accrued interest in the next minimum?** 30,000 on 10 Feb, 2,500 on the 20th of March to August: 15,000 left.
39 x 30,000 = 1,170,000; 31 x 27,500 = 852,500; 30 x 25,000 = 750,000; 31 x 22,500 = 697,500; 30 x 20,000 = 600,000; 31 x 17,500 =
542,500; 13 x 15,000 = 195,000. Sum 4,807,500: 3,161. 1 Sep: 18,161.
| Reading | Minimum | 2,500 paid on 20 Sep |
|---|---|---|
| (a) in full | 181 + 3,161 = 3,342 | 842 short on 24 Sep: past due, late fee min(3,000, 3,342) = 3,000 |
| (b) left out | max(2,500, 181) = 2,500 | in time, no fee |
| (c) as (b), but the interest of the month alone counts | the same as (b) here |
Nothing in 1026.7, .52, .53, .55 limits it: 53-1 leaves the minimum to the issuer; 1026.52(b)(2)(i)(A) caps the fee at the minimum, and
under (a) at 3,342. What the regulation asks is disclosure: the last day on the front of the statement (1026.7(b)(14)).

**Standard part covered, offer not** (promotional 0%, S 20,000, O 100,000, m 2,500): paying 20,000 leaves 2,500 of S: it looks paid and
is not. 22,500 keeps grace, 22,499 loses it by one cent: 1 x 23 = 23 cent-days up to the due day, then the whole standard balance.

**A step after midnight** (no TICK on 10 to 13 May; the TICK of 13 May 01:00 closes 9 to 12 May). Offer balance 10,000 that no statement
has, a fresh standard purchase of 5,000, 12,000 paid. The payment meets the fresh purchase first: 0 / 3,000. On 9 to 12 May the fresh
purchase was not owed, and the 12,000 would have covered the 10,000. One balance (version 8) adds max(0, 3,000 - 5,000) = 0 a day. Two
balances floored each by itself would add 3,000 a day for the offer. So what one balance has too much on such a day must count against
the other: standard 0 - 5,000 = -5,000, offer 3,000 - 5,000: 0.

**Credit at a close.** 50,000 at 6%, S 0, O 50,000; 2,500 on 20 Mar, 60,000 on 28 Mar. After the first, 0 / 47,500. After the second
P 62,500: 50,000 to the offer, 12,500 credit: -12,500 / 0. Interest of the offer: 47,500 x 23 = 1,092,500 up to 24 Mar; 25 to 27 Mar
47,500 x 3 = 142,500; from the 28th 0. 1,235,000 x 600 / 3,650,000 = 203.01: 203. Set against the credit: -12,297 / 0.

## 3. The argument for VA1

`T = S + O`, `P' = min(P, T)`, `q` what of `P'` the offer got. The conditions
(a) `q >= min(P', m, O)` and `P' - q >= min(P', m) - min(P', m, O)`;
(b) in the ordinary order `q > min(P', m, O)` only if `P' - q = S`; in the turn `P' - q > min(P', m) - min(P', m, O)` only if `q = O`
have exactly one solution. *At least one*: the split of the rule. *At most one*: suppose q1 < q2, both good. Ordinary order: q2 is above
the minimum's share, so P' - q2 = S; then P' - q1 > S, more than the standard part has. Turn: q1 < q2 <= O, so P' - q1 > P' - q2 >= the
minimum's share of the standard part, so q1 = O: contradiction. So one cent moved between the balances, sums equal, breaks (a) or (b),
or takes a part above what the statement has. From a table `q` is known only while P <= T: `previous offer balance + purchases -
offer balance`. When P > T both parts are covered and what is left open is where the surplus went: which new debits. That needs the
order of events, so the ingress.

What no table can show: (1) the surplus of a cycle between new debits of both balances when both still have some uncovered; (2) an offer
bit on a purchase without a confirmed approval; (3) one posted before the offer was taken in with a request time ahead; (4) an offer
window that began in another cycle.
