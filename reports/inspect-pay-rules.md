# Inspection: payments delta of the rules leaf (`980cbd5..edb17ec`, NC-GYM-CARD-RULES)

Worktree `~/projects/nanocrick-cy-payments` at `edb17ec`, clean. Both rules files read whole, 2026-12-24.
Short names below drop the prefix `NC-GYM-CARD-RULES-`.

**57 new lines (WIRE 17, AUTH 6, SETTLE 9, STMT 21, INV 4), 19 reworded lines, 3 reworded preamble paragraphs.
4 BLOCKING, 14 NON-BLOCKING, 6 FORKS.**

- **(a) Version 1:** I found no input on which state, egress or dead letters differ at `R = 1`. What does change at
  `R = 1` is the invariant checker's verdict (B3). The version-1 digest is also at risk from how `R` reaches a run (B4).
- **(b) Version 2:** the operative lines give one outcome for every hostile input the dispatch names. Two lines are
  false of a correct implementation (B1, B2).

## BLOCKING

**B1. AUTH-053 contradicts AUTH-051 on overtaken payments.**
AUTH-053: when a PAYMENT "follows another of the same account in the same window with a greater `payment_number` ...
than that one, the card year shall take both amounts". It does not require that either number is still acceptable.
- Smallest input, one window: numbers 5, 3, 4. Payment 4 follows 3 with a greater number, so AUTH-053 takes 3 and 4.
  AUTH-051 and design §5.6 take neither, because `payment_next` is 6.
- The same happens with 3, 4 in a window that starts with `payment_next = 6`.
- *Fix:* "When two accepted PAYMENT records of one account stand in one window, the first with a number not below
  `payment_next` and the second with a greater number than the first, ...".

**B2. SETTLE-065 contradicts AUTH-004 when the account opens after the payment.**
SETTLE-065: when a PAYMENT is applied, "leave ... `AUTH.open_to_buy` ... of its account unchanged until the next
effective TICK".
- Smallest input, one window: `PAYMENT` 5,000 to an account that is not open, then `ACCOUNT_OPEN` with limit 50,000.
  AUTH-004 makes `open_to_buy` 50,000 before the TICK; SETTLE-065 demands 0.
- HR-32 makes payment before opening an ordinary test case, so a test team will meet this.
- No byte is in doubt, but the line cannot be tested as written.
- *Fix:* "shall change none of ... on account of that record before the next effective TICK".

**B3. The invariants at `R = 1`: the lines disagree with each other, and with the version-1 text.**
- INV-021 has the checker evaluate "V20 (`INV-031`)" always, and only V19 "where `R` is 2". Design §7 agrees ("V19 in
  version 2 runs only"). INV-031 itself begins "Where the run parameter `R` is 2".
- INV-033 (V22) also begins "Where ... `R` is 2", while design §7 says V22 holds "at every barrier of every stream".
- INV-032 (V21) has no version condition.
- INV-003 and INV-004 now read `STATEMENT.payments` and `LEDGER.cycle_payments` at both versions. INV-002 says the
  subtracted sums "are 0 where the run parameter `R` is 1". That can be a rule for the checker (take them as 0) or a
  claim about the table.

Verdicts on a version-1 image with one byte corrupted, at a clean barrier:

| Byte changed | Text of 980cbd5 | Delta |
|---|---|---|
| LEDGER 56 = 1 | V13 | V13, or V13 and V20 |
| LEDGER 48 = 1 | V13 | V13 and V4, with or without V2 |
| STATEMENT 48 = 1 (cut) | V13 | V13 and V3, with or without V2 |
| LEDGER 32 = 1 | V13 | V13 and V21 |

- Correct tables pass either way. The output of `card-year check` for version 1, including which invariants it names
  as evaluated or skipped (PROOF-188), depends on the reading.
- *Fix:* one sentence in §7 and INV-021. For example: at `R = 1`, V19 to V22 are not evaluated, and V2 to V4 take
  `payments` and `cycle_payments` as 0.

**B4. `R` has no named place in any interface, and one obvious choice changes the version-1 digest.**
- §2.1 says `R` is "given"; WIRE-013 says a manifest records it. No line says that `R` *is* the manifest's existing
  line `rules_version`.
- `RUN_TAG` is the first 8 bytes of the SHA-256 of the manifest (engine §5.2) and is stored in WORLD bytes 0 to 7. A
  team that adds a manifest line for `R` changes the tag, and so the export and the known digest, of every version-1 run.
- `Params` in `proof-design.md` §9.1 has no field for `R`, yet WIRE-124 and the preamble have the oracle's `new`
  refuse a bad one.
- Engine §5.4 step 4 and WORLD-085, 088 and 132 compare with "this program's" single rules version. That refuses
  `R = 2`, or `R = 1`, in a program that follows both.
- *Fix:* state in §2.1 that `R` is the manifest line `rules_version`, that a version-1 manifest keeps its bytes, and
  the name and type of the oracle's field (for example `rules_version: u32`).

## NON-BLOCKING

1. **V20 can be made exact at the barrier that matters.** Its silent case (credits reached the minimum) hides wrong
   marks. When `last_settle_ns = (z.due_day + 1) × DAY_NS`, with `z` the last statement, `past_due` is 1 exactly when
   `cycle_payments < z.minimum_due`. One table shows this, and in a well-formed stream such a barrier follows every due
   day inside the range. It held on all 1,500 random streams of my model.
2. **V18 does not cover the mark.** A program that clears `past_due` when a late payment arrives (against STMT-050)
   passes V1 to V22. Fix: between barriers with equal `cycles_closed`, `past_due` never goes from 1 to 0.
3. **The invariants cannot see the credit placed after the cycle close.** The payment moves to the next statement and
   V1 to V22 still hold. Only the oracle finds it. §7 should say so beside the note on decline codes.
4. **STMT-045 to 047 do not say when `cycles_closed` is read.** STMT-005 says "when the day is processed". Only
   STMT-049 rules out the value before the step (case (e) below). Add the same words.
5. **INV-021 names no evaluator for V21 and V22.** The proof leaf stops at V18 (PROOF-174 to 176, 182, 201, 382). V22
   also needs the checker to decide acceptance of PAYMENT records from the ingress.
6. **The preamble's list of lines that do not bind the oracle omits WIRE-135**, the payment encoder. WIRE-098, its
   counterpart, is listed.
7. **SETTLE-057, SETTLE-058 and WIRE-114 are weaker at `R = 1` than before.** They now permit writes to LEDGER 32 to 39
   and 48 to 56 and STATEMENT 41 and 44 to 55. Only WIRE-137 forbids them. Add "where `R` is 2" to the added ranges.
8. **WIRE-125 cannot be tested through `card-year run`:** two manifests that differ in `R` have different `RUN_TAG`s,
   so WORLD bytes 0 to 7 differ. Say that `RUN_TAG` is equal. The line also has no basis in the design; add one there.
9. **No line forces a window sum above `u32`.** 43 payments of 99,999,999 in one window give 4,299,999,957 > 2^32.
   A `u32` accumulator passes every worked example. Add the case to WIRE-138 or AUTH-049.
10. **WIRE-131 computes `domain_id − A`** also when `domain_id` is not a LEDGER slot, for example 0. The reason is 11
    either way, but an unsigned subtraction panics or wraps. Write `account_slot + A = domain_id`, evaluated exactly.
11. **STMT-051 states an intention** ("by the same rules as for any other account"). A test needs a pair of streams
    that differ only in the mark; name them or drop the line.
12. **House rules.** HR-30 lacks its value, the greatest number 65,534 (only in §3.4 and §15). The rule that a payment
    is received on the day its *window ends* has no HR entry; HR-26 covers the cut-off only.
13. **Text slips.** WIRE-104 lacks a comma before "reserved bytes 28 to 31". §14 has "§6.1 to §6.3: and the credit".
14. **Documents outside the leaf now disagree:** parent §4 (LEDGER written "at settlement") and §5 (statement has "no
    payments ... or minimum payment"); proof §9.1; the world mutation `unknown_kind`, which offers 5 as "one above the
    highest kind the rules define".

## FORKS (both readings, no choice made)

| Line | Reading 1 | Reading 2 | Smallest input |
|---|---|---|---|
| AUTH-053 | both payments are taken whenever their numbers ascend | only when both are at or above `payment_next` | 5, 3, 4 in one window |
| INV-021 / INV-031 | V20 is evaluated at `R = 1` | V20 applies at `R = 2` only | version-1 image, LEDGER byte 56 = 1 |
| INV-002 | at `R = 1` the checker takes the two sums as 0 | it reads the bytes and expects 0 | version-1 image, LEDGER byte 48 = 1 |
| INV-033 / design V22 | V22 is evaluated at `R = 1` (`payment_next` must be 0) | not evaluated there | version-1 image, LEDGER byte 38 = 1 |
| INV-031 / design V20 | `past_due` is checked for 0 or 1 even when `cycles_closed > C` | "not judged on `past_due`" at all | `cycles_closed = C + 1`, `past_due = 2` |
| STMT-045, read alone | `cycles_closed` as the day is processed | value before the step | a late-cut statement; one step closes the next cycle day and then its due day |

For the other new lines I found no second reading that I could defend.

## Answers to the dispatch

**(a) Version 1, line by line.** WIRE-070 with WIRE-129 gives the old reason 11 for kind 5. WIRE-104 and 105 with
WIRE-137 give the old zero bytes. WIRE-008, 011, 013, 023, AUTH-048 and SETTLE-009 reduce to the old text at `R = 1`.
INV-013 names the same bytes. INV-019 and 020 only add V21. The rest is in B3 and item 7. The version-1 worked
examples (SETTLE-051 to 055, STMT-033, 034) name no `R` and hold at both versions.

**(b) Hostile inputs at `R = 2`.**

| Input | Outcome |
|---|---|
| amount 0, or 2^64 − 1 (reads as −1) | dead letter 11, operator 0 (WIRE-073) |
| amount 99,999,999 | accepted |
| number 0, 65,534 / 65,535 | accepted / 11 (WIRE-132). After 65,534 no payment of that account is taken again |
| repeated or lower number / far ahead | accepted, no effect (AUTH-051) / taken (AUTH-049) |
| slot of another kind, or `account_slot` of another account / `domain_id >= slot_count` | 11 / 8 |
| account not open, never opened, or without a statement | credited (SETTLE-064) |
| timestamp at or after `END_NS`, or before `OPEN_NS` | 11 (WIRE-069) |
| accepted after the last effective TICK | stays in `payments_window`; never credited in the run |
| around the cut or due day | position before or after the 00:00 TICK decides, never the stamp (STMT-042, 048) |
| two in one second | both taken when the numbers ascend |
| overpayment | negative balance, minimum 0, open-to-buy above the limit (SETTLE-066) |

**(c) Arithmetic.** The greatest sum of payments is 65,535 × 99,999,999 = 6.55 × 10^12 < 2^43. It fits `u48` and
`i64`, so a window sum cannot reach 48 bits (WIRE-126). `m + 1 <= 65,535` fits `u16`, thanks to WIRE-132. The minimum
is at most 99,999,999 and fits `u32`. The balance range of WIRE-023 is right. No new line can wrap on a reachable
table. On a corrupted table the sums of INV-002 to 004 and 033 can leave `i64`; WIRE-117 asks for exact evaluation,
which means a wider type in the checker. Every value of STMT-039 is right; I also computed 99,999,999 for the greatest
reachable balance.

**(d) Invariants.** A small Python model of clearings, payments and statements, written from the text, ran on 1,500
random streams of two accounts (missing TICKs, overtaken numbers, late openings, barriers inside windows). V2 to V4 and
V19 to V22 never failed. The same streams with one fault each:

| Fault | Found by |
|---|---|
| credited twice; to the wrong account; one window late; overtaken number taken | V22 |
| minimum off by one | V19 |
| mark never set; tested a day early or late; not copied; not cleared; earlier credits counted | V20 |
| credited after the cycle close | nothing in V1 to V22 (item 3) |
| mark cleared by a late payment | nothing (item 2) |
| test fails also on equality | nothing in V1 to V22 (item 1 finds it) |

The model did not cover V13. By reading, no line writes a reserved byte at either version.

**(e) A statement cut late.** Defined and sane. The earlier statement is never tested (STMT-045 uses the last statement,
STMT-049 says so), no mark is set for it, and the next statement asks for a minimum on the whole balance. A statement
cut by the same step as the next one behaves the same way. V20 agrees. The design does not say how little lateness is
enough: a `cut_day` 3 to 6 days after `closing_day`, depending on cycle day and month. The next statement can then carry
the same `due_day`. With an ordinary cut the due day always precedes the next close (checked for every day of four years).

**(f) Regulation Z.** Each cited paragraph supports the claim made of it: 1026.5(b)(2)(i), (b)(2)(ii)(A)(1) and (2);
1026.7(b)(1), (2), (3), (10), (11)(i)(A), (13); 1026.10(a), (b)(2)(ii); 1026.11(a)(1). Two are worded more strongly than
the text. 1026.11(a) applies to a credit balance "in excess of $1", so crediting smaller ones is the card year's choice.
1026.10(b)(2)(ii) gives the 5 p.m. bound for cut-offs a creditor sets, "at the location specified by the creditor"; UTC
is the house rule. The values of HR-26 to HR-32 are labelled as house rules. HR-27 matches the handoff's H43 without
interest and fees, and HR-26 matches H45.

## Checked and found right
349 ids, all unique, all `[ ]`, house form kept. The payment record of WIRE-135 decodes to the stated fields and its CRC
is `0x97B2CDEF`. Every date and amount of §10.2, SETTLE-067, 068 and STMT-053 to 056. Due tests and cycle closes of one
account never share a day, so the different orders in design §6.1 and SETTLE-009 cannot be observed.

## Where I looked hardest, and what I did not check
Hardest: `R = 1` equivalence, V20, late cuts. Not checked: the version-1 lines the delta left alone, except where a new
line touches them; approvals and holds beside payments in the model; the sibling leaves beyond their mentions of rules
version, run tag, oracle interface, invariants and LEDGER. No cargo command was run. Model:
`~/projects/card-year-run/scratch/pay-rules-ears/m.py`.
