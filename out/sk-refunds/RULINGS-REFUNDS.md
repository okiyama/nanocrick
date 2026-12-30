# Merchant refunds: what is settled so far

Ruled by Julian (28 December 2026, `out/rulings/RULINGS-LIST.md` L5 and 2.6): merchant refunds are an area of their own, after interest and before disputes. On 30 December he asked for every future area that is not blocked to be designed, on the coordinator's recommendations, each call recorded for a later review with a specialist (`out/DECISIONS-FOR-REVIEW.md`).

The decision draft is `docs/intent/gym/card-year/decisions/refunds.md` on `cc/sk-refunds` at `59498dc7`; its report is `REPORT.md` beside this page.

## Working (coordinator's readings, 30 December; Julian has not seen them)

- The ten questions of the draft's section 6 are taken as the draft recommends, all "yes" (table in `REPORT.md`). **Questions 5 and 6 decide fees and rest on no source that was read**: a refund is no payment, and the minimum stays due unless less than it is left; only a refund of a purchase already on the statement lowers what that statement asks for and helps grace. They go to the head of the review list. Question 2 (cleared only, no refund authorization) departs from the manual's rule 2.13.1 for the United States; the manual seems to disagree with itself there (a table in 3.14.1), which a specialist should settle.
- Numbers: merchant refunds are **rules version 9**; disputes move to **10**. Record kind **11** is the refund's (6 limit, 7 advice, 8 reversal, 9 and 10 disputes); tokens, whose draft had 11 pencilled in, take the next free kind when they land. No response code, no `legs` bit, no STATEMENT byte or `flags` bit.
- **APPROVAL byte 51** is the refund area's (the cycle of the first posting). Version 7 leaves it free; the provisional disputes text wanted it for nearly the same meaning and is reworked against this.
- `slot_count` changes with this version, so no run changes into it in mid-year.
- The rules text is not started: it stands on the texts of versions 7 and 8 (interest), which are not written. The draft is given one fresh reading meanwhile.

## After the fresh reading (`REVIEW.md`, 30 December): verdict accept with changes

The reviewer opened the regulation and the manual himself, worked ten cases by hand and disagreed in these places. The coordinator's readings after it (working; Julian has not seen them):

- **Question 6 is changed.** As drafted, a refund that fits no purchase counted as "new" and lowered nothing, so an account that owes nothing, or is in credit, could still be charged a late fee of 2,500 (cases W5 to W7 of the review), against the tree's own statement that a late fee never uses up a credit balance. Taken instead, as the reviewer proposes: (a) what a statement requires is never more than the account still owes; (b) only the part of a refund whose purchase was posted in the current cycle counts as new; everything else, a refund that names no purchase included, counts as old and lowers what the last statement asks for. Known consequence, stated in the draft: a merchant who leaves out the link lets a cardholder buy and return in one cycle and owe no minimum (case W8). The tie is broken for the cardholder, as in the disputes rulings D9 and D10. **For the specialist first:** no source was found for any old/new split in issuers' practice.
- **Question 5 stands**, now with one source: one large issuer's public help page says a refund does not count toward the minimum while a balance is carried. Only that one page was confirmed.
- **Question 1:** the record per refund stands. The number of places per account is a run parameter whose default follows from the world's refund rate and the length of the run, not a bare 64. A refund beyond the last place is rejected to the dead letters and **is not credited**; the draft says so among the outcomes and under what is given up (it departs from 12 CFR 1026.12(e)(2) for a stream no generator makes).
- **Question 4** is asked as four questions (larger than the purchase; purchase never posted; expired; declined), each "yes, credited and marked", with the real-world alternative named (the issuer holds or reviews the credit).
- **Question 9:** carrying a credit balance without paying it out departs from a rule (1026.11(a)), not only from practice; said so.
- **Question 2:** the manual does conflict with itself: rules 2.13.1 and 3.3.1 require an authorization for a refund in the United States, a table in 3.14.1 does not. Both are named; the card year clears only.
- **Numbers:** rules version and record kind are "the next free at landing" (expected: version 9, kind 11; the table of numbers keeps 9 and 10 for disputes, and tokens, pencilled at 11, take the next). The draft says that 11 was pencilled for tokens.
- **APPROVAL byte 51** is unused on the tree but held there for reversal and parts. Version 7 does not need it (the mark for two terms was not taken) and leaves it free. Whether refunds need this byte at all after the change to question 6 (which asks for the amount posted in the current cycle, not the cycle of the first posting) is for the draft's revision. The draft no longer offers the byte to disputes as the start of their 60 days: for a purchase cleared in parts that would start the clock too early for every later part.
- Into the draft from its report: no run changes into this version in mid-year (the slot table grows). Stated needs added: a refund and a dispute on one item must not be subtracted twice; a refund that arrives between two parts; the fee and past-due invariants on a stream with missing TICKs. 1026.13(a)(4) is read narrowly.

## After the revision (`cc/sk-refunds` at `c2b994eb`, 30 December)

- The draft now has 14 questions (table "Final questions" in `REPORT.md`, with old and new numbers). All are taken as recommended (working; Julian has not seen them). **For the specialist first: 9 and 10** (which refunds lower what the last statement asks for; whether a refund without a link counts for the cardholder), then the refund rate in 1, then 8 (a refund is no payment).
- The rule of question 9 needs, for a purchase cleared in parts over two cycles, the amount posted in the current cycle. The area takes APPROVAL byte 51 (cycle of the latest posting) **and APPROVAL `32..36`**. Versions 6 and 7 leave both free; their authors are told.
- A mark `AFTER_TEST` on the refund's slot (the refund came after the due test) lets the late fee be checked at every barrier, also behind missing TICKs. By reasoning; no model yet.
- Places per account: from an invented rate of 33 refunds for 1,000 purchases, 66 for the set `year`. The one outside figure found (15.8% of retail sales returned in 2025, by value, retail only, read through a summarising tool) points higher. The rate is a parameter of the world.
- That "a statement never asks for more than the account owes" follows from the rule and is kept as a check; tried by the rule's author on 300,000 random small accounts, no model, no second reader.
- Nobody but the author has read the revised rule. The rules text, with two models and an inspection, is where it is tested; that waits on the texts of versions 7 and 8.
