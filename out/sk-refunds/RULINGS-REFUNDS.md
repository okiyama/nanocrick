# Merchant refunds: what is settled so far

Ruled by Julian (28 December 2026, `out/rulings/RULINGS-LIST.md` L5 and 2.6): merchant refunds are an area of their own, after interest and before disputes. On 30 December he asked for every future area that is not blocked to be designed, on the coordinator's recommendations, each call recorded for a later review with a specialist (`out/DECISIONS-FOR-REVIEW.md`).

The decision draft is `docs/intent/gym/card-year/decisions/refunds.md` on `cc/sk-refunds` at `59498dc7`; its report is `REPORT.md` beside this page.

## Working (coordinator's readings, 30 December; Julian has not seen them)

- The ten questions of the draft's section 6 are taken as the draft recommends, all "yes" (table in `REPORT.md`). **Questions 5 and 6 decide fees and rest on no source that was read**: a refund is no payment, and the minimum stays due unless less than it is left; only a refund of a purchase already on the statement lowers what that statement asks for and helps grace. They go to the head of the review list. Question 2 (cleared only, no refund authorization) departs from the manual's rule 2.13.1 for the United States; the manual seems to disagree with itself there (a table in 3.14.1), which a specialist should settle.
- Numbers: merchant refunds are **rules version 9**; disputes move to **10**. Record kind **11** is the refund's (6 limit, 7 advice, 8 reversal, 9 and 10 disputes); tokens, whose draft had 11 pencilled in, take the next free kind when they land. No response code, no `legs` bit, no STATEMENT byte or `flags` bit.
- **APPROVAL byte 51** is the refund area's (the cycle of the first posting). Version 7 leaves it free; the provisional disputes text wanted it for nearly the same meaning and is reworked against this.
- `slot_count` changes with this version, so no run changes into it in mid-year.
- The rules text is not started: it stands on the texts of versions 7 and 8 (interest), which are not written. The draft is given one fresh reading meanwhile.
