# Blind reading A of `interest-specs.md` (rules version 4)

Read: `interest-specs.md` whole; `rules-specs.md` for the lines it builds on. Its worked examples and the
decision-leg lines (AUTH-008 to 032) were only skimmed or skipped. No design, examples, draft or source was opened.

**Counts:** 8 forks (3 between lines that contradict each other, 4 wordings with two builds, 1 low-risk ordering);
6 terms or values not defined; 5 uncovered cases.
"Notice" is a guess at how likely an implementer is to spot the fork alone.

## Forks

### 1. An opening with a rate above 10,000: accept or dead-letter? (WIRE-083 against WIRE-153)
- Words: the header says a run with `R = 4` satisfies every line that holds for every `R` except those in the table.
  WIRE-083 holds for every `R`, is not in the table, and lists what is enough for "shall accept it and not dead-letter
  it": for code 1 a `cycle_day` in `1 ..= 28` and "zero in the payload bytes that must be zero". At version 4 bytes 66
  to 67 are not bytes that must be zero (WIRE-152), so WIRE-083 has no condition on the rate.
- Build 1: WIRE-153 wins, dead letter with reason 11. Build 2: WIRE-083 wins, accepted, `AUTH.rate` = 10,001.
- Input: a valid `ACCOUNT_OPEN`, `cycle_day` 1, `rate` 10,001, `R = 4`. Differs in the dead letters and the AUTH slot.
- Notice: high, and most would choose build 1. It is still a contradiction: a test written from WIRE-083 fails a
  correct build. Fix: put WIRE-083 in the table, with `rate <= 10,000` added.

### 2. What `u` sums (SETTLE-093, SETTLE-094)
- Words: "the sum of `APPROVAL.clearing_amount` over the approvals of the account to which this step applied the post
  rule". SETTLE-092 says that a step goes, "for each of its approvals", through "the confirm rule and after it the post
  rule", so the rule is applied to all `N`. SETTLE-048 uses "applies" for `posted` going from 0 to not 0.
- Build 1: only approvals that this step posted. Build 2: every cleared approval of the account, old ones included.
- Input: `grace` not 0, 600,000 cents posted weeks ago, a 3,000 fee, nothing new. The midnight TICK is missing and one
  at 01:00 closes day `d`. Build 1 adds 603,000 to `interest_sum`; build 2 adds 3,000.
- Notice: medium. Invisible while every day is closed by a midnight TICK, because `u` is then 0.
  Fix: "whose `APPROVAL.posted` this step changed from 0".

### 3. The days charged back after a late cut (SETTLE-098 against INV-048 and STMT-113)
- Words: SETTLE-098 multiplies by `z.due_day + 1 − z.cut_day`; INV-048 by `z.due_day − z.closing_day`. They are equal
  only when `cut_day = closing_day + 1`. STMT-113 says that when "the account's next cycle is charged" the closed
  cycle's interest is in the balance "from day `d + 1` on", which is the INV-048 count if a cycle that loses its grace
  at the due day is "charged".
- Build 1: SETTLE-098 as written. Build 2: counts from `closing_day + 1`, as V30 and STMT-113 do.
- Input: `START_DAY` 21,184, cycle day 1, rate 2,499, 600,000 cents cleared and posted on 1 January, no payment, first
  late fee 3,000. Hourly TICKs, except none after 2028-01-01T23:00Z until 2028-01-03T00:00Z. Then `closing_day` is 21,184,
  `cut_day` 21,186, `due_day` 21,207. Charged back: 22 × 600,000 = 13,200,000 against 23 × 600,000 = 13,800,000. With
  8 days at 603,000 after the due day the statement's `interest_sum` is 18,024,000 against 18,624,000, and the interest
  12,340 against 12,751 cents.
- A build faithful to SETTLE-098 violates V30 here if such a stream is well formed. This file cannot tell: that
  definition is in `rules-design.md` §9.
- Notice: low. Every ordinary stream agrees.

### 4. Posting day when the posting step does not end at midnight, or closes several days (INV-048 against SETTLE-093)
- Words: "a posting day being the day that the posting step closes, or the day of its timestamp when it closes none".
- (a) A step at 01:00 on 10 February closes 9 February and posts a clearing of 10,000. SETTLE-093 has `S` not equal to
  `(d + 1) × DAY_NS`, so `u` = 10,000 and the purchase is left out of 9 February. INV-048 gives it posting day
  9 February and counts it. For an account with `NO_GRACE` on `z`, V30 expects 10,000 more than the rule adds.
- (b) A step that closes several days has no single "day that the posting step closes". Build 1 takes the first,
  build 2 the last. With days 9 to 11 closed at 00:00 on the 12th, a posted 10,000 counts for three days or for one.
  SETTLE-093 matches the last.
- (c) The same step closes a cycle and then further days: the clearing is in `z.new_balance` (STMT-035), so `G(d)` has
  it from `z.closing_day + 1`, while SETTLE-093 still subtracts `u` on every later day of the step but the last.
- Harmless only if well-formed streams always have a TICK at each midnight; nothing here says so.
- Notice: low for whoever writes the rules, high for whoever runs V30 on a stream with a gap.

### 5. "Payments of `y` credited by the end of day `d`" (INV-048)
- Words: purchases get a definition of their day; payments get none. A payment is credited by a step (base Words). The
  midnight step that closes `d` has the timestamp `(d + 1) × DAY_NS`, whose epoch day is `d + 1` (WIRE-014).
- Build 1: a payment credited by the step that closes `d` counts for `d` (what SETTLE-093 and SETTLE-104 do).
  Build 2: it is credited on day `d + 1`, so it does not count for `d`.
- Input: a charged cycle with a balance of 600,000 and a payment of 100,000 stamped 23:30. `G(d)` for that day is
  500,000 or 600,000. Build 2 reports a violation of V30 on a correct table.
- Notice: medium, at the first false alarm. Fix: define the credit day in the same words as the posting day.

### 6. What a checker does with V30 (INV-048 to INV-051)
- Words: INV-049 requires V26 to V29 from a table alone. INV-051 forbids reporting V30 as violated when the stream is
  not known to be well formed. INV-050 forbids naming it at `R <= 3`. No line requires a checker to evaluate V30 ever,
  says what input it needs besides the table (the credit days of payments are in no slot), or says whether an
  unevaluated V30 is reported as skipped. For V22, INV-021 does state the extra input.
- Build 1: evaluates V30 when given the stream, and otherwise prints it as skipped. Build 2: never evaluates it or
  mentions it. Both satisfy every line.
- Input: a year whose `STATEMENT.interest_sum` is wrong by one day's balance, with `new_balance`, `minimum_due` and
  the ledger consistent with the wrong sum. V2, V3, V19 and V26 to V29 all pass; only V30 can catch it. Build 2 is green.
- Notice: low, and the consequence is a silent hole: V30 is the only invariant that recomputes the sum.

### 7. "The date by which the new balance must be paid to avoid interest on it" (STMT-121)
- Words: for every cut statement, show `due_day` as that date.
- For a statement with `NO_GRACE` set the sentence is false. STMT-112 sets bit 0 of `grace` for the next cycle, so
  SETTLE-093 charges the balance from the first day even when it is paid in full by `due_day`. For a `new_balance` of
  0 or less nothing has to be paid.
- Build 1: prints the sentence on every statement. Build 2: prints it only where paying by then does avoid interest
  (`NO_GRACE` clear, `new_balance` above 0).
- Input: the third statement of the account in fork 3, with regular TICKs and no payment. Its `flags` bit 1 is set.
- Notice: medium. Worth a ruling, since the line is sourced to a disclosure rule and would show a cardholder a wrong
  promise. I did not check the regulation's text.

### 8. Which `LEDGER.interest_sum` goes to the statement (STMT-109 against STMT-111) — low risk
- Words: STMT-109 qualifies `grace` with "before this close" but not `LEDGER.interest_sum`. STMT-111 zeroes it "after
  the interest of the cycle has been taken from it", not "after it has been copied to the statement", the wording of
  STMT-012, 037, 041 and 058.
- Build 1: copy, then zero. Build 2: take the interest, zero, then write the statement, giving `interest_sum` 0.
- Input: any close with `grace` not 0 and a sum above 0. Build 2 then breaks V2 and V3 as soon as the interest is above 0.
- Notice: high.

## Terms and values used but not defined here
1. "Well formed" (INV-048, INV-051): defined only in `rules-design.md` §9. Forks 3 and 4 depend on it.
2. "Charged", of a cycle (WIRE-159, STMT-113): from its first day, or also from the due day on? The base Words define
   "charged" only for a late fee.
3. "Applied the post rule" (fork 2) and "credited by the end of day `d`" (fork 5).
4. "The purchases of `y`" for one posting day (INV-048): `STATEMENT.purchases` has only the total. The line does not say
   which approvals belong to `y` or where their posting day is read.
5. How amounts are shown (STMT-118 to STMT-120): cents or dollars. Also the wording that "names" the sum.
6. V26 to V30 are "of `interest-design.md` §6": should that text differ, no line says which governs.

## Cases the lines do not cover
1. No worked example runs a stream. STMT-104 and STMT-116 pin the division and the minimum, but no line gives a number
   for a day's addition, `u`, the charge-back of SETTLE-098, or `grace` through several cycles. Those are the parts most
   easily built wrong; the base file pins its equivalents with streams (STMT-078 onwards).
2. The bound on `LEDGER.confirmed_holds` is lost at `R >= 4`: the table replaces WIRE-023, which states it, with
   WIRE-162, which does not mention it.
3. No known-answer record for an `ACCOUNT_OPEN` with a rate (WIRE-098 and WIRE-135 cover other records), so the
   place and the byte order of `rate` are pinned by words alone.
4. SETTLE-105 drops the closing clause of SETTLE-057, "and these only as a SETTLE or STMT line states". Read alone it
   permits any change within the listed bytes.
5. STMT-114 keeps the days' *additions* after the last close of the range; it does not mention the charge-back of a
   full-balance test there. SETTLE-098 does apply (`cycles_closed` in `1 ..= C`), so this is a gap in words only.

## Checked and found single-valued
The numbers in STMT-104 and STMT-116 agree with their formulas (recomputed). The due day can never be the next
closing day, so the order of due test and cycle close on one day is not a fork. The order of the two due tests is not
observable. Two cycles closed in one step are decided by STMT-112 and SETTLE-103.

## What I would have asked before starting
1. Does a well-formed stream always have a TICK at every midnight? If so, forks 3 and 4 only touch hostile streams.
2. Does the table of replaced lines claim to be complete? WIRE-083 says it is not.
3. Must the checker evaluate V30, from which inputs, and what does it print when it cannot?
