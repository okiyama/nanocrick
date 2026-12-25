# cite-regz: Regulation Z citations of the card year, rules versions 1 to 3

Read: `origin/cc/card-year` `71529fc` (versions 1 and 2) and `origin/cc/m-a6` `cea9fd6` (version 3): `card-year-design.md`, `rules-design.md`, `rules-specs.md`, and every other mention of Regulation Z under `gym/card-year` and `docs/intent/gym/card-year`.
Source: 12 CFR 1026 with Supplement I, eCFR issue of 2026-12-22, fetched again on 25 December 2026 from the eCFR's versioner API; 1026.52 also as of 2024-05-01.

Requirement lines cite no clause themselves. STMT-031 points to `rules-design.md` §6.4, so the design's citations were judged and tied to the lines that carry them. "§" below means `rules-design.md` unless another file is named. "From R" is the first rules version the row concerns.

**Counts, 42 rows:** SAYS IT 34, SAYS LESS 7, SAYS OTHERWISE 1, NOT FOUND 0, COULD NOT OPEN 0. No clause number is wrong.

## 1. Verdicts

| # | Requirement or place | Clause of 12 CFR 1026 | Verdict | From R | Reason |
|---|---|---|---|---|---|
| 1 | STMT-031; design §6.4, §13 | 5(b)(2)(ii)(A)(1), comment -1 | SAYS IT | 1 | Due day is at least `cut_day + 21`. The comment's own example (sent 4 April, due 25 April) is exactly 21 days. |
| 2 | STMT-031; §6.4, §13 | 7(b)(11)(i)(A), comment -6 | SAYS IT | 1 | One numeric day, 1 to 28, so it exists in every month. |
| 3 | STMT-032; §6.4 "23 to 26 days" | derived from the two above | SAYS IT | 1 | Recomputed for all cycle days and month lengths. |
| 4 | §13, §15 "Delivery day" | 5(b)(2)(ii), comment -1 | SAYS IT | 1 | A fixed sending lag is added to the 21 days, as §15 says. |
| 5 | §13, §15 statement cut regardless; STMT-011 | 5(b)(2)(i) | SAYS IT | 1 | Quotation is exact; the clause sets when a statement is needed, not when it is forbidden. |
| 6 | §13 monthly cycles, first cycle exempt | 2(a)(4), comment -3 | SAYS IT | 1 | Holds while a statement is cut within four days of its regular date; a stream with missing TICKs can exceed that. |
| 7 | STMT-016, 017; §6.4 previous balance | 7(b)(1) | SAYS IT | 1 | Balance at the start of the cycle. |
| 8 | STMT-020, 021; §6.4 closing date, new balance | 7(b)(10) | SAYS IT | 1 | The document itself states the exception for a late step. |
| 9 | §6.4 "The purchases it identifies ((b)(2))"; §13 row | 7(b)(2), 8(a)(1)(ii) | SAYS LESS | 1 | The clause needs amount, date, seller's name, and city with state or country. The table has a merchant number and no name or place. |
| 10 | §6.4 payments "as one sum ((b)(3))"; STMT-036, 043; §13 row | 7(b)(3), comment -3 | SAYS LESS | 2 | The clause wants each credit; the comment says a total is not required. The statement has only what is optional. §6.4 admits half of this, the §13 row does not. |
| 11 | §6.4 dates of credits may be left out (R = 2) | 7(b)(3) | SAYS IT | 2 | At R = 2 nothing is charged, so the exception applies. |
| 12 | §6.4 dates may still be left out (R = 3) | 7(b)(3) | SAYS LESS | 3 | The exception ends where a delay in crediting can cause a charge. At R = 3 a credit one step later across the due day costs a fee. Defining receipt as crediting does not remove the dependence. |
| 13 | §6.4, §13 minimum payment shown, amount not fixed | 7(b)(13) | SAYS IT | 2 | Placement only. Comment 53-1 is the better citation: it leaves the amount to the issuer. |
| 14 | §6.5, §13; SETTLE-060, 061 credit as of receipt | 10(a), comments -1, -2 | SAYS IT | 2 | Holds for a well-formed stream and for missing TICKs. It fails in the two cases of MISSING 1 and 2. |
| 15 | HR-26, §15 "Cut-off: later than the regulation asks"; §13 row; proof §13 R8 | 10(b)(2)(ii) | SAYS LESS | 2 | 5 p.m. is measured at the place named for receiving payments. 00:00 UTC is 16:00 in Pacific standard time, too early there; it is late enough from Mountain time eastward. No document names the place. |
| 16 | §13 payment within 21 days is not late; STMT-045, 046 | 5(b)(2)(ii)(A)(2), comment -2 | SAYS IT | 2 | Due day is never before day 21, and a payment on it counts. |
| 17 | §6.5, §13, §15 credit balance | 11(a)(1) | SAYS IT | 2 | Over $1 must be credited; crediting less is allowed. |
| 18 | §13 refund duties of (a)(2), (a)(3) "not modelled" | 11(a)(2), (3) | SAYS IT | 2 | Correct description of a gap; see MISSING 3. |
| 19 | §1 "$8 ... the default amounts lie above it"; §13 "limits a late fee to $8 without a higher amount for a repeat"; §13 "800 charges as the printed text would allow" | 52(b)(1)(ii)(E), 52(b)(3)(i), comment 52(b)(1)(ii)-4 | SAYS OTHERWISE | 3 | The printed text exempts issuers with fewer than one million open accounts and gives them $32 and $43. No named world comes near a million accounts, so for the card year's own issuers the defaults lie below the printed limits. §13 mentions (E) but does not apply it. |
| 20 | §13 printed $32 and $43 for other penalty fees | 52(b)(1)(ii)(A), (B) | SAYS IT | 3 | Figures as printed. |
| 21 | §13 two limits, text of 2024-05-01, $30 and $41 | 52(b)(1)(ii)(A), (B) of that date | SAYS IT | 3 | Fetched again; the SHA-256 is the one in §13. |
| 22 | §13 $30 and $41 through 13 May 2024 | comment 52(b)(1)(ii)-2.i.J | SAYS IT | 3 | As printed. |
| 23 | SETTLE-069, 070; §6.6 six cycles | 52(b)(1)(ii)(B), comment -1.i | SAYS IT | 3 | Fee in cycle w, higher amount in w+1 to w+6. The comment's March example gives April to September. |
| 24 | §13 the comment speaks of fees other than late fees, and of smaller issuers | comments 52(b)(1)(ii)-1.i, -4 | SAYS IT | 3 | Read correctly. |
| 25 | §15 "After a repeat fee" a new span starts | comment 52(b)(1)(ii)-1.i | SAYS IT | 3 | The span runs until six complete cycles pass without that violation. |
| 26 | §15 "sooner than the comment asks" | comment 52(b)(1)(ii)-1.i | SAYS LESS | 3 | The comment permits the higher amount and asks for nothing. Charging the lower one sooner is always allowed. Wording only. |
| 27 | §6.6, §13 cycle of a late payment | comment 52(b)(1)(ii)-1.i.A | SAYS IT | 3 | The day after the due day is always in the next cycle. |
| 28 | SETTLE-069, 070, 072; §6.6, §13, §15 cap | 52(b)(2)(i)(A), comment -1.i to iii | SAYS IT | 3 | Whole missed minimum, not the unpaid part, not the next minimum. |
| 29 | SETTLE-074; §6.6, §13 one fee per missed minimum | 52(b)(2)(ii), comment -1.i | SAYS IT | 3 | Both of the comment's cases (A and B) agree with the rules. |
| 30 | §13 next minimum with or without the missed one | comment 52(b)(2)(ii)-1.i.A, B | SAYS IT | 3 | Both occur in the comment as lawful. |
| 31 | §13 late fees outside the first-year limit | 52(a)(2)(i) | SAYS IT | 3 | As printed. |
| 32 | STMT-063, 064; §6.4, §13 fee totals | 7(b)(6)(iii) | SAYS IT | 3 | Period and calendar-year totals are both provided for. |
| 33 | §6.6, §13, §15 year by closing day | comment 7(b)(6)-3.i.B | SAYS IT | 3 | Closing in January to December equals beginning in December to November, for every cycle day 1 to 28. "Three ways" is right. |
| 34 | SETTLE-076; §15 fee apart from purchases | 7(b)(6), comment 7(b)(2)-1 | SAYS IT | 3 | The comment is the clause that forbids mixing them; §15 cites only (b)(6). |
| 35 | §6.4, §13 amount of a possible late fee | 7(b)(11)(i)(B) | SAYS IT | 3 | Clause described correctly; the statement does not carry it (MISSING 5). |
| 36 | §15 days of courtesy | comments 7(b)(11)-1, -2 | SAYS IT | 3 | Left to issuer practice, contract and State law. |
| 37 | §12 balance subject to interest | 7(b)(5) | SAYS IT | 3 | For the planned area. |
| 38 | §12 minimum charge is a fee | comment 7(b)(6)-4 | SAYS IT | 3 | For the planned area. |
| 39 | card-year-design §8.1, §8.2 registry and hashes | part 1026, issue 2026-12-22 | SAYS IT | all | All 14 files fetched again. Supplement I and Appendix M1 were compared on the whole SHA-256, the 12 sections on its first 16 digits; all agree. |
| 40 | card-year-design §8.2 note on vacated amounts | 52(b)(1)(ii) | SAYS IT | all | The issue still prints them. |
| 41 | README "Statement dates and contents follow Regulation Z" | 7(b) as a whole | SAYS LESS | 1 | Dates do. Contents are a subset; rules §6.4 disclaims completeness, the README does not. |
| 42 | decisions/intake-and-settlement C3 "figures Regulation Z needs, such as ... daily balance sums" | 7(b)(5), comment -4 | SAYS LESS | 1 | A sum of daily balances is one of several permitted forms, not a required figure. |

## 2. MISSING

Obligations that bear on what the card year already does. "Open" means that no document mentions the clause as a gap.

| # | Clause | What it requires | What the card year does | State |
|---|---|---|---|---|
| 1 | 10(a) | Credit a payment as of the day it is received. An exception exists for harmless delay, none for never crediting | A payment whose number is below one already taken is accepted and never credited (AUTH-051, HR-30). At R = 3 it can also bring a late fee. Reproduced: 600,000 cents paid 12 days early vanish and 3,000 is charged | Open. §16 question 3 asks whether to credit it, without naming the clause. No named world produces it; the mutation `payment_numbers_exchanged` does |
| 2 | 10(c) | When late crediting caused a charge, credit that charge back in the next billing cycle | No waiver and no reversal exists (§6.6, HR-34, SETTLE-075). Reproduced: a payment stamped on the due day but standing after the midnight TICK is charged 3,000 and keeps it | Open. Only outside well-formed streams |
| 3 | 11(a)(2), (3) | Refund a credit balance within seven business days of a written request; try in good faith to refund what stays more than six months | Carried without limit (HR-28). Reproduced: −10,000 on nine statements running | Admitted in §13. A full year is long enough to reach six months. Whether a generated account does was not checked |
| 4 | 10(d), comment 7(b)(11)-9 | When no mail is accepted on the due day, a mailed payment on the next day mail is accepted is not late. Other channels are exempt under (d)(2) | "Every day of the year is a payment day" (HR-26); no document says how payments arrive | Open. One sentence settles it: payments are electronic |
| 5 | 7(b)(11)(i)(B) | Each statement states the late fee that may be imposed | The amounts are run parameters and are on no statement; no requirement line shows them. STMT-063 and 064 already cover fee totals in the text form and could be the model | Admitted in §6.4 |
| 6 | 8(a)(1)(ii) with 7(b)(2) | Seller's name and place for each purchase | Merchant number only | Open |
| 7 | 7(b)(12) | Repayment warning and estimates on each statement, except where the minimum pays the whole balance, or after two cycles paid in full, at zero or in credit | None. §6.4 ties it to interest, but the clause does not depend on interest being charged | Admitted |
| 8 | 7(b)(9) | An address for billing-error notices, on the statement or on the billing-rights statement | None | Open; minor |

Not missing, because nothing in the card year triggers them yet: 1026.53, 1026.54 and 1026.55 (one balance, no interest), 1026.56 (no over-limit fee), 1026.13(d) (no disputes). Disputes will add a duty to the late fee: a disputed amount need not be paid while the dispute is open.

## 3. Mislabelled

**Presented as sourced, but a choice of the card year**
- "Later than the regulation asks" (HR-26, §15). True only once the place of receipt is fixed. Fix: say that the place of receipt keeps UTC.
- Receipt means the end of the window (§6.5). Comment 10(a)-2 puts receipt at the moment the payment reaches the creditor. The two agree in a well-formed stream only.
- "Dates may be left out" at R = 3 (§6.4).

**House rules that a source settles, in whole or in part**
- HR-30, a number that was overtaken has no effect: 10(a) settles it the other way.
- HR-28, "not refunded": 11(a)(2) and (3) settle it the other way.
- HR-26, every day is a payment day: 10(d) settles it for mail.
- HR-34, "without waiver or reversal": the waiver is the issuer's choice, the reversal is not when 10(c) applies.

**House rules whose source could be named**
- HR-27, minimum payment: comment 53-1 leaves the amount to the issuer. That is stronger than §13's "none of these fixes".
- HR-35, no rounding: comment 52(b)-2 allows rounding to the nearest dollar and does not require it.
- HR-36, year of a fee: a choice among the forms in comment 7(b)(6)-3.i.

HR-33 is labelled correctly. Nothing bounds the two amounts by 52(b)(1): they may be set up to $655.35. The documents claim only the two rules of (b)(2), so this is no contradiction.

## 4. Suggested wording for the one contradiction (row 19)

For §1: "The current eCFR text of 1026.52(b)(1)(ii) limits a late fee to $8 for an issuer with a million or more open accounts, and to $32 and $43 for a smaller one, all figures of a vacated rule." The sentence that a run at 800 charges as the printed text would allow then needs "for an issuer that is not a smaller one". The defaults need not change.

## 5. Compared with the earlier session's reading

Verdicts were written first (`verdicts-before-comparison.md`), then `regz-a.md` and `regz-b.md` were opened. The clause texts agree. Differences:

1. **Smaller issuers.** `regz-b.md` found the $32 and $43 and set them aside as irrelevant under the vacatur. I differ: §1 and §13 argue from the printed text, and there the exemption decides the answer.
2. **Dates of credits.** `regz-a.md` P3 states the exception correctly. Version 3 went on using it after a delay began to cost money.
3. **Findings that did not reach the rules.** `regz-a.md` has the time zone of the cut-off (M3), the reversal duty (M7) and the mail-day rule (M8, M9). None of the three is in the rules documents.
4. **A date in a comment.** Comment 5(b)(2)(ii)-2.iii prints "April 26" where its own arithmetic gives 26 May. `regz-a.md` writes 26 May without saying that the text differs. I agree with 26 May. No rule depends on it.
5. **Amounts in force.** `regz-b.md` infers $30 and $41; §13 claims nothing. The CFPB's page on the rule confirms the vacatur and gives no amounts. A law firm's page (Kilpatrick Townsend, May 2025) names $30 and $41. That is a secondary source, so §16 question 4 stays open.

## 6. Reproduction

`python3 /home/claude/nc/out/cite-regz/repro.py`, output in `repro.log`. No seed is needed. It ran on the earlier session's Python model A of version 3 only, not on the Rust oracle, the pipeline or model B.

## 7. Not opened or not verified

- The court order itself. The CFPB's page confirms the date and the docket number, not the document number 150 or the SHA-256.
- 89 FR 19128 was confirmed from search listings only, not read. The eCFR's own note for 1026.52 gives page 19202 of the same rule.
- State law on late fees, and 1026.6 and 1026.9 on account-opening and change notices, were not examined.
- Hashes of the 12 sections were compared on 16 of 64 digits.

## 8. Decisions

- An admitted gap counts as SAYS IT where the sentence describing it is right, and is listed again under MISSING.
- A line that is right only for well-formed streams counts as SAYS IT, with the exception named.
