# Inspection A of rules version 3 (late fee): `cc/m-a6` at `7b18cc4`

Inspected: the delta against `cc/card-year` in `rules-design.md` and `rules-specs.md`, read cold. Scripts: `m-a6-A-work/`.

## Counts

- Lines: 53 new (WIRE 7, SETTLE 22, STMT 21, INV 3), 14 reworded, 43 only widened. 404 ids, none twice, none removed.
- **Blocking: 0.** Non-blocking: 12, of which NB-1 to NB-3 should be fixed before tests are written. Forks: 2.
- Arithmetic: a model written from the design text alone agrees with every number of §10.3 it was compared with (70 groups) and with all 218 field values of SETTLE-077 to 090 and STMT-065 to 074, 076, 077, and the four totals of STMT-075. One general sentence of §10.3 is false (NB-2).
- Wrong implementations: 6 of 8 tried pass every one of the 27 worked-example lines (NB-1).

## BLOCKING

None. I looked for an input on which two readers of the rule text get a different cent, date, flag or byte and found none: amount, cap, look-back range, order, posting, minimum payment and reset are each stated once as a rule and agree between design and lines.

## NON-BLOCKING

**NB-1. Six wrong implementations pass all worked-example lines (check 6).** The rule lines forbid each of them, but a team that tests SETTLE-069 to 076 and STMT-057 to 064 with the examples at hand will not notice. Reproduce: `specs_check.py <specs> <name>`; the telling inputs are in `mutants.py`. Smallest fix: one worked example, with its line, per row. Fees are listed S0, S1, …

| Wrong implementation (name) | Input that tells | Text | Wrong |
|---|---|---|---|
| Repeat decided from `PAST_DUE` marks, not `late_fee` (`flags`) | F0 with `LATE_FEE_FIRST = 0`, repeat 4,100 | 0, 0, 0 | 0, 0, 4,100 |
| Only a fee equal to the first amount makes a repeat (`firstonly`) | F2, one statement further: S8 | 4,100 | 3,000 |
| A capped fee does not count as an earlier fee (`uncapped`). In F4, F5, F6 and F9 the second fee is capped below both amounts, so they cannot show which applied | F4 with `DAYS = 91`, plus a purchase of 600,000 on 3 Feb and a payment of 5,000 on 20 Feb; fee at 25 Mar | 4,100 | 3,000 |
| Look-back without `max(0, …)` reads the statements of the account before (`underflow`). Every example uses account 0, and account 1 is never opened | `C = 3`; account 0 as F0; account 1 the same purchase, paid 10,000 on 20 Jan; its S2 | 3,000 | 4,100 |
| `cycle_late_fee` reset at the end of the step, not at the close (`noreset`). No example closes two cycles in one step | F0 without TICKs between 24 Jan 23:00 and 2 Mar 00:00: S1, S2 | 3,000, 0 | 3,000, 3,000 |
| All due tests of a step before all its closes (`tests_first`) | see B, second item | no fee | 3,000 |

Three more, by reading or partly run:
- Year to date by the year of `due_day`: F11 has cycle day 1, where both days fall in one year. With cycle day 28 from 1 Oct 2028 the text gives 0, 3,000, 7,100, 4,100 and the wrong rule 0, 3,000, 4,100, 8,200. By `cut_day` the F11 totals are right too; the two differ only when a December statement is cut in January.
- `LATE_FEE_REPEAT = 0` with a first amount above 0 has no example. §6.6 decides it (that cycle does not count), and no line says so directly.
- INV-036 and INV-037 recompute the fee and would catch the first five rows, but only on a stream that contains the input. The checker needs its own planted tables: a repeat after a capped fee, and a fee with `PAST_DUE` 0.

**NB-2. §10.3, a sentence that is false.** "`open_to_buy` after a step is 1,000,000 − `posted_balance` in every case." After the TICKs at 10:00 to 15:00 on the first day the request is held and not posted: in F0 `open_to_buy` is 400,000 and the sentence gives 1,000,000. A case built from it fails a correct program. Fix: "after every step from 16:00 on the first day on".

**NB-3. Values of the design without a requirement line (check 1).** §14 says the state after the example of §10 "is specified in `SETTLE` and `STMT`". For §10.3 these have none:
- the whole table "The end of each run", except F4 (SETTLE-082);
- S0 of every case; F2 S1 to S6 and S8; F3 S7; F7 S1; F10 S1 in both ranges; F11 S1 and S2 but for fee and total;
- the second fee of F5 (2,500; 5,500), the run of F7 without a payment, the F9 payment stamped 00:00:00.

F2 S8 matters most: it is the only number of §10.3 that catches `firstonly`. Fix: add the lines, or let §14 say which numbers are illustration.

**NB-4. §1 claims more than the source.** A missed minimum "costs the account a late fee, within the limits that 12 CFR 1026.52(b) sets". The printed limit is $8; the defaults are $30 and $41, and the parameters go up to $655.35. §13 says rightly that no opened text states the amounts in force. Fix: "with the cap and the one-fee rule of 12 CFR 1026.52(b)(2); the amounts are the card year's own".

**NB-5. §15, "What makes a fee a repeat": "The regulation asks whether a fee was imposed."** Comment 52(b)(1)(ii)-1.i asks that for the start and ends the span otherwise: "until that type of violation has not occurred for a period of six consecutive complete billing cycles". The two differ here only when the repeat amount is 0. The rule stays within the limit; the reason given is incomplete, and the row "After a repeat fee" quotes it correctly.

**NB-6. §6.6, "one of the two ways comment 7(b)(6)-3.i names".** The comment names three: cycles beginning January to December, "alternatively" the exact calendar year, and cycles beginning December to November. The last is the one used, and it is used correctly.

**NB-7. §6.6, "No other field changes on its behalf"** stands two paragraphs before "`open_to_buy` … is lower by it". Fix: "No other field of LEDGER".

**NB-8. V2 in the §7 table** reads "… `C` − `cycle_payments` + `cycle_late_fee`", which parses as `C` minus the payments. INV-002 is clear. Fix: put the condition on `c` last.

**NB-9. SETTLE-072 repeats the cap** already in SETTLE-069 and 070 and adds only "also when part of it has been credited". Its test is SETTLE-084. Fix: merge, or keep it as the partial-payment case only.

**NB-10. Status marks.** All 57 changed lines went from `[x]` to `[ ]`, under the added rule that a line is `[x]` only when it holds at every version it names. The file therefore no longer shows that 43 of them are built and tested at version 2.

**NB-11. Room for interest (F)** has a double booking, a field that is too narrow, and no room for other fees. See F.

**NB-12. Joins with documents outside the delta**, for the sibling authors:
- WORLD-278 refuses payment lines in any manifest whose `rules_version` is not 2, so every version 3 manifest; WORLD-243 and WORLD-305 refuse version 3.
- ENGINE-TICK-018 names the writable bytes at `R` = 2 only; `RunConstants::new` and PROOF-597 refuse 3; the oracle's `Params` has no fee fields.
- The parent's §5 row "Statement" still says "no interest and no fees".

## FORKS

1. **A run with `R = 3` that is given no fee amounts.** (a) It runs with 3,000 and 4,100: WIRE-143, "The default run parameters of a run with `R = 3` shall be …". (b) It is refused: §2.1, "The manifest of a version 3 stream states both", as WIRE-116 does for `RUN_TAG`. Input: a version 3 manifest without the two lines. The oracle always receives both.
2. **A version 1 or 2 manifest that contains a fee line.** (a) It runs and the values are ignored: WIRE-144, "whatever values it is handed for them", and §2.1, "refuses no run because of them". (b) The reader refuses the text: §2.1, such a manifest says "nothing about fees", and WORLD-278 treats payment lines so. Input: a version 2 manifest with `late_fee_first = 3000`.

## A. Arithmetic

`model.py` (rules), `design_check.py` (tables of §10.3 transcribed by hand), `specs_check.py` (parses the lines and also checks opening stamp, first TICK and approval slot). All fees, caps, minimum payments, balances, dates, totals and end-of-run values agree. STMT-060 checked by hand: all eleven values right. No step left a choice.

## B. Order of steps

The order is total: §6.1 step 3 and SETTLE-009 state it alike, and SETTLE-071 and STMT-061 agree. Inputs on which another order gives other cents:
- **Payment in the TICK that closes the due day** (F8, F13): credited first, so no fee. Tests before credits would charge 3,000 in F13. Covered.
- **A cycle day before the due day in one step.** S0 cut late on 15 Jan (due 24 Feb), then no TICK between 31 Jan and 26 Feb. By day: 1 Feb closes S1, so S0 is never tested, no fee, balance 600,000. All tests first: fee 3,000, balance 603,000. SETTLE-009 and STMT-049 decide it; no example shows it.
- **Due day equal to a closing day:** impossible for any cycle day; §6.5 says so and still fixes the order.
- **Two due days of one account in one TICK:** impossible. A statement cut by the step is due at least 21 days after it. The text does not say this in so many words.
- **Fee in the last cycle:** stays in `cycle_late_fee` (STMT-062); V2, V4 and V25 include it.
- **A statement slot overwritten by a newer one:** cannot happen; each cycle has its own slot and is written once.

## C. Bounds

`bounds.py`: `C` is at most 122, closes of one account at most 121, so "at most 121 statements" and the bound `C × 65,535` hold. `late_fee` and `cycle_late_fee` never exceed 65,535 (`u16`). `minimum_due` is capped at 99,999,999 (`u32`). A year's total is at most 786,420. From a due day to the next cycle day there are at least 5 days, for every cycle day and for cuts up to 39 days late.

## D. Versions 1 and 2

I compared all 57 changed lines word by word. None changes meaning at version 1 or 2. INV-002, 003, 004 and 030 take the fee as 0 without reading it; INV-013 names bytes 58 to 59 and 42 to 43 at `R` 1 or 2 and still all of 28 to 63 and 41 to 63 at `R` 1; STMT-038, 039 and 051 stay at version 2 alone, rightly. INV-038 states the "V13 alone" consequence for `R` 2 only; for `R` 1 it follows from INV-013.

## E. The law, from the files on disk

| Rule | Passage | Verdict |
|---|---|---|
| Higher amount in the same or next six cycles | 1026.52(b)(1)(ii)(B), text of 2024-05-01: "during the same billing cycle or one of the next six billing cycles" | says it; range right (comment 1.iii.A: March, then April to September) |
| In the 2026 issue only for other penalty fees and smaller issuers | comments 52(b)(1)(ii)-1.i and -4 | says it; §13 is exact |
| Cycle of a late payment | comment -1.i.A: "in which the payment may first be treated as late" | says it |
| Cap is the whole missed minimum, not the next | comment 52(b)(2)(i)-1.ii, "rather than the unpaid portion", and -1.iii | says it |
| One fee per missed minimum | 1026.52(b)(2)(ii), comment -1.i | says it, both cases of the next minimum included |
| Period and year-to-date totals; December to November | 1026.7(b)(6)(iii); comment 7(b)(6)-3.i.B | says it; see NB-6 |
| Payment dates may be left out | 1026.7(b)(3) | says it |
| 21 days; credit as of receipt; 5 p.m. | 1026.5(b)(2)(ii)(A), 1026.10(a), (b)(2)(ii) | says it |
| $8, $32, $43; $30, $41 to 13 May 2024; vacated 15 April 2025 | both texts, comment -2.i.J, the order | says it; the SHA-256 of the 2024 text matches |

House rules (amounts, no courtesy days, no waiver, UTC cut-off, minimum formula) are labelled so in §11. Overclaims: NB-4, NB-5, NB-6.

## F. Room for interest

Free: LEDGER 28..32, 40..48, 57, 60..64; STATEMENT 56..64 and flag bits 1 to 7. §4, §12, WIRE-104, WIRE-105 and INV-013 agree.
- **Double booking.** §4.1 holds bytes 40..48 of AUTH, APPROVAL *and LEDGER* "for a rule added to a running year"; §12 gives LEDGER 40..48 to interest and keeps the slack on AUTH and APPROVAL only. Both texts are older than the delta, which now builds a plan on one of them.
- **Too narrow.** §12 suggests a `u32` on LEDGER for "a balance on which interest is not yet due". A posted balance can reach about 6.5 × 10^12 cents, above 2^32.
- **Nothing left for other fees.** The `i64` for interest takes the last free bytes of STATEMENT, yet §12 says another kind of fee "takes bytes of its own". Only the missing room for 1026.7(b)(5) is admitted.

## Where I looked hardest, and what I did not check

Hardest: look-back range, order in catch-up steps, version 2 meaning of the widened lines, the two texts of 1026.52. Not checked: the slot bytes in hexadecimal, the published eCFR (only the files on disk), State law, code of either program, sibling documents beyond a search for version and fee mentions. The model covers accounts, holds, payments, statements and fees, not malformed records.
