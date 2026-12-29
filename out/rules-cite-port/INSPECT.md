MERGE

# Inspection of `cc/rules-cite-port` at `d28d80ba`

Read: `git diff cc/card-year...cc/rules-cite-port` (merge base `0a9ee75c`, which is the head of `cc/card-year`), the five documents around the changed lines, the code named below, rulings 3.1 and 3.2, and official texts. No build and no test was run by me.

## Blocking findings

None. Findings 1 and 2 are wrong or too-wide statements about the regulation. They do not block because the text they replace on the line claims more, but they are one-line repairs and best made before the merge.

## Other findings

**1. The sources table says 1026.7(b)(13) is met. It is not.**
`docs/intent/gym/card-year/rules/rules-design.md` §13 (line 708): "Statement contents, met: previous balance; closing date and new balance; place of the minimum payment | 12 CFR 1026.7(b)(1), (10), (13)".
(b)(13) is a format rule. It wants the due date on the front of the first page, and the due date, late fee, ending balance, minimum payment and the (b)(12) disclosures "grouped together". The card year has no (b)(12) disclosures (§6.4 says so), version 1 has no minimum payment, and `report statements` (`src/proof/report_cmd.rs`, `statements`) prints one line with the due date apart from the minimum. The row's grade is about the source; "met" is a new claim of this branch.
Smallest correction: take "place of the minimum payment" and "(13)" out of this row and add them to the row "met in part", as "the minimum payment, of version 2, without the grouping the clause asks for".

**2. "Every gap" is wider than the document.**
- `gym/card-year/README.md`, "Sources and house rules": "lists every gap and what is to be done about it".
- `docs/intent/gym/card-year/decisions/regulation-z-gaps.md`, "What it obliges": "states every gap that version 1 or 2 has".

The decision covers seven gaps in statements and payments. Regulation Z has more that the card year lacks: billing errors (1026.13, held for area 8), account-opening and change-in-terms disclosures (1026.6, 1026.9), and the grouping of finding 1.
Smallest correction: README "lists these gaps and what is to be done about each"; decision "states each of these gaps that version 1 or 2 has".

**3. An overtaken payment also breaks 1026.5(b)(2)(ii)(A)(2), and no text says so.**
`rules-design.md` §13 (line 714): "A minimum payment received within 21 days after delivery of the statement is not treated as late". The new preface of §13 promises that where the card year does less, "the row or the section it serves says so". In the decision's own example, 600,000 cents arrive on 12 January for a statement due on 24 January, and the account is marked past due: a sufficient payment inside the 21 days is treated as late. §6.5 names the past-due mark but ties it to 1026.10(a) alone.
Smallest correction: add to that row "Not kept for an overtaken payment (§6.5)". Optionally name the clause beside 1026.10(a) in row 1 of the decision's first table.

**4. The place of a purchase is not always required.**
`rules-design.md` §6.4: "*The seller's name and the place of each purchase*, (b)(2) with 12 CFR 1026.8(a)(1)(ii)"; the same in gap 7 of the decision. The clause lets the creditor omit the address for mail, Internet and telephone orders and for places that are not fixed. The name is always missing, so the gap stands.
Smallest correction: "the seller's name and, for most purchases made in person, the place".

**5. The address for billing errors has an alternative.**
`rules-design.md` §6.4: "*An address for notices of billing errors*, (b)(9)". The clause also allows it on the billing rights statement of 1026.9(a)(2). The card year has neither, so the gap stands.
Smallest correction: none needed; or add "on the statement or on the billing rights statement".

**6. A comment is cited in a form a reader cannot look up.**
`regulation-z-gaps.md` gap 5: "(comment 10(a)-2, 2.iv)". Correction: "(comment 10(a)-2.iv)".

**7. "Read here" has no referent for a cold reader.**
`card-year-design.md` §8.2: "No official text read here that was published since the vacatur says which amounts are in force", and the same phrase in gap 6. Correction: "None of the sources in §8.1 published since the vacatur says ..." (in the decision: "none of the registry's sources").

**8. The reason in the §10 row does not fit all it covers.**
`card-year-design.md` §10, "Where the card year does less than Regulation Z": "a repair would change outcomes or take bytes that interest needs". For the statement omissions of gap 7 the decision gives another reason: none moves money, and adding everything is an area of its own. Correction: append "or be an area of its own".

## The five checks

**1. Late fee, version 3, present behaviour: passes.** Every mention of version 3 or the late fee in the five files is of something planned; the decision says "which is not built" at the start and "not built" in each row that needs it. Checked against code:

| Statement | Code |
|---|---|
| a lower payment number has no effect | `ops/network.rs`, `take_in` |
| the window's payments are credited at the step, whatever the account's state | `settle/settlement.rs`, `credit_payments` |
| the mark tests `cycle_payments` against `minimum_due` on the due day | `settle/settlement.rs`, `test_due_day` |
| the statement has payments only as one sum, and a minimum and mark at version 2 only | `proof/report_cmd.rs`, `statements` |
| a statement has a text form, to which version 3 could add the fee | the same function |

**2. The decision against ruling 3.1: passes.** All seven answers and their versions agree with the bold answers.

| # | Ruling | Decision |
|---|---|---|
| 1 | yes, 5 bits in `32..38`, folded into version 3, more than five still lost | the same, "not built" |
| 2 | not now; say that `year` reaches it | the same |
| 3 | yes, the higher parameter, with version 3 | the same, "not built" |
| 4 | a place that keeps UTC | the same, version 2, no outcome changes |
| 5 | position is receipt, no reversal | the same; for the fee, with version 3 |
| 6 | $30 and $41, an inference | the same, "not built" |
| 7 | leave off, list each | the same, versions 1 and 2 |

Two obligations go beyond the words of the ruling: a pinned hostile stream that shows the credit, and the date of each credit joining the omissions once a fee exists. Both follow from the answers; I do not count them as new decisions. The coordinator should know they are there.

**3. Requirement lines: passes.** No `*-specs.md` and no `.rs` file differs. The edited HR-26, HR-28, HR-30, §6.5, §12, §15 and §16 agree with `RULES-AUTH-049` to `054`, `SETTLE-060` to `066`, `WIRE-126` and engine design §3. Recomputed by hand:
- 65,535 x 99,999,999 is below 2^43, so bits 43 to 47 of the `u48` are free: five.
- Bit `k` from 0 to 4 names the five numbers below the highest one taken, so "at most five numbers" is the right bound.
- 19 bytes of LEDGER and 10 of STATEMENT are free at version 2.
- The 32-number map is ruled out as stated: AUTH `28..32` is `holds_window`, in the mask of `card.issuer`.
- The example of gap 1 gives 599,900 and a past-due mark.

**4. Citations: the text supports the sentences, except as in findings 1 and 3 to 5.** See below.

**5. Cold reading: passes, with findings 6 and 7.** No session, brief, rulings list or earlier wording is mentioned in the five documents. The decision has the parts of `decisions/intake-and-settlement.md`.

## Citations opened by me

From the eCFR versioner API, issue of 2026-12-22. SHA-256 equal to the registry for 1026.5, .7, .8, .10, .11, .14, .52, .53, .60 and Supplement I, and for 1026.52 and Supplement I as of 2024-05-01.

| Clause | Supports the sentence |
|---|---|
| 1026.5(b)(2)(i), (ii)(A)(1), (ii)(A)(2) | yes; see finding 3 |
| 1026.7(b)(1), (2), (3), (10), (11)(i)(A), (11)(i)(B) | yes |
| 1026.7(b)(9) | yes; see finding 5 |
| 1026.7(b)(12), (12)(v)(C) | yes, also that it does not depend on interest being charged |
| 1026.7(b)(13) | not as "met"; finding 1 |
| comment 7(b)(3)-3 | yes |
| 1026.8(a)(1)(ii) | yes; see finding 4 |
| 1026.10(a), (b)(2)(ii), (c), (d)(1); comments 10(a)-1, 10(a)-2.iv | yes |
| 1026.11(a)(1) to (3); comment 11(a)-1 | yes |
| 1026.52(b)(1)(i), (b)(1)(ii), (b)(3), and (b)(1)(ii) as of 2024-05-01 | yes: $8, $32, $43; before, $30 and $41 |
| comment 53-1; comment 2(a)(4)-3 | yes |

Also opened:
- Court documents 82, 128 and 150, SHA-256 equal to the registry: stay on 10 May 2024, "current safe harbor" of $30 and $41 in document 128, vacatur on 15 April 2025.
- Document 128 is of 6 December 2024 and denies the CFPB's motion.
- 89 FR 19128: effective date 14 May 2024, after the stay; it names $30 and $41 as the amounts before it.
- The CFPB page on the rule: says it was vacated on 15 April 2025.
- The W3C draft: dated 17 November 2026, as the registry says.
- The two EMVCo pages: they name 2.4 and 2.3.1.1. I did not confirm the date 9 July 2026.

I ran the author's `credit_days.py` on the files another lane left in `nanocrick-readme-truth/target/card-year/year`: 225 accounts, account 75 for 186.71 days from 19 April to 23 October 2028, 0 ledger mismatches. The script is the author's and I read it; the files were not regenerated.

## Not checked

- Mastercard rules, ISO and ISO 20022 pages: not tried. What HR-10 and HR-11 report, and the versions in those registry rows, are unverified.
- 89 FR 19128 beyond its effective date and its statement of the earlier amounts.
- Appendix M1 and the SHA-256 of 1026.2, .6, .9, .12, .13, .54, .55 and Appendix M1.
- Whether any official text since the vacatur states the amounts in force.
- Every relative link and anchor; the author's script claims them. The author's test run was not repeated.
- The five-bit design beyond the arithmetic above.
