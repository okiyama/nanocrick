# A complete statement, and waiving and correcting a late fee (planned as rules version 22): for the inspector

Branch `cc/statement-text`, base `cc/v8-text` at `0b46ff5a`, head `5d0c1a30`, not pushed. Worktree `/home/julian/Projects/nanocrick-statement-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/statement/`. Source: the draft `decisions/statement-completeness.md` on `cc/sk-statement` at `6a73193a`. Versions 6 and 9 to 21 are not under this text; version 8 was still under inspection when it was written.

Read in this order: `rules/statement-design.md`; `rules/statement-examples.md` (J1, J3, J5, J12, J13, J18, J25, J30, J33, J38, J39, J40, J52, J57, J64 to J68); `rules/statement-specs.md`; `decisions/statement-completeness.md`; then engine §13, world §17, proof §19; then the shared text (below).

## First: what Julian and the coordinator should see

**1. This version reverses a ruling of the owner** (D-006 and D-017: a late fee is never waived or reversed). It stands at the top of the decision page, with the case against it. A veto takes out record kind 22, bytes 0 to 27 of the new slot, the judgement and VM1 to VM7, VM9 and VM10; the page and the notices of the minimum payment stay.

**2. The house rules start at HR-M10.** HR-M1 to HR-M9 belong already to the request limit (`mid-year-rule-design.md` on the base). Somebody has to confirm the series or name another one. Invariants are VM1 to VM10; no VM number was taken.

**3. What the cardholder loses, although the issuer corrects the fee with all the interest that was billed:**

| Case | Stays with the cardholder |
|---|---|
| J1: 100,000 paid two days late, corrected ten days after the due day | 733 cents, the interest of the running cycle; it is billed after the correction. The issuer may return it with a correction for the *next* statement (J40), which no rule makes it do |
| J4: the same, corrected a cycle later | 0, but the money is back a month later |
| J5: corrected after a second fee | 1,078, of which 110 more than without the mistake (J6 has 968 in the same months) |
| J39: corrected after the next due day, grace lost because the wrong fee was not paid | 888; 0 if corrected before that day (J38) |
| J3: the issuer names no interest | 3,205 |
| J49: a waiver | 49 cents of interest on the waived fee |

**A cheap exact rule exists, and it is not taken.** The place of a statement would hold two more sums of daily balances (8 bytes each): the cycle as if grace had held, and the cycle as if it had ended at the due day; and the correction would name the amount and the two days of the payment. Then the interest follows from the table and the issuer names none. A prototype (`exact.py` beside this page) gave the interest of the same account without the mistake in 298 of 298 cycles, 178 of which were wrong before. It is exact while the balance never falls below 0 and the payment entered before the next cut. It costs 16 bytes (8 are free at 56 to 63; the others need `months_cost` and `payment_36` to move to the text), two additions for each account and day, and a record that carries days again, which nothing can check. The working ruling gives the running cycle's interest up; I followed it. It is fork 1.

**4. Where my reading differs from the rulings page or the draft:**

- The rulings page speaks of "a ceiling on waivers and corrections by two run settings". The draft and `ALLOCATION.md` give the two settings to the *amounts* of the late fee. I followed these two. Nothing limits how often an issuer waives.
- The draft stores no estimate (its C3). The rulings page and my prompt put the notices into the place. I followed them: a wrong figure is then found by every comparison of tables.
- The draft's 2,442 after a waiver of 27 February is 2,436 (J8 has the days).
- The draft says that the notice of (b)(12)(ii), "never repays", cannot arise. It can, for huge balances: `MAX_AMOUNT` cuts the minimum. That begins at about 1.06 thousand million cents at 100%, 3.3 at 24%.
- The saving at 36 months can be negative at a rate of 0, by the rounding of 36 payments. It is shown as 0 (HR-M20).

**5. One judgement with disputes, and two differences.** `cc/v11-text` (looked at again at `3052370d`) has "the kept book", the same walk over the cut statements with the same cap and the same rule for a repeat. It differs in two points: it counts all payments of a cycle, those after the due day too, where I count what the due test found; and it gives grace back where I do not. Design §7.6 states both. Whoever joins the two areas has to choose for each source of a wrong amount. For a wrongly charged *fee* the first difference is money: in J13 a missing cent that came a day late would take 3,000 back.

## What was run

Python 3 in the worktree on 30 December, no lock. The laptop was last suspended until 15:12:46 (`journalctl -k`), before the first of these runs. Commands in `gym/card-year/third-model/statement/`.

| Command | Result |
|---|---|
| `statement_check.py examples` | both models equal the stated values on 68 of 68 examples, 4,191 values each. For most examples model A wrote the tables, so its own agreement says little there (see *Not verified*) |
| `statement_check.py raised` | 3,274 numbers of the results raised by one, one at a time: 0 not noticed |
| `statement_check.py compare 320 1000` | 400 streams (320 mixed, 80 regular), 0 differences, 0 violated invariants; 129,430 records, 44,246 barriers, 2,160 single restarts, 82,188 restarts in a row; 360 streams at this version, 40 at version 8; 720 pairs of version 8 and this version agree when the fee credits are left out; 413 corrections, 190 waivers, 18 fees that hold in part, 91 interest amounts cut by the bound; 1,600 settings of fees and ceilings start or are refused alike |
| `statement_check.py misreadings 96` (in two halves) | 70 of 70 planted misreadings show on a stream and break at least one example. 11 pass every invariant. Ten are rare: they show on one to three of the 120 streams |
| `statement_check.py planted` | 20 of 20 planted images give the invariant wanted, or none where none is expected |
| `statement_check.py world 300` | 243 accounts at rate 0 with one or two payments entered late and corrected end to the cent as the same accounts without the mistake (311 wrong fees, 43 corrections that took later fees along); 57 left out, because the range ended first or the payment came after the cut |
| `statement_check.py vectors` | 110 vectors, 30,039 records, 0 differences, both models |
| `statement_world.py` | without waivers and held-up payments the set `interest` has the records of version 8, 14,886. The set `statement`: 14,954 records, 29 waivers, 47 corrections, 59 payments held up; every situation of its floor occurs, four of them once; W24 holds; the busiest account has 275 requests of 512; sha256 `84459057e0c3b4b475b49c19661966fffc45bf6d447a3b25ad795e028a683e89` |
| `statement_world.py attacks` | kinds 73 to 85, up to four targets each: 73 and 74 change no table; 79 to 84 dead-letter the record each time; W24 breaks for the kinds that world §17.5 names and for no other. Run as two processes, the second for 81 to 85. The other entries of the column "Breaks" (W3 to W12) were read off the edits and not run |
| `statement_prose.py` | 60 equations, 68 examples, 19 sentences that state an example, the drawn page of J1, the table of wrong programs, 20 planted images, 70 mutant rows and the settings of the world agree with code and runs; 283 numbers raised by one: 0 not noticed |
| `exact.py 40` (beside this page) | the prototype of fork 1: 298 of 298 cycles right |

Scripts beside this page: `lines_check.py` (3,196 lines, 226 new; ids unique, every cited id exists, every new id cited by a design document, one "shall" each, all `[ ]`; no marker of an old line changed, 42 old lines bounded; no network named in a specs file) and `sections_check.py` (142 section references in the added text, none to a missing section).

**Rust: not run.** Two tests read a document that I changed:

- `tests/proof-errors.rs:164` reads the table under "The suite must be able to fail" in `proof-design.md`. That section is byte for byte the base's.
- `tests/proof-core/versions.rs:606` reads the lines of `world-specs.md` with "scale `release`" and wants an ignored test for each. There are two, as on the base.

No `.rs`, `.toml`, `README.md` or `BREAKS.md` differs from the base. The inspector should run the two programs all the same.

## The conditions of the task

| Condition | Where |
|---|---|
| The page against 1026.7(b), paragraph by paragraph | design §3.1, §9; `PAGE`-083 to -108 |
| The three notices, to the cent and the month | design §8; `PAGE`-063 to -073; J52 to J55; twenty-two accounts worked in exact fractions before any model |
| A correction is one judgement of the later fees | design §7; J11 to J24, J30, J35, J62 to J65 |
| Interest given back is bounded | design §6.4; J8, J9, J40, J57, J66 |
| Ceiling, odd records, restarts, missing TICKs | J58 to J60; J18, J10; J45 to J47, J68 |
| Pairs with versions 2 to 5, 7 and 8 | design §13, with an example for each |
| No fee credit, no difference | `PAGE`-003 and -077; proof §19.3 |
| `slot_count` grows, no change in mid-year | J61; design §1, §4; engine §13.4 |
| Needs of areas not under this one | design §13 |

## Claims to check

1. **The order in a pass** (design §6.1): places in ascending order, in each the correction before the waiver, at the start of the first pass after the record; a credit of that pass is in the balance of that very day.
2. **What a test asks for** (§7.2): what a correction found wrong is wrong from the start; what a waiver or an interest credit gave back counts from its day. J25, J37, J42 and J49 fail under the other reading.
3. **A repeat goes by the fees that hold**, six statements back (J62 to J64). A waived fee counts (comment 52(b)(1)(ii)-1.i), a corrected one does not.
4. **The bound of interest** (§6.4) is the least over every later statement, not the range of the place alone (J57, J66).
5. **The checker's judgement** for VM1 and the two models' are three pieces of code by one author.
6. **`PAGE`-107**: no text claims that 1026.7(b) is met.
7. **Eleven wrong programs satisfy every invariant** (design §11).
8. **Bounded lines.** Forty-two old lines are bounded to versions below `R_STATEMENT`, and new lines say the same with the fee credits in them. An old line that I should have bounded and did not is the likeliest fault.

## Changed against the source, and why

- The draft had questions and two cases of its own numbering; the examples are J1 to J68, 58 of them streams (letter J, since F names the late-fee cases of version 3 in the rules and the proof). J62 to J68 were added because a planted misreading passed all the others.
- The place holds the estimates, the interest that was asked for, `counted`, and three days. The draft left the layout open.
- `counted` is what the due test found. Without it a second judgement would have to guess which payments were in time.
- The decision page has no questions and no draft marks. Engine, world and proof text is new.

**What the outside sources changed.** Read as XML from the eCFR (issue of 2026-12-22): 1026.5, .7, .8, .10, .52, Appendices G and M1 and M2, and Supplement I, in the parts that the design cites. The samples G-18(A) to (D) are pictures and were not read. 1026.9 and 1026.13 were fetched and **not read**. New against the source text: comment 7(b)(6)-5 lets the totals of the year keep a fee that was given back; comment 52(b)(1)(ii)-1.i counts a waived fee towards a repeat. No rule of a card network was needed.

## Numbers taken

Rules version 22 (named in `statement-design.md` §1 alone; everywhere else `R_STATEMENT`); record kind 22; one slot kind, PAGE; run settings `LATE_FEE_FIRST_MAX` and `LATE_FEE_REPEAT_MAX`. `RULES-PAGE` 001 to 129; `ENGINE-OPS` 097 to 102, `ENGINE-TICK` 053 to 056, `ENGINE-SETTLE` 098 to 100, `ENGINE-RUN` 240 to 245; `WORLD` 604 to 640; `PROOF` 1427 to 1467. World property W24, draw concerns 19 to 22, mutation kinds 73 to 85. VM1 to VM10, HR-M10 to HR-M23. The numbers of the leaves are the next free ones on my base and will collide with the texts of 9 to 21. No response code, no flag bit, no byte of an existing slot. Nothing in `BREAKS.md`.

## Forks taken, for Julian

Each is the reading that is cheaper to reverse, and my recommendation unless it says otherwise.

1. **The interest of a correction is an amount that the issuer names, within a bound.** Case J1: a cardholder paid 1,000.00 on time, the bank entered it two days late. The bank gives back the fee of 25.00 and the 24.42 of interest billed by then. Another 7.33 arises in the cycle that is running, and stays. *Other option:* the exact rule above, 0 left, 16 bytes and a record that carries dates. *Rests on:* 1026.10(c), "the charges imposed", which may well cover the 7.33. Reversing later means two sums per cycle and another record layout; no earlier byte moves. **A specialist should look at this one first.**
2. **Grace is not judged again.** Case J39: because of the wrong fee the cardholder did not pay "everything" and lost the interest-free period; the correction comes after that day, and 8.88 stay. *Other option:* give grace back too, as the disputes text does. It needs the same sums as fork 1.
3. **A waiver is a favour, a correction an admission.** A waived missed payment still counts as missed and makes a later fee a repeat (J62: 41.00 instead of 30.00). The regulation allows it and does not ask for it. The kinder rule changes one line and four examples.
4. **Interest on a waived fee stays** (J49: 49 cents). Nothing asks for it back. A bank that wants to can correct instead.
5. **Payments after the due day do not count when a later statement is judged again** (J13: one cent short, 30.00 stay). Disputes decide otherwise. One rule for both would be easier to explain; the regulation says nothing.
6. **The past-due mark on a statement already sent stays**, and no rule reads it for a corrected statement. The next page says that the payment was in time.
7. **The estimate is by the bank's own minimum formula, starting afresh**, not from the printed minimum, which can hold a late fee. Appendix M1 asks for the formula. Case J1: 30 months at the minimum for 549.42.
8. **The totals of the year keep a fee that was given back** (comment 7(b)(6)-5 allows both). Lowering them changes text only.
9. **Shares of waivers and late entries in the generator are invented** (world §17.1). Nothing depends on them.

## Shared-file changes to revisit

- `card-year-design.md`: the table of slots (§4), the row "Statement" (§5), the paragraph on area 6 (§6), two registry rows (§8.2).
- `decisions/regulation-z-gaps.md`: gaps 5 and 7, and when it is reopened.
- `rules/rules-design.md`: header, scope, §1, §2.1, §2.3, §3.2, §4.1, §6.4 to §6.6, §7, §10, HR-18, 19, 24, 33, 34, §13 (two rows), §14.
- `rules/rules-specs.md`: header and 14 lines. `rules/interest-specs.md`: 16 lines, two entries under *Words*.
- `engine/engine-design.md` §13 and a last section of `engine/engine-specs.md` are new. `world/world-design.md` §17 and a last section of `world/world-specs.md` are new. `proof/proof-design.md` §19 is new; `proof/proof-specs.md`: 12 lines bounded, a new section.
- **When versions 9 to 21 come under this text:** `R_STATEMENT` must stand on the version before it, not on 8 (design §1; `PAGE`-001, -003, -022, -026, -029; W24; the set `statement`). The formula of `slot_count` gains their terms, and PAGE goes behind their slots. Every later line that names a payment, a credit or a minimum has to be read against §7 and §13.
- `mid-year-rule-design.md` and `approval-parts-*` were not changed.

## For the builders

Rust tests that will need a change (found by a search, so perhaps not all):

- `oracle/src/state_tests.rs:837` says that the plan of a table does not depend on the rules version. At this version it does. So do the readers of `slot_count`: `src/wire/plan.rs`, `tests/proof-core/inputs.rs:66`, `tests/proof-compare.rs:387`, `src/proof/compare.rs:341`.
- Unknown kinds: `src/world/mutate/tests/payments.rs:216`, `src/world/mutate/tests.rs:521` (`unknown_kind` offers 23 here), `oracle/tests/payments.rs:234`.
- Parameter texts and manifests with two more lines: `tests/world-params/fees.rs`, `tests/world-gen/fees.rs`, `tests/run-start.rs:1037`, `tests/proof-core/manifests.rs`.
- `report statements` prints pages: `tests/proof-core/inputs.rs:139` to `:148` count entries by the word "statement".
- The late fee and its invariants: `tests/settle/fees.rs`, `oracle/tests/late_fee.rs`, `src/proof/check/tests/payments.rs`. They stay for lower versions.

## Not verified

- No Rust was written, and no line was tested against a program.
- **Not every example was worked by hand before the models ran**, as the brief asks. Worked first, in `NOTES.md`: the 22 accounts of J52, the edges of J55, twelve cases of corrections and waivers, and J68; the draft's N1 to N6 and L6 to L8 were worked in the draft. The tables of the other examples were printed by model A and hold because model B, written another way, gives the same and because the arithmetic in the sentences was written and checked against them afterwards. An inspector who works some of J17 to J51 and J62 to J67 by hand adds evidence that I do not have.
- Both models, the judge, the examples and the checks come from one author.
- The exact rule of fork 1 is a prototype on random accounts at one kind of mistake, with no worked example and no text.
- The floors of the hostile sets (proof §19) and all run times were not computed; the digest of the set `statement` comes from the Python generator alone. Four of its floor situations occur once only.
- `J18-aimed`: what the survivors hold was read off model A. No kill was made.
- The mutants of proof §19.7 are the misreadings of the Python model. Whether each can be made in one place in Rust is for the lane that builds it.
- No two estimates with a second rate, no joint example with disputes: those texts are not under this one.
- Prose that `statement_prose.py` does not read was checked by reading only.
- The wording of the page was compared with the text of 1026.7(b)(12), not with a printed sample.

## The changed lines, before and after

No marker changed and no line was lost.

| Line | Mark | Before -> after |
|---|---|---|
| PROOF-010 | x | "When `card-year" -> "Where the rules version of the manifest is below `R_STATEMENT`, when `card-year" |
| PROOF-579 |  | "2 or higher, `card-year" -> "2 or higher and below `R_STATEMENT`, `card-year" |
| PROOF-580 |  | "2 or higher, `card-year" -> "2 or higher and below `R_STATEMENT`, `card-year" |
| PROOF-1052 |  | "3 or higher, `card-year" -> "3 or higher and below `R_STATEMENT`, `card-year" |
| PROOF-1053 |  | "3 or higher, `card-year" -> "3 or higher and below `R_STATEMENT`, `card-year" |
| PROOF-1170 |  | "3 or higher, `card-year" -> "3 or higher and below `R_STATEMENT`, `card-year" |
| PROOF-1196 |  | "4 or higher, `card-year" -> "4 or higher and below `R_STATEMENT`, `card-year" |
| PROOF-1242 |  | "5 or higher, `card-year" -> "5 or higher and below `R_STATEMENT`, `card-year" |
| PROOF-1377 |  | "8 or higher, `card-year" -> "8 or higher and below `R_STATEMENT`, `card-year" |
| PROOF-1378 |  | "8 or higher, `card-year" -> "8 or higher and below `R_STATEMENT`, `card-year" |
| PROOF-1379 |  | "8 or higher, `card-year" -> "8 or higher and below `R_STATEMENT`, `card-year" |
| PROOF-1398 |  | "8 or higher, the" -> "8 or higher and below `R_STATEMENT`, the" |
| RULES-INTEREST-012 |  | "8 or higher, when" -> "8 or higher and below `R_STATEMENT`, when" |
| RULES-INTEREST-019 |  | "8 or higher, when" -> "8 or higher and below `R_STATEMENT`, when" |
| RULES-INTEREST-032 |  | "8 or higher, when" -> "8 or higher and below `R_STATEMENT`, when" |
| RULES-INTEREST-035 |  | "8 or higher, when" -> "8 or higher and below `R_STATEMENT`, when" |
| RULES-INTEREST-039 |  | "8 or higher, when" -> "8 or higher and below `R_STATEMENT`, when" |
| RULES-INTEREST-040 |  | "8 or higher, when" -> "8 or higher and below `R_STATEMENT`, when" |
| RULES-INTEREST-054 |  | "8 or higher, when" -> "8 or higher and below `R_STATEMENT`, when" |
| RULES-INTEREST-055 |  | "8 or higher, when" -> "8 or higher and below `R_STATEMENT`, when" |
| RULES-INTEREST-063 |  | "8 or higher, when" -> "8 or higher and below `R_STATEMENT`, when" |
| RULES-INTEREST-066 |  | "8 or higher, when" -> "8 or higher and below `R_STATEMENT`, when" |
| RULES-INTEREST-067 |  | "8 or higher, when" -> "8 or higher and below `R_STATEMENT`, when" |
| RULES-INTEREST-069 |  | "8 or higher, when" -> "8 or higher and below `R_STATEMENT`, when" |
| RULES-INTEREST-070 |  | "8 or higher, when" -> "8 or higher and below `R_STATEMENT`, when" |
| RULES-INTEREST-072 |  | "8 or higher, when" -> "8 or higher and below `R_STATEMENT`, when" |
| RULES-INTEREST-075 |  | "8 or higher, when" -> "8 or higher and below `R_STATEMENT`, when" |
| RULES-INTEREST-077 |  | "8 or higher, when" -> "8 or higher and below `R_STATEMENT`, when" |
| RULES-WIRE-007 | x | "If `1" -> "Where the run parameter `R` is below `R_STATEMENT`, if `1" |
| RULES-WIRE-124 | x | "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, then" -> "8 and `R_STATEMENT`, then" |
| RULES-WIRE-013 |  | "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8), in" -> "8 or `R_STATEMENT`), in" |
| RULES-WIRE-030 | x | "The card" -> "Where the run parameter `R` is below `R_STATEMENT`, the card" |
| RULES-SETTLE-069 | x | "3 or higher, when" -> "3 or higher and below `R_STATEMENT`, when" |
| RULES-SETTLE-070 | x | "3 or higher, when" -> "3 or higher and below `R_STATEMENT`, when" |
| RULES-SETTLE-071 | x | "3 or higher, when" -> "3 or higher and below `R_STATEMENT`, when" |
| RULES-SETTLE-072 | x | "3 or higher, when" -> "3 or higher and below `R_STATEMENT`, when" |
| RULES-SETTLE-073 | x | "3 or higher, when" -> "3 or higher and below `R_STATEMENT`, when" |
| RULES-STMT-045 | x | "2 or higher, when" -> "2 or higher and below `R_STATEMENT`, when" |
| RULES-STMT-046 | x | "2 or higher, when" -> "2 or higher and below `R_STATEMENT`, when" |
| RULES-INV-004 |  | "When a" -> "Where the run parameter `R` is below `R_STATEMENT`, when a" |
| RULES-INV-036 |  | "3 or higher, when" -> "3 or higher and below `R_STATEMENT`, when" |
| RULES-INV-037 |  | "3 or higher, when" -> "3 or higher and below `R_STATEMENT`, when" |
