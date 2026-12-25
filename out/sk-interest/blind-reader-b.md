# Blind reading B: interest-specs.md (rules version 4)

## Counts
- Forks (two honest builds, observably different): 5. Four are in the checker (INV-048/049/051), one in the text statement.
- Contradictions between lines on some inputs: 2.
- Uncovered cases: 4. Undefined or unstated: listed at the end.
- No fork found in any table byte written by WIRE-148..162, AUTH-055/056, SETTLE-092..106 or STMT-102..116.
  The arithmetic in STMT-104 and STMT-116 was checked by hand and agrees.

Short ids: V30 = INV-048. "d+1 00:00" = (d+1) x DAY_NS.

## Forks

F1. INV-048, "payments of y credited by the end of day d" / "by the end of z.due_day".
- Build 1: includes a payment credited by the step with S = d+1 00:00 (matches SETTLE-104).
- Build 2: only steps with S < d+1 00:00; the midnight step belongs to d+1.
- Input: hourly TICKs; z.new_balance 10,000; one payment of 4,000 at 23:30 on the due day, credited at 00:00.
  Build 1 expects (due - closing) x 6,000 in the grace term, build 2 x 10,000. Build 2 rejects a correct table.
- Would probably be noticed (guess): yes, at the first V30 run with a late-evening payment.

F2. INV-048, "a posting day being the day that the posting step closes", when a step closes several days.
- Build 1: the first day the step closes. Build 2: the last.
- Input: no TICK at 2 Jan 00:00; the next is at 3 Jan 00:00 and posts a clearing on a charged account.
  SETTLE-093/094 leave it out of 1 Jan (u) and count it on 2 Jan. Only build 2 agrees.
- Noticed (guess): only if streams with skipped TICKs count as well formed.

F3. INV-048, "or the day of its timestamp when it closes none": "its" is the step or the clearing.
- Build 1: the TICK's day. Build 2: the clearing's day (APPROVAL.clearing_s is at hand, so this is tempting).
- Input: midnight TICK at 2 Jan 00:00; clearing stamped 1 Jan 23:59 arrives after it; posted by a TICK at 2 Jan 01:00.
  Build 1: posting day 2 Jan. Build 2: 1 Jan, one day's balance more than SETTLE adds.
- Noticed (guess): yes if the generator makes late records, else no.

F4. INV-048/049/051: V30 needs per-day purchases and credited payments, so it needs the stream. No line says which
inputs the checker takes for V30, or what it reports when it does not evaluate it.
- Build 1: names V30 as skipped (no stream, or not told well formed). Build 2: omits V30 altogether.
- Input: one R = 4 table and its parameters, nothing else. The reports differ. INV-050 settles this for R < 4 only;
  INV-051 only forbids "violated". Also open: told "well formed" but given no stream.
- Noticed (guess): yes, by any test that compares the checker's list of names.

F5. STMT-117..121: the text of a statement has no format for money, dates or labels beyond the rate.
- Build 1: STATEMENT.interest_sum 930000 as "Balance Subject to Interest Rate (sum of daily balances): 9,300.00".
- Build 2: "930000" (cents). Same question for the two Total Interest figures and the due date.
- Noticed (guess): only if something parses the text.

## Contradictions

C1. INV-048 against SETTLE-098 when a statement is cut late (cut_day > closing_day + 1).
SETTLE-098 multiplies by due_day + 1 - cut_day; INV-048 by due_day - closing_day. Equal only if cut = closing + 1.
- Input: cycle_day 1, 2028; TICK at 31 Jan 00:00, the next at 4 Feb 00:00. z closes 1 Feb, cut 4 Feb, due 24 Mar.
  Test failed, z cycle not charged: SETTLE gives factor 50, INV-048 gives 52.
  Days 2 and 3 Feb carry z.new_balance in neither the added cycle_purchases nor the test's product under SETTLE.
  A cycle that is charged from its first day does count them (SETTLE-093). Is that asymmetry meant?
- V30 binds well-formed streams only; these files do not say whether well formed forbids the gap.

C2. INV-048 against SETTLE-093/094 for a day-closing TICK not at midnight.
TICK at 2 Jan 10:00 closes 1 Jan and posts a clearing. SETTLE excludes it from 1 Jan (S != 2 Jan 00:00, so u counts it);
INV-048 gives it posting day 1 Jan and includes it in G(1 Jan). Same proviso about "well formed".

## Uncovered cases

U1. The range of LEDGER.confirmed_holds at R = 4. The give-way table replaces WIRE-023 with WIRE-162, and WIRE-162
    bounds only posted_balance and interest_sum. WIRE-023's 0 ..= N x 99,999,999 for confirmed_holds is lost.
U2. STMT-121 on a statement with NO_GRACE set: bit 0 of grace is then 1 for the running cycle (STMT-112, SETTLE-099),
    so paying new_balance by due_day does not avoid interest on it. The line still requires that claim.
U3. STMT-121 when new_balance <= 0: is a "pay by" date still shown? As worded, yes.
U4. INV-044..048: which slot a violation is reported at. INV-040 says it for one case only.

## Used before defined, or never defined
- "charged" (a cycle "charged from its first day", "the next cycle is charged": WIRE-159, STMT-113). In rules-specs
  "charged" is defined only for a late fee.
- "full-balance test": used in WIRE-159 and SETTLE-092, described only by SETTLE-098..101.
- "well formed" (INV-048, INV-051): defined in a design file, not in either specs file. C1, C2, F2 and F3 turn on it.
- "posting day": defined at the end of the sentence that uses it, and loosely (F2, F3).
- WORLD.days_closed is not in the field list of this file (it is in rules-specs; harmless).

## What I would have had to ask
1. What does a well-formed stream guarantee about TICK times: one at every midnight, no record late?
2. Does "by the end of day d" include the step at d+1 00:00, and what does the checker take as input for V30?
3. Are confirmed_holds still bounded, and may the pay-by sentence appear on a NO_GRACE statement?

## Scope of this reading
Read interest-specs.md in full. From rules-specs.md read the run-parameter, slot-layout, AUTH-opening, SETTLE, STMT
and INV lines that the version 4 lines build on; some long command output was cut off, and I did not read the record,
host-check, decision, record-leg, clearing-leg, payment-leg or worked-example sections through. No other file in the
rules folder was opened.
