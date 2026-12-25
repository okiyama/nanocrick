# INSPECT-A: interest, rules version 4 (`claude/sk-interest` at `c81e1c9`)

Zero-context inspection, 25 December 2026, 12:07 to 12:22 UTC. Read: `interest-specs.md` first, then
`interest-design.md`, `../decisions/interest.md`, `rules-design.md` §2, §3.4, §3.6, §6, §7, §9, the lines of
`rules-specs.md` that the give-way table names, then `interest-examples.md`, then the two blind readings.
The model folders were not opened, and neither was `evidence/`. No file of the worktree was changed.

## Counts

- **3 blocking**, 11 not blocking, 4 forks left open by the lines.
- Examples recomputed with a model of my own: **43 of 47, 0 that do not follow**: all of E1 to E38 as streams,
  E41's CRC, E42, E45, E46, and E47's totals from E25's rows. E39, E40, E43, E44 were checked by reading only.
- Regulation Z: every cited section and comment was opened at eCFR (issue 2026-12-22). All say what the
  lines claim **except STMT-121** (B2). The hashes of 1026.14 and 1026.60 in design §10 are reproduced.
- Provisional answers: all six questions of the draft have a row. Three things were settled without one (N9).

## Blocking

**B1. V30 has two readings on a well-formed stream, and no line makes a checker evaluate it.**
`INV-048` to `INV-051`.
- "the payments of `y` credited by the end of day `d`": the step that closes `d` stands at `(d + 1) × DAY_NS`,
  whose epoch day is `d + 1`. Reading 1: its payments count for `d` (what `SETTLE-104` and HR-26 do).
  Reading 2: they count for `d + 1`. Input: any charged cycle with a payment stamped 23:30. Reading 2 reports
  a correct table as violated. Purchases get a definition of their day in the line; payments get none.
- No line says what V30 is given besides the table. The payments' days are in no slot. `INV-021` states the
  extra input for V22; nothing does for V30.
- No line requires V30 to be evaluated, or says what is reported when it is not. A checker that never
  evaluates it satisfies `INV-049` to `INV-051`, and design §6 says V30 is the only invariant that finds a
  wrong positive sum.
- Fix: define the day of receipt in the line as HR-26 does; name the inputs (table, accepted `PAYMENT`
  records, the statement that the stream is well formed); require evaluation when they are given and a named
  "skipped" when not.
- Not a defect of the rule itself: with reading 1, `INV-048` as worded equals what `SETTLE-093` to `098`
  produce on 18,363 statement pairs of 4,000 random well-formed streams (7,094 with a positive sum).

**B2. `STMT-121` requires a statement that is false, and `E47` fixes it in an example.**
- The line: show `due_day` "as the date by which the new balance must be paid to avoid interest on it", for
  every cut statement, citing 1026.7(b)(8).
- For a statement with `NO_GRACE` set, the next cycle is charged from its first day (`STMT-112`,
  `SETTLE-093`), so paying the whole `new_balance` by `due_day` does not avoid interest on it. E24 shows it:
  S1 (`flags` 3) is paid to the cent four days before its due day, and S2 charges 602. E47 shows the
  sentence for S2 of E25, whose `flags` is 3.
- 1026.7(b)(8) asks for the date by which the balance "must be paid to avoid additional finance charges".
  It supports the line only where such a date exists.
- Fix: show the date only when `NO_GRACE` of the shown statement is 0 and `new_balance` is above 0;
  otherwise say that interest runs until the balance is paid. Binds the display program only; no byte of a
  table depends on it.

**B3. `WIRE-083` contradicts `WIRE-153`.**
- `WIRE-083` holds for every `R`, is not in the give-way table, and accepts an `ACCOUNT_OPEN` with "zero in the
  payload bytes that must be zero". At version 4 bytes 66 to 67 are no such bytes (`WIRE-152`).
- Input: valid opening, `rate` 10,001, `R = 4`. `WIRE-083`: accepted. `WIRE-153`: dead-lettered.
- Fix: one table row, `WIRE-083` read with `rate <= 10,000` for code 1. Low risk of a wrong build; a test
  written from `WIRE-083` fails a correct one.

## Not blocking

- **N1. `WIRE-162` loses the bound of `confirmed_holds`.** It replaces `WIRE-023`, which bounds both fields.
- **N2. `STMT-102`** says "when `LEDGER.grace` is not 0" without "before this close"; `STMT-112` changes
  `grace` in the same close. Read after it, E10's S2 would cost 0 instead of 352. `STMT-109` and `110` say it.
- **N3. `STMT-109` / `STMT-111`**: nothing says the sum is copied before it is zeroed ("after the interest of
  the cycle has been taken from it" is not "after it is copied").
- **N4. `SETTLE-093`, `094`, "to which this step applied the post rule"**: `SETTLE-092` runs the rule over
  every approval. Say "whose `APPROVAL.posted` this step changed from 0". Shows only with a missing TICK.
- **N5. `INV-048`, loose words that are harmless only inside §9**: "the day that the posting step closes"
  (a step may close several), "the day of its timestamp" (the step's or the clearing's), and the count
  `due_day − closing_day` against `SETTLE-098`'s `due_day + 1 − cut_day`. All agree when a TICK stands at
  every midnight, which `rules-design.md` §9 gives and neither specs file states. Write the count as
  `SETTLE-098` does and state the midnight TICK in the line.
- **N6. Terms used and not defined in a specs file**: "charged" of a cycle, "full-balance test" (used in
  `WIRE-159` before `SETTLE-098`), "well formed".
- **N7. `SETTLE-105`** drops "and these only as a SETTLE or STMT line states" of `SETTLE-057`.
- **N8. `STMT-117` to `120`** give no format for money, dates or labels beyond the rate. `STMT-118` names
  the figure "the sum of the daily balances"; in a cycle that loses grace after a part payment it is less
  than that sum (E5: 620,000 against 700,000). 1026.60(g)'s first sentence covers the method's name, not
  this label.
- **N9. Settled without a row in design §8.** (a) The departure from the draft for a step that closes days
  and does not stand at midnight; it is in §11 with its way back, and only E29 shows it. (b) Question 4
  also raises the cap of the late fee, since the cap is the minimum: in E25 the fee on S2 is 3,784, and
  without interest in the minimum it would be 2,834. Row 4 does not say so. (c) Interest on unpaid
  interest and on late fees: the draft takes both in its text and asks no question; comment 14(a)-4 notes
  that other law may forbid the first.
- **N10. The 128-bit product is not needed.** With `q = a × 3,650,000 + b`, `i = a × rate + (b × rate) /
  3,650,000` is the same value in 64 bits (checked on every row of `STMT-104` and E45). The invariant of
  `AGENTS.md` on integer widths names none above 64. The line may keep "without overflow".
- **N11. EARS form.** `INV-045` holds five conditions and `INV-048` three cases in one line; a test can
  half pass each. No analogue of V23 says that bit 1 of `grace` does not fall back within a cycle.

## Forks the lines leave open (no choice made here)

| Place | Reading 1 | Reading 2 | Input that tells them apart |
|---|---|---|---|
| `INV-048`, day of a payment | credited by the step that closes `d` counts for `d` | counts for `d + 1` | payment stamped 23:30 in a charged cycle |
| `STMT-121` | on every statement | only where it is true | E24, S1 |
| `INV-049` to `051` | V30 named as skipped | V30 not named | a version 4 table without its stream |
| `STMT-102`, `grace` | before the close | after `STMT-112` | E10, S2 |

## Divisions and day counts

| Place | Checked | Result |
|---|---|---|
| D1, `STMT-102`, `119`, `i(c)` of `INV-039`, `040`, `042` | all ten pairs of `STMT-104`, fourteen of E45 with remainders; operands never negative, so truncation is the floor | right |
| D2, `STMT-115`, `INV-042` | eleven triples of `STMT-116` and E46; `b <= 0` is taken before the division, so no negative operand is divided | right |
| Widths, `WIRE-162` | growth over 3,660 days at 100% is below `e^(3,660/365)` = 22,639; times 6.56 × 10^12 is 1.49 × 10^17, below `2^58`; 31 such are below `2^63` | right |
| `SETTLE-098`, `due_day + 1 − cut_day` | E3 (23 days), E33 (22 after a late cut), comment 54(a)(1)-6.i through E7 | right; days before the cut are free, more than 1026.54(a)(1)(i) asks |
| Days of a cycle | E21 (29 days with 29 February), E36 (31 days, cycle day 28), E13 | right; divisor 3,650,000 throughout |
| Day of a fee and of posted interest | E22 (fee owed from the day after the test), E13 | right |
| Year to date | E25, E47; comment 7(b)(6)-3.i.B is the cycles that begin in December to November, which is "by closing day" for every cycle day 1 to 28 | right |
| Never above the exact amount | a day's addition is at most the true balance: payments of a late step count on all its days, its purchases on none before their posting day | right |

## Payment allocation and the single rate

**A defensible reading, and the author's own only in part: it is option B1 and question 3 of the draft.**

- 1026.53(a) orders the excess of a payment by annual percentage rate. With one rate on purchases, fees
  and interest it selects nothing. Comment 53-4 lets balances of one rate be treated as one.
- A grace period makes no second rate. The commentary to 53(b)(1) says a grace period "is not a deferred
  interest or similar program", so new purchases in grace and the old balance are not balances of
  different rates.
- The hard part that remains with one rate is 1026.54(a)(1)(ii), and it is built: `SETTLE-098` applies the
  payments to the balance of the last statement first and charges only what stays unpaid, which is the way
  comment 54(a)(1)-5 names "in a manner consistent with" 1026.53. E5 and E7 test it, and E7 reproduces the
  regulation's own figures (615,000 cent-days, 252 cents).
- It is recorded where it must be: first line of each file, design §5, §8 row 3, §12.
- What it costs: nothing in version 4 exercises 1026.53. Design §1 lists it among the requirements that
  version 4 "meets"; it meets it for want of a case. Any summary should say "not exercised". A promotional
  rate, a deferred-interest balance (rate zero under comment 53-4), a cash advance or a penalty rate needs a
  balance and a sum per rate, which this layout cannot grow in place.

## Citations

Supported as cited: 1026.5(b)(2)(ii)(B)(1)(ii); 1026.7(b)(4)(i), (5), (6)(ii), (6)(iii), (10); 1026.10(a);
1026.14(b); 1026.54(a)(1)(i), (ii); 1026.55(a); 1026.60(g) first sentence and (1)(i); comments 7(b)(5)-4.i.C,
7(b)(6)-3.i.B, 14(a)-4, 14(a)-6, 53-1, 54(a)(1)-1, -2.ii.A, -4, -5, -6.i. Comment 14(a)-6 speaks of the rate
disclosed, not of how interest is computed; that is the use `STMT-105` needs. Not supported for every
statement: 1026.7(b)(8) for `STMT-121` (B2). Not opened: 1026.13, 1026.52 and their comments, cited only in
design §4.5 and §7.

## The two blind readings

| Theirs | Verdict |
|---|---|
| A1 `WIRE-083` | confirmed: B3 |
| A2 `u` | confirmed as wording: N4 |
| A3, B-C1 day count after a late cut | confirmed as wording only: N5. Not a contradiction inside §9; A's example has a missing TICK, and E33 pins the 22 days |
| A4, B-F2, B-F3, B-C2 posting day | confirmed as wording only: N5 |
| A5, B-F1 day of a payment | confirmed: B1 |
| A6, B-F4 what a checker does with V30 | confirmed: B1 |
| A7, B-U2 `STMT-121` | confirmed, and checked against 1026.7(b)(8) and E24: B2. B-U3 (`new_balance <= 0`) is in the fix |
| A8 copy before zero | confirmed: N3 |
| A and B, `confirmed_holds` | confirmed: N1 |
| A, `SETTLE-105` clause | confirmed: N7 |
| A and B, undefined terms | confirmed: N6 |
| B-F5 format of the text | confirmed: N8 |
| A, no stream example and no known-answer opening in the specs | true, and intended: E1 to E38 and E41 are withheld from model writers. E41 could become a `WIRE` line |
| A, `STMT-114` and the charge-back after the last close | no gap: `SETTLE-098` applies while `cycles_closed` is in `1 ..= C` |
| B-C1, "is the asymmetry meant?" | yes: design §4.3, E33 |
| B-U4 slot of a violation | not checked |

Found here and by neither reader: N2, N9, N10, the judgment on 1026.53, and that `INV-048` is consistent
with the SETTLE lines once the day of a payment is fixed.

## Checked and found right

Order of a step and of a closed day; `u`; the lump of `SETTLE-098` and that bit 0 decides it; never-tested
statements (E32, E37); two cycles closed by one step; V28 (`minimum_due` never exceeds a positive
`new_balance`); `WIRE-151` and E44; the reserved bytes of `INV-041` against `INV-013`; that V4, V24 and V25
need no change; that every dead letter of an opening has reason 11, so the order of its checks cannot show.

## Not checked

The engine, the oracle and any Rust (no cargo was run). E39, E40, E43, E44 as record streams. The LEDGER
side of `INV-045` to `INV-047` by a run. Whether ids `WIRE-148` up, V26 up, HR-37 up, bit 1 of
`STATEMENT.flags` and LEDGER `40..48` collide with sibling areas.

## Evidence

`/home/claude/nc/scratch/sk-interest-inspA/`: `insp_model.py` (model written from the lines), `insp_ex.py`
and `insp_ex2.py` (`python3 insp_ex.py`: 33 examples, 0 mismatches; `python3 insp_ex2.py`: 6 more),
`insp_v30.py` (`python3 insp_v30.py`: V30 on 18,363 pairs, 0 differences; E41's CRC `0xfc5e43c7` after the
routine reproduces `0x981bc068` of `rules-design.md` §3.6), `ecfr/` (the sections and Supplement I as fetched,
not for git).
