# Card year: register of design decisions, for review

Date: 30 December 2026.

## What this is

The "card year" is a synthetic year of US credit card accounts, generated from a seed and processed by the project's own software. No real cardholder, issuer or network is involved. Its rules come in numbered rules versions. In short: 1 and 2 are the base, 3 the late fee and payments out of turn, 4 expiry of a hold, 5 a request limit added in mid-year, 6 stand-in, 7 reversal and clearing in parts, 8 interest. Then merchant refunds (expected version 9) and disputes (expected 10); older pages call disputes version 9. Versions 6 and 7 are being written; interest, refunds and disputes are drafts, not built.

This page lists the design calls made so far. It is for the project owner, Julian, to go through with a card-payments specialist. The per-version pages hold the detail. Paths below are relative to the folder `out/` of the notes repository.

## How to read an entry

- **Decision**: what was decided, in one sentence.
- **Chosen** / **Rejected**: the option taken and the alternatives that were on the table.
- **Rests on**: the source and how it was read ("read as text", "read through a summarising tool", "inferred", or "house rule with no source", meaning the card year made its own rule and the pages name no source for it).
- **Departs from the source?**: whether the card year does something a published source says otherwise.
- **Who decided**: one of four. "Julian, in his own words". "Julian, by accepting the recommendation on" a date. "coordinator's working reading, not yet seen by Julian" (the coordinator is the AI session that runs the work). "author's fork, not yet seen by Julian" (an author is an AI session that wrote a text or code and had to pick one reading).
- **Cost to reverse**: what would have to change.
- **Detail in**: the page and item. A code such as L3 or D10 is the question's letter and number in `rulings/RULINGS-LIST.md`.

"Not stated in the page" means the pages give nothing for that field. Nothing has been filled in by guess. One general rule the pages do give (`rulings/RULINGS-LIST.md`): a change of outcome takes a new rules version, and each version needs its own recorded digests.

## Words used here

- **Record**: one input line of the data: an authorization request, a clearing, a payment and so on. The **stream** is the ordered file of records.
- **TICK**: a time-signal record. The **settlement step** is the periodic batch run it drives: it posts, expires holds, credits payments, charges fees and cuts statements. A **CHECKPOINT** is a point where all saved state is compared.
- **Slot**: a fixed-size stored record of one account, approval or statement. The **slot layout** is which bytes hold what.
- **Digest**: a recorded fingerprint of a run's result. If it moves, behaviour changed.
- **Manifest**: the settings file of a run. A **run parameter** is a setting in it.
- **Invariant**: a check that must hold on the saved state. **Oracle**: a second program, written separately, whose results are compared with the first.
- **Response code**: the number in the card year's own answer to a request (these are not ISO 8583 codes).
- **House rule**: a rule the card year made itself.

---

## Look at these first

Each line has its entry number. The letters say why: **a** departs from what a published source says (or does not do what it asks); **b** rests on a source read only in summary or not opened; **c** moves money or marks an account past due. Each entry is listed once.

### The three at the head of the list

- **D-146** (c): a merchant refund is not a payment, so the minimum stays due. Decides late fees. No law or network rule speaks to it; one issuer's help page does.
- **D-147** (c): which refunds lower what a statement asks for (old against new). Decides late fees and grace. No source at all.
- **D-143** (a): no authorization for refunds, against the network's US rules 2.13.1 and 3.3.1. The manual conflicts with itself (table in 3.14.1).

### Departs from a published source

- D-001 (a, c): a payment overtaken by more than five is never credited.
- D-003 (a, c): credit balances are never paid out.
- D-004 (a): the late-fee line is not claimed to sit beside the due date.
- D-006 (a, c): no late-fee reversal where late crediting caused the charge.
- D-007 (a, c): $30 and $41 late fees; the printed text shows other figures, and that these are in force is an inference.
- D-008 (a): required statement contents left off.
- D-009 (a): payment dates missing from statements.
- D-012 (a, c): a clearing above the approval is posted in full.
- D-013 (a): one final clearing per approval until version 7.
- D-017 (a, c): no fee waiver or reversal.
- D-029 (a): one seven-day hold period for every authorization.
- D-030 (a): the hold period starts at confirmation, not at the approval date.
- D-068 (a, b): stand-in timer and limits are invented.
- D-070 (a): stand-in daily limits reset at the settlement step.
- D-078 (a): three stand-in cases modelled as one.
- D-079 (a): no card verification during stand-in.
- D-085 (a): no extension of a hold.
- D-086 (a): reversals carry a running total, not the remaining amount.
- D-087 (a, c): a part after the final one is posted.
- D-089 (a): no 30-day period for preauthorizations in version 7.
- D-097 (a): hold release can take longer than the manual's 60 minutes.
- D-101 (a): some generated merchants leave a split clearing to expire.
- D-105 (a): payment allocation (1026.53) is not exercised.
- D-117 (a): no explanation of the interest balance on the statement.
- D-137 (a, unclear): dispute credit dates are not shown; two pages disagree on whether they must be.
- D-140 (a): parts of the cardholder's claims and defences are not modelled.
- D-142 (a, c): a refund beyond the account's last refund place is not credited.
- D-150 (a, c): an account put in credit by a refund is not paid out.
- D-151 (a, c): a refund sent by mistake cannot be taken back.
- D-154 (a): merchant refund deadlines are not enforced.
- D-156 (a): the keyed check value is shorter than RFC 2104 advises.

### Rests on a source read only in summary, or not opened

- D-064 (b): the stand-in advice and values, ruled on a summary reading.
- D-077 (b): how the stand-in rules are graded; two pages disagree on how they were read.
- D-121 (b): chargebacks left out; no current chargeback guide was opened.
- D-155 (b): card presentment model; the chip books were not opened.
- D-163 (b), D-164 (b), D-165 (b, c), D-166 (b), D-167 (b): tokens and virtual cards; EMVCo's framework was not opened.
- D-168 (b): message element names from an unofficial code copy.
- D-171 (b): ISO 8583 from an open-source project, older edition.
- D-172 (b): the ISO 20022 schemas are not yet opened.
- D-173 (b), D-174 (b), D-175 (b), D-176 (b): response codes chosen by code names, not definitions.
- D-177 (b), D-181 (b): elements not found in any source read for a clearing message.

### Moves money or marks an account past due

- D-005: payment cut-off at the end of the UTC day.
- D-011: a payment is received at the end of its processing window.
- D-014: the base minimum payment formula.
- D-018: how much the late fee is and when the repeat amount applies.
- D-019: statement closing and due dates.
- D-020: a fee stands although an overtaken payment would have prevented it.
- D-021: the five-place reach counts numbers, so a gap can lose a payment.
- D-031: a clearing after expiry is posted in full, even over the limit.
- D-066: stand-in may approve with no credit, or on an account not open.
- D-067: a lost advice stays lost until the clearing.
- D-073: a stand-in answer overrides the issuer's request limit.
- D-102: the interest method.
- D-103: full payers pay no interest.
- D-104: new purchases bear interest while a balance is carried.
- D-106: the minimum payment becomes 1% plus interest.
- D-107: any rate from 0 to 100%, invented bands.
- D-108: fractions of a cent are dropped.
- D-109: no interest for closed days on a late-posted purchase.
- D-110: interest on interest and on late fees.
- D-114: a late fee bears interest from the next day.
- D-120: the core dispute design.
- D-123: no verdict means full credit.
- D-124: the minimum still owed during a dispute.
- D-127: unauthorized use may be claimed at any time.
- D-128: one dispute per purchase.
- D-129: late payments count when a fee is judged again.
- D-130: a credited fee does not make the next one a repeat (less than the comment allows).
- D-131 and D-132: related late fees held back during a dispute.
- D-133: the past-due mark stays although the minimum was met (against the cardholder).
- D-134, D-135, D-136: how related fees and verdicts are computed (hardest text, not inspected).
- D-139: no liability for unauthorized use.
- D-144: a refund naming no purchase is credited.
- D-145: mismatched refunds are credited in full.
- D-148: earlier fee and interest stay after a refund.
- D-149: a refund counts from receipt.
- D-157: unproven requests are approved on credit alone.
- D-161: without the amendment, forged requests would be approved under stand-in.


---

## The entries

### Base rules and Regulation Z gaps

"Regulation Z" is 12 CFR 1026, the US rule on credit card accounts. "Question 1" to "question 7" are the seven gaps put to Julian in `rulings/RULINGS-LIST.md` 3.1. That page says no official text was opened for it; the citation audits (`cite-regz/`, `cite-other/`) say they read the text.

#### D-001
- **Decision:** A payment that arrives after higher-numbered payments of the same account is still credited, if at most five payment numbers have overtaken it (question 1).
- **Chosen:** Five spare bits beside the running payment sum remember missed numbers (`payments_owed`). Example: number 10 is still taken after 15, and lost once 16 has been taken. A lost payment leaves no rejection record.
- **Rejected:** Leave it dropped. Remember 32 numbers (the gaps document's proposal; cannot be built, it collides with storage ownership). One slot per payment.
- **Rests on:** 12 CFR 1026.10(a), credit as of the date of receipt. Read as text (`cite-regz/`). The five-bit encoding was an idea from reading, with no model or inspection when ruled.
- **Departs from the source?** Yes. A payment overtaken by more than five is never credited. Money is lost and the account can be charged a late fee for it. Only damaged input streams produce this.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page. (The page says vectors with an overtaken payment had to be rerun.)
- **Detail in:** `rulings/RULINGS-LIST.md` 3.1; `rulings/regulation-z-gaps.md` 1; `v3/RULINGS-V3.md`

#### D-002
- **Decision:** The overtaken-payment repair is part of version 3, not a version of its own.
- **Chosen:** Fold it into version 3.
- **Rejected:** A later version of its own.
- **Rests on:** house rule with no source (version planning).
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page. (Folding it in was chosen because it costs no extra version to keep forever.)
- **Detail in:** `rulings/RULINGS-LIST.md` 3.1; `v3/RULINGS-V3.md`

#### D-003
- **Decision:** A credit balance (money the issuer owes the cardholder) is carried without limit: no refund after six months and none on written request (question 2).
- **Chosen:** Not now. State it in the rules, including that the ordinary one-year data set (`year`) reaches the six-month case.
- **Rejected:** Refund in the settlement step (the gaps document recommended this).
- **Rests on:** 12 CFR 1026.11(a)(2) and (a)(3). Read as text (`cite-regz/`).
- **Departs from the source?** Yes. The regulation requires a refund within seven business days of a written request and a good-faith effort after six months. The gaps document reports 225 of 1,000 accounts in credit by more than $1 at some time, one for 186 days; not rerun.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** A later refund may need only one statement flag bit (an untested idea).
- **Detail in:** `rulings/RULINGS-LIST.md` 3.1; `rulings/regulation-z-gaps.md` 2; `cite-regz/REPORT.md` missing 3

#### D-004
- **Decision:** Each version 3 statement names the highest late fee that may be charged (question 3).
- **Chosen:** A text line `late fee up to <cents>`, with the higher of the two fee settings.
- **Rejected:** No line. Two bytes of statement storage.
- **Rests on:** 12 CFR 1026.7(b)(11)(i)(B) and comment 7(b)(11)-4. Read as text (`cite-regz/`, `v3/L2/NOTES.md`).
- **Departs from the source?** Partly: the place beside the due date asked for by 1026.7(b)(13) is not claimed.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** One line of output; no slot byte, no digest.
- **Detail in:** `rulings/RULINGS-LIST.md` 3.1; `v3/L2/NOTES.md`; `v3/RULINGS-V3.md`

#### D-005
- **Decision:** The issuers receive payments at a place that keeps UTC, so the payment cut-off is the end of the UTC day (19:00 US Eastern, 16:00 Pacific, in standard time) (question 4).
- **Chosen:** Say that the place of receipt keeps UTC.
- **Rejected:** Leave the place unnamed. Move the cut-off to 01:00 UTC.
- **Rests on:** 12 CFR 1026.10(b)(2)(ii) (5 p.m. at the place named for receiving payments). Read as text (`cite-regz/`). The place itself is invented.
- **Departs from the source?** no, given the invented place. Without it, the cut-off would be too early in Pacific time.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 3.1; `rulings/regulation-z-gaps.md` 4; `cite-regz/REPORT.md` row 15

#### D-006
- **Decision:** A payment counts as received where it stands in the input stream, whatever time it is stamped, and no late fee is reversed afterwards (question 5).
- **Chosen:** Stream position is the moment of receipt.
- **Rejected:** Reverse the fee for a payment stamped in time but standing late.
- **Rests on:** 12 CFR 1026.10(c), read as text (`cite-regz/`). That position is receipt is a house rule.
- **Departs from the source?** Yes, outside well-formed streams. 1026.10(c) requires crediting back a charge caused by late crediting. A payment stamped on the due day but standing after midnight is charged and keeps the fee.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** A reversal needs the due day stored on the account record and would make money depend on a time stamp nothing can check.
- **Detail in:** `rulings/RULINGS-LIST.md` 3.1; `rulings/regulation-z-gaps.md` 5; `cite-regz/REPORT.md` missing 2

#### D-007
- **Decision:** The default late fees are $30 for a first late payment and $41 for a repeat (question 6).
- **Chosen:** 3,000 and 4,100 cents, as run parameters.
- **Rejected:** The printed $8, and $32 and $43.
- **Rests on:** 12 CFR 1026.52(b)(1)(ii) as of 1 May 2024, read as text. That $30 and $41 are still in force is an inference. The 2024 rule that changed the figures was vacated on 15 April 2025.
- **Departs from the source?** Yes against the current printed text. `cite-regz/REPORT.md` row 19 finds it still shows $8, and $32 and $43 for issuers under one million accounts (the card year's issuers are that small), "all figures of a vacated rule".
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** A parameter.
- **Detail in:** `rulings/RULINGS-LIST.md` 3.1; `rulings/regulation-z-gaps.md` 6; `cite-regz/REPORT.md` rows 19 to 22
- **Note:** The pages differ on the court order. `cite-other/REPORT.md` read a hosted copy (its hash does not match the registry's). `cite-regz/REPORT.md` says it did not open the order.

#### D-008
- **Decision:** Some required statement contents are left off: seller names and places, each single payment, the billing-error address, and the repayment warning and estimates (question 7).
- **Chosen:** Leave them off and list each omission in the rules.
- **Rejected:** not stated in the page.
- **Rests on:** 12 CFR 1026.7(b)(2), (b)(3), (b)(9), (b)(12) and 1026.8(a)(1)(ii). Read as text (`cite-regz/`).
- **Departs from the source?** Yes. The statement lacks items the regulation requires.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page. (None of the omissions moves money.)
- **Detail in:** `rulings/RULINGS-LIST.md` 3.1; `rulings/regulation-z-gaps.md` 7; `cite-regz/REPORT.md` rows 9, 10, missing 6 to 8

#### D-009
- **Decision:** Statements from version 3 on still do not show the date each payment was credited.
- **Chosen:** Leave the dates off.
- **Rejected:** not stated in the page.
- **Rests on:** 12 CFR 1026.7(b)(3), read as text. Dates may be left out only where a delay in crediting causes no charge.
- **Departs from the source?** Yes. From version 3 a payment credited one step late can cost a fee.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `cite-regz/REPORT.md` row 12; `v3/INSPECT-TEXT.md`; `v3/L1/NOTES.md`
- **Note:** The pages record no ruling on this item by name. It falls under the omissions of D-008 only in part.

#### D-010
- **Decision:** Every day of the year is a payment day, and the rule about mail not accepted on the due day is taken not to apply.
- **Chosen:** "The simulation has no mail" settles 1026.10(d).
- **Rejected:** State that all payments are electronic (the audit's proposed sentence).
- **Rests on:** 12 CFR 1026.10(d), read as text (`cite-regz/`); the reading is a house rule (HR-26).
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** One sentence of text, per the audit.
- **Detail in:** `rules-cite-fixes/REPORT.md`; `cite-regz/REPORT.md` missing 4

#### D-011
- **Decision:** A payment counts as received at the end of the processing window it falls in.
- **Chosen:** Receipt means the end of the window.
- **Rejected:** not stated in the page.
- **Rests on:** house rule; comment 10(a)-2 (receipt when the payment reaches the creditor), read as text.
- **Departs from the source?** The two agree in a well-formed stream only.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `cite-regz/REPORT.md` section 3

#### D-012
- **Decision:** A clearing (the merchant's submission of the purchase) for more than the approved amount is posted in full and flagged.
- **Chosen:** Post and flag (house rule HR-10).
- **Rejected:** not stated in the page.
- **Rests on:** house rule. Mastercard rule 2.7 requires the two amounts to be equal for a final authorization; read through a summarising tool (`cite-other/`), and as text by the coordinator on 30 December (`v7/RULINGS-V7.md`).
- **Departs from the source?** The source requires equality; what an issuer does otherwise was not found.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `cite-other/REPORT.md` "Mislabelled" and missing 7
- **Note:** The pages record no ruling on this base rule.

#### D-013
- **Decision:** Before version 7, one approval takes one final clearing only.
- **Chosen:** One final presentment per approval (HR-11).
- **Rejected:** Several parts (built as version 7).
- **Rests on:** house rule. Mastercard rule 2.10.1.1 allows several; read through a summarising tool, then as text.
- **Departs from the source?** Yes until version 7.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** Version 7 is the change.
- **Detail in:** `cite-other/REPORT.md` "Mislabelled"; `v7/RULINGS-V7.md`

#### D-014
- **Decision:** The minimum payment is the issuer's own formula (a percentage of the balance with a floor, not above the balance).
- **Chosen:** House formula (HR-27); from version 3 the late fee is added to it.
- **Rejected:** not stated in the page.
- **Rests on:** comment 53-1 leaves the amount to the issuer; read as text.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `cite-regz/REPORT.md` section 3; `v3/pipe/FOR-INSPECTOR.md`

#### D-015
- **Decision:** No amount is rounded to a whole dollar.
- **Chosen:** No rounding (HR-35).
- **Rejected:** Round to the nearest dollar.
- **Rests on:** comment 52(b)-2 allows rounding and does not require it; read as text.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `cite-regz/REPORT.md` section 3

#### D-016
- **Decision:** A fee belongs to the calendar year of the statement's closing date, for the year-to-date total.
- **Chosen:** By closing date (HR-36).
- **Rejected:** The other forms the comment allows.
- **Rests on:** comment 7(b)(6)-3.i, read as text; a choice among its forms.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `cite-regz/REPORT.md` rows 32, 33 and section 3

#### D-017
- **Decision:** A late fee is never waived or reversed.
- **Chosen:** No waiver, no reversal (HR-34).
- **Rejected:** not stated in the page.
- **Rests on:** house rule. 1026.10(c) settles the reversal the other way where late crediting caused the charge (see D-006).
- **Departs from the source?** Yes where 1026.10(c) applies. Waiver is the issuer's choice.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** See D-006.
- **Detail in:** `cite-regz/REPORT.md` section 3

#### D-018
- **Decision:** A late fee is charged once for each missed minimum payment, is never more than that whole missed minimum, and is the higher (repeat) amount if a late fee was charged in any of the six previous billing cycles.
- **Chosen:** As stated. The fee is kept apart from purchases.
- **Rejected:** not stated in the page.
- **Rests on:** 12 CFR 1026.52(b)(1)(ii) and (b)(2) with comments, and 1026.7(b)(6). Read as text (`cite-regz/`).
- **Departs from the source?** no. The audit found these rules agree with the text.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `cite-regz/REPORT.md` rows 23 to 34
- **Note:** The pages record no separate ruling on these mechanics.

#### D-019
- **Decision:** The statement closes on a fixed day of the month from 1 to 28, and payment is due at least 21 days after the cut.
- **Chosen:** As stated; the due day falls 23 to 26 days after the closing day.
- **Rejected:** not stated in the page.
- **Rests on:** 12 CFR 1026.5(b)(2)(ii) and 1026.7(b)(11), read as text.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `cite-regz/REPORT.md` rows 1 to 3

### Version 3: the late fee and payments out of turn

#### D-020
- **Decision:** A late fee stands even when the payment that would have prevented it was only overtaken and arrives late.
- **Chosen:** Credit the payment in the window in which it arrives. Take back no fee or past-due mark set before.
- **Rejected:** Reverse the fee (needs a new kind of posting).
- **Rests on:** 12 CFR 1026.10, date of receipt, with receipt taken as arrival (house rule, D-006).
- **Departs from the source?** See D-006: 1026.10(c) asks for a credit back where late crediting caused the charge.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** A rule of its own in a later version. The page calls it easy to change later.
- **Detail in:** `v3/RULINGS-V3.md`; `v3/PLAN.md` 6
- **Note:** The version 3 page says this reading was put to Julian on 28 December and not objected to. It records no ruling.

#### D-021
- **Decision:** "Overtaken by more than five" counts payment numbers, not payments that actually arrived.
- **Chosen:** Numbers: payment 10 is lost once number 16 is taken, even if 11 to 15 never came.
- **Rejected:** Count payments.
- **Rests on:** house rule with no source.
- **Departs from the source?** See D-001.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v3/RULINGS-V3.md`; `v3/PLAN.md` 6
- **Note:** Put to Julian on 28 December and not objected to, per the page.

#### D-022
- **Decision:** The late-fee phrase is on every version 3 statement, also one whose minimum payment is 0.
- **Chosen:** Every statement, with the higher of the two fee settings.
- **Rejected:** Only where a payment is due.
- **Rests on:** 12 CFR 1026.7(b)(11)(i)(B), read as text.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v3/RULINGS-V3.md`; `v3/PLAN.md` 6
- **Note:** Put to Julian on 28 December and not objected to, per the page.

#### D-023
- **Decision:** The late-fee phrase is printed after "fees this year" and before the past-due mark, in plain cents, and reads "up to 0" when both fee settings are 0.
- **Chosen:** As stated.
- **Rejected:** Directly after the minimum payment.
- **Rests on:** house rule with no source.
- **Departs from the source?** See D-004 (placement beside the due date not claimed).
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v3/L2/NOTES.md`

#### D-024
- **Decision:** No committed reference output files exist for version 3; a test on a worked example holds the exact statement line.
- **Chosen:** No committed golden texts.
- **Rejected:** Commit them.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v3/RULINGS-V3.md`
- **Note:** Put to Julian on 28 December and not objected to, per the page.

#### D-025
- **Decision:** Version 3 reaches the main card-year code line as one merge.
- **Chosen:** One merge from a side branch.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v3/RULINGS-V3.md`
- **Note:** Put to Julian on 28 December and not objected to, per the page. An engineering call, kept with the other version 3 readings.

#### D-026
- **Decision:** The damaged-data test for late fees uses another random seed so that at least one payment is lost for being overtaken by more than five.
- **Chosen:** Seed 3 instead of 1; the minimum count stays.
- **Rejected:** Lower the minimum.
- **Rests on:** house rule with no source (test design).
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v3/RULINGS-V3.md` (29 December; "For Julian to see")

### Version 4: expiry of a hold

An approval puts a hold on the cardholder's credit. Version 4 makes an unused hold end.

#### D-027
- **Decision:** Expiry of an unused hold is built alone, before reversal and partial clearing (L2).
- **Chosen:** Expiry is version 4; reversal and parts are version 7.
- **Rejected:** Build both at once.
- **Rests on:** house rule with no source (planning).
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.1 (L2); `v4/RULINGS-V4.md`

#### D-028
- **Decision:** A run never forgets an approval and never reuses its storage slot (L1).
- **Chosen:** Keep every approval.
- **Rejected:** Reuse slots.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** Reuse needs a generation byte, running totals and a rewrite of four sections.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.1 (L1)

#### D-029
- **Decision:** The hold period (`HOLD_DAYS`) is seven days for every merchant and every kind of authorization (L3).
- **Chosen:** One run parameter, default 7.
- **Rejected:** 30 days for estimated amounts, with a mark on the request and a second parameter.
- **Rests on:** Mastercard Transaction Processing Rules 2.7 and 2.8. When ruled, not read as text. Read as text on 30 December: 30 calendar days for a preauthorization (an estimate), 7 for a final authorization (5 for a refund).
- **Departs from the source?** Yes for preauthorizations.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** A parameter for the number; a second period needs a mark on the record and a second parameter.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.1 (L3); `v7/RULINGS-V7.md`
- **Note:** Pages differ. `v4/text/FOR-INSPECTOR.md` calls seven days a house rule with no opened published text. `cite-other/REPORT.md` says rules 2.7 and 2.8 give it for final authorizations. Decided again for version 7 (D-089).

#### D-030
- **Decision:** The hold period runs from the settlement step that confirms the approval, not from the approval date, and the hold ends at the first step that closes a day at or after its end.
- **Chosen:** Count from confirmation, in seconds; reaching the end exactly counts as expired.
- **Rejected:** Count calendar days from the approval date, as the card network's manual does.
- **Rests on:** house rule. Mastercard rule 2.8 (release at the latest when the period ends, counted from the approval date), read as text on 30 December.
- **Departs from the source?** Yes. A late confirmation can push release past the manual's date.
- **Who decided:** Julian, by accepting the recommendation on 30 Dec 2026 ("I agree with each of your recommendations on those 6 questions.")
- **Cost to reverse:** Moves the recorded digests of version 4.
- **Detail in:** `v7/RULINGS-V7.md` (sixth answer); `v4/text/FOR-INSPECTOR.md`; `cite-other/REPORT.md` missing 3

#### D-031
- **Decision:** A clearing that arrives after its hold expired is posted in full, even over the credit limit, and flagged (L4).
- **Chosen:** Post with the flag `AFTER_END` (and the over-amount flag if above the approval). It counts as a purchase of the cycle.
- **Rejected:** Not post it (the money would be missing from the books).
- **Rests on:** house rule when ruled. On 30 December the version 7 text author found rule 3.15.1 (an issuer must accept a late presentment if the account is in good standing or it can be honoured and posted), read from a text copy.
- **Departs from the source?** no, as far as read. The citation audit did not read rule 3.15.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.1 (L4); `v7/text/NOTES.md`

#### D-032
- **Decision:** In one settlement step, waiting clearings are posted before holds expire, and expiry comes before payments are credited.
- **Chosen:** Post, then expire. A clearing waiting at the expiring step is in time.
- **Rejected:** Expire first.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v4/text/FOR-INSPECTOR.md`

#### D-033
- **Decision:** Expiry releases only the hold on the approval record; declined or never-answered requests never expire, and an approval not yet confirmed has no hold.
- **Chosen:** As stated; the amount of the request is kept.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v4/text/FOR-INSPECTOR.md`

#### D-034
- **Decision:** In generated data a share of approvals is never cleared, and the hold period may not be shorter than the longest clearing delay, so normal data never has a late clearing.
- **Chosen:** Setting `uncleared_permille`, default 10 per 1,000; a shorter period is refused.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source (data generation).
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v4/text/FOR-INSPECTOR.md`; `v4/world/FOR-INSPECTOR.md`

#### D-035
- **Decision:** The hold period may be set from 1 to 3,660 days.
- **Chosen:** That range.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-approval-life/FOR-INSPECTOR.md`; `v4/text/FOR-INSPECTOR.md`

### Version 5: a request limit, and the first change of rules in mid-year

Version 5 adds a cap on authorization requests per billing cycle. A run can switch to it part way through the year; the point is to show that saved state survives a changed rule set. The limit itself is invented.

#### D-036
- **Decision:** The limit caps the number of authorization requests in a cycle, not the amount of money (M1).
- **Chosen:** Limit requests.
- **Rejected:** A money limit.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** A money limit needs four bytes each for limit and sum and leaves none to stop a repeated record counting twice.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.2 (M1)

#### D-037
- **Decision:** The limit starts account by account, when a limit record arrives, not on a fixed date (M2).
- **Chosen:** A record per account (`LIMIT_SET`).
- **Rejected:** A start date.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page. (The choice leaves every byte comparable before the first record.)
- **Detail in:** `rulings/RULINGS-LIST.md` 2.2 (M2)

#### D-038
- **Decision:** One manifest covers the whole year (M3).
- **Chosen:** One manifest.
- **Rejected:** Two manifests.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** Two manifests force an eight-byte mask in the comparison. The cost of one: the first half of the run knows a rule is coming.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.2 (M3)

#### D-039
- **Decision:** The new rule may touch the intake, issuer and settlement steps by a few lines (M4).
- **Chosen:** Allow it.
- **Rejected:** Keep it in one step (a refused request would then leave no log entry and could get no response).
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.2 (M4)

#### D-040
- **Decision:** The request limit need not wait for its place in the landing order (M5).
- **Chosen:** It depends on no other area.
- **Rejected:** Wait.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.2 (M5)

#### D-041
- **Decision:** A record repeated from before the limit was set may use up the limit (M6).
- **Chosen:** Allow it.
- **Rejected:** Prevent it.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** Needs a starting number on the limit record.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.2 (M6)

#### D-042
- **Decision:** The program may refuse even a harmless mid-year change once any limit record has been seen (M7).
- **Chosen:** Refuse, also after a limit record that fails a check.
- **Rejected:** Judge each record's acceptance first.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** Judging first needs the new version's checks before the program starts. Relaxing it later breaks nothing (`v5/text-inspect/INSPECT.md`).
- **Detail in:** `rulings/RULINGS-LIST.md` 2.2 (M7)

#### D-043
- **Decision:** The mid-year change passes only if every minimum situation, every kind of forced process death and all five runs that must differ are present (M8).
- **Chosen:** Require all.
- **Rejected:** Require less.
- **Rests on:** house rule with no source (test design).
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.2 (M8)

#### D-044
- **Decision:** A year-long test stream must have an open hold and a late fee at its July change (M9).
- **Chosen:** Require both.
- **Rejected:** Claim less about a year.
- **Rests on:** house rule with no source (test design).
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.2 (M9)

#### D-045
- **Decision:** The program's refusals of unsafe mid-year changes are switched off in all runs of a comparison (M10).
- **Chosen:** Off in all, so runs differ only in version and range. No run is then made quite as a user makes it.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source (test design).
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.2 (M10)

#### D-046
- **Decision:** The claim that saved state survives a changed rule set is worded "attested" (by the run's own records), not observed.
- **Chosen:** "Attested". A successor manifest, so that a program that never knew the rule writes the first half, is the named next step and not built.
- **Rejected:** Claim it as observed.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v5/RULINGS-V5.md`; `rulings/RULINGS-LIST.md` 2.2
- **Note:** Stated weakness: before the first limit both versions write the same bytes, so which one ran cannot be observed, and two forged runs still pass.

#### D-047
- **Decision:** Decline reasons are tested in this order: route, credential, open account, presentation, request limit, card control, funds.
- **Chosen:** That order. Version 5 has only the steps that exist.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 4.1 and 5; `v5/RULINGS-V5.md`

#### D-048
- **Decision:** Every request of a limited account counts, whatever its answer, also on an account not open and beyond the 16 decisions logged per account per window.
- **Chosen:** Count first. The count returns to 0 at each cycle close.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v5/text/FOR-INSPECTOR.md`; `sk-mid-year-rule/FOR-INSPECTOR.md`

#### D-049
- **Decision:** On a limited account, a request that a higher request number has overtaken is refused.
- **Chosen:** Refuse (`LIMIT-022`, HR-M4).
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v5/text/FOR-INSPECTOR.md`

#### D-050
- **Decision:** An account's limit is set once; a second limit record is not stored.
- **Chosen:** First one only (`LIMIT-018`).
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v5/text/FOR-INSPECTOR.md`; `v5/oracle/FOR-INSPECTOR.md`

#### D-051
- **Decision:** A payment still owed at the change must also be present in the comparison (fork 1).
- **Chosen:** A minimum for it (`SWITCH-052`), beyond the ruling, which named the hold.
- **Rejected:** A worked example alone.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** One line and its proof line.
- **Detail in:** `v5/text/FOR-INSPECTOR.md` fork 1

#### D-052
- **Decision:** The year must have a hold that expires after the July change (fork 2).
- **Chosen:** Require it (`SWITCH-048`).
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v5/text/FOR-INSPECTOR.md` fork 2

#### D-053
- **Decision:** The generated year alone gives the result "incomplete"; it passes only with a hand-made stream beside it (fork 3).
- **Chosen:** Keep the hand-made stream `Z`.
- **Rejected:** Make the generator produce both situations, against its own well-formedness rules.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v5/text/FOR-INSPECTOR.md` fork 3

#### D-054
- **Decision:** Finished requirement lines widened by version 5 stay for version 4 and lower and get a new open line for 5 (fork 4).
- **Chosen:** Keep and add.
- **Rejected:** Widen in place.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v5/text/FOR-INSPECTOR.md` fork 4

#### D-055
- **Decision:** Finished requirement lines about the order of start-up checks were reopened (fork 5).
- **Chosen:** Mark `ENGINE-RUN-045` and `134` not done, and `136` in the fix round.
- **Rejected:** Split each into an old done line and a new open one.
- **Rests on:** house rule with no source.
- **Departs from the source?** It departs from the author's instruction to change no line's status.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v5/text/FOR-INSPECTOR.md` fork 5

#### D-056
- **Decision:** The program is told the earlier rules version and the stop point by command options, with one switch that turns the refusals off (fork 6).
- **Chosen:** `--apply-rules`, `--stop-at-epoch`, `--unchecked-change`.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v5/text/FOR-INSPECTOR.md` fork 6

#### D-057
- **Decision:** The issuer takes only an explicit "within limit" signal as consent, so at version 5 a processing chain without the limit step declines everything (fork 7).
- **Chosen:** Only the value 1 is consent.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v5/text/FOR-INSPECTOR.md` fork 7

#### D-058
- **Decision:** A process that applies a different version records it in an extra line of the run's progress file (fork 8).
- **Chosen:** A line `applied` in `epochs.tsv` for such a process only.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v5/text/FOR-INSPECTOR.md` fork 8

#### D-059
- **Decision:** The data generator gets five limit settings, a year-long small set with limits from August, seven kinds of deliberate damage, and no count of limits in run output (fork 9).
- **Chosen:** As stated.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v5/text/FOR-INSPECTOR.md` fork 9

#### D-060
- **Decision:** The mid-year change has a test suite of its own with three results: passed, failed, incomplete (fork 10).
- **Chosen:** `attack change`, plus 25 matrix test cells in the merge check.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source (test design).
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** Two proof lines change if the fast test tier goes over five minutes.
- **Detail in:** `v5/text/FOR-INSPECTOR.md` fork 10
- **Note:** The time was not measured. On 30 December Julian said test time is not a worry now (D-201).

#### D-061
- **Decision:** Any limit record, also one that fails a check, makes the program refuse a change after it (fork 11).
- **Chosen:** As stated, under M7.
- **Rejected:** Refuse only after an accepted record.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v5/text/FOR-INSPECTOR.md` fork 11

#### D-062
- **Decision:** In the runs that must differ, a process with a life record (the file in which it attests what it applied) is not held to expected record counts, so it must still exit successfully (fork 12).
- **Chosen:** No expected counts for such a process.
- **Rejected:** Tie this to the unchecked-change switch. Accept the missed-count exit code.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v5/text/FOR-INSPECTOR.md` fork 12; `v5/RULINGS-V5.md`
- **Note:** The version 5 page speaks of eleven forks and then adds this one.

#### D-063
- **Decision:** A running year may change only from version 4 to version 5; any other change is refused, and going back is outside the rules.
- **Chosen:** 4 to 5 only.
- **Rejected:** A change from any earlier version.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v5/text/FOR-INSPECTOR.md`; `v6/RULINGS-V6.md`

### Version 6: stand-in (the network answers for a late issuer)

The text is being written now. The card network is called "the network" here. Sources: Mastercard Transaction Processing Rules 2.2.2 and 2.3 (read through a summarising tool when ruled; read as text by the coordinator on 30 December) and Visa documents (summary only).

#### D-064
- **Decision:** The stand-in values and the later message telling the issuer what was decided (the "advice") are invented on a public outline (S1).
- **Chosen:** House values as run parameters and a house advice record. No value rests on the outline.
- **Rejected:** not stated in the page.
- **Rests on:** Mastercard and Visa rules read through a summarising tool; 2.2.2 and 2.3 later read as text. They say nothing of an advice.
- **Departs from the source?** not stated in the page. The advice is not in the manual.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** The values are parameters. For the advice, not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.3 (S1); `v6/text/NOTES.md`

#### D-065
- **Decision:** A late issuer is shown by an answer time written on the request, and comparing it with a timer stands for the race between issuer and network (S2).
- **Chosen:** Compare the time with the timer. "Both answered" is excluded by construction and never attacked.
- **Rejected:** A separate answer record.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** An answer record needs a second log and two more record kinds.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.3 (S2)

#### D-066
- **Decision:** The network may approve for an account that has no credit left or is not open (S3).
- **Chosen:** Yes; the network cannot see the issuer's books.
- **Rejected:** not stated in the page.
- **Rests on:** house rule. Rule 2.2.2 (issuer liable for stand-in approvals) read as text on 30 December.
- **Departs from the source?** not stated in the page.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.3 (S3); `v6/text/NOTES.md`

#### D-067
- **Decision:** A lost advice stays lost until the clearing arrives, which is posted in full and flagged (S4).
- **Chosen:** As stated; no hold exists until then.
- **Rejected:** not stated in the page.
- **Rests on:** house rule. The manual makes the issuer liable for every stand-in approval (read as text), which supports the outcome.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.3 (S4); `cite-other/REPORT.md` missing 8

#### D-068
- **Decision:** The defaults are a 2,000 ms answer timer, $200 for one stand-in approval, $500 per account per day and five approvals per account per day (S5).
- **Chosen:** Four run parameters (`STANDIN_TIMER_MS`, `STANDIN_MAX_AMOUNT`, `STANDIN_DAY_SUM`, `STANDIN_DAY_COUNT`).
- **Rejected:** not stated in the page.
- **Rests on:** house rules with no source. The manual read as text has no timer value and no US credit limit. Visa's reported timer, read in summary only, is 10 s (US) and 5 s (Europe).
- **Departs from the source?** Yes from Visa's reported timer. The manual sets limits by transaction category code, with network defaults an issuer may not go below; the default values are not in it.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** Parameters.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.3 (S5); `sk-stand-in/evidence/examples_head.md`; `v6/text/NOTES.md`

#### D-069
- **Decision:** A late request that a higher request number overtook is declined although nobody answered it (S6).
- **Chosen:** Decline it.
- **Rejected:** Approve it.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** Approving needs a list of numbers and more bytes than the authorization record has free.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.3 (S6)
- **Note:** `v6/RULINGS-V6.md` names S1 to S5 only. `RULINGS-LIST.md` records S1 to S8 as accepted.

#### D-070
- **Decision:** Stand-in's daily limits start again at the settlement step that closes a day, so one UTC day can get up to two sets if a midnight TICK is missing (S7).
- **Chosen:** Reset at the settlement step.
- **Rejected:** Store the day (a false time stamp could then reset the limits).
- **Rests on:** house rule with no source.
- **Departs from the source?** The manual's debit limits (read as text) accumulate over days 1 to 4; here each day starts at zero.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.3 (S7); `v6/text/NOTES.md`
- **Note:** Stated weakness: in a normal stream the counters are only tested at checkpoints inside a day.

#### D-071
- **Decision:** The manifest counts the advices (S8).
- **Chosen:** Count them, as payments are counted.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.3 (S8)

#### D-072
- **Decision:** Stand-in is decided inside the network's processing step, from the network's own counters, with no copy of the issuer's figures and no repair of a lost message.
- **Chosen:** Answer time on the request, network-owned counters, the advice as one more record.
- **Rejected:** Issuer state or an answer record to decide the race. A copy of the issuer's figures.
- **Rests on:** house design with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.3; `rulings/sk-rules-texts.md`
- **Note:** Accepted as part of taking the stand-in text, not as a question of its own.

#### D-073
- **Decision:** A late request on an account with a request limit counts toward the limit, and the network's answer stands.
- **Chosen:** Count it; the network does not know the issuer's limit.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.6; `v6/RULINGS-V6.md`

#### D-074
- **Decision:** A stand-in approval the issuer is never told of puts no hold on the account and never expires.
- **Chosen:** It stays pending, with no hold.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.6; `v6/RULINGS-V6.md`

#### D-075
- **Decision:** A repeated late request from before the limit is still counted by the limit, although the stand-in draft said a repeat changes nothing.
- **Chosen:** Except the limit's six bytes from "change nothing" (`STANDIN-051`).
- **Rejected:** Keep the draft's line, which contradicts `LIMIT-020`.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v6/text/NOTES.md`

#### D-076
- **Decision:** Version 6 applies to a whole run; a running year cannot change into it.
- **Chosen:** The only mid-year change stays 4 to 5.
- **Rejected:** A change from 5 to 6 (listed as a question for Julian).
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v6/RULINGS-V6.md`

#### D-077
- **Decision:** The card-network text is graded as read in part, no value rests on it, and no card network is named in a requirement line.
- **Chosen:** As stated.
- **Rejected:** Keep the draft's statement that no published text could be opened (it was wrong).
- **Rests on:** Mastercard rules 2.2.2 and 2.3.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v6/RULINGS-V6.md`; `cite-other/REPORT.md` row 32
- **Note:** Pages differ on how the rules were read: `v6/RULINGS-V6.md` says read in summary; `v6/text/NOTES.md` (30 December) says read as text.

#### D-078
- **Decision:** The three cases in which the network answers (issuer unavailable, request not deliverable, answer too late) are all modelled as one late answer.
- **Chosen:** One late answer.
- **Rejected:** not stated in the page.
- **Rests on:** Mastercard's definition of the stand-in service, read as text.
- **Departs from the source?** Yes. The manual has three cases. It also allows another provider named by the issuer to answer, which is not modelled.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v6/text/NOTES.md`

#### D-079
- **Decision:** No card verification checks are made during stand-in.
- **Chosen:** Leave them out.
- **Rejected:** not stated in the page.
- **Rests on:** Mastercard rule 2.2.2 (card verification codes and chip cryptogram are still checked in stand-in), read as text.
- **Departs from the source?** Yes.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v6/text/NOTES.md`; `cite-other/REPORT.md` missing 8

#### D-080
- **Decision:** A late request sent to the wrong issuer is answered "wrong route", not by stand-in.
- **Chosen:** Response code 4.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-stand-in/FOR-INSPECTOR.md`

#### D-081
- **Decision:** A stand-in approval beyond the account's 16-entry decision log uses up the daily limits, although it is never logged or sent out and ends declined.
- **Chosen:** It counts.
- **Rejected:** Only a logged approval counts.
- **Rests on:** the draft's own rule; no outside source.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-stand-in/FOR-INSPECTOR.md`; `sk-stand-in/model-a/FORKS.md`
- **Note:** The model writer calls this surprising.

#### D-082
- **Decision:** The day before the data range shares its stand-in limits with the first day.
- **Chosen:** Share.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-stand-in/FOR-INSPECTOR.md`

#### D-083
- **Decision:** Some stand-in inputs are accepted but not used, and two legs that disagree on a stand-in approval are not counted as a reconciliation break.
- **Chosen:** Range-check the advice amount and ignore it; ignore the answer time on the second-leg record; no break count.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-stand-in/FOR-INSPECTOR.md`

### Version 7: reversal and clearing in parts

The text is being written now. All entries rest on Mastercard Transaction Processing Rules, edition of 9 June 2026. The coordinator read rules 2.5 to 2.11 from a text copy on 30 December (`v7/RULINGS-V7.md`). The text author read it too and differs on several points (`v7/text/NOTES.md`, listed under D-101). `RULINGS-LIST.md` 2.1 had asked that Julian open the rules first; `v7/RULINGS-V7.md` reports that he saved the file and the coordinator read it. The sixth of the 30 December answers is D-030.

#### D-084
- **Decision:** A posted part or a partial reversal does not restart the hold period on what is still held (L7; first answer of 30 December).
- **Chosen:** No renewal; the period runs once.
- **Rejected:** A posted part renews the period (the first draft).
- **Rests on:** rules 2.9 and 2.10.1.1, read as text. No single sentence says it: inferred from the two together.
- **Departs from the source?** no, as read.
- **Who decided:** Julian, by accepting the recommendation on 30 Dec 2026 ("I agree with each of your recommendations on those 6 questions.")
- **Cost to reverse:** Needs no new byte.
- **Detail in:** `v7/RULINGS-V7.md`; `rulings/RULINGS-LIST.md` 2.1 (L7); `cite-other/REPORT.md` row 40
- **Note:** L7 was accepted on 28 December on condition that the source was read. Rule 2.10.1.1 also refers to rule 3.15.1, which counts from the latest approval date (`v7/text/NOTES.md`).

#### D-085
- **Decision:** A merchant cannot extend a hold with an additional preauthorization (third answer).
- **Chosen:** Leave it out and name it as given up.
- **Rejected:** Model rule 2.9.
- **Rests on:** rule 2.9, read as text.
- **Departs from the source?** Yes. Rule 2.9 is what renews a period in the manual.
- **Who decided:** Julian, by accepting the recommendation on 30 Dec 2026
- **Cost to reverse:** not stated in the page. Named as a possible later area.
- **Detail in:** `v7/RULINGS-V7.md`; `cite-other/REPORT.md` missing 4

#### D-086
- **Decision:** A reversal message carries the total reversed so far, not the amount that remains (fourth answer).
- **Chosen:** Total reversed, so a repeated or reordered message does no harm and zero is never ambiguous.
- **Rejected:** Carry the remaining amount, as the manual does.
- **Rests on:** rule 2.11, read as text.
- **Departs from the source?** Yes, stated as a departure.
- **Who decided:** Julian, by accepting the recommendation on 30 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v7/RULINGS-V7.md`

#### D-087
- **Decision:** A part submitted after the part marked final is posted in full and flagged, not refused (fifth answer).
- **Chosen:** Post with `AFTER_END`; a claim is never lost.
- **Rejected:** Refuse it.
- **Rests on:** rule 2.10.1.1 says none may be submitted; read as text. Rule 3.15.1 (text author) says an issuer must accept some late presentments.
- **Departs from the source?** Yes. The manual forbids the merchant to send it.
- **Who decided:** Julian, by accepting the recommendation on 30 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v7/RULINGS-V7.md`; `v7/text/NOTES.md`

#### D-088
- **Decision:** An approval counts as one purchase for each settlement step that posts to it, however many parts that step posts (L8).
- **Chosen:** Count once per step.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.1 (L8); `v7/text/NOTES.md`
- **Note:** The two halves of L8 disagree. Its reason is "one approval is one purchase, however it clears"; its rule counts per step, so an approval cleared in two steps counts twice. The text author found that the size bound (D-090) only fits the per-step rule, follows it, and marks this as a fork for Julian.

#### D-089
- **Decision:** Version 7 keeps the single hold period (`HOLD_DAYS`, default 7) for every approval (second answer).
- **Chosen:** No mark for estimate or final; no 30-day period.
- **Rejected:** Two periods, as the manual has.
- **Rests on:** rule 2.8, read as text.
- **Departs from the source?** Yes: the manual has 30 days for a preauthorization and 7 for a final authorization.
- **Who decided:** Julian, by accepting the recommendation on 30 Dec 2026
- **Cost to reverse:** A mark on the record and a second parameter. Named as a possible later area.
- **Detail in:** `v7/RULINGS-V7.md`
- **Note:** `v7/text/NOTES.md`: rule 2.8 footnote 3 also leaves an installment billing preauthorization without a time limit.

#### D-090
- **Decision:** An approval has at most 32 parts and an account at most 2,047 approvals (L9).
- **Chosen:** Those bounds, so a 16-bit purchase count cannot overflow; the one-year set uses 1,024 approvals instead of 2,048.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.1 (L9); `v7/RULINGS-V7.md`

#### D-091
- **Decision:** Reversal and parts get their own version, record kind and storage bits, and their worked examples are worked by hand.
- **Chosen:** As stated.
- **Rejected:** Expected values that came from a model and were only read through.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.1; `v7/RULINGS-V7.md`
- **Note:** The draft's weakness, as stated: six planted misreadings pass every invariant.

#### D-092
- **Decision:** When nothing is left to hold, the approval ends as "cleared" if anything was posted, else as "reversed".
- **Chosen:** That rule.
- **Rejected:** The draft also gives both states for that case.
- **Rests on:** the draft's own rule; no outside source.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-approval-life/FOR-INSPECTOR.md`

#### D-093
- **Decision:** A part posted to an approval that is still pending ends the approval, whether the part is final or not.
- **Chosen:** It ends it.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-approval-life/FOR-INSPECTOR.md`

#### D-094
- **Decision:** The "after the end" flag also marks a posting after the approval was already cleared or reversed, including an ordinary part that the final one overtook; a second final part is marked by a storage bit, not a flag.
- **Chosen:** As stated.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-approval-life/FOR-INSPECTOR.md`

#### D-095
- **Decision:** A part that arrives in the last window of the hold period is posted, and the rest of the hold expires in the same step.
- **Chosen:** As stated.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-approval-life/FOR-INSPECTOR.md`

#### D-096
- **Decision:** A repeat under a part number already used is dropped, even if the repeat says "final" and the first did not.
- **Chosen:** Drop it.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-approval-life/FOR-INSPECTOR.md`

#### D-097
- **Decision:** The manual's 60-minute deadline to release a hold after a reversal is met only where the settlement period is at most 3,600 seconds, and the text claims no more.
- **Chosen:** State that limit. The default period is 3,600 s.
- **Rejected:** not stated in the page.
- **Rests on:** rule 2.11.2, read as text.
- **Departs from the source?** Yes for runs with a longer settlement period (allowed up to 86,400 s).
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v7/RULINGS-V7.md`; `cite-other/REPORT.md` missing 6

#### D-098
- **Decision:** The version 7 text is written first as if it followed version 5, then moved onto version 6, where the rules for parts on stand-in approvals are added.
- **Chosen:** Two steps.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source (work order).
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v7/RULINGS-V7.md`

#### D-099
- **Decision:** Version 7 applies to a whole run; the mid-year change stays 4 to 5.
- **Chosen:** Whole run.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v7/RULINGS-V7.md`

#### D-100
- **Decision:** The version 7 design is written as new documents beside version 4's, which keep their section numbers.
- **Chosen:** A new set `approval-parts-*`.
- **Rejected:** Extend the version 4 documents.
- **Rests on:** engineering choice, no outside source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v7/text/NOTES.md`

#### D-101
- **Decision:** The generated data has merchants who end a split clearing properly (a final part, or a reversal of the rest) and merchants who leave the rest to expire.
- **Chosen:** Both kinds.
- **Rejected:** Only proper ones.
- **Rests on:** rule 2.10.1.1, read as text.
- **Departs from the source?** Yes for the second kind of merchant, at least on preauthorizations.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v7/RULINGS-V7.md`; `v7/text/NOTES.md`
- **Note:** Disagreements between the two pages. (1) The rulings page says a merchant must send a reversal after a last non-final part; the text author says the manual writes that duty for preauthorizations only. (2) The page says reversals are spoken of before clearing only; the author says 2.10.1.1 is itself a reversal after parts cleared. (3) The page names rule 2.8 for the time frame; the author says it also refers to 3.15.1. (4) The author adds: release on partial marks is only "advised" in 2.10.1.1 while 2.8 and 2.11.2 say "must"; "more may follow" for code 1403 is the page's own gloss; 2.7 (presented equals authorized) stands beside partial clearing of final authorizations with no rule about the sum.

### Interest (planned as version 8; draft text, not built)

The draft was accepted on 28 December with conditions. It must still be renumbered, reworked for clearing in parts and inspected again. Regulation Z was read as text by the citation audit.

#### D-102
- **Decision:** Interest is charged on daily balances including new purchases, added once per closed day, with one truncating division per statement, on one balance; grace is lost at the due day and regained with the next cycle.
- **Chosen:** That method, with the rate in basis points.
- **Rejected:** No grace. Regaining grace within the cycle. A decimal daily rate. A carried remainder. A second statement slot. A balance per rate.
- **Rests on:** 12 CFR 1026.5 and 1026.54 with comments, read as text. The choice among lawful methods is the house's.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.4; `rulings/sk-rules-texts.md`
- **Note:** Accepted as part of taking the interest text.

#### D-103
- **Decision:** An account that pays in full pays no interest (I1).
- **Chosen:** A grace period.
- **Rejected:** No grace.
- **Rests on:** 12 CFR 1026.5(b)(2)(ii)(B), read as text.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** Without grace, four invariants and the loss-of-grace handling go.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.4 (I1)
- **Note:** `cite-other/REPORT.md` missing 9: a statement cut late should be a stated case, since grace is not lost if payment arrives within 21 days of delivery.

#### D-104
- **Decision:** While a balance is carried, new purchases cost interest from the day they are posted (I2).
- **Chosen:** Daily balance with new purchases.
- **Rejected:** Charge only the unpaid part.
- **Rests on:** 12 CFR 1026.54(a)(1) and comments, read as text.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.4 (I2)

#### D-105
- **Decision:** There is one balance and one interest rate for now, and nothing may claim that the payment allocation rule (1026.53) is met (I3).
- **Chosen:** One of each.
- **Rejected:** A second rate.
- **Rests on:** 12 CFR 1026.53(a), read as text.
- **Departs from the source?** The rule is not exercised: with one rate no run can show it kept or broken.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** A second account slot, a second statement slot and a new id plan.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.4 (I3)

#### D-106
- **Decision:** The minimum payment becomes 1% of the balance plus the interest (I4).
- **Chosen:** 1% plus interest. This also raises the late-fee cap (3,784 against 2,834 cents in one example).
- **Rejected:** Keep the minimum without interest (a balance could grow although every minimum is paid).
- **Rests on:** comment 53-1 leaves the amount to the issuer.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** Taking the minimum without interest makes the warning of 1026.7(b)(12)(ii) due.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.4 (I4) and 3.1

#### D-107
- **Decision:** Any rate from 0 to 100% is allowed, fixed when the account opens, and the generator's rate bands are invented (I5).
- **Chosen:** A rate per account.
- **Rejected:** One rate for the whole run.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** One run-wide rate would free two bytes of the authorization record and give less to test.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.4 (I5)

#### D-108
- **Decision:** The cardholder keeps the part of a cent left by the division (I6).
- **Chosen:** Truncate.
- **Rejected:** Carry the remainder.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** Four more bytes on the account record.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.4 (I6)

#### D-109
- **Decision:** A purchase posted by a settlement step that runs after midnight bears no interest for the days that step closes (I7).
- **Chosen:** Owed from the next day. It arises only when a TICK is missing.
- **Rejected:** Owed on the last closed day (the first draft).
- **Rests on:** house rule; comment 7(b)(5)-5 mentions posting-day practice.
- **Departs from the source?** It departs from the first draft; no departure from a published source is stated.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.4 (I7)

#### D-110
- **Decision:** Unpaid interest and late fees themselves bear interest (I8).
- **Chosen:** They do.
- **Rejected:** Exclude them.
- **Rests on:** comment 14(a)-4, read as text. Regulation Z does not forbid it; other law may.
- **Departs from the source?** no for Regulation Z. Other law was not examined.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** Excluding them needs a second balance.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.4 (I8)

#### D-111
- **Decision:** A statement without a grace period says there is no date by which paying avoids interest (I9).
- **Chosen:** Say it.
- **Rejected:** Say nothing.
- **Rests on:** 12 CFR 1026.7(b)(8) is the clause for statements with a grace period.
- **Departs from the source?** not stated in the page.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.4 (I9)

#### D-112
- **Decision:** Interest takes the last eight free bytes of the statement record (I10).
- **Chosen:** Take them.
- **Rejected:** A second statement slot.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** A later refund must be derived from other figures or take a second statement slot.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.4 (I10)

#### D-113
- **Decision:** Before building, the interest text gets rule names of its own, the credit-balance refund is settled first, an example must catch one rule that no example exposes yet (`STMT-120`), and if parts are built first it charges from the amount each step actually added.
- **Chosen:** Those four conditions.
- **Rejected:** Take the text as written (under clearing in parts it misses a second part and dates a whole purchase by its last part).
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.4
- **Note:** Stated weakness: only one invariant (V30) recomputes a sum, and only for cut statements.

#### D-114
- **Decision:** On the due day, the day's balance is added before the past-due test, so a late fee bears interest from the next day.
- **Chosen:** That order.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-interest/FOR-INSPECTOR.md`

#### D-115
- **Decision:** In a cycle with grace the interest sum is still collected, then dropped at the close; the statement shows 0; a 0% rate still keeps sums and marks.
- **Chosen:** As stated.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-interest/FOR-INSPECTOR.md`

#### D-116
- **Decision:** The statement calls the method "average daily balance (including new purchases)", also when grace is lost after a part payment, with no extra sentence.
- **Chosen:** That name alone.
- **Rejected:** A sentence of explanation (the draft's first expectation).
- **Rests on:** 1026.60(g), read as text; the audit says the name probably suffices.
- **Departs from the source?** no, "probably".
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-interest/FOR-INSPECTOR.md`; `cite-other/REPORT.md` row 53

#### D-117
- **Decision:** The statement shows the sum of daily balances, with no explanation of the balance and no telephone number.
- **Chosen:** The sum, which needs no third division.
- **Rejected:** An average balance (it would truncate).
- **Rests on:** 12 CFR 1026.7(b)(5), read as text.
- **Departs from the source?** Yes. It asks for an explanation, or the method's name with a telephone number for one.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-interest/FOR-INSPECTOR.md`; `sk-interest/REPORT.md`

#### D-118
- **Decision:** Year-to-date interest is counted by the statement's closing date, like fees.
- **Chosen:** By closing date.
- **Rejected:** not stated in the page.
- **Rests on:** comment 7(b)(6)-3.i allows forms; read as text.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-interest/FOR-INSPECTOR.md`

### Disputes (planned as version 9, now to be version 10; issuer's side only; sent back for rework)

On 28 December the text was sent back. The answers D1 to D13 below were accepted. The text must be reworked once against clearing in parts and interest, inspected again and built last. 12 CFR 1026.13 was read as text by the citation audit. Codes such as "D3" are question numbers; "D-003" style numbers are this register's entries.

#### D-119
- **Decision:** The disputes text is not taken as written: rework it once, inspect it again, build it last.
- **Chosen:** Send back.
- **Rejected:** Build it now (the related-fee recursion would be written twice).
- **Rests on:** house judgement, no outside source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.5
- **Note:** Stated weakness: the first text let a fee on a fee survive a fully upheld dispute, against 1026.13(e)(1); the repair is uninspected. It changes the number of slots, so no run can switch into it mid-year.

#### D-120
- **Decision:** A dispute is kept in slots of its own per account with deadlines stored as days; the disputed amount stays in the balance but is left out of the past-due test; with no verdict the cardholder is credited.
- **Chosen:** That design, with the verdict coming from the input stream.
- **Rejected:** Fields in the approval record. One slot per approval. Timer records. Provisional credit. The network's side.
- **Rests on:** 12 CFR 1026.13, read as text.
- **Departs from the source?** no, as far as stated.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.5; `rulings/sk-rules-texts.md`
- **Note:** Accepted only through the D questions; the text itself was sent back.

#### D-121
- **Decision:** The card network is left out, and the word "chargeback" is never used (D1).
- **Chosen:** Issuer's side only.
- **Rejected:** Model the network's side.
- **Rests on:** no current Mastercard Chargeback Guide could be opened (only the 2018 edition).
- **Departs from the source?** not stated in the page.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** The rules stand either way; row 8 of the landing order names chargebacks and needs an edit.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.5 (D1); `cite-other/REPORT.md` row 75

#### D-122
- **Decision:** Disputes are not built before interest (D2).
- **Chosen:** Interest first.
- **Rejected:** Disputes first (the draft's reason, to come after the late fee, is met: the late fee is version 3).
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** Build order.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.5 (D2)

#### D-123
- **Decision:** If no verdict is given in time, the disputed amount is credited in full (D3).
- **Chosen:** Silence credits.
- **Rejected:** Let the dispute lapse.
- **Rests on:** 12 CFR 1026.13 and comment 13(c)(2)-2, read as text.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** A lapse would need another ending.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.5 (D3)

#### D-124
- **Decision:** While an item is disputed, the minimum payment on the balance without that item is still owed (D4).
- **Chosen:** Recompute the minimum without the item.
- **Rejected:** Take the whole disputed amount off the minimum.
- **Rests on:** 12 CFR 1026.13(d)(1), read as text; the reading between the two is the house's.
- **Departs from the source?** not stated in the page.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** The other reading reworks some twenty examples.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.5 (D4)

#### D-125
- **Decision:** A purchase may be disputed before any statement shows it (D5).
- **Chosen:** Allow.
- **Rejected:** Refuse.
- **Rests on:** house rule. 1026.13(b)(1) times the 60 days from the statement.
- **Departs from the source?** not stated in the page.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** Refusing needs its own response code and protects nothing.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.5 (D5)

#### D-126
- **Decision:** The draft's use of one approval byte and one statement flag bit for disputes is not accepted as designed (D6).
- **Chosen:** Redesign.
- **Rejected:** Keep it (the byte cannot name parts, and the bit is also interest's).
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.5 (D6) and 5
- **Note:** On 30 December that approval byte was given to the refund area (D-153).

#### D-127
- **Decision:** Unauthorized use may be claimed at any time; the 60-day limit applies to billing errors only (D7).
- **Chosen:** As stated.
- **Rejected:** Apply 60 days to all claims.
- **Rests on:** 12 CFR 1026.13(b)(1) and 1026.12(b), read as text.
- **Departs from the source?** not stated in the page.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.5 (D7)

#### D-128
- **Decision:** A purchase can be disputed once only (D8).
- **Chosen:** One dispute per purchase.
- **Rejected:** Several.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** Several need a common bound on the disputed amounts.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.5 (D8)

#### D-129
- **Decision:** When a late fee is judged again after a credit, payments made after the due day but before the next statement cut count (D9).
- **Chosen:** Count them; it favors the cardholder.
- **Rejected:** Do not count them.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.5 (D9)

#### D-130
- **Decision:** A late fee credited back in full does not make the next late fee a repeat (D10).
- **Chosen:** No repeat; it favors the cardholder.
- **Rejected:** Still charge the repeat amount.
- **Rests on:** comment 52(b)(1)(ii)-1.i, read as text, would allow the repeat.
- **Departs from the source?** It asks for less than the comment allows.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.5 (D10); `sk-disputes/REPORT.md`
- **Note:** `sk-disputes/FOR-INSPECTOR.md` fork 7 takes the opposite reading (a credited fee still makes the next one a repeat). The ruling D10 is the later one.

#### D-131
- **Decision:** All that is still owed of an earlier related late fee may be held back while a dispute is open (D11).
- **Chosen:** Hold back all.
- **Rejected:** Tell a claim of one cent from a claim of everything.
- **Rests on:** house rule; 1026.13(d)(1) is the context.
- **Departs from the source?** not stated in the page.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.5 (D11)

#### D-132
- **Decision:** All of a later repeat fee above the first-fee amount may be held back while a dispute is open (D12).
- **Chosen:** Hold back the excess.
- **Rejected:** Separate by the size of the claim.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.5 (D12)

#### D-133
- **Decision:** The past-due mark stays after a credit shows that the smaller minimum had in fact been met (D13).
- **Chosen:** Keep the mark, for now.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.5 (D13)
- **Note:** Stated: it is the one reading against the cardholder, and is harmless only while nothing reports from the mark.

#### D-134
- **Decision:** An upheld or unanswered dispute also credits the late fee that the disputed amount caused, and that fee is left out of the required minimum while the dispute is open.
- **Chosen:** "Caused" means what the past-due test would not have charged without the credited amount, not the whole fee; fees are recomputed statement by statement.
- **Rejected:** Leave related charges for later (the first draft).
- **Rests on:** 12 CFR 1026.13(d)(1), (e)(1) and comments 13(c)(2)-2, 13(d)(1)-3, read as text.
- **Departs from the source?** no. The first draft did.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-disputes/FOR-INSPECTOR.md`; `sk-disputes/REPORT.md`; `cite-other/REPORT.md` missing 1

#### D-135
- **Decision:** A later verdict can credit fee money that an earlier one opened up; a fee charged during a dispute is capped by the reduced minimum; a claim upheld for less than the disputed amount credits only that amount.
- **Chosen:** As stated.
- **Rejected:** not stated in the page.
- **Rests on:** house rules; 1026.52(b)(2)(i) is the context for the cap.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-disputes/FOR-INSPECTOR.md`

#### D-136
- **Decision:** A verdict names no approval and may arrive before its claim; a verdict held from an earlier window is judged by the last day of the step that takes the claim in; a refused claim keeps only its state.
- **Chosen:** As stated.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-disputes/FOR-INSPECTOR.md`

#### D-137
- **Decision:** The date of a credit made by a verdict is stored nowhere and shown on no statement.
- **Chosen:** Store no date.
- **Rejected:** Store it (waits for interest, which needs it).
- **Rests on:** 12 CFR 1026.7(b)(3), read as text.
- **Departs from the source?** Unclear: two pages disagree. `sk-disputes/FOR-INSPECTOR.md` says 1026.7(b)(3) asks for the date; `sk-disputes/REPORT.md` says it does not ask for it here.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** those two pages

#### D-138
- **Decision:** Each account has 8 dispute slots by default, and 0 is allowed.
- **Chosen:** A run parameter `D`.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** A parameter, though it changes the number of slots.
- **Detail in:** `sk-disputes/FOR-INSPECTOR.md`

#### D-139
- **Decision:** The issuer charges the cardholder nothing for unauthorized use.
- **Chosen:** No liability imposed.
- **Rejected:** not stated in the page.
- **Rests on:** 12 CFR 1026.12(b) sets the most that may be charged (the lesser of $50 and what was obtained before notice), read as text.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `cite-other/REPORT.md` row 71

#### D-140
- **Decision:** The cardholder's claims and defences against the issuer about a merchant (1026.12(c)) are only partly modelled: the required good-faith attempt with the merchant, and the exceptions to the $50 and distance limits, are not.
- **Chosen:** Not modelled.
- **Rejected:** not stated in the page.
- **Rests on:** 12 CFR 1026.12(c)(3), read as text.
- **Departs from the source?** Yes in what is left out.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `cite-other/REPORT.md` row 72

### Merchant refunds (expected rules version 9; decision draft; rules text not started)

A refund is money a merchant gives back for a purchase. The decision draft is `docs/intent/gym/card-year/decisions/refunds.md` on the code branch `cc/sk-refunds` (`59498dc7`); a second, sceptical reading (`sk-refunds/REVIEW.md`, 30 December) gave "accept with changes". The coordinator's readings after it (`sk-refunds/RULINGS-REFUNDS.md`, "After the fresh reading") are included below; the draft itself has not yet been revised to match. Its ten questions (§6) are D-142 to D-151, marked "Q1" to "Q10". Sources as the author's report gives them: 12 CFR 1026.12(e), 1026.11(a), 1026.7(b)(3) and 1026.54 read as text; the Mastercard rules 2.13, 3.14, 3.15 and refund passages read as text in part; the Chargeback Guide not opened. **No source that was read says whether a refund counts toward the minimum payment or the grace period.**

#### D-141
- **Decision:** Merchant refunds are an area of their own, built after interest and before disputes (L5).
- **Chosen:** Own place in the order.
- **Rejected:** Leave them without a place (no area had them).
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.1 (L5) and 2.6; `sk-refunds/RULINGS-REFUNDS.md`

#### D-142
- **Decision:** Each refund gets a numbered record of its own, with a fixed number of places per account (`F`); a refund beyond the last place is rejected and **not credited**; the statement lists refunds from those records (Q1).
- **Chosen:** A slot per refund; no new statement byte. The default of `F` follows from the generated refund rate and the length of the run (the draft's bare 64 was dropped after the second reading).
- **Rejected:** Refund total on the approval. A refund number on the account record. A clearing marked as going the other way. (For the statement: derive by subtraction, a flag bit, or a second statement slot.)
- **Rests on:** the statement must show each credit (1026.7(b)(3), read as text), and nothing else has room. The second reader calls this reason weak, since payments are already shown as one total; the better reasons are recognising repeats and checking each refund.
- **Departs from the source?** Yes for the refund beyond the last place: 12 CFR 1026.12(e)(2) requires the credit. No generated stream does this.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** Expensive: table layout, statement rule and what disputes read all change.
- **Detail in:** `sk-refunds/REPORT.md` question 1; `sk-refunds/REVIEW.md` sections 3 and 5; `sk-refunds/RULINGS-REFUNDS.md`
- **Note:** The number of slots changes, so no run can change into this version mid-year.

#### D-143
- **Decision:** A refund arrives only as a finished, cleared transaction, with no refund authorization and no pending credit (Q2).
- **Chosen:** Cleared only, stated as a departure.
- **Rejected:** Authorize first, then clear.
- **Rests on:** Mastercard rule 2.13.2 (the authorization releases no money), read as text.
- **Departs from the source?** Yes. Rules 2.13.1 and 3.3.1 require online authorization of a refund in the United States (dual message system) since 1 October 2025, with exceptions; 2.13.2 also requires a pending credit to be shown. **The manual disagrees with itself:** a table in 3.14.1 still allows completion without authorization. The second reader infers that the two rules are current and the table is old wording; a specialist should confirm it.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** Moderate: a second message and a pending state; there is room for both.
- **Detail in:** `sk-refunds/REPORT.md` question 2 and "Claims rested on and not verified"; draft §1 and §3 question 2

#### D-144
- **Decision:** A refund that names no purchase is still credited (Q3).
- **Chosen:** Credit it, with no mark.
- **Rejected:** Set it aside as a rejected record.
- **Rests on:** rule 2.13.1 recommends the link to the purchase and does not require it; read as text.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** Cheap: one check at intake.
- **Detail in:** `sk-refunds/REPORT.md` question 3; draft §3 question 3

#### D-145
- **Decision:** Every refund is credited in full and at once, and marked, in each of four cases: larger than the purchase; purchase never posted; purchase expired; purchase declined (Q4).
- **Chosen:** Credit, with marks `OVER_REFUNDED` or `NOT_POSTED`.
- **Rejected:** Credit only up to what was posted. Hold it until something is posted. Refuse. The real-world alternative named after the second reading: the issuer holds or reviews the credit.
- **Rests on:** 12 CFR 1026.12(e)(2) ("the amount of the refund") and the return-shipping exception of rule 3.14.1, read as text. That the money has reached the issuer with the clearing is the author's reading of 2.13.2, not a sentence in it.
- **Departs from the source?** not stated in the page.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** Moderate: a held refund needs a queue or a refusal that somebody follows up.
- **Detail in:** `sk-refunds/REPORT.md` question 4; draft §3 question 3

#### D-146
- **Decision:** A refund is not a payment: the minimum payment stays due unless the refund leaves less than the minimum owed on that statement (Q5).
- **Chosen:** The past-due test asks for the lesser of the minimum and what is left of the statement.
- **Rejected:** Ignore refunds (an account whose only purchase was fully refunded would pay a late fee while owing nothing). Count every refund like a payment.
- **Rests on:** **no law and no network rule.** The author found no source. The second reader found one: a large issuer's (Discover) public help page says a refund does not count toward the minimum while a balance is carried. Only that one page was confirmed. Regulation comments that speak of "payments and other credits" point the same way (a reading).
- **Departs from the source?** no source to depart from. The late fee stays within 1026.52(b)(2)(i)(A).
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** Cheap in bytes, but every fee and every example around a refund changes.
- **Detail in:** `sk-refunds/REPORT.md` question 5; draft §3 question 4

#### D-147
- **Decision:** A statement never requires more than the account still owes, and every refund lowers what the last statement asks for except the part whose purchase was posted in the current billing cycle (Q6, changed after the second reading).
- **Chosen:** (a) The requirement is capped at what is owed. (b) Only the part of a refund whose purchase was posted in the current cycle is "new". All else, a refund naming no purchase included, is "old" and eases the last statement (late fee and grace period).
- **Rejected:** As first drafted: a refund that fits no purchase counted as new, so an account owing nothing, or in credit, could still pay a 2,500-cent late fee. Every refund lowers the statement. No refund does. Compare only with what is still owed, with no old/new split.
- **Rests on:** **no source; no old/new split was found in any issuer's practice.** A house rule argued from worked cases. "For the specialist first."
- **Departs from the source?** no source to depart from.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** Cheap in layout, costly in results: fees, interest and examples change.
- **Detail in:** `sk-refunds/RULINGS-REFUNDS.md` "After the fresh reading"; `sk-refunds/REVIEW.md` section 4; draft §3 question 4
- **Note:** Known weakness, taken in the cardholder's favor: a merchant who leaves out the link lets a cardholder buy and return in one cycle and owe no minimum. A refund of a new, linked purchase still does not help: a fee can be charged although the balance fell.

#### D-148
- **Decision:** A late fee and interest charged before the refund arrived stay charged (Q7).
- **Chosen:** They stay.
- **Rejected:** Give them back.
- **Rests on:** 12 CFR 1026.13(e)(1) gives related charges back for a billing error, and a return corrects none; 1026.12(e)(2) asks for the amount of the refund. Read as text.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** Expensive: needs a recount over earlier statements.
- **Detail in:** `sk-refunds/REPORT.md` question 7; draft §3 question 4

#### D-149
- **Decision:** A refund counts from the day the issuer receives it, not from the day the goods went back (Q8).
- **Chosen:** Day of receipt (credited by the step that ends its window).
- **Rejected:** Day of return.
- **Rests on:** comment 12(e)(2)-1 measures from receipt; read as text.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** Expensive once interest runs (closed days would be reopened).
- **Detail in:** `sk-refunds/REPORT.md` question 8; draft §3 and §4

#### D-150
- **Decision:** An account put in credit by a refund simply stays in credit (Q9).
- **Chosen:** Carried for now; a payout after six months as the next small version.
- **Rejected:** Payout after six months now. Payout on request.
- **Rests on:** nothing is lost meanwhile and each statement shows it. 12 CFR 1026.11(a), read as text.
- **Departs from the source?** Yes, against 1026.11(a)(2) and (3), and refunds make it more common (see D-003).
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** Cheap to moderate.
- **Detail in:** `sk-refunds/REPORT.md` question 9; draft §3 question 6

#### D-151
- **Decision:** A merchant cannot take back a refund sent by mistake (Q10).
- **Chosen:** Not possible, stated.
- **Rejected:** Allow a reversal of a refund.
- **Rests on:** rules 2.11.1 and 2.13 allow it only for clerical errors within one calendar day; read as text.
- **Departs from the source?** Yes: the manual allows that correction. A duplicate under a second number is credited twice.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** Moderate: one record kind and a debit that is no purchase.
- **Detail in:** `sk-refunds/REPORT.md` question 10; draft §4

#### D-152
- **Decision:** Merchant refunds take the next free rules version and record kind when they land, expected to be version 9 and kind 11; disputes then take version 10.
- **Chosen:** "Next free at landing". The table of numbers keeps record kinds 9 and 10 for disputes; tokens, pencilled at 11, take the next. No response code, approval status bit or statement byte.
- **Rejected:** The 28 December table as written (disputes version 9, kind 11 pencilled for tokens).
- **Rests on:** house rule: numbers follow landing order.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-refunds/RULINGS-REFUNDS.md`; `sk-refunds/REVIEW.md` section 5

#### D-153
- **Decision:** One spare byte of the approval record (byte 51) is kept for the refund area; version 7 leaves it free.
- **Chosen:** Refunds hold the claim. It is not offered to disputes as the start of their 60 days (for a purchase cleared in parts that would start the clock too early for later parts).
- **Rejected:** Leave the byte to the disputes draft. Keep it for reversal and parts, which the current tree does (version 7 does not need it).
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-refunds/RULINGS-REFUNDS.md`; `sk-refunds/REVIEW.md` section 5; `v7/text/NOTES.md`
- **Note:** Whether refunds need this byte at all, now that question 6 has changed, is left to the draft's revision.

#### D-154
- **Decision:** The draft fixes some cases outside its ten questions: a refund never touches the approval it names (hold and posted amount stay); a second refund in a used slot has no effect; a refund naming another account's approval is rejected; an account not open is still credited; no temporary hold is put on refunded money; the merchant's deadlines are not enforced.
- **Chosen:** As stated.
- **Rejected:** not stated in the page, except as alternatives per case in draft §3 question 3.
- **Rests on:** house rules; the manual allows an issuer a temporary hold (2.13.2).
- **Departs from the source?** The draft lists these as "given up", including the clocks of 1026.12(e)(1) and of the manual, which the merchant owes.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** draft §3 question 3 and §4 "What is given up"; `sk-refunds/RULINGS-REFUNDS.md`
- **Note:** After the second reading, also to be written in: no mid-year change into this version; a refund and a dispute on one item must not be subtracted twice; a refund arriving between two parts; the fee and past-due checks on a stream with a missing TICK; 1026.13(a)(4) ("a missing credit is a billing error") is read narrowly.

### Front of the path: how a card was presented (draft, not built)

Ruled as a decision now; to be built after stand-in and before disputes. Per `sk-front-of-path`: two web payment specifications and RFC 2104 were opened as text; the Mastercard rules, the ISO message schema and the EMV chip books were not opened for this draft.

#### D-155
- **Decision:** A request says whether chip, stripe or typed number was used, as outcomes the data generator plays, with a keyed check value the software recomputes; no card commands or authentication messages are modelled (F1).
- **Chosen:** Outcome model with evidence.
- **Rejected:** Labels alone. A protocol simulator. (The draft's parent also proposed that the check happen at intake and processing see only a flag.)
- **Rests on:** house rule. EMV books not opened.
- **Departs from the source?** It departs from the parent document's proposed house rule H9. No published source stated.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 4.1 (F1); `sk-front-of-path/REPORT.md`

#### D-156
- **Decision:** The processing path may recompute a house-made keyed hash, not just read a flag; it is labelled neither EMV nor secure (F2).
- **Chosen:** Recompute it; measure the cost.
- **Rejected:** A flag written by the generator or an earlier adapter (a flag could never be wrong).
- **Rests on:** RFC 2104, read as text.
- **Departs from the source?** Yes. The 8-byte value is shorter than RFC 2104 advises. It also does not cover merchant category, issuer or time.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 4.1 (F2); `rulings/decision-drafts.md`

#### D-157
- **Decision:** A request with no proof (swiped, typed, on file) may be approved on credit alone and is recorded as "claimed" (F3).
- **Chosen:** Approve on credit.
- **Rejected:** Limits by entry method now.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** Limits by entry method can follow as a new version.
- **Detail in:** `rulings/RULINGS-LIST.md` 4.1 (F3)

#### D-158
- **Decision:** The front of the path moves ahead of disputes and tokens, and acquirers are split off from it (F4).
- **Chosen:** Move it, split acquirers off, change both parent documents.
- **Rejected:** Leave acquirers last "as the parent has it" (the parent ties them to this area).
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 4.1 (F4)

#### D-159
- **Decision:** A failed online authentication sends no authorization request (F5).
- **Chosen:** Send none; count it in the manifest.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 4.1 (F5)

#### D-160
- **Decision:** The front of the path takes ten bytes of the request and one byte of the approval record (F6).
- **Chosen:** Take them. One bit is left for tokens.
- **Rejected:** Keep that approval byte free for reusing slots later.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** Slot layout; approval life can then not reopen slot reuse with that byte.
- **Detail in:** `rulings/RULINGS-LIST.md` 4.1 (F6)

#### D-161
- **Decision:** Before building: stand-in must refuse what the presentment check refused; the second card number goes into the checked message now; the key is a fixed named constant.
- **Chosen:** Those amendments.
- **Rejected:** The draft as written, under which a forged request on a late issuer would be approved.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 4.1
- **Note:** A card transaction counter becomes close to impossible to add later, since interest takes the only free issuer bytes of the authorization record.

#### D-162
- **Decision:** Swiped-card data is reduced: no track data, every swipe is treated as a chip fallback, and a phone wallet is not an entry method.
- **Chosen:** As stated.
- **Rejected:** Full track data; a "wallet token" entry method.
- **Rests on:** house rule with no source.
- **Departs from the source?** It departs from the parent document's proposed house rules H7, H8 and H10.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-front-of-path/REPORT.md`

### Tokens and virtual card numbers (draft, put off)

On 28 December the draft was sent back: rule it after the front of the path. The answers T1 to T5 are the accepted answers to its questions. EMVCo's token framework was not opened, so every number rule is a house rule. A clearing carries no card number in this design, so two tokens of one account cleared against each other cannot be expressed.

#### D-163
- **Decision:** It is enough that the software checks card number against account while the input already names the account (T1).
- **Chosen:** Yes, said plainly; nothing may say the pipeline swaps a token for the account.
- **Rejected:** A true swap (needs a stage in front of the engine).
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** A stage in front of the engine.
- **Detail in:** `rulings/RULINGS-LIST.md` 4.2 (T1)

#### D-164
- **Decision:** Each account gets two tokens and one virtual card to start (T2).
- **Chosen:** Two and one, accepting that the authorization record is then full (3 bytes free).
- **Rejected:** A larger number.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 4.2 (T2)

#### D-165
- **Decision:** When the issuer is late, the network declines a virtual card whose controls it cannot see (T3).
- **Chosen:** Decline.
- **Rejected:** Approve (a single-use number could then appear in two approvals).
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 4.2 (T3)
- **Note:** Which decline code is logged is not said.

#### D-166
- **Decision:** What a virtual card was approved for is used up for good in the first slice (T4).
- **Chosen:** Gone for good.
- **Rejected:** Give it back.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** One bit, still free.
- **Detail in:** `rulings/RULINGS-LIST.md` 4.2 (T4)

#### D-167
- **Decision:** The front of the path is built before tokens (T5).
- **Chosen:** Yes; its entry method replaces the draft's channel byte.
- **Rejected:** Tokens first.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** Build order.
- **Detail in:** `rulings/RULINGS-LIST.md` 4.2 (T5)

### Wire edge: published message formats (documents only)

The card year speaks its own records. This work only maps them to two published formats: ATICA (the card part of ISO 20022, messages `cain.*`) and ISO 8583. No bytes, version or digest change. The mapping is written on a side branch, not pushed (`wire-edge/REPORT.md`). A second reader inspected it (`wire-edge/INSPECT.md`, verdict FIX, five blocking sentence-level findings); the report's "Fix round" section says all five held and were answered. "DE" means a numbered data element of ISO 8583; a "1240" is the ISO 8583 clearing message.

#### D-168
- **Decision:** A table mapping the house records to the two published formats is enough for now; no converter is built (W1).
- **Chosen:** Mapping only.
- **Rejected:** A converter now.
- **Rests on:** ATICA element names from a generated code copy (the publisher refused a download); ISO 8583 from an open-source project.
- **Departs from the source?** not stated in the page.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page. (A converter today would have to invent card number, acquirer and entry mode.)
- **Detail in:** `rulings/RULINGS-LIST.md` 4.3 (W1)

#### D-169
- **Decision:** Which format gets a converter first is left open, leaning to ATICA (W2).
- **Chosen:** Leave open.
- **Rejected:** Fix ATICA now (the draft). Fix ISO 8583 first.
- **Rests on:** house judgement, no outside source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** Nothing is built.
- **Detail in:** `rulings/RULINGS-LIST.md` 4.3 (W2)

#### D-170
- **Decision:** There is no live network listener (W3).
- **Chosen:** None.
- **Rejected:** A live listener.
- **Rests on:** house rule: a run is a function of one finished file.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page. (A listener weakens the claim the card year exists to prove.)
- **Detail in:** `rulings/RULINGS-LIST.md` 4.3 (W3)

#### D-171
- **Decision:** An open-source project may stand in the list of sources for ISO 8583 (W4).
- **Chosen:** Yes (`moov-io/iso8583`), marked secondary with its commit.
- **Rejected:** not stated in the page.
- **Rests on:** open-source code, read; the ISO 8583 standard was not opened. Its table is of the 1987 edition, while a clearing message is of the 1993 edition (inspection finding B2).
- **Departs from the source?** not stated in the page.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 4.3 (W4); `wire-edge/REPORT.md`; `wire-edge/INSPECT.md`

#### D-172
- **Decision:** Julian fetches the ISO 20022 schema files and the ATICA definition report by hand, if it is little work (W5).
- **Chosen:** Fetch them; otherwise mark the names "from a generated copy". The files stay out of the repository.
- **Rejected:** not stated in the page.
- **Rests on:** not yet opened.
- **Departs from the source?** not stated in the page.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 4.3 (W5); `wire-edge/REPORT.md` "Files to fetch by hand"
- **Note:** The report asks for more files than the ruling named: schemas `cain.001` to `cain.006`, `cain.027` and `cain.028` (chargebacks), the ATICA definition report and the external code sets file.

D-173 to D-180 are the forks of `wire-edge/REPORT.md` ("Forks for Julian and the payments specialist" and "Fix round"). The codes are ISO 8583 response codes. The report says of the values in forks 1 to 4 that they rest on the *names* of codes in tables the manual (read in part, as text) prints for other purposes, not on definitions. The inspection judged the first seven (its companion-file row included) "defensible as house rules"; it did not see the eighth. For forks 1 to 7 the report says: until a converter exists, each costs an edit of the mapping to reverse; after that, the converter and its files too, never a digest.

#### D-173
- **Decision:** A request for an account not yet opened maps to code 14, "invalid card number" (fork 1).
- **Chosen:** 14: the issuer knows nothing of the account before it is opened.
- **Rejected:** 72, "account not yet activated".
- **Rests on:** a code's name, not a definition. Inspection: defensible as a house rule; stated fairly in part. The manual bars any further attempt after 14 (the fix round: for card-not-present purchases), although the account may be opened the next day. 72 is listed as unrecoverable too.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** An edit of the mapping; later also the converter and its files.
- **Detail in:** `wire-edge/REPORT.md` fork 1; `wire-edge/INSPECT.md`

#### D-174
- **Decision:** A message sent to an issuer that does not hold the account maps to code 92, "unable to route" (fork 2).
- **Chosen:** 92: the issuer named exists, it is the wrong one.
- **Rejected:** 15, "invalid issuer"; or 14, as an issuer might say.
- **Rests on:** a code's name, not a definition. Inspection: defensible; an issuer receiving a foreign account would say 14, while 92 is what a network or acquirer says.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** An edit of the mapping; later also the converter and its files.
- **Detail in:** `wire-edge/REPORT.md` fork 2; `wire-edge/INSPECT.md`
- **Note:** The fix round also records that in ISO 8583 no request can produce this answer (D-180).

#### D-175
- **Decision:** A request over the account's request limit maps to code 65, "exceeds withdrawal count limit" (fork 3).
- **Chosen:** 65: the only value read that speaks of a count, though of withdrawals.
- **Rejected:** 61. 05.
- **Rests on:** a code's name, not a definition. Inspection: defensible; the manual allows a retry after 65, which suits a limit that starts anew each cycle.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** An edit of the mapping; later also the converter and its files.
- **Detail in:** `wire-edge/REPORT.md` fork 3; `wire-edge/INSPECT.md`

#### D-176
- **Decision:** A request nobody decided (more than 16 for one account in one settlement window) gets no answer message (fork 4).
- **Chosen:** No answer: none was given.
- **Rejected:** 91 or 96 (system fault).
- **Rests on:** code names, not definitions. Inspection: defensible; in a real network silence leads to stand-in or to 91 for the merchant, and stand-in reopens the question.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** An edit of the mapping; later also the converter and its files.
- **Detail in:** `wire-edge/REPORT.md` fork 4; `wire-edge/INSPECT.md`

#### D-177
- **Decision:** A message names its approval by the storage slot number (fork 5).
- **Chosen:** The slot number: the same rule fits the 12 characters of DE 37 and the 15 of `cain.003`.
- **Rejected:** Account and request number.
- **Rests on:** field lengths in the two formats. Inspection: defensible; DE 37 is in reality assigned by the acquirer, and no source read places DE 37 in a 1240.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** An edit of the mapping; later also the converter and its files.
- **Detail in:** `wire-edge/REPORT.md` fork 5; `wire-edge/INSPECT.md`

#### D-178
- **Decision:** Account openings, bill payments and limits go in a companion file of the card year's own, headed by the manifest, not in the nearest card message (fork 6).
- **Chosen:** Own file: the nearest messages mean something else.
- **Rejected:** Use the nearest card message.
- **Rests on:** house judgement. Inspection: defensible; no objection expected.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** An edit of the mapping; later also the converter and its files.
- **Detail in:** `wire-edge/REPORT.md` fork 6; `wire-edge/INSPECT.md`

#### D-179
- **Decision:** A clearing maps to message type 1240 (authorize first, clear later), not 0220 (one system for both) (fork 7).
- **Chosen:** 1240: the card year holds first and posts later.
- **Rejected:** 0220.
- **Rests on:** house judgement. Inspection: defensible; the manual supports the split.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** An edit of the mapping; later also the converter and its files.
- **Detail in:** `wire-edge/REPORT.md` fork 7; `wire-edge/INSPECT.md`

#### D-180
- **Decision:** ISO 8583 has no element for the issuer, so a writer refuses a record sent to a wrong issuer, and such a request has no ISO 8583 form (fork 8).
- **Chosen:** Refuse: in a real message the card number leads to the issuer, and a later area brings card numbers.
- **Rejected:** Carry the issuer in the private data element.
- **Rests on:** house rule (HR-W9 and the report's table of carriers). Not judged by the inspection; it raised the gap (finding B3).
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** Five digits in the private element and edits to the mapping; no digest moves. The price of the choice: a request declined with code 4 cannot be written as ISO 8583.
- **Detail in:** `wire-edge/REPORT.md` "Fix round" fork 8

#### D-181
- **Decision:** To make a round trip lossless, the whole message number travels with year and nanoseconds in ISO 8583's private element DE 62.
- **Chosen:** As stated (house rules HR-W1, HR-W2).
- **Rejected:** The draft's round trip, which failed past 999,999 messages.
- **Rests on:** house rules. No source read places DE 62 (or DE 7, 11, 37) in a 1240; the mapping now marks these "1987 only".
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `wire-edge/REPORT.md` "The draft's weaknesses" and "Fix round"
- **Note:** Stated risk: the manifest in the companion file holds the random seed, so a "reader" of messages could cheat by regenerating the stream.

### Numbers and build order

#### D-182
- **Decision:** The late fee (version 3) is finished before any of the five later areas.
- **Chosen:** Finish it first.
- **Rejected:** Skip it and rewrite all five texts.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.0

#### D-183
- **Decision:** The build order is late fee, expiry, request limit, stand-in, reversal and parts, interest, disputes, with merchant refunds between interest and disputes.
- **Chosen:** That order.
- **Rejected:** Swap expiry and the request limit (to get the public claim first).
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** The swap costs only one extra test case.
- **Detail in:** `rulings/RULINGS-LIST.md` 2.6

#### D-184
- **Decision:** Each area gets its own rules version (N1).
- **Chosen:** One per area.
- **Rejected:** Several areas sharing a version.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** The cost of this choice is more versions to keep running; sharing loses the ability to say which area broke a digest.
- **Detail in:** `rulings/RULINGS-LIST.md` 5 (N1)
- **Note:** The ruling counted six versions, 4 to 9. With refunds (D-152) they run to 10.

#### D-185
- **Decision:** Approval life may be split, with other areas between expiry and reversal (N2).
- **Chosen:** Yes.
- **Rejected:** Build the halves together.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 5 (N2)

#### D-186
- **Decision:** Version numbers are given in landing order, not reserved in advance (N3).
- **Chosen:** By landing.
- **Rejected:** Reserve now.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** Reserved gaps are versions every checker must refuse.
- **Detail in:** `rulings/RULINGS-LIST.md` 5 (N3)

#### D-187
- **Decision:** Interest and the request limit get requirement-name groups of their own (N4).
- **Chosen:** `INTEREST` and `LIMIT`.
- **Rejected:** Keep the shared names (33 identical ids).
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page.
- **Detail in:** `rulings/RULINGS-LIST.md` 5 (N4)

#### D-188
- **Decision:** The house codes are fixed: record kinds limit 6, advice 7, reversal 8, disputes 9 and 10; response codes limit refusal 5, stand-in approval 6, stand-in refusal 7; later the front of the path takes 8 and tokens 9 and 10.
- **Chosen:** That table, with the storage bits and statement flags listed there.
- **Rejected:** The drafts' clashing numbers (code 5 meant both an approval and a decline).
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** A record's kind is under its checksum, so renumbering changes known records and regenerates 240 test vectors per area.
- **Detail in:** `rulings/RULINGS-LIST.md` 5
- **Note:** Record kind 11, pencilled in for tokens there, now goes to refunds (D-152).

### Engineering and process calls (not payments rules; one line each)

Codes: **J28** = Julian, by accepting the recommendation on 28 Dec 2026. **CW** = coordinator's working reading, not yet seen by Julian. **AF** = author's fork, not yet seen by Julian. A specialist can skip this group.

- **D-189.** Take the engine repair for losing both saved state images after a crash and power cut (B-072), with conditions; rejected: keep the old commit. J28. `rulings/RULINGS-LIST.md` 1.
- **D-190.** A restart may need disk room for three state images instead of two; rejected: a design that writes over the newest image. J28. `RULINGS-LIST.md` 1.1.
- **D-191.** A later directory sync is trusted to cover a failed one, with the limit stated; rejected: treat the restored image as unknown. J28, but the loss was later found larger than described (see Open). `RULINGS-LIST.md` 1.2.
- **D-192.** Remove one public program interface of the engine (unreleased). J28. `RULINGS-LIST.md` 1.3.
- **D-193.** Copy the corrected Regulation Z citations as documents only; rejected: merge the old branch. J28. `RULINGS-LIST.md` 3.2.
- **D-194.** No timer library is built in the engine first; the rules say when a hold expires, not how the program finds it (L6). J28. `RULINGS-LIST.md` 2.1.
- **D-195.** Every corrected rules text gets one fresh inspection before code. J28. `RULINGS-LIST.md` 2; `v4/RULINGS-V4.md`.
- **D-196.** Move the accepted card-year branch forward to the documented state; rejected: move only what the full test run covered. J28. `RULINGS-LIST.md` 6.1.
- **D-197.** Land the export-protection fix as a small job of its own. J28. `RULINGS-LIST.md` 6.2.
- **D-198.** Merge the workflow document into the main branch and add two sentences to the project's working rules. J28. `RULINGS-LIST.md` 6.3, 6.4.
- **D-199.** Keep six earlier choices (how the test tool cleans its build copy; a file-mount risk stated in text, not blocked in code; an unavailable test counts as passed; worktree location; commit identity; recorded attack results from one machine). J28. `RULINGS-LIST.md` 6.5.
- **D-200.** The reference machine still owes measurements and the long test tier; fix two stale design texts in the export job. J28. `RULINGS-LIST.md` 6.6, 6.7.
- **D-201.** Slow tests are not a worry now and suites will later run in a cloud container; the five-minute fast tier stays as text. Julian, in his own words (30 Dec 2026, spoken, paraphrased in the page). `v6/RULINGS-V6.md`. `v3/RULINGS-V3.md` still lists the question as open.
- **D-202.** Version 6 may start: "Nothing blocks version 6; start it." Julian, in his own words (30 Dec 2026, spoken, paraphrased in the page). `v6/RULINGS-V6.md`.
- **D-203.** Verified work is pushed, with standard practice: "And push ... Follow standard development practices". Julian, in his own words (28 Dec 2026). `RULINGS-LIST.md` header.
- **D-204.** The engine rule on reading its state table uses Julian's 24 December wording (`NC-CORE-RT-083`). Julian, in his own words (quote not in the page). `RULINGS-LIST.md` 1.
- **D-205.** The five later areas are meant to need no engine change, and the recorded digests of versions 1 and 2 must not move. J28. `RULINGS-LIST.md` 2 and 2.6.
- **D-206.** A release-build test that alone guards a missed-clearing rule is run by the coordinator before every merge, with an attack case planned; adding it to the standard test command is recommended and not answered. CW. `v4/TODO.md`.
- **D-207.** Above version 3 the consistency checker evaluated nothing and said so, rather than judge with unverified rules (as of the version 3 merge into version 4); two requirement lines then disagreed on its exit code. CW. `v4/v3-merge/FOR-INSPECTOR.md`.
- **D-208.** When several settings are out of range, the first in the rules' order should be named; programs differed. AF (inspector's recommendation). `v4/oracle/INSPECT.md`; `v4/TODO.md`.
- **D-209.** Hand-made settings that no settings file could hold are refused. AF. `v4/join/FOR-INSPECTOR.md`.
- **D-210.** The default late-fee amounts belong to whoever writes the manifest; a version 3 manifest without them is refused. AF. `v3/L2/NOTES.md`.
- **D-211.** The version 3 checker follows every version, and a test case fails if fewer checkpoints were judged than the run has. AF. `v3/join/FOR-INSPECTOR.md`.
- **D-212.** A version 5 run with four processing stages refuses early for older streams; proof lines need new wording. AF. `v5/pipe/FOR-INSPECTOR.md`.
- **D-213.** Under the limit, a record that cannot be addressed to an account is treated as refused (the text is silent). AF. `v5/pipe/FOR-INSPECTOR.md`.
- **D-214.** Version 5 runs four processing stages although the engine's design says one to three; its owner is asked what is supported. AF. `v5/RULINGS-V5.md`; `v5/text/FOR-INSPECTOR.md`.
- **D-215.** A test line "July 2028" was read as 1 July up to 1 August. AF. `v5/world/FOR-INSPECTOR.md`.
- **D-216.** Attack-test wording points from version 3 (test names chosen by the author, one ambiguous phrase, stale design sections). AF. `v3/L5/FOR-INSPECTOR.md`.
- **D-217.** Two agency notices on fee thresholds stay out of the rules' source list until someone opens them. AF. `v3/L1/NOTES.md`.
- **D-218.** Expiry looks at every approval on each closing day, with no index; measured later at about 20 ms per closed day. AF. `v4/text/FOR-INSPECTOR.md`; `v4/pipe/NOTES.md`.

---

## Open, with no decision yet

### Waiting on Julian, or marked for him, with no working answer

1. **The lost saved state after a failed directory sync (B-072).** The ruling (D-191) was given on a smaller description of the loss. It was found larger on 29 December and "put to Julian again". No answer is recorded. `rulings/RULINGS-LIST.md` 1.2; `b072-followup/INSPECT.md`, `INSPECT-2.md`. (Engineering.)
2. **Adding the release settlement test to the standard test command** in the project's working rules (D-206). Recommended yes; not answered. `v4/TODO.md`. (Engineering.)
3. **A mid-year change from version 5 to 6.** The version 6 page lists it as a question for Julian. The working reading keeps 4 to 5 only (D-076). `v6/RULINGS-V6.md`.
4. **Line L8's two halves** (D-088): is a purchase counted once per approval, or once per settlement step that posts to it? Marked by the text author as a fork for Julian. A working answer exists in the text (per step). `v7/text/NOTES.md`.

### For the specialist (a working answer exists, but the pages say a specialist should settle it)

5. **Which rule of the card network's manual holds for US refund authorization** (D-143).
6. **Whether any issuer splits old and new refunds** as D-147 does.
7. **Other law** on a late fee charged when little or nothing is owed: state law, unfair-practices rules and card agreements were not checked. `sk-refunds/REVIEW.md` section 4.

### Questions the pages leave unanswered

8. **Tokens** (`rulings/RULINGS-LIST.md` 4.2): ending and reissuing a card's own number; whether every authorization record must then carry a number; what the credential step does on an account that is not open, and where its data sits in the record; whether the last free block of the authorization record is worth more kept.
9. **Wire edge** (`wire-edge/REPORT.md`): how finely ATICA states time and how it writes cents; which elements are mandatory; which function code a presentment has; which ATICA element holds what remains after a partial reversal; whether an ISO 8583 1240 carries DE 37 at all.
10. **Rules nobody has written yet** for two areas together: disputes with clearing in parts; disputes with interest; one combined order for a closed day under expiry, interest and disputes. `rulings/RULINGS-LIST.md` 2.6.
11. **Merchant refunds, silences listed by the second reader** (`sk-refunds/REVIEW.md` section 6), in short: what share of purchases is refunded and unlinked; whether the excess of a refund over its new purchase is old or new; which part of a purchase split across two cycles a partial refund gives back; whether a mismatch mark stays when the purchase posts later; whether a refund larger than the statement reduces new purchases for interest; how a dispute and a refund of one item combine; whether a mismatched merchant number deserves a mark; what the statement text says of a refund and with which date; whether a simulated cardholder should pay the full statement after a refund. Some of these may be settled when the draft is revised.

### Possible later areas, set aside

- Two hold periods by kind of authorization: 30 days for estimates, 7 for final amounts (`v7/RULINGS-V7.md`; D-089).
- The extending (additional) preauthorization of rule 2.9 (`v7/RULINGS-V7.md`; D-085).
- A refund authorization before the refund clears (D-143).
- Payout of a credit balance, after six months or on request (D-003, D-150).
- A second interest rate, and with it payment allocation (D-105).
- Limits by entry method (D-157). A card transaction counter (D-161).
- A separate slot per card number; giving back what a virtual card had spent (D-164, D-166).
- Acquirers, now split off from the front of the path (D-158).
- A successor manifest, so the mid-year claim can be observed (D-046).
- A separate answer record, so "issuer and network both answered" can be attacked (D-065).
- A message converter, and later perhaps a live listener (D-168 to D-170).

### An older list, not checked

`cold-reader/REPORT.md` (25 December, read before versions 3 to 5 were finished) has its own "Ask Julian" items. It is not one of the sources of this register and no one here checked which have been answered. Four touch payment behaviour: a seventeenth request in an hour gets a silent decline; a jump in request numbers can end an account's decisions; how a partial last record is treated; whether one rules version per area, and keeping the January digest, is a promise. Harness reports under `fix-export/`, `fix-files/`, `fix-life/`, `oracle-year/` and `prop-first-commit/` also have "Decisions for Julian" sections on test tooling; they are not listed here.

