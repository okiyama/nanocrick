# rules-cite-fixes: the card year's text against its sources

Branch `claude/rules-cite-fixes`, commits `b7313a4` (first agent) and `1fcc25b` (second agent), on `cea9fd6`. Documents only: no requirement line, test or program changed. No requirement line cites a clause, and none was found wrong. Not pushed.

Paths below are under `docs/intent/gym/card-year/`. "Rules" is `rules/rules-design.md`, "registry" is `card-year-design.md` §8, "Q1" to "Q7" are the questions in `decisions/regulation-z-gaps.md`.

## How it was checked

On 25 December the second agent fetched from the eCFR API again: 14 sections, Supplement I and Appendix M1 for 2026-12-22 (the latest issue), and 1026.52 and Supplement I for 2024-05-01. Every SHA-256 equals the registry's (Supplement I of 2024 was added). The clauses below were read there, not taken from the audits. Also fetched: 89 FR 19128, the CFPB's page on the rule, and three court orders.

## Regulation Z audit (out/cite-regz)

| Row | Auditor | My verdict | Done |
|---|---|---|---|
| 9, purchases, 7(b)(2) with 8(a)(1)(ii) | SAYS LESS | Right | Rules §6.4 and §13 say name and place are missing. Q7 |
| 10, payments as one sum, 7(b)(3) | SAYS LESS | Right; comment 7(b)(3)-3 says a total is not required | §6.4 and §13 corrected. Q7 |
| 12, dates of credits at R = 3 | SAYS LESS | Right | §6.4: the exception holds at R = 2 only. Q7 |
| 15, cut-off, 10(b)(2)(ii) | SAYS LESS | Right: 5 p.m. is measured at the place the creditor specifies | HR-26, §13, §15. Q4 |
| 19, late fee "limited to $8" | SAYS OTHERWISE | Right that smaller issuers have $32 and $43. The old text had a second fault: the figures are safe harbors, not caps, since (b)(1)(i) allows a cost-based fee. I do not adopt the auditor's claim that the card year's issuers are "smaller": nothing says how many accounts they hold | §1, §13, §15, HR-33. Q6 |
| 26, "sooner than the comment asks" | SAYS LESS | Right: the comment permits, never requires | §15 |
| 41, README on contents | SAYS LESS | Right | README |
| 42, "daily balance sums" needed | SAYS LESS | Right: one of four forms in comment 7(b)(5)-4.i | `decisions/intake-and-settlement.md` C3 |

| MISSING | My verdict | Done |
|---|---|---|
| 1, overtaken payment, 10(a) | Right. Repro rerun: 602,900 owed, 3,000 charged | Departure stated in §6.5, HR-30, §16. Q1 |
| 2, reversal, 10(c) | Right that the duty is not modelled. Whether it applies depends on what a payment's stamp means | §6.6, HR-34, §13. Q5 |
| 3, refunds, 11(a)(2) and (3) | Right, and reached by the ordinary year: account 75 is in credit for 186.7 days from 19 April 2028 (recomputed from `runs/year`) | §6.5, HR-28. Q2 |
| 4, days without mail, 10(d) | Right, but moot: the simulation has no mail | HR-26 says so |
| 5, possible late fee, 7(b)(11)(i)(B) | Right | §6.4, §13. Q3 |
| 6, seller's name | Same as row 9 | Q7 |
| 7, repayment warning, 7(b)(12) | Right; it does not depend on interest | §6.4, §13. Q7 |
| 8, billing-error address, 7(b)(9) | Right | §6.4, §13. Q7 |

Mislabelled: all accepted. The cut-off, receipt and date claims are covered above. HR-26, 28, 30 and 34 name the clause they touch or depart from. HR-27, 35 and 36 name comments 53-1, 52(b)-2 and 7(b)(6)-3.i.

## The late fee

- **Printed today** (issue of 2026-12-22): safe harbor $8; $32 and $43 for an issuer with fewer than one million open accounts. Not caps on every late fee.
- **What the court did** (N.D. Tex., 4:24-cv-00213-P): stayed the rule on 10 May 2024, four days before its effective date (doc. 82); refused to lift the stay on 6 December 2024 (doc. 128); vacated the whole rule on 15 April 2025 (doc. 150, confirmed by the CFPB's page). The first commit had only the vacatur.
- **In force: not established by an official text since the vacatur.** $30 and $41 is a strong inference: it is the text the rule would have replaced, and doc. 128 calls it "the current safe harbor". That was said in passing and before the vacatur. A Federal Register search for CFPB documents since March 2024 that mention 1026.52 found none restating the amounts.
- The eCFR still prints the vacated text. Why was not established.

## Other audit (out/cite-other)

| Item | My verdict | Done |
|---|---|---|
| ISO 18245 edition and link | Right (edition 2, 2023) | Registry |
| W3C Payment Request date | Right (17 November 2026) | Registry, dated link |
| EMVCo link | Right for two titles. No own page was found for the chip books | Registry; the chip row keeps a search page and says so |
| Mastercard grade | Right, with a limit: read only through a summarising tool | New grade "read as a summary"; HR-10 and HR-11 name rules 2.7 and 2.10.1.1 as reported |
| ISO 20022 "others V03 to V05" (auditor: SAYS IT) | I differ: the listing shows cain.001 to 006 at V05 and all others at V04 | Registry |
| Court order hash (auditor: COULD NOT OPEN) | Opened; the registry's SHA-256 is correct | URL added |
| 1026.14, 1026.60, 1026.52 of 2024 missing | Right | Registry |

**Findings about the drafts on other branches, not edited here.** Their lanes own the files.

| Draft | Auditor | My verdict |
|---|---|---|
| interest Q1, "would owe a sentence of explanation" | SAYS OTHERWISE | Right: 1026.60(g) says such variations make no separate method |
| disputes, finality | SAYS LESS | Right: comment 13(c)(2)-2 includes related charges, so a late fee too |
| disputes, liability; 12(c) | SAYS LESS | Right on both |
| disputes and the late fee (MISSING 1) | needed | Right: 13(e)(1), comments 13(d)(1)-3 and 13(g)(1)-1 |
| stand-in, approval-life, disputes: "no network text could be opened" | SAYS OTHERWISE | Right in substance: rules 2.2.2, 2.3 and 2.7 to 2.11 are readable, by summary only |
| approval-life, "a posted part renews the term" | SAYS OTHERWISE | Right by the summary: only a further preauthorization extends it |

The audit read these drafts at older commits. I did not check whether their lanes have corrected them since.

## For Julian

Nothing here is built. Details and costs: `decisions/regulation-z-gaps.md`.

1. Credit a payment that a higher number overtook, by remembering the last 32 numbers? Recommended: yes, in the next rules version that touches payments.
2. Refund a credit balance that has stood about six months? Recommended: yes, with the rest of the account.
3. Show the highest possible late fee on the text of a version 3 statement? Recommended: yes, before its golden files exist.
4. Say that the issuers receive payments at a place that keeps UTC? Recommended: yes.
5. Keep position in the stream as the moment of receipt, with no fee reversal? Recommended: yes.
6. Keep $30 and $41 as default late fees? Recommended: yes.
7. Leave seller names, single payments, the billing-error address and the repayment warning off for now? Recommended: yes.

## Decisions made

- "The simulation has no mail" (already in rules §15) is taken to settle 1026.10(d).
- The gaps are stated in the rules now, whatever Julian decides on repairing them.
- A new source grade, "read as a summary", rather than calling the Mastercard rules opened.

## Not verified

- Orders 82 and 128 were read as CourtListener's copies of the docket, which the CFPB's page does not link. Order 150 is the copy that page links.
- Mastercard, ISO and EMVCo pages were read through a summarising tool, never as text.
- No zero-context inspector read the text: this agent could not start one.
- No cargo command was run, because only documents changed.

## Reproduce

- Sources: `/home/claude/nc/scratch/rules-cite-fixes/v2/`.
- Overtaken payment and late crediting: `python3 -B /home/claude/nc/out/cite-regz/repro.py`.
- Credit balances: `python3 -B /home/claude/nc/scratch/rules-cite-fixes/bin/credit_days.py /home/claude/nc/runs/year/ingress.bin /home/claude/nc/runs/year/export.bin`.

No new break was found. The two proposed by the audit are in `/home/claude/nc/out/cite-regz/breaks.md`.
