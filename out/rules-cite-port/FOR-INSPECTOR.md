# For the inspector of `cc/rules-cite-port`

Read `git diff cc/card-year...cc/rules-cite-port` in `/home/julian/Projects/nanocrick-rules-cite`. Five files, documents only. Judge the end state, not the single commits: the first two carry a draft of the gaps document that the third replaces.

## What it is

The card year (`gym/card-year/`, design in `docs/intent/gym/card-year/`) computes a year of synthetic credit card accounts by written rules. `rules/rules-design.md` cites Regulation Z (12 CFR Part 1026) for some of them. The line has rules versions 1 (no payments) and 2 (payments). Version 3, a late fee, is a design on another branch and is not built.

## What was ported

Two commits, `b7313a4e` and `1fcc25b0`, from `origin/claude/rules-cite-fixes`. They correct places where the text claimed more than its source says, repair the source registry (`card-year-design.md` §8) and add `decisions/regulation-z-gaps.md`.

## What was edited out, and why

Those commits sit on the version 3 design and describe the late fee as existing. Every such sentence was taken out and stands verbatim, with its place, in `/home/julian/Projects/nanocrick-notes/out/rules-cite-port/V3-SENTENCES.md`. Section 4 of that file lists what the port says that version 3 will make untrue.

## What was decided

The gaps document was a draft with seven open questions. They are answered, and it is now a decision:

| # | Gap | Answer | Takes effect |
|---|---|---|---|
| 1 | a payment overtaken by a higher number is lost | credit it, five bits in LEDGER `32..38`; beyond five numbers still lost | version 3, not built |
| 2 | no refund of a credit balance | not now; stated, with the fact that the ordinary set `year` reaches six months | version 2, as it is |
| 3 | the possible late fee on the statement | name the higher amount in the text form | version 3, not built |
| 4 | where payments are received | at a place that keeps UTC (an invention) | version 2, no outcome changes |
| 5 | moment of receipt | position in the stream; no fee credited back | version 2, as it is |
| 6 | default late fees | $30 and $41 | version 3, not built |
| 7 | seller names, single payments, billing-error address, repayment warning | left off, each listed | versions 1 and 2, as they are |

The answers themselves are not under inspection. Whether the text states them correctly, completely and without contradiction is.

## What to check

1. No sentence in the five files speaks of version 3 or a late fee as existing. In `rules-design.md` the late fee may appear only as something planned.
2. Nothing changes behaviour: no requirement line, no field, no value, no digest. In particular HR-26, HR-28, HR-30 and rules §5.6, §6.5, §12 and §15 still agree with each other, with `rules-specs.md` (`AUTH-049` to `AUTH-053`, `SETTLE-063`) and with `engine-design.md` §3.
3. The arithmetic of gap 1: the sum stays below 2^43 in 48 bits; bit `k` names payment `payment_next − 2 − k`; "more than five numbers" is the right bound; a repeat of a credited payment has no effect; the reason the 32-number map is ruled out (`holds_window` on AUTH `28..32`).
4. The example of gap 1: 600,000 owed, minimum 6,000, then 599,900 owed and past due.
5. The free bytes: 19 on LEDGER and 10 on STATEMENT at version 2 (rules §4.4, §4.5).
6. The clauses, against the official text. `NOTES.md` lists which were opened and what was found; open some yourself (`https://www.ecfr.gov/api/versioner/v1/full/2026-12-22/title-12.xml?part=1026&section=1026.10`; for the comments `&appendix=Supplement%20I%20to%20Part%201026`).
7. The figures for `year` (225 accounts, account 75 for 186 days): `credit_days.py` in the notes folder.
8. `regulation-z-gaps.md` reads cold and has the form of `decisions/intake-and-settlement.md` and of the decision template in `docs/lid/workflow.md` (that file is on `main`).
9. The README paragraph "Sources and house rules" says no more than the rules do.

## Not verified by the author

The Mastercard and ISO sources (403 here), the EMVCo and W3C specifications behind their pages, and the five-bit design beyond reading. The tests that ran are at the end of `NOTES.md`; no test judges this prose.
