# Card year: register of design decisions, for review

Date: 30 December 2026.

## What this is

The "card year" is a synthetic year of US credit card accounts, generated from a seed and processed by the project's own software. No real cardholder, issuer or network is involved. Its rules come in numbered rules versions. 1 and 2 are the base; then 3 the late fee and payments out of turn, 4 expiry of a hold, 5 a request limit added in mid-year, 6 stand-in (the card network answers for a late card issuer), 7 reversal and clearing in parts, 8 interest, 9 merchant refunds, 10 how a card was presented ("front of the path"), 11 disputes, 12 tokens and virtual cards, 13 kinds of authorization, 14 paying out a credit balance and taking a refund back, 15 payments completed, 16 a second interest rate, 17 stand-in completed, 18 accounts that change during the year, 19 acquirers (the merchants' banks), 20 limits by entry method, 21 card numbers, 22 a complete statement and late-fee correction, 23 chargebacks. Accounts opened during the year have since become a version of their own, so the last number will be about 24. Numbers past 7 are not fixed until a text is accepted, and older pages give other numbers (disputes as 9 or 10, chargebacks as 19).

Versions up to 5 are built or being built. Later ones are rules texts or decision drafts, most of them read by few readers and none of them built. An entry that speaks of a later version describes what is planned, not what runs.

This page lists the design calls made so far. It is for the project owner, Julian, to go through with a card-payments specialist. The per-version pages hold the detail. Paths below are relative to the folder `out/` of the notes repository.

**Issues.** The first issue is D-001 to D-218. The second (30 December, later the same day) adds D-219 to D-516. An old entry that a later decision changes carries one added line, "Overtaken by D-nnn"; nothing else in it was altered. Where it says overtaken "from version N", the old entry still describes the versions before N. Pages were being written while this issue was made: what a page said after about 15:25 is not here.

## How to read an entry

- **Decision**: what was decided, in one sentence.
- **Chosen** / **Rejected**: the option taken and the alternatives that were on the table.
- **Rests on**: the source and how it was read ("read as text", "read through a summarising tool", "inferred", or "house rule with no source", meaning the card year made its own rule and the pages name no source for it).
- **Departs from the source?**: whether the card year does something a published source says otherwise.
- **Who decided**: who made the call, and whether Julian has seen it.
  - "Julian, in his own words", or "Julian, by accepting the recommendation on" a date.
  - "coordinator's working reading, not yet seen by Julian" (the coordinator is the AI session that runs the work; a rulings page records the reading).
  - "coordinator, 30 December, not seen by Julian": a call the coordinator made as reviews came in. Several were in no rulings page when made.
  - "recommended by the author (or the reviewer), taken by the coordinator, not yet seen by Julian".
  - "author's fork, not yet seen by Julian" (an author is an AI session that wrote a draft, a text or code and had to pick one reading). With the words "a recommendation; no page read says it was taken", the choice is a draft's proposal and may still change.
- **Cost to reverse**: what would have to change.
- **Detail in**: the page and item. A code such as L3 or D10 is the question's letter and number in `rulings/RULINGS-LIST.md`.

A page named without a folder, such as `entry-limits.md`, is a draft page on a code branch, not in the notes folder; the report cited with it says which.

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

Each line has its entry number. The letters say why: **a** departs from what a published source says (or does not do what it asks); **b** rests on a source read only in summary or not opened; **c** moves money or marks an account past due.

### A reversal of Julian's own ruling, not yet answered

- **D-461** (c): a late fee can now be waived or corrected. It overturns D-006 and D-017. The coordinator went ahead and told Julian he can veto it; no answer yet.

### The head of the list

- **D-285** (c): which refunds lower what a statement asks for. Decides late fees and grace. No source at all; the draft's version failed in one case and the text changed it.
- **D-284** (c): a merchant refund is not a payment, so the minimum stays due. No law or network rule speaks to it.
- **D-354** with **D-352** (c): interest after a returned payment. Still being revised, and the rule as written is not exact.
- **D-358** with **D-357** (a, c): money paid beyond the debt is held 60 days, and part of it is not paid out in the time Regulation Z gives.
- **D-394** (a, c): stand-in limits now add up over a block of up to four days of issuer silence, with invented amounts (D-398).
- **D-282** (a): no authorization for refunds, against the network's US rules 2.13.1 and 3.3.1. The approved plan had named it.
- **D-297** (c): an estimate lives 90 days at most. The number is invented.

### Questions the authors marked for a specialist first

Question numbers are the draft's own.

| Draft or text | Marked | Entries |
|---|---|---|
| Merchant refunds (`sk-refunds/`) | questions 9 and 10, then the refund rate in 1, then 8 | D-285, D-286, D-281, D-284 |
| Stand-in completed (`sk-standin-complete/`) | revised numbers 11, then 2, 3, 4, then 9 and 10 (the report says 16 of the 18 are for a specialist) | D-404, D-395, D-396, D-397, D-402, D-403 |
| Payments completed (`sk-payments/`) | questions 14, 15, 16, 19, 20, 25, then 9, 10, 12 | D-352, D-353, D-354, D-357, D-358, D-362, then D-347, D-348, D-350 |
| Credit balance (`sk-credit-balance/`) | questions 15 with 14 and 16, then 3, then 17 and 18 | D-329, D-328, D-330, then D-317, then D-331, D-332 |
| Second rate (`rate/RULINGS-RATE.md`) | questions 10, 18, 11, 16; the text notes add row 20 | D-375, D-383, D-376, D-381, D-373 |
| Statement completeness (`sk-statement/`) | questions 20, then 15 to 17, then 10 | D-474, then D-469, D-470, D-471, then D-463 |
| Kinds of authorization (`sk-auth-kinds/`) | questions 7, 3, 10, 8 | D-297, D-293, D-300, D-298 |
| Front of the path (`fop/text/`) | fork 2 | D-257 |
| Clearing in parts, version 7 text | forks 1 and 2 | D-234, D-235 |
| Design triage (`vfinal/TRIAGE-DESIGN.md`) | its section 2 | D-225 |

No "specialist first" list: disputes, account openings and changes, the year change. Chargebacks, entry limits and acquirers have none either; their reports point at D-492, D-496 and D-506 (chargebacks: what issuers do in practice) and at D-436 to D-438, D-441, D-442 and D-446 (acquirers and entry limits). For account changes the reviewer would look first at D-425 and D-431.

### Departs from a published source

- D-001 (a, c): a payment overtaken by more than five is never credited. *Later: from version 15: D-340.*
- D-003 (a, c): credit balances are never paid out. *Later: paid out from version 14: D-314.*
- D-004 (a): the late-fee line is not claimed to sit beside the due date.
- D-006 (a, c): no late-fee reversal where late crediting caused the charge. *Later: reversed from version 22: D-461.*
- D-007 (a, c): $30 and $41 late fees; the printed text shows other figures, and that these are in force is an inference.
- D-008 (a): required statement contents left off. *Later: mostly printed from version 22: D-454.*
- D-009 (a): payment dates missing from statements. *Later: from version 22: D-454.*
- D-012 (a, c): a clearing above the approval is posted in full.
- D-013 (a): one final clearing per approval until version 7.
- D-017 (a, c): no fee waiver or reversal. *Later: reversed from version 22: D-461.*
- D-029 (a): one seven-day hold period for every authorization. *Later: two periods from version 13: D-291.*
- D-030 (a): the hold period starts at confirmation, not at the approval date.
- D-068 (a, b): stand-in timer and limits are invented.
- D-070 (a): stand-in daily limits reset at the settlement step. *Later: from version 17: D-394.*
- D-078 (a): three stand-in cases modelled as one.
- D-079 (a): no card verification during stand-in. *Later: from version 10: D-260.*
- D-085 (a): no extension of a hold. *Later: from version 13: D-292.*
- D-086 (a): reversals carry a running total, not the remaining amount.
- D-087 (a, c): a part after the final one is posted.
- D-089 (a): no 30-day period for preauthorizations in version 7. *Later: from version 13: D-291.*
- D-097 (a): hold release can take longer than the manual's 60 minutes.
- D-101 (a): some generated merchants leave a split clearing to expire.
- D-105 (a): payment allocation (1026.53) is not exercised. *Later: from version 16: D-365.*
- D-117 (a): no explanation of the interest balance on the statement. *Later: from version 22: D-455.*
- D-137 (a, unclear): dispute credit dates are not shown; two pages disagree on whether they must be. *Later: date stored from version 11: D-275.*
- D-140 (a): parts of the cardholder's claims and defences are not modelled.
- D-154 (a): merchant refund deadlines are not enforced. *Later: partly decided since: D-290.*
- D-156 (a): the keyed check value is shorter than RFC 2104 advises.
- D-228 (a, c): stand-in limits restart each day in a long outage (version 6). From version 17: D-394.
- D-244 (a): the interest balance is shown in cent-days with no explanation.
- D-247 (a): version 8 leaves out the repayment estimates a statement must carry.
- D-261 (a): the card-present check value is eight bytes; RFC 2104 advises ten or more.
- D-268 (a, c): four kinds of billing error cannot be claimed.
- D-280 (a, c): a refund beyond the account's last refund place is not credited.
- D-303 (a, c): a final-amount approval claimed for a different amount is posted as claimed.
- D-305 (a, c): partial approvals, the tip allowance and the fuel pre-hold are left out.
- D-317 (a, c): a payout of a credit balance keeps back what open approvals claim.
- D-326 (a, c): a refund can be taken back only until the day after it was credited.
- D-341 and D-342 (a, c): a payment beyond the last place, or a second one under a used number, is not credited.
- D-358 (a, c): held payment money above the credit limit is not paid out within seven business days.
- D-371 (a, c): the day of purchase decides what an interest offer covers, against comment 55(b)-4.
- D-388 (a, c): a missing time signal can make deferred interest cost the cardholder more.
- D-416 and D-427 (a): no ability-to-pay check before an account is opened or a limit raised.
- D-426 (a): no Regulation B notice when a limit changes.
- D-456, D-458 and D-459 (a): no merchant names, billing-error address or counselling number on a statement.
- D-464 (a, c): a late-fee correction does not give back the running cycle's interest.
- D-474 (a, c): the past-due mark stays on a statement already cut, after a correction.
- D-478 (a, c): the default late fees stay $30 and $41.
- D-489 (a, c): chargebacks leave alone anything up to 30% above the approval, for every kind of purchase.
- D-497 and D-501 (a, c): charging back comes later than the network's rules ask, and its later stages are left out.

### Rests on a source read only in summary, or not opened

- D-064 (b): the stand-in advice and values, ruled on a summary reading.
- D-077 (b): how the stand-in rules are graded; two pages disagree on how they were read.
- D-121 (b): chargebacks left out; no current chargeback guide was opened. *Later: chargebacks are now designed: D-485.*
- D-155 (b): card presentment model; the chip books were not opened.
- D-163 (b), D-164 (b), D-165 (b, c), D-166 (b), D-167 (b): tokens and virtual cards; EMVCo's framework was not opened. *Later: from version 21: D-448.*
- D-168 (b): message element names from an unofficial code copy.
- D-171 (b): ISO 8583 from an open-source project, older edition.
- D-172 (b): the ISO 20022 schemas are not yet opened.
- D-173 (b), D-174 (b), D-175 (b), D-176 (b): response codes chosen by code names, not definitions.
- D-177 (b), D-181 (b): elements not found in any source read for a clearing message.
- D-246 (b, c): two sections of Regulation Z not opened for the interest arithmetic.
- D-281 (b, c): the refund rate is invented; the one outside figure was read in summary.
- D-356 (b, c): returns after 60 days are refused; the US bank-transfer network's rules were not opened.
- D-402 and D-403 (b, c): stand-in assumes what the issuer is told about its late answer; no source was opened.
- D-487 (b, c), D-492 (b, c), D-498 to D-500 (b, c), D-502 to D-505 (b, c): chargebacks. The full Mastercard Chargeback Guide is not public and was not read (D-482).

### Moves money or marks an account past due

- D-005: payment cut-off at the end of the UTC day.
- D-011: a payment is received at the end of its processing window.
- D-014: the base minimum payment formula.
- D-018: how much the late fee is and when the repeat amount applies.
- D-019: statement closing and due dates.
- D-020: a fee stands although an overtaken payment would have prevented it.
- D-021: the five-place reach counts numbers, so a gap can lose a payment. *Later: from version 15: D-340.*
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
- D-128: one dispute per purchase. *Later: widened: D-270.*
- D-129: late payments count when a fee is judged again.
- D-130: a credited fee does not make the next one a repeat (less than the comment allows).
- D-131 and D-132: related late fees held back during a dispute.
- D-133: the past-due mark stays although the minimum was met (against the cardholder).
- D-134, D-135, D-136: how related fees and verdicts are computed (hardest text, not inspected).
- D-139: no liability for unauthorized use.
- D-144: a refund naming no purchase is credited.
- D-148: earlier fee and interest stay after a refund.
- D-149: a refund counts from receipt.
- D-157: unproven requests are approved on credit alone. *Later: limits from version 20: D-441.*
- D-161: without the amendment, forged requests would be approved under stand-in. *Later: the counter it mentions was dropped: D-447.*

Only the new entries most likely to matter are listed. Most other new entries also move money; read them by group.

- D-236, D-241, D-242: a reversal above the approval; interest after payment in full; what keeps the interest-free period.
- D-257: forged requests count against the real cardholder's request limit.
- D-270 to D-274: dispute rules on claims, interest, grace and payment order.
- D-283 and D-286: mismatched refunds are credited in full; a refund with no link can let a minimum be skipped again and again.
- D-293 and D-298: a zero extension is approved over the limit; another merchant can extend a hold.
- D-329 and D-330: when a refund cannot be taken back, and one hole that lets an account end over its limit.
- D-347, D-348, D-352, D-357, D-363: returned payments (late fee, past-due mark, interest, money held 60 days).
- D-373 to D-377, D-382: how a payment is split between two rates, and deferred interest charged in full for one cent left.
- D-394 to D-398 and D-404: stand-in limits over a block of days, and the hold after a late "yes".
- D-425: after a limit cut the issuer still pays out what the old limit covered.
- D-436, D-441, D-442, D-446: purchases refused or a virtual card's cap passed under the acquirer and entry-limit rules.
- D-462, D-469 to D-473: what a late-fee waiver or correction gives back.
- D-485 to D-491, D-494 to D-496: who bears the loss in chargebacks.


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
- **Overtaken by D-340**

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
- **Overtaken by D-314**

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
- **Overtaken by D-461**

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
- **Overtaken by D-454**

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
- **Overtaken by D-454**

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
- **Overtaken by D-461**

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
- **Overtaken by D-340**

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
- **Overtaken by D-291**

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
- **Overtaken by D-393**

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
- **Overtaken by D-428**

#### D-051
- **Decision:** A payment still owed at the change must also be present in the comparison (fork 1).
- **Chosen:** A minimum for it (`SWITCH-052`), beyond the ruling, which named the hold.
- **Rejected:** A worked example alone.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** One line and its proof line.
- **Detail in:** `v5/text/FOR-INSPECTOR.md` fork 1
- **Overtaken by D-251**

#### D-052
- **Decision:** The year must have a hold that expires after the July change (fork 2).
- **Chosen:** Require it (`SWITCH-048`).
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v5/text/FOR-INSPECTOR.md` fork 2
- **Overtaken by D-251**

#### D-053
- **Decision:** The generated year alone gives the result "incomplete"; it passes only with a hand-made stream beside it (fork 3).
- **Chosen:** Keep the hand-made stream `Z`.
- **Rejected:** Make the generator produce both situations, against its own well-formedness rules.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v5/text/FOR-INSPECTOR.md` fork 3
- **Overtaken by D-251**

#### D-054
- **Decision:** Finished requirement lines widened by version 5 stay for version 4 and lower and get a new open line for 5 (fork 4).
- **Chosen:** Keep and add.
- **Rejected:** Widen in place.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v5/text/FOR-INSPECTOR.md` fork 4
- **Overtaken by D-251**

#### D-055
- **Decision:** Finished requirement lines about the order of start-up checks were reopened (fork 5).
- **Chosen:** Mark `ENGINE-RUN-045` and `134` not done, and `136` in the fix round.
- **Rejected:** Split each into an old done line and a new open one.
- **Rests on:** house rule with no source.
- **Departs from the source?** It departs from the author's instruction to change no line's status.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v5/text/FOR-INSPECTOR.md` fork 5
- **Overtaken by D-251**

#### D-056
- **Decision:** The program is told the earlier rules version and the stop point by command options, with one switch that turns the refusals off (fork 6).
- **Chosen:** `--apply-rules`, `--stop-at-epoch`, `--unchecked-change`.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v5/text/FOR-INSPECTOR.md` fork 6
- **Overtaken by D-251**

#### D-057
- **Decision:** The issuer takes only an explicit "within limit" signal as consent, so at version 5 a processing chain without the limit step declines everything (fork 7).
- **Chosen:** Only the value 1 is consent.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v5/text/FOR-INSPECTOR.md` fork 7
- **Overtaken by D-251**

#### D-058
- **Decision:** A process that applies a different version records it in an extra line of the run's progress file (fork 8).
- **Chosen:** A line `applied` in `epochs.tsv` for such a process only.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v5/text/FOR-INSPECTOR.md` fork 8
- **Overtaken by D-251**

#### D-059
- **Decision:** The data generator gets five limit settings, a year-long small set with limits from August, seven kinds of deliberate damage, and no count of limits in run output (fork 9).
- **Chosen:** As stated.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v5/text/FOR-INSPECTOR.md` fork 9
- **Overtaken by D-251**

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
- **Overtaken by D-251**

#### D-061
- **Decision:** Any limit record, also one that fails a check, makes the program refuse a change after it (fork 11).
- **Chosen:** As stated, under M7.
- **Rejected:** Refuse only after an accepted record.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v5/text/FOR-INSPECTOR.md` fork 11
- **Overtaken by D-251**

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
- **Overtaken by D-390**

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
- **Overtaken by D-410**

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
- **Overtaken by D-398 and D-399**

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
- **Overtaken by D-394 and D-396**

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
- **Overtaken by D-390**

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
- **Overtaken by D-260**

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
- **Overtaken by D-405**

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
- **Overtaken by D-292**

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
- **Overtaken by D-291**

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
- **Overtaken by D-390**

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
- **Overtaken by D-365**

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
- **Overtaken by D-455**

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
- **Overtaken by D-485**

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
- **Overtaken by D-270**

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
- **Overtaken by D-275**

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
- **Overtaken by D-280 and D-281**

#### D-143
- **Decision:** A refund arrives only as a finished, cleared transaction, with no refund authorization and no pending credit (Q2).
- **Chosen:** Cleared only, stated as a departure.
- **Rejected:** Authorize first, then clear.
- **Rests on:** Mastercard rule 2.13.2 (the authorization releases no money), read as text.
- **Departs from the source?** Yes. Rules 2.13.1 and 3.3.1 require online authorization of a refund in the United States (dual message system) since 1 October 2025, with exceptions; 2.13.2 also requires a pending credit to be shown. **The manual disagrees with itself:** a table in 3.14.1 still allows completion without authorization. The second reader infers that the two rules are current and the table is old wording; a specialist should confirm it.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** Moderate: a second message and a pending state; there is room for both.
- **Detail in:** `sk-refunds/REPORT.md` question 2 and "Claims rested on and not verified"; draft §1 and §3 question 2
- **Overtaken by D-282**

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
- **Overtaken by D-283**

#### D-146
- **Decision:** A refund is not a payment: the minimum payment stays due unless the refund leaves less than the minimum owed on that statement (Q5).
- **Chosen:** The past-due test asks for the lesser of the minimum and what is left of the statement.
- **Rejected:** Ignore refunds (an account whose only purchase was fully refunded would pay a late fee while owing nothing). Count every refund like a payment.
- **Rests on:** **no law and no network rule.** The author found no source. The second reader found one: a large issuer's (Discover) public help page says a refund does not count toward the minimum while a balance is carried. Only that one page was confirmed. Regulation comments that speak of "payments and other credits" point the same way (a reading).
- **Departs from the source?** no source to depart from. The late fee stays within 1026.52(b)(2)(i)(A).
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** Cheap in bytes, but every fee and every example around a refund changes.
- **Detail in:** `sk-refunds/REPORT.md` question 5; draft §3 question 4
- **Overtaken by D-284**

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
- **Overtaken by D-285 and D-286**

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
- **Overtaken by D-314**

#### D-151
- **Decision:** A merchant cannot take back a refund sent by mistake (Q10).
- **Chosen:** Not possible, stated.
- **Rejected:** Allow a reversal of a refund.
- **Rests on:** rules 2.11.1 and 2.13 allow it only for clerical errors within one calendar day; read as text.
- **Departs from the source?** Yes: the manual allows that correction. A duplicate under a second number is credited twice.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** Moderate: one record kind and a debit that is no purchase.
- **Detail in:** `sk-refunds/REPORT.md` question 10; draft §4
- **Overtaken by D-326**

#### D-152
- **Decision:** Merchant refunds take the next free rules version and record kind when they land, expected to be version 9 and kind 11; disputes then take version 10.
- **Chosen:** "Next free at landing". The table of numbers keeps record kinds 9 and 10 for disputes; tokens, pencilled at 11, take the next. No response code, approval status bit or statement byte.
- **Rejected:** The 28 December table as written (disputes version 9, kind 11 pencilled for tokens).
- **Rests on:** house rule: numbers follow landing order.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-refunds/RULINGS-REFUNDS.md`; `sk-refunds/REVIEW.md` section 5
- **Overtaken by D-287**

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
- **Overtaken by D-287**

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
- **Overtaken by D-290**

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
- **Overtaken by D-441**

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
- **Overtaken by D-448**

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
- **Overtaken by D-445 and D-446**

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
- **Overtaken by D-221**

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
- **Overtaken by D-221**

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
  - Overtaken by D-252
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
  - Overtaken by D-478
- **D-218.** Expiry looks at every approval on each closing day, with no index; measured later at about 20 ms per closed day. AF. `v4/text/FOR-INSPECTOR.md`; `v4/pipe/NOTES.md`.

### The final version: plan, numbers and the never list

#### D-219
- **Decision:** The project goes on until it holds a true final version: every area ruled so far and every item set aside earlier gets a version, and anything left out is named in a written "never" list.
- **Chosen:** The plan of `vfinal/PLAN.md`: design work runs side by side; code and tests stay one at a time; every text gets two models (two independent small programs) and an inspection by a fresh reader before code; every call goes into this register.
- **Rejected:** Leave the set-aside items as they were.
- **Rests on:** house rule with no source (planning).
- **Departs from the source?** no
- **Who decided:** Julian, in his own words ("I want VFinal to really, truly be VFINAL. Can you at least plan out what it would take to cover absolutely everything, including the 'set aside' items?"; approved with "go", 30 December 2026)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `vfinal/PLAN.md`
- **Note:** Stated risk: the slot bytes are nearly used up. No engine change is allowed on a card-year branch.

#### D-220
- **Decision:** Seven things are left out of the card year for good: a live network listener; debit cards, cash machine (ATM) transactions and cash advances; more than one currency; real card numbers; installment plans; annual fees and every other fee beyond the late fee; closing an account.
- **Chosen:** The "never" list. An area that would need one of these says so and stops there.
- **Rejected:** Make any of them a later version.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 30 Dec 2026 (confirmed with the plan)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `vfinal/NEVER.md`; `vfinal/PLAN.md`
- **Note:** Eleven further lines are proposed and not confirmed. They are listed under "Open".

#### D-221
- **Decision:** The version line past version 7 is: 8 interest, 9 merchant refunds, 10 front of the path, 11 disputes, 12 tokens and virtual cards, 13 kinds of authorization, 14 paying out a credit balance and taking a refund back, 15 payments completed, 16 second interest rate, 17 stand-in completed, 18 an account that changes during the year, 19 acquirers, 20 entry limits, 21 card numbers, 22 statement completeness and fee correction, 23 chargebacks.
- **Chosen:** Numbers follow the landing order and are not fixed until a text is accepted. The account-changes version is the first to drop if time runs short.
- **Rejected:** The first issue of the line (3 to 19), which had acquirers with version 10 and no version for payments or account changes.
- **Rests on:** house rule with no source (planning).
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** Numbers can move until a text is accepted.
- **Detail in:** `vfinal/PLAN.md` "Second issue of the version line"; `vfinal/ALLOCATION.md` "Version numbers"
- **Note:** Since that page, "accounts opened during the year" and "account changes" became two versions, so the last number is about 24 (stated by the coordinator, 30 December). Not rules versions: the message converter for the wire edge (planned as work of its own), a hardening package, a clean-up of the design text of versions 1 and 2, and the list of engine changes.

#### D-222
- **Decision:** One page holds who gets which record type, response code and stored byte through the final version; no author claims anything beyond it.
- **Chosen:** Precedence: built code first, then committed text (versions 6 and 7), then what a ruling names, then the earlier area in the landing order. The later claimant moves.
- **Rejected:** Each draft takes the next free number or byte.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `vfinal/ALLOCATION.md`
- **Note:** The page says nothing in it needs an engine change. Response code 14 is the last free one.

#### D-223
- **Decision:** Requirement ids and test numbers that collide between texts written side by side are renumbered in the branch that is brought onto the other; the branch already accepted keeps its numbers.
- **Chosen:** Renumber by script and inspect the changed lines.
- **Rejected:** Reserve numbers in advance for each lane.
- **Rests on:** house rule with no source (engineering).
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `vfinal/ALLOCATION.md` "Texts written side by side: who renumbers"

#### D-224
- **Decision:** A run cannot change in mid-year into any version that adds a new kind of stored record (refunds, disputes, credit balance, second rate, acquirers, chargebacks and the others named), and each text says so.
- **Chosen:** New slot kinds, which make the stored table larger.
- **Rejected:** not stated in the page.
- **Rests on:** engineering fact as stated by the page: the number of slots grows with each.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `vfinal/ALLOCATION.md` "Slot kinds beyond the four built"

#### D-225
- **Decision:** The 373 design items that had no version were each placed: a planned or new version, a test gap, a fix, a stated limit that stays (151 items), the never list, an engine change for the owner, or a larger machine.
- **Chosen:** The placement in `vfinal/TRIAGE-DESIGN.md`, with two new versions (payments completed; account changes). Stated limits are said in the final documents.
- **Rejected:** Five new versions.
- **Rests on:** project pages; Regulation Z (12 CFR 1026) and the card network's processing rules read as text, except 12 CFR 1026.5 and 1026.7, cited as the project's pages cite them. Nothing was built or run.
- **Departs from the source?** not stated in the page.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `vfinal/TRIAGE-DESIGN.md` sections 1 to 4; `vfinal/PLAN.md`
- **Note:** The page lists items the specialist should see first (its section 2). Among the invented choices that favor the cardholder: how a refund counts for the minimum and for grace, crediting a refund that does not fit, a refund with no purchase standing in for the month's minimum, and no liability for unauthorized use.

#### D-226
- **Decision:** Changes that only the shared engine can make are not made on a card-year branch; they go to Julian as one list after the last version.
- **Chosen:** Keep them as a list: 18 items from the design backlog (for example an answer that can say "declined", tying a saved table to its input, output files that survive a power cut) and the engine faults from the loose-ends backlog.
- **Rejected:** Change the engine inside a card-year version.
- **Rests on:** standing project rule.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `vfinal/TRIAGE-DESIGN.md` section 6.1; `vfinal/OWNERS.md`
- **Note:** The page puts two first: the soundness item (293) and the output-files item (290), because they bear on what the proof claims.

#### D-227
- **Decision:** Test-tool gaps, proof gaps and old design text are cleaned up after the last version, and each loose end has a named owner.
- **Chosen:** A hardening package after the last version and one clean-up lane for the design text of versions 1 and 2. Code formatting of all files is offered to Julian as a clean-up after the last version.
- **Rejected:** Clean up inside each version now (every text lane is editing the same files).
- **Rests on:** house rule with no source (engineering).
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `vfinal/OWNERS.md`

### Text lanes and code lanes, versions 3 to 8

#### D-228
- **Decision:** In stand-in (the card network answering a request when the issuer is late), the daily limits do not add up over the days of a long issuer outage.
- **Chosen:** Each day starts again at the full limits. In a four-day outage one account can be approved for 2,000 dollars, 500 a day.
- **Rejected:** Limits that accumulate over the days of an outage, as the printed debit limits do.
- **Rests on:** Mastercard rules 2.2.2 and 2.3, read as text. The printed multi-day limits are for debit only. The limit values themselves are house values.
- **Departs from the source?** Yes from the printed debit limits. The manual prints no limit for a United States credit card.
- **Who decided:** author's fork, not yet seen by Julian (the reset each day was accepted under D-070; this exposure and cost were not in that entry)
- **Cost to reverse:** A new rules version, not a setting. One byte beside the counters on the authorization record is free.
- **Detail in:** `v6/text/FOR-INSPECTOR.md` fork 3; `v6/text-inspect/INSPECT.md` fork 3
- **Note:** The inspector agrees "for now" and says this is the fork a specialist is most likely to object to, and that Julian should confirm it knowingly. A later draft (stand-in completed) takes up multi-day limits.

#### D-229
- **Decision:** When the advice (the record that tells the issuer what the network approved while it was late) arrives after the day its hold would have ended, the hold still runs a whole term from then.
- **Chosen:** An approval never advised stays `PENDING` (waiting) past that day. A late advice starts a full hold period.
- **Rejected:** not stated in the page.
- **Rests on:** house rule; no source named (worked examples S59 and S60).
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v6/text/FOR-INSPECTOR.md` claim 4

#### D-230
- **Decision:** A stand-in approval that the issuer was never told about is counted in the run's output and does not fail the run.
- **Chosen:** A line `advices` in the output of a run. These are open items an issuer would have somebody chase, oldest first.
- **Rejected:** not stated in the page (the text implies failing the run).
- **Rests on:** house rule with no source. The program cannot tell a lost advice from one still on its way.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v6/text/FOR-INSPECTOR.md` fork 7; `v6/text-inspect/INSPECT.md` fork 7
- **Note:** The inspector agrees and says the count should be described as open items, not as harmless.

#### D-231
- **Decision:** Test set-up choices for version 6 (engineering only): six issuer-behaviour settings in the run's settings file, a small test world of its own, and more test runs before each merge.
- **Chosen:** Usual and slow answer times, silence and advice delay are settings in the manifest (settings file). The set `standin` is eleven weeks. 25 more test cells run before each merge.
- **Rejected:** Constants that nobody could vary. Using the larger set `limits`, where the network's limits almost never refuse. Running the 25 cells only at release.
- **Rests on:** house rule with no source (test design).
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** If the merge gate is too slow, the 25 cells are the first thing to move to release. Other costs are not stated.
- **Detail in:** `v6/text/FOR-INSPECTOR.md` forks 4 to 6; `v6/text-inspect/INSPECT.md`
- **Note:** Stated weaknesses: only one request in `standin` is refused by the daily sum alone, so a small change of the generator can empty that case. 12 planted wrong programs pass every invariant (check on saved state). The kill test `standin-noon` is a weak test of the limit counters. Two planted errors in the text are noticed by no script. Both reference models come from one author. No Rust was written or run by the author.

#### D-232
- **Decision:** Which earlier code each version's text and code are built on, and how requirement and break numbers are given (engineering and numbering only, versions 3 to 8).
- **Chosen:** Version 4 on version 3 as built, 5 on 4, 6 on 5, 7 on 5 and later moved onto 6, 8 on the version 7 text without 6. Lanes reserve or take the next free numbers, and the coordinator renumbers at merges. Version 3 also: no recorded value of versions 1 and 2 may change, the author of the oracle (the second, independent program) works from the rules text alone, and old sketch test vectors are remade only when their area is built.
- **Rejected:** Building on the older draft branches.
- **Rests on:** house rule with no source (work order).
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page. The version 7 inspection states the cost of the number clash: 154 requirement ids were taken twice by versions 6 and 7, and version 7 moves.
- **Detail in:** `v3/RULINGS-V3.md`; `v4/RULINGS-V4.md`, `v5/RULINGS-V5.md`, `v6/RULINGS-V6.md`, `v7/RULINGS-V7.md`, `v8/RULINGS-V8.md` (Working); `v7/text-inspect/INSPECT.md`
- **Note:** `v8/text/FOR-INSPECTOR.md` says version 8's numbers also collide with version 6.

#### D-233
- **Decision:** The five-minute limit on the quick test tier (`fast`) is left as written, although the card-year part took about 14 minutes on the laptop.
- **Chosen:** No change now. Measure alone on the main PC at the handoff, then either change the limit or move work of the three longest test programs to release.
- **Rejected:** Changing the text or moving tests now.
- **Rests on:** project rule (proof design section 15). The limit is stated for the reference machine; these times were taken on another machine under load.
- **Departs from the source?** no (no published source is involved). The laptop runs over the project's own limit.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v3/RULINGS-V3.md` (30 December)
- **Note:** D-201 records Julian saying test time is not a worry now.

#### D-234
- **Decision:** In clearing in parts, a part (one of several submissions of one purchase) that was sent before the final one but arrives after it is flagged like a late one.
- **Chosen:** It is posted and flagged `AFTER_END` (after the approval had ended). A second part marked final leaves a stored mark of its own.
- **Rejected:** No flag at all, or an order number that the merchant's side vouches for.
- **Rests on:** house rule. Clearings travel in batches and can change places, and the program cannot tell the two cases apart.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** One rule, no layout change.
- **Detail in:** `v7/text/FOR-INSPECTOR.md` forks 1 and 8; `v7/text-inspect/INSPECT.md` forks 1 and 8
- **Note:** Restates D-094 with its alternatives and cost. A reader of the flag must not take it as proof of a merchant's error. The author puts this first among what a specialist should see.

#### D-235
- **Decision:** A part number used twice on one approval counts once, even when the second record carries another amount, and the account shows no trace.
- **Chosen:** Drop the second record silently. Only the message log shows it.
- **Rejected:** A mark on the approval. The inspector also names a dead letter (a kept rejection record) when the amounts differ.
- **Rests on:** house rule with no source. A repeat after a failure is common; two claims under one number are an error.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** A free bit of the approval record. Cheap now and dearer once test streams are fixed.
- **Detail in:** `v7/text/FOR-INSPECTOR.md` fork 2; `v7/text-inspect/INSPECT.md` fork 2
- **Note:** The inspector says a specialist will object to this one: a merchant that numbers two shipments alike loses the second amount. Following the repeat rule justifies dropping it, not dropping it silently. No check can see it.

#### D-236
- **Decision:** A reversal (the merchant taking back an approval before clearing) for more than the approved amount is kept as named, and the approval then stands at zero.
- **Chosen:** Keep it. The original request may still be on its way, so the amount cannot be judged when it arrives.
- **Rejected:** Refuse it.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** Moderate, since the handling of repeats depends on it.
- **Detail in:** `v7/text/FOR-INSPECTOR.md` fork 3; `v7/text-inspect/INSPECT.md` fork 3

#### D-237
- **Decision:** A statement counts one purchase for each settlement step (the periodic batch run) that charged an approval, so two parcels charged on two days count as two.
- **Chosen:** Count per step, as ruling L8 states the rule.
- **Rejected:** One per approval, which the reason given with L8 would suggest ("one approval is one purchase, however it clears").
- **Rests on:** house rule with no source. Regulation Z, read as text, says nothing about how a statement counts purchases.
- **Departs from the source?** no. No amount and no past-due mark depends on it.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026 (the rule; D-088). The clash with its reason has not been answered by him.
- **Cost to reverse:** Cheap, but it needs a way to know that an approval was already counted.
- **Detail in:** `v7/text/FOR-INSPECTOR.md` fork 6; `v7/text-inspect/INSPECT.md` fork 6
- **Note:** The inspector says to ask Julian to confirm the rule, not the reason, and that a specialist would rather show every submission as its own statement line, which is neither option.

#### D-238
- **Decision:** A statement's purchases are what was charged in its billing cycle, so one order shipped in parts can appear on two statements.
- **Chosen:** As stated.
- **Rejected:** Put the whole order on one statement (the author says this would charge twice).
- **Rests on:** house rule with no source. Regulation Z, read as text, says nothing about several shipments of one purchase.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v7/text/FOR-INSPECTOR.md` fork 7; `v7/text-inspect/INSPECT.md` fork 7
- **Note:** The author sees no real choice. Disputes will have to name the posting. When the first minimum is missed, the late fee is worked from the statement that has the first part alone (examples P14, P15).

#### D-239
- **Decision:** The generated test data splits, takes back and leaves open set shares of purchases.
- **Chosen:** 10 % of purchases split, 2 % taken back, a fifth of the split ones never closed.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source. These are invented defaults, not market figures.
- **Departs from the source?** not stated in the page. Never closing a split preauthorization departs from rule 2.10.1.1 (D-101).
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v7/text/FOR-INSPECTOR.md` fork 10; `v7/RULINGS-V7.md` (Corrections)
- **Note:** The disagreements listed under D-101 are now settled. The rulings page says the coordinator read the passages again and the text author is right in each.

#### D-240
- **Decision:** Interest (rules version 8) applies to a whole run; a running year cannot change into or out of it.
- **Chosen:** No change in mid-year is defined.
- **Rejected:** Two ways to start in mid-year. Example E1 (30,000 cents at 36.5 %, never paid, change on 15 January): from the start of the run the 1 February statement has 930 cents. A sum that begins on the day of the change gives 540 cents. A due day that charges back to the statement cut gives 930, for 13 days on which the account was promised no interest.
- **Rests on:** house rule with no source. No text says which way is right, and the account opening carries no rate then.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** A record that sets a rate and a rule for the open statement. Nothing in version 8 has to move.
- **Detail in:** `v8/RULINGS-V8.md` (Working, last); `v8/text/FOR-INSPECTOR.md` fork 1
- **Note:** The author names forks 1 to 3 as deciding money and asks that Julian look at them.

#### D-241
- **Decision:** A billing cycle that began charged is charged interest to its end, also after the old balance has been paid in full ("trailing interest").
- **Chosen:** Charge to the end of the cycle. Example E24: 33,450 cents is paid to the cent on 20 February, four days before the due day, and the next statement still has 602 cents of interest, for 2 to 19 February.
- **Rejected:** Payment in full brings back the grace period (interest-free time) at once, which would give 0.
- **Rests on:** 12 CFR 1026.54, comment 54(a)(1)-2.ii.A, read as text: the issuer in the regulation's own example does this.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** A second running sum of eight bytes, and the account record has no whole field of that size left.
- **Detail in:** `v8/text/FOR-INSPECTOR.md` fork 2

#### D-242
- **Decision:** To keep the grace period, the cardholder must pay the whole new balance, late fee and interest included.
- **Chosen:** Whole balance. Example E11: 30,000 of 30,930 cents is paid, all but the interest. The account stays without grace, pays 266 cents on the next statement and is charged in the cycle after.
- **Rejected:** Count purchases only, which would make that later cycle free.
- **Rests on:** 12 CFR 1026.54, comment 54(a)(1)-1, read as text: the condition is left to the issuer. The choice is a house rule.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** A second amount on the statement record, which is full.
- **Detail in:** `v8/text/FOR-INSPECTOR.md` fork 3

#### D-243
- **Decision:** The year-to-date interest is the sum of the interest actually charged on each statement, filed by the statement's closing day.
- **Chosen:** Add statement by statement. Example E67: 930 + 928 = 1,858 cents.
- **Rejected:** Divide the whole year's sum once, which gives 1,859, a cent nobody was charged.
- **Rests on:** house rule; no source named for adding statement by statement.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** A change of text only.
- **Detail in:** `v8/text/FOR-INSPECTOR.md` fork 4
- **Note:** Adds to D-118, which fixed the closing day.

#### D-244
- **Decision:** The statement shows the balance that interest was figured on as a sum of daily balances in cent-days (cents times days), not as an average in dollars.
- **Chosen:** The sum.
- **Rejected:** An average daily balance in dollars.
- **Rests on:** 12 CFR 1026.7(b)(5), comment 7(b)(5)-4.i.C, read as text: the sum is among the accepted forms.
- **Departs from the source?** not stated in the page. D-117 records that the explanation of the balance, or a telephone number for one, is missing.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** A change of text only.
- **Detail in:** `v8/text/FOR-INSPECTOR.md` fork 5
- **Note:** The author says a cardholder would find it odd.

#### D-245
- **Decision:** A statement cut so late that its due day falls after the next close is never tested for full payment, and its account keeps the grace period.
- **Chosen:** Keep grace. Example E32: 30,000 cents unpaid and no interest in that cycle.
- **Rejected:** not stated in the page.
- **Rests on:** house rule; the past-due mark has done the same since version 2.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v8/text/FOR-INSPECTOR.md` fork 6
- **Note:** It takes a gap in the time-signal records (TICKs). An ordinary run never has one.

#### D-246
- **Decision:** Details of the interest arithmetic: a 365-day year, no minimum interest charge, a day when the account is in credit adds nothing, and the unpaid part counts from the day of the statement cut to the due day, both included.
- **Chosen:** As stated. A day in credit adds 0 and never lowers the sum (E12). After a late statement cut the days before it are free (E1, E4, E33).
- **Rejected:** not stated in the page.
- **Rests on:** house rules with no source (HR-I1 to HR-I8: method, 365 days, truncation and the condition of grace among them). 12 CFR 1026.9 and 1026.11 were not opened; 1026.11(a) is taken from the gap decision page.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v8/text/FOR-INSPECTOR.md` "What the outside sources changed", claims 2 and 3; `v8/text/NOTES.md`
- **Note:** Federal Register notices keep the threshold for disclosing a minimum interest charge at $1.00 through 2027; version 8 has no such charge. The author says the text was not inspected and both models come from one author.

#### D-247
- **Decision:** The repayment estimates required on statements (12 CFR 1026.7(b)(12)) stay left out of version 8 and are planned for a later statement completeness version.
- **Chosen:** Leave them out for now. The page calls that version 18; `vfinal/PLAN.md` (second issue) numbers it 22.
- **Rejected:** Adding them with interest.
- **Rests on:** 12 CFR 1026.7(b)(12), read as text. The estimates are asked for at every version, with interest or without, except for cycles whose minimum payment pays the whole balance, among other cases.
- **Departs from the source?** Yes. The statement lacks items the regulation requires.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v8/RULINGS-V8.md` (Working, fourth); `v8/text/FOR-INSPECTOR.md` "Where my reading differs" (from the rulings page)
- **Note:** The omission itself was accepted earlier (D-008). One sentence of the earlier ruling needs care: the 1 % plus interest minimum (D-106) stops the warning of 1026.7(b)(12)(ii) falling due, not the estimates.

#### D-248
- **Decision:** Build and test arrangements for interest (engineering only).
- **Chosen:** The text is written on the uninspected version 7 text, without version 6. It tells merchant refunds where to find three things they need (the day's balance in an interest-free cycle, the full-balance test, the unpaid part charged when grace is lost) and writes no refund text. The big cross-check run (`matrix`) and the seeded kills over `interest` start at release scale; the quick tier has only aimed kills.
- **Rejected:** `matrix` in the merge gate, which could be done later if there is room. Writing refund rules now.
- **Rests on:** house rule with no source (work order and test design).
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian (the test scale is the author's fork)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v8/RULINGS-V8.md` (Working, first and third); `v8/text/FOR-INSPECTOR.md` fork 8 and "Claims to check"
- **Note:** Stated weaknesses: no Rust was written or run; seven planted wrong programs pass every invariant; run times and two floors of the attack tests were not computed; the text has not been inspected.

#### D-249
- **Decision:** The version 3 attack-test lane was sent back once because one test would still pass when five of the ten test suites were no longer required to pass (the test of requirement line PROOF-412).
- **Chosen:** Send it back for a repair. The inspector found no defect in the program, and the line was true at that point; only its guard was not.
- **Rejected:** Accepting the lane as it was.
- **Rests on:** the inspection (engineering; no outside source).
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v3/L5/INSPECT.md` blocking finding 1; `v3/L5/FOR-INSPECTOR.md` Commits (B-105, B-106)

#### D-250
- **Decision:** The version 5 data generator and checker lane was merged locally on the inspector's verdict MERGE, with four known gaps in its tests.
- **Chosen:** Merge, and close the four gaps (lines WORLD-415, WORLD-417, WORLD-118 and WORLD-119) in the joining step.
- **Rejected:** Sending the lane back first.
- **Rests on:** the inspection (engineering; no outside source). The inspector says the code is right in all four cases, but the tests would not notice if it stopped being right.
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v5/world/INSPECT.md` non-blocking finding 1

#### D-251
- **Decision:** The eleven open questions the author of the version 5 rules text raised (entries D-051 to D-061) are no longer only the author's choices: the coordinator builds on them.
- **Chosen:** Proceed on all eleven as working readings; the inspector's view on each is in its report.
- **Rejected:** Wait for Julian before the code lanes start.
- **Rests on:** the text passed its inspection with no blocking finding (engineering).
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page. Code for version 5 is being built on them.
- **Detail in:** `v5/RULINGS-V5.md` "State on 29 December, evening"; `v5/text-inspect/INSPECT.md`

#### D-252
- **Decision:** The release-build test that alone guards the missed-clearing rule is added to the card-year test command in the project's working rules (`AGENTS.md`).
- **Chosen:** Add it.
- **Rejected:** Leave the coordinator to run it by hand before each merge.
- **Rests on:** house rule with no source (engineering).
- **Departs from the source?** no
- **Who decided:** Julian, in his own words ("Yep go ahead", 30 December 2026)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v4/TODO.md` "Julian, 30 December"
- **Note:** Ruled, not yet committed (stated by the coordinator, 30 December). The requirement it guards is `ENGINE-SETTLE-087`, from version 4 on.

### Front of the path and tokens (versions 10 and 12)

#### D-253
- **Decision:** The front of the path (how a card was presented: chip, stripe or typed number) is rules version 10, its text is written before versions 7 to 9 are finished, and the merchants' banks (acquirers) are left to a later version of their own.
- **Chosen:** Version 10. The text is written on version 6's text, because the stand-in rule (the network answering for a late issuer) is needed first. It says what the acquirer version will need and writes none of it. The source is the decision draft.
- **Rejected:** Put acquirers into this version (the parent design does). Wait for versions 7 to 9 before writing. (The plain opposite of the choice; the page names no other.)
- **Rests on:** house rule with no source; the acquirer split rests on the ruling of 28 December (D-158).
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** Numbers follow landing order; if the order changes, only the number changes.
- **Detail in:** `fop/RULINGS-FOP.md` section "Working"
- **Note:** The page says disputes then take 11 and tokens 12, and names the acquirer version 17. `vfinal/PLAN.md`, second issue, is later: acquirers are version 19 and entry limits version 20.

#### D-254
- **Decision:** The check of the proof of presentation (a house-made keyed value) is made once, at intake, and whoever answers the request reads that result; anything that is not "proven" or "claimed" counts as refused.
- **Chosen:** The intake step (`card.edge`) recomputes the value on both halves of an authorization and notes proven, claimed or refused. The network step reads it for a late request, the issuer step otherwise.
- **Rejected:** The issuer step overrides a stand-in approval afterwards (a forged request would use up the real cardholder's stand-in limits). Treat a bad value as a rejected record with no answer (the request is left unanswered).
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `fop/text/NOTES.md` "Decided, with the reason"
- **Note:** A missing note reads as refused.

#### D-255
- **Decision:** A request whose presentation is refused is answered with one code, 8, whether the issuer or the network answers it.
- **Chosen:** One code, 8. For a late request the order is: no route 4, presentation 8, overtaken 7, limits 7, approve 6. In time: no route 4, account not open 3, presentation 8, request limit 5, funds 2, approve 1.
- **Rejected:** Not stated in the page beyond the ordering.
- **Rests on:** house rule with no source; the order of tests was accepted on 28 December (route, credential, open account, presentation, request limit, credential control, funds).
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `fop/text/NOTES.md`; `fop/RULINGS-FOP.md` "Ruled"
- **Note:** The same forged request on an account that is not open gets 8 when late and 3 when in time. These are the card year's own codes, not ISO 8583 codes.

#### D-256
- **Decision:** When the presentation of a request is refused, no credit decision is made on it.
- **Chosen:** As version 6 does with late requests: a routed request on an open account with a refused presentation gets no credit decision. The existing request limit and authorization lines stay unchanged.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `fop/text/NOTES.md` "Decided, with the reason"

#### D-257
- **Decision:** A forged request still counts against the account's request limit (the cap on how many requests an account may make in a period).
- **Chosen:** Every accepted authorization request counts, forged or not.
- **Rejected:** Not counting a refused forgery. A forger who states a huge amount would then lock the account in the same way.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian (the page marks it "Fork")
- **Cost to reverse:** not stated in the page.
- **Detail in:** `fop/text/NOTES.md` "Decided, with the reason"; `fop/text/FOR-INSPECTOR.md` fork 2
- **Note:** Forged requests can use up the real cardholder's limit where one is set (with a limit of 2, two forgeries and a genuine request for 1.00 dollar is declined). The author marks this as the one to ask a specialist about first.

#### D-258
- **Decision:** A request that states no entry method (value 0) is malformed from version 10 on.
- **Chosen:** Entry method 0 is malformed.
- **Rejected:** Accept it (not spelled out in the page).
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian (the page marks it "Fork")
- **Cost to reverse:** not stated in the page.
- **Detail in:** `fop/text/NOTES.md` "Decided, with the reason"
- **Note:** So a data stream (the ordered file of records) built for an earlier version has no accepted authorization half at version 10.

#### D-259
- **Decision:** Engineering choices of the version 10 text: message layout, storage byte, and how the change is tested (one entry for all).
- **Chosen:** A 40-byte keyed message; byte 1 of the stored approval record holds entry method, authentication and result, with one bit left for tokens; the intake step declares its working byte only from version 10, so older chains are unchanged; six exceptions in the data generator's design listed in a table; extra crowded test streams; a separate measurement command for the cost of the check.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source. RFC 2104, RFC 4231 and one web payment specification read as text; the card network's manual read in named passages, which give no cryptogram layout and no answer to a wrong one.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `fop/text/NOTES.md`
- **Note:** Stated costs, from the ruling page: two keyed hashes per authorization, a change to one engine requirement line, and a hand-written SHA-256 in the second checking program. The keyed value does not cover merchant category, issuer or time (D-156).

#### D-260
- **Decision:** A forged request (the keyed proof of the card does not match) that arrives while the issuer is silent is refused by the network before it looks at its own limits.
- **Chosen:** The network refuses it, and it takes nothing from the day's stand-in amount.
- **Rejected:** The network approves within its limits and the issuer corrects afterwards: a forger could use up the day and the real cardholder would be declined.
- **Rests on:** ruling 4.1 and Mastercard Transaction Processing Rules 2.2.2, read as text.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** Changes to two processing steps and four requirement lines.
- **Detail in:** `fop/text/FOR-INSPECTOR.md` "Forks taken, for Julian" 1

#### D-261
- **Decision:** The keyed value that proves a card was present has eight bytes.
- **Chosen:** Eight bytes; forging it blind succeeds once in 2^64 tries.
- **Rejected:** Ten bytes or more.
- **Rests on:** RFC 2104 (the standard for keyed hashes), read as text: it recommends ten bytes or more.
- **Departs from the source?** Yes: shorter than RFC 2104 recommends; the design says so.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** A longer value needs bytes kept for tokens.
- **Detail in:** `fop/text/FOR-INSPECTOR.md` "Forks taken, for Julian" 11

#### D-262
- **Decision:** A card's own number cannot be ended and reissued (for example after it is lost or stolen).
- **Chosen:** Not in this version: the record that manages credentials touches only the two tokens (stand-in numbers) and the virtual card. The later card-numbers area says a number is never replaced.
- **Rejected:** Let the card's own number be ended and reissued.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian (the pages before had no recommendation)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `tokens/RULINGS-TOKENS.md` "Decided by the coordinator at launch"

#### D-263
- **Decision:** A request that carries no card number is a request by the card itself, under the account the data stream names.
- **Chosen:** As stated, as in versions 1 to 11. Every earlier stream stays well formed.
- **Rejected:** Every authorization must carry a number, which would make every earlier stream malformed.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `tokens/RULINGS-TOKENS.md` "Decided by the coordinator at launch"

#### D-264
- **Decision:** An instruction about a token or virtual card for an account that is not open has no effect and is counted.
- **Chosen:** The rule versions 1 to 5 already have for a record naming an account that is not open.
- **Rejected:** A second, separate rule.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `tokens/RULINGS-TOKENS.md` "Decided by the coordinator at launch"

#### D-265
- **Decision:** When the issuer is late and the card network declines a virtual card, the answer is the same refusal code as any other stand-in refusal.
- **Chosen:** No new response code.
- **Rejected:** A code of its own for this case (response codes are nearly used up).
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `tokens/RULINGS-TOKENS.md` "Decided by the coordinator at launch"
- **Note:** An observer cannot tell this cause apart from the code alone; it can be read from the approval's place and the stand-in mark. The decline itself was ruled earlier (D-163 to D-167).

### Disputes (version 11)

#### D-266
- **Decision:** The text for disputes (rules version 11, the issuer's side only) is written now, on the unfinished interest text.
- **Chosen:** Write on versions 1 to 5, the text of 7 and the text of 8; versions 6, 9 and 10 reach it by later merges. The number of accounts' stored records grows, so no run can change into this version in mid-year.
- **Rejected:** Wait until the other texts are accepted.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v11/RULINGS-V11.md` "Working"; "Ruled" for the numbers
- **Note:** Changes the plan of D-119 (rework once, build last) only in timing of the text. `vfinal/ALLOCATION.md` names the dispute invariants VD; this later page says keep DV.

#### D-267
- **Decision:** A dispute names the posting it contests (a purchase cleared in parts has several), and the 60 days run from the first statement that shows that part.
- **Chosen:** The dispute record names the part and holds what it needs; no byte of the approval record is used.
- **Rejected:** The first design, one byte on the approval record, which cannot name parts (D6, not accepted, D-126).
- **Rests on:** Item 80 of the backlog sweep; 12 CFR 1026.13(b)(1) gives the 60 days from the statement.
- **Departs from the source?** no, as far as stated
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v11/RULINGS-V11.md` "Working" (item 80); `vfinal/TRIAGE-DESIGN.md` section 4, "Version 11"
- **Note:** This is the answer to D6 (D-126). The page asks the text to settle the item or to state it as left out with its reason. No text notes for version 11 exist yet.

#### D-268
- **Decision:** A claim that a payment or a refund was not credited can be made; four other kinds of billing error are left out.
- **Chosen:** Add kind 4 of 1026.13(a). State kinds 2, 5, 6 and 7 as not modelled.
- **Rejected:** Keep the earlier set of kinds only. (The plain opposite of the choice; the page names no other.)
- **Rests on:** 12 CFR 1026.13 (read as text for the disputes draft, `sk-disputes/REPORT.md`), 1026.13(a).
- **Departs from the source?** yes: kinds 2, 5, 6 and 7 of the rule's billing errors are not modelled.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v11/RULINGS-V11.md` "Working" (item 161); `vfinal/TRIAGE-DESIGN.md` section 4, "Version 11"
- **Note:** The page asks the text to settle the item or to state it as left out with its reason. No text notes for version 11 exist yet.

#### D-269
- **Decision:** A cardholder can withdraw a claim.
- **Chosen:** One more verdict value for a withdrawal.
- **Rejected:** No withdrawal (the earlier state). (The plain opposite of the choice; the page names no other.)
- **Rests on:** Comment 13(b)-1 to 12 CFR 1026.13, cited; how it was read is not stated in the page.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v11/RULINGS-V11.md` "Working" (item 163); `vfinal/TRIAGE-DESIGN.md` section 4, "Version 11"
- **Note:** The page asks the text to settle the item or to state it as left out with its reason. No text notes for version 11 exist yet.

#### D-270
- **Decision:** After one dispute, a different error, or another part, of the same purchase can still be claimed, within the amount posted.
- **Chosen:** Widen D8: only the same error cannot be raised again. A common bound keeps the disputed amounts within the posting.
- **Rejected:** One dispute per purchase (D8 as accepted, D-128).
- **Rests on:** 12 CFR 1026.13 (read as text for the disputes draft, `sk-disputes/REPORT.md`), 1026.13(h).
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v11/RULINGS-V11.md` "Working" (item 165); `vfinal/TRIAGE-DESIGN.md` section 4, "Version 11"
- **Note:** Overtakes D-128, which was Julian's accepted answer. The page asks the text to settle the item or to state it as left out with its reason. No text notes for version 11 exist yet.

#### D-271
- **Decision:** Holding back a disputed amount does not cost the interest-free period on the rest of the statement.
- **Chosen:** Grace (no interest if the statement is paid in full) is kept on the rest.
- **Rejected:** Treat the unpaid disputed amount as losing grace (the earlier state). (The plain opposite of the choice; the page names no other.)
- **Rests on:** Comment 13(d)(1)-3 to 12 CFR 1026.13, cited; how it was read is not stated in the page.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v11/RULINGS-V11.md` "Working" (item 167); `vfinal/TRIAGE-DESIGN.md` section 4, "Version 11"
- **Note:** The page asks the text to settle the item or to state it as left out with its reason. No text notes for version 11 exist yet.

#### D-272
- **Decision:** When a claim is upheld, the interest charged on the amount is credited back with it.
- **Chosen:** The credit brings back the interest on the amount.
- **Rejected:** Credit the amount and late fee only (the earlier state). (The plain opposite of the choice; the page names no other.)
- **Rests on:** 12 CFR 1026.13 (read as text for the disputes draft, `sk-disputes/REPORT.md`), 1026.13(e)(1).
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v11/RULINGS-V11.md` "Working" (item 168); `vfinal/TRIAGE-DESIGN.md` section 4, "Version 11"
- **Note:** Needs the day of the credit (item 171). The page asks the text to settle the item or to state it as left out with its reason. No text notes for version 11 exist yet.

#### D-273
- **Decision:** After a claim is denied, the account gets its time to pay without interest again, if it had that right when it complained.
- **Chosen:** Restore the time to pay without interest after a denial.
- **Rejected:** Do not restore it (the earlier state). (The plain opposite of the choice; the page names no other.)
- **Rests on:** Comment 13(g)(2)-1 to 12 CFR 1026.13, cited; how it was read is not stated in the page.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v11/RULINGS-V11.md` "Working" (item 169); `vfinal/TRIAGE-DESIGN.md` section 4, "Version 11"
- **Note:** Needs the day of the credit (item 171). The page asks the text to settle the item or to state it as left out with its reason. No text notes for version 11 exist yet.

#### D-274
- **Decision:** A payment goes to amounts not in dispute first.
- **Chosen:** Undisputed amounts are paid first.
- **Rejected:** Let a payment go to the disputed amount (the earlier state). (The plain opposite of the choice; the page names no other.)
- **Rests on:** Item 170 of the backlog sweep; `vfinal/TRIAGE-DESIGN.md` says the draft cites comment 53-3 to 12 CFR 1026.53; how it was read is not stated in the page.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v11/RULINGS-V11.md` "Working" (item 170); `vfinal/TRIAGE-DESIGN.md` section 4, "Version 11"
- **Note:** The page asks the text to settle the item or to state it as left out with its reason. No text notes for version 11 exist yet.

#### D-275
- **Decision:** The day a dispute credit is made is stored on the dispute record.
- **Chosen:** Store the day, in the dispute record (bytes `50..52`).
- **Rejected:** Store no date (the earlier choice, D-137).
- **Rests on:** Needed to work out the interest to give back (items 168, 169); the later chargeback area reads it.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v11/RULINGS-V11.md` "Working" (item 171); `vfinal/TRIAGE-DESIGN.md` section 4, "Version 11"; `vfinal/ALLOCATION.md`
- **Note:** Overtakes D-137 on storing the date. Showing dispute credits on statements is a separate item (185) for statement completeness.

#### D-276
- **Decision:** A data stream with more claims for an account than it has places is refused at the start where the text can say so, and otherwise the extra claim is rejected and counted; no claim is lost in silence.
- **Chosen:** Refuse at the start, else dead-letter (set the record aside as rejected) and count.
- **Rejected:** Drop the extra claim silently. (8 places per account by default, D-138.)
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v11/RULINGS-V11.md` "Working" (item 184); `vfinal/TRIAGE-DESIGN.md` section 4, "Version 11"
- **Note:** Refused claims also use up places (backlog item 184). The page asks the text to settle the item or to state it as left out with its reason. No text notes for version 11 exist yet.

#### D-277
- **Decision:** The past-due mark still stays after a credit shows that the smaller minimum had been met, until a later version corrects statements.
- **Chosen:** Keep D13 in this version and state the need: statement completeness will count a corrected statement as met.
- **Rejected:** Clear the mark in this version. (The plain opposite of the choice; the page names no other.)
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v11/RULINGS-V11.md` "Working"
- **Note:** D-133 stands for version 11 and is to be revisited by a later area. It is the reading against the cardholder.

#### D-278
- **Decision:** A refund and a dispute on the same purchase must not be taken off twice.
- **Chosen:** Write the pair as worked examples in a file of their own, marked as waiting for the merge with merchant refunds. The network's side, a second rate and returned payments are stated as needs and not written here.
- **Rejected:** Write the refund and dispute rule now, or leave the pair unstated. (The plain opposite of the choice; the page names no other.)
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v11/RULINGS-V11.md` "Working" ("Later areas, stated as needs")
- **Note:** The rule itself is not yet written.

#### D-279
- **Decision:** How an upheld dispute gives back fees and interest: the text works out what the account would owe had the disputed amount never been charged, and credits the difference.
- **Chosen:** One rule for fees and interest together. It never raises interest, rewrites no statement and clears no past-due mark. It is not exact in four places, each in the cardholder's favor (days with a balance below the removed amount; payments after the due day; grace lost again at the due day; the running cycle).
- **Rejected:** Exact recalculation as if the charge had never existed (the table holds no day for each payment).
- **Rests on:** 12 CFR 1026.13, comment 13(g)(2)-1 for the time to pay after a denial; the method itself is a house rule.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian (a choice of the text lane; the text is not yet inspected)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v11/text/NOTES.md` section 1

### Merchant refunds (version 9)

#### D-280
- **Decision:** Each merchant refund (money a shop gives back for a purchase) gets a numbered record of its own, with a fixed number of places per account (`F`), and a stream with more refunds than places is refused at the start where the rules can say so.
- **Chosen:** One record (slot) per refund. `F` is a run setting that follows from the generated refund rate and the length of the run. A generator never makes a stream with too many. A hostile stream is refused at the start where the text can say so, else the extra refund is set aside as a rejected record (dead-lettered), counted and stated, and is not credited.
- **Rejected:** A refund total on the approval. A refund number on the account record. A clearing marked as going the other way. A bare 64 places. The draft's first form, where a 65th refund was simply set aside.
- **Rests on:** the statement must show each credit (12 CFR 1026.7(b)(3), read as text). The second reader calls that reason weak and names better ones: recognising repeats and checking each refund.
- **Departs from the source?** Yes, for a refund beyond the last place: 12 CFR 1026.12(e)(2) requires the credit.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** expensive (table layout, statement rule and what disputes read all change).
- **Detail in:** `sk-refunds/REPORT.md` "Final questions" 1; `v9/RULINGS-V9.md` "Working"
- **Note:** The refusal at the start comes from the backlog triage and is later than the draft's answer.

#### D-281
- **Decision:** The number of refund places rests on an invented refund rate of 33 refunds for 1,000 purchases, which gives 66 places for the one-year data set (`year`).
- **Chosen:** 33 per 1,000. The rate is a setting of the data generator (the "world"). Ten years at this rate would need 512 places.
- **Rejected:** A fixed 64 with no rate. The second reader showed that at 8 or 10 refunds per 100 purchases a busy account would often pass 64.
- **Rests on:** invented. The one outside figure found (15.8% of retail sales returned in 2025, National Retail Federation, by value, retail only) was read through a summarising tool and points higher.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page (the page says the rate is a parameter of the world)
- **Detail in:** `sk-refunds/REPORT.md` "Revision", thing 5, and question 1
- **Note:** The generator also invents that 100 refunds in 1,000 name no purchase. The later rules text uses 30 refunds per 1,000 purchases, not 33, and by default gives each account twice the expected number of places and 16 more (`v9/text/FOR-INSPECTOR.md` forks 6 and 7). Both rates are for the specialist.

#### D-282
- **Decision:** A refund authorization (the shop's announcement of a refund to the issuer before it clears) is not modelled, and a refund is credited with or without one.
- **Chosen:** A refund arrives only as a finished, cleared transaction. There is no pending refund and no answer to an announcement. This is a stated omission.
- **Rejected:** A pending announced refund that lapses after 5 days and gets no answer (the first draft of version 13, kinds of authorization). An announcement with an answer, as a separate version.
- **Rests on:** Mastercard Transaction Processing Rules 2.8, 2.13.1, 2.13.2, 3.3.1 and 3.14.1, read as text in part. No money and no answer depends on the announcement.
- **Departs from the source?** Yes. Rules 2.13.1 and 3.3.1 require online authorization of refunds in the United States (2.13.1 since 1 October 2025). Rules 2.2 and 2.13.2 require the issuer to support and answer the request, and 2.13.2 to show a pending refund. The manual conflicts with itself: a table in 3.14.1 allows a refund without authorization.
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page. The bytes the announcement wanted have since gone to taking a refund back. The reviewer says that if it is wanted it belongs in a version of its own.
- **Detail in:** `sk-refunds/REPORT.md` "Final questions" 2; `sk-auth-kinds/REPORT.md` "Revision" question 11; `sk-auth-kinds/REVIEW.md` finding 3; `vfinal/ALLOCATION.md` "Changes after the first reviews"
- **Note:** The plan Julian approved on 30 December (`vfinal/PLAN.md`) names refund authorization for version 13. The reviewer says dropping it is his choice and should be put to him as one question. A specialist should say which of the manual's two rules holds.

#### D-283
- **Decision:** The four cases of D-145 are now asked one by one, and a refund against a reversed approval is added: every such refund is still credited in full and marked.
- **Chosen:** Credit in full and at once: a refund larger than its purchase (`OVER_REFUNDED`), of a purchase never posted (`NOT_POSTED`), of a declined purchase, and of an expired or reversed approval.
- **Rejected:** Hold it. Refuse it. The issuer holds or reviews the credit. For a refund above its purchase, credit only up to what was posted.
- **Rests on:** 12 CFR 1026.12(e)(2) and the return-shipping exception of Mastercard rule 3.14.1, read as text. That the money has reached the issuer with the refund's clearing is the author's reading of rule 2.13.2, not a sentence in it.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** moderate
- **Detail in:** `sk-refunds/REPORT.md` "Final questions" 4 to 7
- **Note:** The mark for a purchase never posted stays when the purchase posts later.

#### D-284
- **Decision:** A refund is not a payment: the minimum payment stays due unless the refund leaves less than the minimum owed on that statement.
- **Chosen:** The past-due test asks for the lesser of the minimum and what is left of the statement.
- **Rejected:** Ignore refunds (an account whose only purchase was fully refunded would pay a late fee while owing nothing). Count every refund like a payment.
- **Rests on:** no law and no network rule. One large issuer's public help page (Discover), now opened by the author too, says a refund does not count toward the minimum while a balance is carried. A second page (Capital One) says the same and is counted as one voice, since Discover's page calls itself a Capital One page. The "less than the minimum is left" half is on neither page: it is the draft's inference.
- **Departs from the source?** no source to depart from
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** cheap in layout, costly in results (every fee and example around a refund changes).
- **Detail in:** `sk-refunds/REPORT.md` "Final questions" 8 and "Declined or put differently"; `v9/RULINGS-V9.md`
- **Note:** Discover's page also says to pay the minimum when the refund comes after the due date. The rules text must say in both due-day tests (minimum and full balance) whether a refund counts. Marked for the specialist after questions 9, 10 and the refund rate.

#### D-285
- **Decision:** A refund lowers what the last statement asks for (minimum payment and grace period, the time in which no interest is charged if the statement is paid in full), except for the part that gives back purchases charged since that statement; where one purchase was charged partly before and partly after the statement date, a refund gives back the oldest charge first.
- **Chosen:** Old against new as in the draft, and oldest charge first (the rules text, later than the draft). A statement never asks for more than the account owes. Example: an order in two parcels, 120.00 on the statement and 180.00 charged after it; when the first parcel goes back, nothing is asked and no fee is charged.
- **Rejected:** Newest charge first (the draft's own wording): in that example it charges a 25.00 late fee and a past-due mark although everything on the statement went back. Also rejected: no split into old and new; every refund lowers the statement; no refund does.
- **Rests on:** no source; no split into old and new was found in any issuer's practice. A house rule argued from worked cases. Tried by the rule's author on 300,000 random small accounts. No model, no second reader.
- **Departs from the source?** no source to depart from
- **Who decided:** coordinator's working reading, not yet seen by Julian (the split into old and new); author's fork, not yet seen by Julian (oldest first, taken by the author of the rules text)
- **Cost to reverse:** One formula and no stored byte, but late fees around such refunds move, so every recorded result with one changes.
- **Detail in:** `v9/text/FOR-INSPECTOR.md` "First: the draft's rule fails in one case" and fork 1; `sk-refunds/REPORT.md` "Final questions" 9; `sk-refunds/RULINGS-REFUNDS.md`; `v9/RULINGS-V9.md`
- **Note:** The price of oldest first: when the second parcel goes back, one minimum is passed over and the money is owed without being asked for until the next statement. The draft's page and the rulings pages still say newest first; the later text page is taken.

#### D-286
- **Decision:** A refund that names no purchase counts for the cardholder against the last statement.
- **Chosen:** Yes. It counts as old, so it lowers what the last statement asks for.
- **Rejected:** Count it as new, so that it lowers nothing.
- **Rests on:** no source. Between two stories with the same records, the tie is broken for the cardholder.
- **Departs from the source?** no source to depart from
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** cheap in layout, costly in results
- **Detail in:** `sk-refunds/REPORT.md` "Final questions" 10 and "Revision", thing 3; `v9/text/NOTES.md` cases H22, H34
- **Note:** Stated weakness: if the shop leaves out the link, a cardholder can buy and return in one cycle and owe no minimum. Repeated every cycle, 60,000 cents can be owed for ever without a minimum (H34). No rule can tell this from a true return. A search of saved documents found that a Mastercard Switch Rules passage (16 December 2025, 5.4.14) gives refunds a field for the purchase's link identifier since 17 October 2025, so a missing link should be rarer than the generator's 100 in 1,000. For the specialist first.

#### D-287
- **Decision:** Project numbering and record layout: merchant refunds are rules version 9 with record kind 11 (`REFUND`), disputes move to version 11, and the area takes five more bytes of the approval record.
- **Chosen:** A new slot kind `REFUND`. Approval record bytes `32..36` (amount posted in the latest billing cycle) and byte `51` (that cycle). Refund checks are numbered `VR1` on, house rules `HR-R`. No response code, approval status bit, statement byte or statement flag. No run can change into this version in mid-year, because the table grows.
- **Rejected:** Disputes as version 10 (the front of the path takes 10). Byte 51 as the cycle of the first posting, with one byte only.
- **Rests on:** house rule: numbers follow landing order and are not fixed until a text is accepted.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v9/RULINGS-V9.md` "Working"; `vfinal/ALLOCATION.md`; `sk-refunds/REPORT.md` "Revision", thing 2
- **Note:** `vfinal/ALLOCATION.md` (later) gives the refund record's spare bytes `20..28` and `60..64` to the take-back of a refund, not to an announcement, and `28..32` to chargebacks.

#### D-288
- **Decision:** The refunds rules text is written beside the interest text, and what refunds need from interest is stated as needs.
- **Chosen:** Written on the version 7 text's branch. Until the interest text is under it, a version 9 run follows a stated interim rule, and the worked examples that pair refunds with interest are marked as waiting for the merge and kept in a file of their own.
- **Rejected:** Wait for the interest text first.
- **Rests on:** house rule with no source
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v9/RULINGS-V9.md` "Working"
- **Note:** The three places where interest must know of refunds: the day's balance (also in an interest-free cycle), the full-balance test, and the unpaid part charged when grace is lost.

#### D-289
- **Decision:** Version 9 leaves to later versions: paying out a credit balance (money the issuer owes the cardholder), taking a refund back, a refund and a dispute on one item, and the acquirer (the shop's bank) of a refund.
- **Chosen:** State them as needs and write none of them.
- **Rejected:** not stated in the page
- **Rests on:** house rule with no source
- **Departs from the source?** not stated in the page. Not paying out a credit balance departs from 12 CFR 1026.11(a) until that version lands (D-150).
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v9/RULINGS-V9.md` "Working"
- **Note:** The page also lists the announcement of a refund as left to kinds of authorization. A later page drops it (D-282).

#### D-290
- **Decision:** The refunds draft also fixes cases outside its questions, after its second reading.
- **Chosen:** A refund and a dispute on one item: the refund comes off first, the dispute only by what exceeds it. A refund between two parts of a purchase is marked as things stood at the step that credits it. A new mark `AFTER_TEST` records a refund that came after the due-day test, so the late fee can be checked exactly. A merchant number that differs from the purchase's gets no mark. A closed account does not exist. "A missing credit is a billing error" (1026.13(a)(4)) is read narrowly.
- **Rejected:** not stated in the page, except that no option "compare with what is owed" replaces the split (D-285).
- **Rests on:** house rules, worked by hand. `AFTER_TEST` rests on reasoning; no model was made.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian (the draft as a whole is the text lane's source, `v9/RULINGS-V9.md`)
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-refunds/REPORT.md` "The review, point by point"
- **Note:** Not covered: a payment returned after a refund, because returned payments did not exist when this was written. A later version (payments completed) adds them.

### Kinds of authorization (version 13)

#### D-291
- **Decision:** A request can be marked as an estimate or a final amount, held for 30 and 7 days; no mark means final.
- **Chosen:** A mark on the request, two hold periods (`ESTIMATE_DAYS` 30 and the existing hold period, `HOLD_DAYS`, 7). No mark is final.
- **Rejected:** One 7-day hold for every approval, as version 7 has it.
- **Rests on:** Transaction Processing Rules (Mastercard, 9 June 2026) 2.5.1, 2.7, 2.8, read as text. "No mark is final" is a house rule.
- **Departs from the source?** no for the two periods; the default for an unmarked request is the card year's own.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-auth-kinds/REPORT.md` section "Revision", question 1; `v13/RULINGS-V13.md`
- **Note:** Overtakes D-089 from version 13 on; Julian's answers of 30 December hold for versions 4 to 12. The reviewer asks who checks the mark: a shop that marks everything as an estimate gains 23 days.

#### D-292
- **Decision:** A merchant can extend an estimate with a further request, for zero or for an added amount.
- **Chosen:** The extension joins the first approval: its amount moves there and the 30 days start again for the whole amount. Only estimates can be extended.
- **Rejected:** No extension (version 7, D-085). Let the extension keep a hold of its own. Store the added amount in separate bytes.
- **Rests on:** Transaction Processing Rules (Mastercard, 9 June 2026) 2.9 and 3.15.1, read as text.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-auth-kinds/REPORT.md` section "Revision", question 2; `v13/RULINGS-V13.md`
- **Note:** Overtakes D-085 from version 13 on. The original amount is then no longer stored on the approval record. No greatest number of extensions was found in the rules read; see the 90-day limit.

#### D-293
- **Decision:** An extension for zero is approved even when the account is over its limit.
- **Chosen:** Approved.
- **Rejected:** Decline it. (The reviewer expects many issuers would.)
- **Rests on:** No source. The nearest text is rule 2.2, the account status inquiry, which must be approved when the account is open.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-auth-kinds/REPORT.md` section "Revision", question 3; `v13/RULINGS-V13.md`
- **Note:** Marked for the specialist first. How real issuers answer it is not known.

#### D-294
- **Decision:** A request that asks to extend a hold which has already ended is kept as an approval of its own.
- **Chosen:** It stands by itself, with its own hold.
- **Rejected:** Decline it, or hold nothing.
- **Rests on:** Transaction Processing Rules (Mastercard, 9 June 2026) 2.8 and 2.9, read as text, and the answer the shop has already been given.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-auth-kinds/REPORT.md` section "Revision", question 4; `v13/RULINGS-V13.md`
- **Note:** The page says an extension that begins to stand after an expiry is for the full amount; see the text-lane entry on that.

#### D-295
- **Decision:** A clearing or reversal sent under one number of a purchase uses up what is held for it under its other numbers.
- **Chosen:** The numbers of a purchase (the first request and its extensions) settle with each other at every settlement step (the periodic batch run), and a final part releases all holds.
- **Rejected:** Release the second hold only at midnight after a final part (the reviewer's rule, which leaves three gaps). Leave the hold (the first draft, which could leave the cardholder 28,000 cents below nothing for a month).
- **Rests on:** Transaction Processing Rules (Mastercard, 9 June 2026) 2.9, item 3, read as text: the issuer must release what is held above the claimed amount.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-auth-kinds/REPORT.md` section "Revision", question 5; `v13/RULINGS-V13.md`
- **Note:** One gap stays: a claim under an extension's own number that arrives before that extension's record shows 18,000 cents below nothing until the record comes, or until the first term ends.

#### D-296
- **Decision:** The merchant is told "approved" even where the extension then holds or extends nothing.
- **Chosen:** Approved is told; stated plainly.
- **Rejected:** Decline where nothing can be extended (the issuer cannot know this at that moment, says the reviewer).
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-auth-kinds/REPORT.md` section "Revision", question 6; `v13/RULINGS-V13.md`
- **Note:** The page lists this as its own question after the review.

#### D-297
- **Decision:** An estimate lives 90 days in all at most, however often it is extended.
- **Chosen:** 90 days, a run parameter (`ESTIMATE_LIFE_DAYS`). Two bytes of the approval record (`46..48`) are given for the day of first confirmation.
- **Rejected:** No limit, stated (the reviewer's choice). A count of renewals. A limit of a set number of days from the request.
- **Rests on:** Invented number, no source. The manual sets no longest life in rules 2.5 to 2.13, 3.3.1 and 3.15.1, read as text and searched.
- **Departs from the source?** not stated in the page. The manual sets none, so a merchant's extension that the manual allows can end early.
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** The number is a setting of the run. The reviewer rates a change to the rule as moderate.
- **Detail in:** `sk-auth-kinds/REPORT.md` section "Revision", question 7; `v13/RULINGS-V13.md`; `vfinal/ALLOCATION.md`
- **Note:** Without a limit, a zero extension every 30 days holds credit for ever. Marked for the specialist first. After the limit, a claim the manual calls in time is marked as late.

#### D-298
- **Decision:** An extension is not checked against the merchant of the first request.
- **Chosen:** The merchant is not compared.
- **Rejected:** Accept an extension only from the same merchant (the first draft).
- **Rests on:** house rule with no source. Rule 2.9 matches by identifiers, and the card year does not interpret the merchant of a clearing or reversal.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-auth-kinds/REPORT.md` section "Revision", question 8; `v13/RULINGS-V13.md`
- **Note:** Marked for the specialist first. The likely objection is number changes within a hotel group; comparing risks leaving a hold on a false mismatch.

#### D-299
- **Decision:** An extension counts against the account's request limit (the cap on how many requests an account may make).
- **Chosen:** It counts.
- **Rejected:** Do not count it.
- **Rests on:** house rule with no source; follows the worked case L4 of the draft.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-auth-kinds/REPORT.md` section "Revision", question 9; `v13/RULINGS-V13.md`
- **Note:** Once the limit is used up the extension is refused and the hold ends with its first period.

#### D-300
- **Decision:** A single-use virtual card can be extended in time but not in amount.
- **Chosen:** Time yes, amount no.
- **Rejected:** No extension at all (where the earlier drafts left a hotel stay on such a card), or an added amount.
- **Rests on:** No source.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-auth-kinds/REPORT.md` section "Revision", question 10; `v13/RULINGS-V13.md`
- **Note:** Marked for the specialist first.

#### D-301
- **Decision:** The day of approval counts as day zero of the hold period.
- **Chosen:** Day zero, so the period ends at the end of calendar day approval date plus 30 or 7.
- **Rejected:** Count the approval day as day one.
- **Rests on:** Transaction Processing Rules (Mastercard, 9 June 2026) 2.8 and 2.13, read as text. The only texts found are a United States debit example and, for refund corrections, rule 2.13; neither is about credit approvals.
- **Departs from the source?** not stated in the page. The reading is to be confirmed.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-auth-kinds/REPORT.md` section "Revision", question 12; `v13/RULINGS-V13.md`
- **Note:** The draft found that version 4's start of term already gives this count for messages that arrive on time, so nothing built has to move.

#### D-302
- **Decision:** Days are counted as UTC days.
- **Chosen:** UTC day, stated.
- **Rejected:** The calendar of the card network or of the merchant.
- **Rests on:** house rule with no source; the rules read do not say whose calendar applies.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-auth-kinds/REPORT.md` section "Revision", question 13; `v13/RULINGS-V13.md`
- **Note:** A request at 17:00 UTC can end some hours before the same date ends in the United States.

#### D-303
- **Decision:** A final-amount request that is later claimed for a different amount is posted as claimed, and marked only when the claim is more.
- **Chosen:** Post the claim; mark it only when it is higher than approved.
- **Rejected:** Mark any difference, or refuse it.
- **Rests on:** Transaction Processing Rules (Mastercard, 9 June 2026) 2.7 (the presented amount of a final authorization equals the authorized amount) and 3.15.1, read as text.
- **Departs from the source?** yes in effect: 2.7 requires equal amounts, and a different one is still posted.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-auth-kinds/REPORT.md` question 13 of the first table; "Revision" (now stated in the text, not a question)

#### D-304
- **Decision:** Stand-in (the network answering for a late issuer) may approve an extension.
- **Chosen:** Allowed.
- **Rejected:** Decline it.
- **Rests on:** house rule with no source; the draft found no exception in the manual.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-auth-kinds/REPORT.md` question 12 of the first table; "Revision" (now stated in the text)
- **Note:** An extension by zero is then advised as zero. Where the advice comes after the first term, the claim is marked late although the manual calls it in time.

#### D-305
- **Decision:** Four things are left out: partial approvals, the tip allowance, the fuel pre-hold, and a separate kind for offline sales.
- **Chosen:** No partial approvals; a tip above the approval stays marked; a 1 dollar fuel request is held as 1 dollar; an offline sale is treated as final.
- **Rejected:** Model each of them.
- **Rests on:** Transaction Processing Rules (Mastercard, 9 June 2026) 2.12 (partial approval is required for debit and prepaid, not named for credit), 3.3.1 US section, 4.10.1, 2.7 and 2.8, read as text.
- **Departs from the source?** yes in what is left out: the United States tip tolerance and the fuel hold of 4.10.1 are not modelled.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-auth-kinds/REPORT.md` questions 19 to 22 of the first table; "Revision"
- **Note:** The page lists these for the specialist.

#### D-306
- **Decision:** An extension joins the first approval only while the total requested stays within the largest amount the system holds (99,999,999 cents).
- **Chosen:** Join only while the requested total plus the addition fits.
- **Rejected:** Compare what the approval currently stands at (the draft): a total could then exceed what any reversal can name.
- **Rests on:** house rule with no source, found while working cases by hand.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v13/text/NOTES.md`, change 1

#### D-307
- **Decision:** An extension joins the lowest-numbered open approval of its purchase, not only the first request.
- **Chosen:** Lowest-numbered open approval of the purchase.
- **Rejected:** Only the first approval (the draft): a hotel that had asked anew for the full amount could never extend that new one.
- **Rests on:** house rule with no source, found while working cases by hand.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v13/text/NOTES.md`, change 2

#### D-308
- **Decision:** Nothing joins an approval that reaches its last possible end in the very same settlement step (the periodic batch run).
- **Chosen:** The extension stands by itself.
- **Rejected:** Join it and release it in the same step (the draft): approved credit would be gone at once.
- **Rests on:** house rule with no source, found while working cases by hand.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v13/text/NOTES.md`, change 3

#### D-309
- **Decision:** An extension that starts to stand by itself after the first hold has expired holds the full amount less what is already claimed.
- **Chosen:** Take the claimed amount out of the full amount.
- **Rejected:** Hold the whole new amount beside the posted one (the draft).
- **Rests on:** Transaction Processing Rules (Mastercard, 9 June 2026) 2.9 (after the period ends the new request is for the full amount).
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v13/text/NOTES.md`, change 4

#### D-310
- **Decision:** A clearing is marked late only when no request of the purchase is still open.
- **Chosen:** Over the amount, yes; late, no, if any request of the purchase is open.
- **Rejected:** Mark it both late and over (the draft).
- **Rests on:** Transaction Processing Rules (Mastercard, 9 June 2026) 3.15.1, which counts from the latest approval.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v13/text/NOTES.md`, change 5

#### D-311
- **Decision:** The 90-day longest life also bounds an estimate that was never extended.
- **Chosen:** It applies to every estimate.
- **Rejected:** Apply it only to extended ones: a setting shorter than 30 days could then make an extension shorten a hold.
- **Rests on:** Invented number, no source (the 90 days itself is D-297).
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v13/text/NOTES.md`, change 8

#### D-312
- **Decision:** Engineering choices of the version 13 text: the order of work in a settlement step and two checks that had to change (one entry for all).
- **Chosen:** For each account: close the window, confirm all, join, post all, settle the numbers of each purchase, release and close, mark, expire. Two consistency checks could not keep their old form and were changed.
- **Rejected:** Confirm and post approval by approval, as before (an extension in the last window would come too late).
- **Rests on:** house rule with no source. By reasoning and a model, earlier versions' results do not change.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v13/text/NOTES.md` "The step", changes 6 and 7; `sk-auth-kinds/REPORT.md` finding 3
- **Note:** The first run of the two models on 66 hand-worked examples had one model at 64 right; the notes record the fixes.

#### D-313
- **Decision:** Numbers and storage for kinds of authorization, and no change of rules in mid-year (one entry for all numbering questions of this draft).
- **Chosen:** Rules version 13. Approval record bytes `44..46` (first approval's number) and `46..48` (day of first confirmation), two bits of its step flags, one flag, one new state, three payload bytes. No new record kind, response code or slot kind. No change into this version in mid-year.
- **Rejected:** Reuse the merchant category field for the first approval's number (the statement page reads it). Allow a mid-year change (possible in principle).
- **Rests on:** house rule with no source. The claim of no engine change was checked in the code for the revision.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-auth-kinds/REPORT.md` section "Revision" "Room needed now"; `v13/RULINGS-V13.md`; `vfinal/ALLOCATION.md`
- **Note:** The page says the draft excludes a mid-year change and that the text must show why or state the fork. The text is written on version 7's text, beside the texts of 8, 9 and 10. Left for the text to close or state: a claim under an extension's number before its record, and three kinds of claim wrongly marked late.

### Paying out a credit balance and taking back a refund (version 14)

#### D-314
- **Decision:** Credit balances (money the issuer owes the cardholder) are now paid out, and a merchant can take back a refund sent in error, in a later rules version (a numbered set of the card year's rules), expected 14.
- **Chosen:** Payout on the cardholder's request and after six statements in a row in credit, plus a take-back of a refund.
- **Rejected:** Leaving credit balances unpaid and refunds final (D-003, D-150, D-151).
- **Rests on:** 12 CFR 1026.11(a), read as text; the network's rules 2.11.1 and 2.13 (Mastercard Transaction Processing Rules, 9 June 2026), read as text in the passages used.
- **Departs from the source?** no for the area as a whole; single departures have their own entries.
- **Who decided:** Julian, by accepting the recommendation on 30 Dec 2026 (the plan for the final version, "go")
- **Cost to reverse:** not stated in the page. (The draft says the payout and the take-back can be landed apart; the reviewer says the take-back could be dropped with a stated omission.)
- **Detail in:** `vfinal/PLAN.md`; `sk-credit-balance/REPORT.md`; `sk-credit-balance/REVIEW.md` section 7
- **Note:** No regulation asks for the take-back. The idea noted in D-003 that one statement flag bit would do was tried and fails as a record.

#### D-315
- **Decision:** Each payout of a credit balance gets a numbered record of its own, which is what the payer is told to pay.
- **Chosen:** A numbered stored record per payout; the number is the run's tag together with the record's number.
- **Rejected:** One flag bit on the statement.
- **Rests on:** house rule with no source. The flag bit fails by worked case: two payouts look like one, and a lost payment would pass as "paid out".
- **Departs from the source?** no
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** expensive
- **Detail in:** `sk-credit-balance/REPORT.md` question 1; `credit-balance/RULINGS-CREDIT-BALANCE.md` "Working" (all taken)
- **Note:** The reviewer found that nothing in the proof plays the payer, so "paid once" is shown only as an unchanged table.

#### D-316
- **Decision:** A payout is the credit balance as it stands on the day it is paid, not on the day it was asked for.
- **Chosen:** The amount on the payout day.
- **Rejected:** not stated in the page.
- **Rests on:** comment 11(a)-2 to 12 CFR 1026.11, read as text. The reviewer calls it the best supported of all the choices.
- **Departs from the source?** no
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** cheap
- **Detail in:** `sk-credit-balance/REPORT.md` question 2; `credit-balance/RULINGS-CREDIT-BALANCE.md` "Working" (all taken)

#### D-317
- **Decision:** A payout keeps back the credit that open approvals (holds) still claim beyond the unused credit limit.
- **Chosen:** Holds are set against the unused limit first; the payout is made only so far that the available credit stays at 0 or above. What is kept back stays the cardholder's.
- **Rejected:** Pay the whole credit although approved purchases are open (the first draft's answer). Pay the credit less all holds.
- **Rests on:** comment 11(a)-2, read as text, which names later purchases and other debits to the account. Whether an approved purchase not yet cleared counts is open. That issuers pay in spite of holds is the author's inference from one bank help page.
- **Departs from the source?** yes: an open approval is not yet a purchase or a debit to the account.
- **Who decided:** recommended by the reviewer, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** cheap (stated for the first form of the question)
- **Detail in:** `sk-credit-balance/REPORT.md` question 3 and "Revision"; `sk-credit-balance/REVIEW.md` 1.3
- **Note:** The first answer let an account end far over its limit (5,000,000 cents owed on a limit of 100,000 cents). Payments completed, a later area, further leaves held money out of a payout (`sk-payments/REPORT.md` question 20).

#### D-318
- **Decision:** A payout made on the six-month rule is put off whole to the next statement close when open approvals claim part of the credit.
- **Chosen:** Pay in full or put off; no part payment.
- **Rejected:** A part payment of an aged credit.
- **Rests on:** house rule with no source. A part payment would collide with the stored place of the payout.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-credit-balance/REPORT.md` question 4 and finding 1.3; `credit-balance/RULINGS-CREDIT-BALANCE.md` "Working" (all taken)

#### D-319
- **Decision:** A payout the cardholder asked for is made five calendar days after the request is received.
- **Chosen:** Five days, as a run setting with a range of 0 to 6.
- **Rejected:** Seven days (at or over the limit, since money can be sent only after the run saves its state).
- **Rests on:** 12 CFR 1026.11(a)(2) (seven business days) and 1026.2(a)(6) (business day), read as text. Counting every calendar day is the strictest reading for a world with no offices.
- **Departs from the source?** no. The first draft says that asked payouts are late when time-signal records (TICKs) are missing.
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** cheap
- **Detail in:** `sk-credit-balance/REPORT.md` question 5; `sk-credit-balance/REVIEW.md` section 3, part 2; `credit-balance/RULINGS-CREDIT-BALANCE.md` "Working" (all taken)

#### D-320
- **Decision:** "More than six months in credit" is counted as six statements in a row that show a credit balance, and the credit is then paid without a request.
- **Chosen:** Six statement closes.
- **Rejected:** Five closes (121 to 153 days) and seven closes (182 to 215 days).
- **Rests on:** 12 CFR 1026.11(a)(3), read as text; comment 11(a)-1 allows paying earlier. Checked by the reviewer: never later than six calendar months, except when TICKs (time-signal records) are missing.
- **Departs from the source?** no, except when missing TICKs run past the sixth month.
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** moderate
- **Detail in:** `sk-credit-balance/REPORT.md` question 6; `credit-balance/RULINGS-CREDIT-BALANCE.md` "Working" (all taken)
- **Note:** A credit that is exactly zero on one closing day starts the count again.

#### D-321
- **Decision:** Money that came in only recently is paid out with the rest of a credit balance.
- **Chosen:** Recent money included.
- **Rejected:** Holding recent money back.
- **Rests on:** house rule; the draft names no source for it.
- **Departs from the source?** no
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** expensive
- **Detail in:** `sk-credit-balance/REPORT.md` question 7 and "Not closed"; `credit-balance/RULINGS-CREDIT-BALANCE.md` "Working" (all taken)
- **Note:** A payment that is paid out and then bounces is the classic loss here. The draft says no payment can be returned until payments completed lands. That later draft changes the answer from its own version on: it holds the part of a payment beyond what was owed for 60 days, and a payout leaves held money out beyond the limit (`sk-payments/REPORT.md` questions 19 and 20).

#### D-322
- **Decision:** A credit balance of any size is paid out, even one cent.
- **Chosen:** No lower limit.
- **Rejected:** Pay only above the regulation's $1.
- **Rests on:** 12 CFR 1026.11(a), which asks for amounts above $1, read as text. Paying smaller ones is a house choice.
- **Departs from the source?** no
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** cheap
- **Detail in:** `sk-credit-balance/REPORT.md` question 8; `credit-balance/RULINGS-CREDIT-BALANCE.md` "Working" (all taken)
- **Note:** The reviewer says a specialist will say nobody mails a cent, and calls that harmless. State law on small credits was not looked at.

#### D-323
- **Decision:** A payout request is accepted without proof of who sent it, because it can name no destination for the money.
- **Chosen:** No proof of sender.
- **Rejected:** not stated in the page.
- **Rests on:** house rule. One bank help page says a banker checks the caller's details (the reviewer read it through a summarising tool).
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** moderate
- **Detail in:** `sk-credit-balance/REPORT.md` question 9; `sk-credit-balance/REVIEW.md` sections 5 and 6; `credit-balance/RULINGS-CREDIT-BALANCE.md` "Working" (all taken)
- **Note:** The first draft let forged requests use up a cardholder's request places. That is closed by D-324.

#### D-324
- **Decision:** Only one payout request waits at a time, and further requests change nothing while it waits.
- **Chosen:** One waiting request; no count of requests that can run out.
- **Rejected:** Four request places a year (the first draft), after which a real request was thrown away.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-credit-balance/REPORT.md` question 10 and finding 1.4; `credit-balance/RULINGS-CREDIT-BALANCE.md` "Working" (all taken)
- **Note:** Given up: a request made before there is a credit, while an earlier one still waits.

#### D-325
- **Decision:** A payout request ends if there is nothing to pay on the day it falls due, and the cardholder has to ask again.
- **Chosen:** The request ends.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** cheap
- **Detail in:** `sk-credit-balance/REPORT.md` question 11; `credit-balance/RULINGS-CREDIT-BALANCE.md` "Working" (all taken)

#### D-326
- **Decision:** A merchant may take back a refund until the day after it was credited.
- **Chosen:** In time up to the day after the card year credited the refund. The day in which the record's processing window ends decides, not the time stamped on it.
- **Rejected:** No take-back at all (D-151).
- **Rests on:** the network's rules 2.11.1 and 2.13 (clerical error, one calendar day), read as text.
- **Departs from the source?** yes in part: the rules count from the day the refund was presented; the card year counts from the day it was credited, a house choice.
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** moderate
- **Detail in:** `sk-credit-balance/REPORT.md` question 12; `sk-credit-balance/REVIEW.md` findings 1.1 and 2.8; `credit-balance/RULINGS-CREDIT-BALANCE.md` "Working" (all taken)
- **Note:** Nothing checks which merchant sent the take-back.

#### D-327
- **Decision:** A refund can only be taken back in full, not in part.
- **Chosen:** The whole amount only.
- **Rejected:** A take-back of part of the refund.
- **Rests on:** the network's rules 2.13 and 2.11.1, read as text. Rule 2.13 also speaks of an adjustment for less; the reviewer says rule 2.11.1 ties adjustments to the single message system, so "whole only" is a fair reading for dual message.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** moderate (stated for the joint first question)
- **Detail in:** `sk-credit-balance/REPORT.md` question 13; `credit-balance/RULINGS-CREDIT-BALANCE.md` "Working" (all taken)

#### D-328
- **Decision:** The issuer always agrees to a take-back that meets the conditions, except where a payout has followed or the account would end over its limit.
- **Chosen:** Agreement fixed by rule.
- **Rejected:** A free choice of the issuer for each case; a temporary hold on the refund money.
- **Rests on:** the network's rule 2.11.1 makes the issuer's agreement a condition, so it may refuse; read as text. When it agrees is a house rule. Rule 2.13.2 (a hold on refund funds) was not used.
- **Departs from the source?** no
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** cheap
- **Detail in:** `sk-credit-balance/REPORT.md` question 14; `credit-balance/RULINGS-CREDIT-BALANCE.md` "Working" (all taken)
- **Note:** The first draft's "always" without the two exceptions let an issuer be made to lend far beyond the limit (`REVIEW.md` 1.2).

#### D-329
- **Decision:** A take-back of a refund is refused when a payout has been made since the refund was credited.
- **Chosen:** Refuse. The merchant then bears it and has to settle outside the network.
- **Rejected:** Take it back anyway, so that the cardholder owes the money (the first draft). Leave the last day's refunds out of the payout.
- **Rests on:** the issuer's right under the network's rule 2.11.1 to refuse, read as text. The manual does not say who bears an error when the money has gone; the draft calls that an inference.
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** cheap in bytes (stated for the first form of the question). It needs one bit of storage.
- **Detail in:** `sk-credit-balance/REPORT.md` question 15; `sk-credit-balance/REVIEW.md` 1.2
- **Note:** With D-330 in place, this only decides who bears a payout within the limit, the merchant or the cardholder. An honest merchant is out of the money.

#### D-330
- **Decision:** A take-back of a refund is also refused when the account would end over its credit limit.
- **Chosen:** Refuse. The author added this condition; the reviewer's cure alone did not close the hole.
- **Rejected:** Refuse only after a payout.
- **Rests on:** house rule with no source. In the author's scratch model of 20,000 random accounts, balance plus holds went over the limit in 19,134 with the payout condition alone and in none with this one.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-credit-balance/REPORT.md` question 16 and "Decide first"
- **Note:** One hole stays open. A purchase that clears after its hold has ended is posted in full (version 4), also over the limit: credit 5,000,000 cents, purchases approved, holds end, payout, then the clearings, and 5,000,000 cents are owed. It is left to chargebacks. The chargebacks draft was written before this draft existed, and no page read says it closes the hole.

#### D-331
- **Decision:** When a refund is taken back before or on the due day, the lowered minimum payment stands, and there is no late fee and no past-due mark for the difference.
- **Chosen:** The relief stays for the minimum, the fee and the mark.
- **Rejected:** Ask for the original minimum again (the first draft), which could mark past due a cardholder who had paid all that was left.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** cheap in bytes (stated for the joint first question)
- **Detail in:** `sk-credit-balance/REPORT.md` question 17; `sk-credit-balance/REVIEW.md` 1.5; `credit-balance/RULINGS-CREDIT-BALANCE.md` "Working" (all taken)

#### D-332
- **Decision:** When a refund is taken back before the due day, the cardholder must pay the full balance to keep the interest-free period (grace).
- **Chosen:** Grace is judged on the balance as if the refund had not stood.
- **Rejected:** Keep the relief for grace too.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** cheap in bytes (stated for the joint first question)
- **Detail in:** `sk-credit-balance/REPORT.md` question 18; `credit-balance/RULINGS-CREDIT-BALANCE.md` "Working" (all taken)
- **Note:** The interest text charges every day from the cut when grace is lost. The day on which nothing was owed has to be subtracted (1,512 cents, not 1,578, in the reviewer's case); the draft states this as a need from interest.

#### D-333
- **Decision:** When a refund is taken back on the due day itself, the cardholder keeps the interest-free period.
- **Chosen:** Grace kept.
- **Rejected:** Grace lost.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** cheap in bytes
- **Detail in:** `sk-credit-balance/REPORT.md` question 19 and "Not closed"; `credit-balance/RULINGS-CREDIT-BALANCE.md` "Working" (all taken)
- **Note:** Given up: a colluding merchant can refund on each due day and take it back the next day, which gives free credit every month within the limit. Every rule tried allows it.

#### D-334
- **Decision:** A take-back that arrives before its refund is refused and marked, and the refund is credited when it comes.
- **Chosen:** Refuse it if the refund has not arrived by the end of the take-back's own processing window.
- **Rejected:** Let it wait and cancel the refund when it comes, even months later.
- **Rests on:** house rule; the network's rule 2.13 corrects a refund that has been presented (read as text).
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-credit-balance/REPORT.md` question 20; `sk-credit-balance/REVIEW.md` 1.6; `credit-balance/RULINGS-CREDIT-BALANCE.md` "Working" (all taken)
- **Note:** Two records that cross a window cost the merchant. A copy of an early take-back that arrives within the day after the refund is accepted, since it cannot be told from a new one.

#### D-335
- **Decision:** After a take-back is refused, the merchant may send a corrected one.
- **Chosen:** A corrected take-back is judged again.
- **Rejected:** Only the first take-back is ever judged, so a typing error could not be put right.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-credit-balance/REPORT.md` question 21; `credit-balance/RULINGS-CREDIT-BALANCE.md` "Working" (all taken)

#### D-336
- **Decision:** The cardholder learns of a taken-back refund only from the next statement.
- **Chosen:** No separate notice; a stated gap.
- **Rejected:** A notice when it happens.
- **Rests on:** house rule. Whether a notice is required was not searched for beyond the rules already read.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-credit-balance/REPORT.md` question 22 and "Not verified"; `credit-balance/RULINGS-CREDIT-BALANCE.md` "Working" (all taken)

#### D-337
- **Decision:** A payout counts as done once it is decided; a returned or failed payout is not modelled.
- **Chosen:** No returned payouts; a stated gap.
- **Rejected:** Modelling returned checks.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** moderate
- **Detail in:** `sk-credit-balance/REPORT.md` question 23; `credit-balance/RULINGS-CREDIT-BALANCE.md` "Working" (all taken)

#### D-338
- **Decision:** The card year makes no effort to trace a cardholder who cannot be paid.
- **Chosen:** No tracing; a stated gap.
- **Rejected:** Modelling tracing.
- **Rests on:** house rule. 1026.11(a) asks for no tracing beyond address and telephone, read as text.
- **Departs from the source?** not stated in the page (the page calls it a gap)
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** moderate
- **Detail in:** `sk-credit-balance/REPORT.md` question 24; `credit-balance/RULINGS-CREDIT-BALANCE.md` "Working" (all taken)

#### D-339
- **Decision:** The project's own numbering and storage for credit-balance payout and take-back.
- **Chosen:** Planned rules version 14; two new record kinds (14 payout request, 15 refund take-back); a stored record kind (slot kind) for payouts, 64 places for each account; the take-back uses the refund record bytes the draft asked for. No change to the engine. No run can switch into this version in mid-year.
- **Rejected:** A change to the engine (needed only if the program wrote the payout out as a message itself).
- **Rests on:** house rule with no source. The reviewer checked the engine claim in the code.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page. (The 64 places cost about 3% more than the account's 2,048 approval places; computed, not measured.)
- **Detail in:** `vfinal/ALLOCATION.md`; `sk-credit-balance/REPORT.md` "Numbers and bytes" and "Revision"

### Payments completed (version 15)

#### D-340
- **Decision:** Each payment gets a stored record of its own (a slot), so that no payment is lost for arriving out of turn and a returned (bounced) payment can be handled (payments completed question 1).
- **Chosen:** One slot per payment, from rules version 15 (payments completed) on.
- **Rejected:** Keep the version 3 memory of at most five overtaken payment numbers.
- **Rests on:** 12 CFR 1026.10(a) and (c), read as text.
- **Departs from the source?** no; it removes the known loss of D-001 (but see D-341 and D-342).
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-payments/REPORT.md`, "Revision", question 1; `vfinal/PLAN.md`, second issue, version 15; `vfinal/ALLOCATION.md`
- **Note:** In the `year` data set this is 75 places per account, 4.8 MB, 3.6% of the stored table. Versions before 15 keep the old memory.

#### D-341
- **Decision:** A payment beyond the last payment place of an account is rejected (a dead letter: listed as rejected) and not credited (payments completed question 3).
- **Chosen:** Reject and list it. With the number of places set as recommended, only number 65,535 and numbers written by hand reach this.
- **Rejected:** not stated in the pages read as a form that needs no more places.
- **Rests on:** house rule with no source.
- **Departs from the source?** yes: the cardholder still owes the money and can be charged a late fee, and 1026.10(c) would ask for that charge back (review).
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-payments/REPORT.md`, "Revision", question 3 and finding 4; `sk-payments/REVIEW.md` M4

#### D-342
- **Decision:** A second payment under an already used payment number is refused, and the account counts such payments and sums their amounts (payments completed question 4).
- **Chosen:** Refuse, count and sum. A second payment of the same amount is told apart from a repeat by its time stamp.
- **Rejected:** Reject it as a dead letter (a listed rejection): impossible without an engine change. Credit it. Only a single mark that another amount arrived (the reviewer's smallest change).
- **Rests on:** house rule; an engine rule on which stage may reject a record.
- **Departs from the source?** yes: 1026.10(a) and (c), stated.
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-payments/REPORT.md`, "Revision", question 4 and "Where I did not take the call" item 2; `sk-payments/REVIEW.md` M3
- **Note:** The review says two minimum payments of the same amount are not rare in damaged streams, and the project's own test tools write reused numbers.

#### D-343
- **Decision:** A payment is always returned whole, never in part (payments completed question 5).
- **Chosen:** Whole.
- **Rejected:** Partial returns.
- **Rests on:** house rule with no source (the review: "debits come back whole", general knowledge).
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-payments/REPORT.md`, "Revision", question 5

#### D-344
- **Decision:** A return that arrives before the payment it refers to waits for that payment (payments completed question 6).
- **Chosen:** It waits, without limit in the pages read, and moves no money until the payment comes.
- **Rejected:** Refuse a return with no payment (a specialist might send it to a clerk).
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-payments/REPORT.md`, "Revision", question 6; `sk-payments/REVIEW.md` O5 and case 13
- **Note:** Stated harm: a wrong return sent early takes back the good payment that arrives later. In the review's case the minimum is then missed, with a fee of $30 and a past-due mark.

#### D-345
- **Decision:** A return whose amount does not match its payment is refused and marked (payments completed question 7).
- **Chosen:** Refuse and mark.
- **Rejected:** not stated in the pages read.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-payments/REPORT.md`, "Revision", question 7

#### D-346
- **Decision:** The statement shows a payment and its return as two separate items (payments completed question 8).
- **Chosen:** Two items.
- **Rejected:** not stated in the pages read.
- **Rests on:** 12 CFR 1026.7(b)(3) and 1026.13(a)(4), read as text.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-payments/REPORT.md`, "Revision", question 8

#### D-347
- **Decision:** After a payment is returned, a minimum payment that had been judged as met is judged again, up to the end of the next billing cycle (payments completed question 9).
- **Chosen:** Judge again only a test that was actually made. A late fee and past-due mark can follow.
- **Rejected:** Never judge again. Date the return back to the day of the payment and charge what was due.
- **Rests on:** comment 52(b)(2)(ii)-1 (a fee a cycle later), read as text. The limit "end of the next cycle" is a house rule.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-payments/REPORT.md`, "Revision", question 9; `sk-payments/REVIEW.md` M6 and the case table
- **Note:** Marked for the specialist first. A return later than that brings no late fee.

#### D-348
- **Decision:** At most one late fee is charged per billing cycle, also when two minimum payments were missed (payments completed question 10).
- **Chosen:** One.
- **Rejected:** One fee for each missed minimum.
- **Rests on:** 12 CFR 1026.52(b)(2)(ii) and comment 52(b)(2)(ii)-1, read as text: one fee per cycle is an allowed option.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-payments/REPORT.md`, "Revision", question 10
- **Note:** Marked for the specialist first. The review says many issuers would charge both misses, and that a stream in which every second payment bounces pays about half the fees of one that misses them all.

#### D-349
- **Decision:** When two late fees would fall in one cycle, the first one stands, not the larger one (payments completed question 11).
- **Chosen:** The first.
- **Rejected:** The larger of the two, still one fee (the review says this is lawful too).
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-payments/REPORT.md`, "Revision", question 11; `sk-payments/REVIEW.md` O4
- **Note:** Review's case: a fee of $1 is charged first and a later fee of $30 is given up.

#### D-350
- **Decision:** For the higher "repeat" late fee, a returned payment counts as late in the billing cycle in which it was returned (payments completed question 12).
- **Chosen:** The cycle of the return.
- **Rejected:** The cycle of the payment.
- **Rests on:** comment 52(b)(1)(ii)-1.i, read as text. It says this for the returned-payment violation; applying it to a late fee is inferred.
- **Departs from the source?** not for the choice of cycle. But the text issue read caps every late fee at $8 with no higher repeat amount, and the draft keeps the project's $30 and $41.
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-payments/REPORT.md`, "Revision", question 12 and "Sources"; `sk-payments/REVIEW.md` O9
- **Note:** Marked for the specialist first.

#### D-351
- **Decision:** A late fee charged one cycle late is limited to the lesser of the two minimum payments already due (payments completed question 13).
- **Chosen:** The lesser.
- **Rejected:** not stated in the pages read.
- **Rests on:** 12 CFR 1026.52(b)(2)(i)(A) and comments, read as text.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-payments/REPORT.md`, "Revision", question 13

#### D-352
- **Decision:** When a payment is returned after its billing cycle has closed, interest runs from the day of the return, even if no payment test fails (payments completed question 14).
- **Chosen:** Charge from the day of the return. A second rule (D-354) also charges the days the payment had covered.
- **Rejected:** Charge only if a test fails (the first draft): a bad cheque each month then avoids all interest and fees for ever. Go back to the day of the credit.
- **Rests on:** house rule; the review says 1026.54 allows going back further.
- **Departs from the source?** no, per the review.
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** moderate (review of the first draft's question 12).
- **Detail in:** `sk-payments/REPORT.md`, "Revision", question 14; `sk-payments/REVIEW.md` M1
- **Note:** Open: the interest rule after a returned payment is in a second revision. Marked for the specialist first. An account with a rate of 0 still pays nothing.

#### D-353
- **Decision:** After a returned payment, interest is charged on the returned money alone, not on the whole balance (payments completed question 15).
- **Chosen:** On the returned money alone, kept in a sum of its own, with no day charged twice.
- **Rejected:** On the whole balance: it charges twice, and charges purchases that were paid in time (review's case: $11.11 where $5.52 is right).
- **Rests on:** 12 CFR 1026.54(a)(1), read as text; the choice is the house's.
- **Departs from the source?** no, as recommended.
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-payments/REPORT.md`, "Revision", question 15; `sk-payments/REVIEW.md` M2
- **Note:** Open: the interest rule after a returned payment is in a second revision. Marked for the specialist first.

#### D-354
- **Decision:** A payment that comes back has repaid nothing, so the days on which it had covered the debt are charged interest when it comes back (payments completed question 16).
- **Chosen:** Charge those days.
- **Rejected:** Interest only from the day of the return: overlapping monthly bad cheques then cost nothing for a year.
- **Rests on:** 12 CFR 1026.54(b)(2) (the exception for a returned payment), quoted in the draft; read as text.
- **Departs from the source?** not stated in the page.
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-payments/REPORT.md`, "Revision", question 16 and "Not closed"
- **Note:** Open: the interest rule after a returned payment is in a second revision. The rule as written is not exact: in 50,000 random streams, 4 were charged more than without the returned payments, at worst $1.53. It has to be sharpened, or its check limited, before a rules text. A purchase paid early by a bad cheque costs more than one never paid early ($3.35 in the draft's case). Marked for the specialist first.

#### D-355
- **Decision:** When a payment is returned before its billing cycle closes, the ordinary full-balance test (was the statement paid in full) is made again, adding interest only on what has newly become unpaid (payments completed question 17).
- **Chosen:** Only the newly unpaid part.
- **Rejected:** Add the whole unpaid part again, which charges more than an account that never paid.
- **Rests on:** house rule, by the ordinary interest rule of the project.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-payments/REPORT.md`, "Revision", question 17; `sk-payments/REVIEW.md` M2 (c)
- **Note:** Open: the interest rule after a returned payment is in a second revision.

#### D-356
- **Decision:** A return that arrives more than 60 days after the payment is refused (payments completed question 18).
- **Chosen:** Refuse. The 60 days are a run parameter (a setting of a run).
- **Rejected:** Accept a return at any age.
- **Rests on:** a house number. The bank-network rules on return time frames (Nacha) were not opened. The review notes that 12 CFR 1005.6 and 1005.11 name 60 days.
- **Departs from the source?** not stated in the page.
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-payments/REPORT.md`, "Revision", question 18 and "Not closed"

#### D-357
- **Decision:** The part of a payment beyond what was owed is held back for 60 days: it does not give new spending room (payments completed question 19).
- **Chosen:** Hold it. The issuer then loses at most one credit limit for each returned payment.
- **Rejected:** No hold (the first answer): one account could owe about 2,000 times its limit after a bad payment. Room only up to the limit while a payment is fresh: it does not bound the loss at one limit. Holding everything after a first return (would close the gap; not recommended).
- **Rests on:** house rule with no source.
- **Departs from the source?** see D-358.
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** "moderate" (review of the first draft's question 15, whose answer was since reversed).
- **Detail in:** `sk-payments/REPORT.md`, "Revision", question 19 and findings 5; `sk-payments/REVIEW.md` M5
- **Note:** Marked for the specialist first. One credit limit per returned payment stays the issuer's loss.

#### D-358
- **Decision:** A payout of a credit balance (money the issuer owes the cardholder) leaves out held payment money above the credit limit (payments completed question 20).
- **Chosen:** Leave it out of the payout.
- **Rejected:** Pay it out regardless (the first answer). Pay on the seventh day after the request instead of the fifth (the reviewer's option).
- **Rests on:** 12 CFR 1026.11(a), read as text.
- **Departs from the source?** yes: a credit above the limit that comes from a fresh payment is not paid within seven business days of a written request (1026.11(a)(2)).
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-payments/REPORT.md`, "Revision", question 20 and finding 5; `sk-payments/REVIEW.md` M5
- **Note:** Marked for the specialist first.

#### D-359
- **Decision:** No fee is charged for a returned payment (payments completed question 21).
- **Chosen:** No returned-payment fee, stated as an omission.
- **Rejected:** Charge one.
- **Rests on:** the list of what the final version leaves out, which names every fee beyond the late fee.
- **Departs from the source?** no
- **Who decided:** Julian, by accepting the recommendation on 30 Dec 2026 (the "never" list)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-payments/REPORT.md`, "Revision", question 21; `vfinal/NEVER.md`
- **Note:** The review says it is the usual fee for this event, and without it the pay-and-bounce streams have no fee of their own.

#### D-360
- **Decision:** A late fee found because a payment was returned may be charged to an account that is by then in credit (payments completed question 22).
- **Chosen:** Yes. It can happen only until the next due day.
- **Rejected:** An exception, so that a late fee never uses up a credit balance.
- **Rests on:** 12 CFR 1026.52 and comments, read as text: nothing makes the fee depend on the balance on the day it is charged.
- **Departs from the source?** no. It does break a sentence of the project's own rules ("no fee without a minimum") from version 15 on.
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** one mark in the payment slot.
- **Detail in:** `sk-payments/REPORT.md`, "Revision", question 22; `sk-payments/REVIEW.md`, "Question 17"
- **Note:** The report says this needs a decision, not just a nod. A specialist may call it petty.

#### D-361
- **Decision:** A statement that was later corrected is not put through the payment test again (payments completed question 24).
- **Chosen:** Not tested again.
- **Rejected:** Test it again.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-payments/REPORT.md`, "Revision", question 24 and findings table, "Statement completeness"

#### D-362
- **Decision:** When the payment that completed a deferred-interest offer (no interest if paid in full by a date) comes back, the interest saved up is charged if the return falls in the offer's last cycle or the next one, not later (payments completed question 25).
- **Chosen:** Charge up to the next cycle.
- **Rejected:** not stated in the pages read.
- **Rests on:** house rule with no source (worked case: $75.74).
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-payments/REPORT.md`, "Revision", question 25 and findings table, "Second rate"
- **Note:** Open: the interest rule after a returned payment is in a second revision. Marked for the specialist first.

#### D-363
- **Decision:** A cardholder who sends a bad cheque every second month still gets every second month free of interest; this is left in.
- **Chosen:** Given up, and stated.
- **Rejected:** not stated in the pages read.
- **Rests on:** the author's own model.
- **Departs from the source?** not stated in the page.
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-payments/REPORT.md`, "Revision", "Not closed"
- **Note:** Open with the interest rule (second revision running). Draft's figures up to 1 December: $29.90 of interest in place of $73.04. Late fees of $181.82 follow, unless each minimum is paid with good money.

#### D-364
- **Decision:** Payments completed, project matters: the least number of payment places at which a run may start, the eight bytes of the account's ledger record that hold the new sum, and no change into this version in mid-year (questions 2, 23 and 26).
- **Chosen:** A run is refused at its start below `2 × C + 51` places per account (`C` is the run's payments setting). LEDGER bytes `32..40` stay in use. No mid-year change.
- **Rejected:** A lower bound of `2 × C + 8`. Freeing those bytes. A mid-year change.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-payments/REPORT.md`, "Revision", questions 2, 23, 26; `vfinal/ALLOCATION.md`
- **Note:** The pages disagree on what LEDGER `32..40` holds (see PROBLEMS in the merge notes). The bytes themselves are kept for this area by the coordinator's allotment.

### Second interest rate (version 16)

#### D-365
- **Decision:** An account can now carry a second interest rate, with payments split between the two balances as US rules require, in a later rules version (a numbered set of the card year's rules), expected 16.
- **Chosen:** A second balance at an offer rate; the payment allocation rule (12 CFR 1026.53) is exercised from that version on.
- **Rejected:** One balance and one rate for good (the answer for the interest version, D-105).
- **Rests on:** 12 CFR 1026.53 and 1026.54 with comments, read as text.
- **Departs from the source?** no for the area as a whole
- **Who decided:** Julian, by accepting the recommendation on 30 Dec 2026 (the plan for the final version, "go")
- **Cost to reverse:** not stated in the page
- **Detail in:** `vfinal/PLAN.md`; `rate/RULINGS-RATE.md` "Ruled"; `sk-second-rate/REPORT.md`
- **Note:** D-105 still holds for the interest version itself (8). Cash advances, balance transfers and installment plans stay out for good.

#### D-366
- **Decision:** The issuer can offer a promotional rate on purchases made in a stated period, which makes a second balance.
- **Chosen:** Yes.
- **Rejected:** A lower rate for new purchases without an end (allowed, comment 55(b)-3); a rate increase.
- **Rests on:** 12 CFR 1026.55(b)(1) and comments, read as text.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-second-rate/REPORT.md` question 1

#### D-367
- **Decision:** The issuer can also offer deferred interest (interest is counted but charged only if the offer is not paid off in time).
- **Chosen:** Yes, as the second kind of offer.
- **Rejected:** Promotional rates only.
- **Rests on:** 12 CFR 1026.53(b)(1), 1026.54 and 1026.7(b)(14), read as text; CFPB Bulletin 2014-02, read as text.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-second-rate/REPORT.md` question 2
- **Note:** In the last two billing cycles the offer can cost the cardholder the interest-free period on other purchases (D-377).

#### D-368
- **Decision:** There is no penalty interest rate.
- **Chosen:** Leave it out of this version.
- **Rejected:** A penalty rate.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-second-rate/REPORT.md` question 3

#### D-369
- **Decision:** An account gets at most one offer in a run, so it never has more than two rates.
- **Chosen:** One offer for each account and run.
- **Rejected:** Several offers at once.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-second-rate/REPORT.md` question 4; `rate/RULINGS-RATE.md`
- **Note:** The reviewer's likely objection: real store cards run several offers at once.

#### D-370
- **Decision:** An offer covers only purchases of at least a stated amount.
- **Chosen:** A least amount.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-second-rate/REPORT.md` question 5

#### D-371
- **Decision:** Whether a purchase belongs to an offer is decided by the day of the purchase, not the day it posts.
- **Chosen:** The day of the purchase.
- **Rejected:** The day of posting.
- **Rests on:** house rule. Comment 55(b)-4 on the date of a purchase with an estimated hold, read as text, says otherwise.
- **Departs from the source?** yes: a purchase estimated the evening before the offer period, whose amount arrives inside it, is dated inside by the comment and refused by the card year.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-second-rate/REPORT.md` question 6; `sk-second-rate/REVIEW.md` sections 5 and 7

#### D-372
- **Decision:** A purchase that posts without a confirmed approval is placed in or outside the offer once, when it is first charged, and stays there.
- **Chosen:** Decided in the first settlement step (the periodic batch run) that posts any of it, and marked with one bit on the approval record.
- **Rejected:** Treat every such purchase as standard, which takes the offer from a cardholder whose request was lost.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-second-rate/REPORT.md` question 7; `sk-second-rate/REVIEW.md` F4

#### D-373
- **Decision:** A payment above the minimum is split between the two balances by the amounts on the last statement.
- **Chosen:** The balances at the end of the previous billing cycle.
- **Rejected:** The balances on the day the payment is credited.
- **Rests on:** comment 53-2, read as text, which leaves the day to the issuer.
- **Departs from the source?** no. Where a time-signal record (TICK) is missing it can depart, see D-388.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-second-rate/REPORT.md` question 8; `rate/text/NOTES.md` row 20
- **Note:** In the last two cycles of a deferred-interest offer, a new purchase of the offer is not reached by this reading, while the day-of-crediting reading would reach it. The text notes say it can cost the cardholder the whole accrued interest.

#### D-374
- **Decision:** Money paid above the statement balances is placed once on a new purchase and is not moved later.
- **Chosen:** The strict rule: what was put on a new purchase stays there, and a credit is used by the next debits as they post.
- **Rejected:** Shift the surplus between new purchases later, to the dearer balance (the first draft).
- **Rests on:** comment 53-2.ii, read as text: it puts the surplus on a purchase that exists when the payment is credited. No comment describes moving it later.
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page. (The strict rule needs no extra stored byte.)
- **Detail in:** `sk-second-rate/REPORT.md` question 9 and F2; `rate/RULINGS-RATE.md`
- **Note:** The ground is the comment, not cost. The coordinator first gave Julian a wrong reason, that the old rule was "dearer for deferred-interest holders": on the author's 1,500 streams the old rule was dearer in 336 and cheaper in 811. For promotional offers the strict rule is always dearer or equal (2,985 cents against 248 at 0% in the worked case). The reviewer's streams gave 721 dearer and 584 cheaper for the old rule.

#### D-375
- **Decision:** The minimum payment goes to the balance with the lowest rate first.
- **Chosen:** Lowest rate first.
- **Rejected:** Highest rate first; standard interest and late fee first, then the lowest rate.
- **Rests on:** comment 53-1 leaves the minimum to the issuer, read as text. Five cardholder agreements of 2016 to 2019, read as text; no current one was read, and two of the five do not name lowest-first as their rule.
- **Departs from the source?** no. It is the order by rate least favourable to the cardholder that 1026.53 allows.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-second-rate/REPORT.md` question 10 and F9; `rate/RULINGS-RATE.md`

#### D-376
- **Decision:** Ordinary purchases keep their interest-free period while the offer balance is carried unpaid.
- **Chosen:** Grace judged for each balance by itself.
- **Rejected:** Lose grace on all purchases while any offer balance is unpaid.
- **Rests on:** 12 CFR 1026.54 with comments, read as text. CFPB Bulletin 2014-02, read as text (the author did not read its last page; the reviewer read all of it).
- **Departs from the source?** no. The bulletin describes the other practice as permitted and objects to not disclosing it.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-second-rate/REPORT.md` question 11; `rate/RULINGS-RATE.md`

#### D-377
- **Decision:** In the last two cycles of a deferred-interest offer, a cardholder may lose the interest-free period on ordinary purchases unless the whole statement balance is paid.
- **Chosen:** Yes, and the statement then names the whole balance as the amount that keeps purchases free of interest.
- **Rejected:** The issuer waives the loss of grace.
- **Rests on:** 12 CFR 1026.53(b)(1)(i) requires the turn; comment 54(a)(1)-3 accepts that it may cost grace; read as text.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-second-rate/REPORT.md` question 12 and F1
- **Note:** The first draft named a wrong amount here. In the reviewer's case 110,000 cents were needed where the statement said 22,500.

#### D-378
- **Decision:** Interest charged at the offer rate stays in the offer balance.
- **Chosen:** It is carried at the offer's rate.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-second-rate/REPORT.md` question 13

#### D-379
- **Decision:** A refund or dispute credit lowers the balance its purchase is in, and any excess lowers the other balance.
- **Chosen:** Statement amounts first, the purchase's own balance before the other; what is left over is surplus and stays where it was put.
- **Rejected:** Work the excess out again at each step.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-second-rate/REPORT.md` question 14 and F8

#### D-380
- **Decision:** A refund that names no purchase lowers the higher-rate balance first.
- **Chosen:** Higher rate first.
- **Rejected:** Treat it like a payment up to the minimum (one agreement read does).
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-second-rate/REPORT.md` question 15; `sk-second-rate/REVIEW.md` section 7

#### D-381
- **Decision:** Deferred interest counted on goods that are later returned is taken off again.
- **Chosen:** Given back.
- **Rejected:** Charge it, although the cardholder no longer has the goods.
- **Rests on:** house rule with no source. Regulation Z was searched and nothing settles it.
- **Departs from the source?** no (the regulation is silent)
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page. (No extra stored byte is needed.)
- **Detail in:** `sk-second-rate/REPORT.md` question 16 and F5; `rate/RULINGS-RATE.md`
- **Note:** In the reviewer's case 5,957 cents would be charged on a returned sofa if it were not given back.

#### D-382
- **Decision:** If even one cent of a deferred-interest balance is left at the end, all the accrued interest is charged.
- **Chosen:** All of it.
- **Rejected:** Charge only on the part left.
- **Rests on:** the revision says a source was added to this question and does not name it.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-second-rate/REPORT.md` question 17

#### D-383
- **Decision:** Deferred interest that falls due goes into the next minimum payment in full, and the statements before say so.
- **Chosen:** In full, announced before.
- **Rejected:** Leave it out of the minimum.
- **Rests on:** comment 53-1 and 12 CFR 1026.7(b)(14), read as text; two old agreements (practice is divided). No limit on the minimum was found in the sections read.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-second-rate/REPORT.md` question 18; `sk-second-rate/REVIEW.md` section 3; `rate/RULINGS-RATE.md`
- **Note:** It decides past-due marks. In a small-account case the minimum jumps to 3,342 cents, and a cardholder who pays 2,500 as usual is past due with a late fee of 3,000.

#### D-384
- **Decision:** When an offer ends, what is left of it joins the ordinary balance and takes that balance's interest-free status.
- **Chosen:** The joined money is free of interest if the ordinary balance has grace.
- **Rejected:** The joined money has no grace.
- **Rests on:** house rule with no source. One agreement charges the rest of one of its plans from the first day, stated as evidence against.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-second-rate/REPORT.md` question 19 and F3

#### D-385
- **Decision:** An offer runs to its last day, also when a payment is more than 60 days late.
- **Chosen:** The offer survives.
- **Rejected:** End the offer early for lateness.
- **Rests on:** 12 CFR 1026.55(b)(4), which permits an increase for 60 days of lateness and does not require it; read as text.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-second-rate/REPORT.md` question 20

#### D-386
- **Decision:** The minimum payment is counted once in a billing cycle when payments are split, not once for each payment.
- **Chosen:** All payments of the cycle are added, the minimum is taken off once, and the rest is the excess.
- **Rejected:** Take the minimum off each payment.
- **Rests on:** 12 CFR 1026.53(a), "required minimum periodic payment", read as text; that it is one for a cycle is the text author's reading.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `rate/text/NOTES.md` section 1, row 10

#### D-387
- **Decision:** When one settlement step (the periodic batch run) closes several days late, a payment that already covered a fresh purchase does not leave interest charged on the offer balance for the days before that purchase was owed.
- **Chosen:** What one balance has in excess on such a day counts against the other.
- **Rejected:** Floor each balance at zero by itself, which would add 3,000 cents a day of offer balance in the worked case.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `rate/text/NOTES.md` section 2, "A step after midnight"

#### D-388
- **Decision:** Where time-signal records (TICKs) are missing over a statement close, the last-two-cycles rule for deferred interest can be applied too late, to the cardholder's cost.
- **Chosen:** Accept both cases: a payment made in the last two cycles can count in the cycle before and go to the wrong balance; a late cut can make the two-cycle turn begin one cycle late.
- **Rejected:** not stated in the page.
- **Rests on:** 12 CFR 1026.53(b)(1)(i) and comment 53(b)-2, read as text; the outcome follows from the order of the card year's settlement step.
- **Departs from the source?** yes, only where a TICK is missing over a cut.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `rate/text/NOTES.md` section 1, rows 21 and 22

#### D-389
- **Decision:** The project's own numbering and storage for the second interest rate.
- **Chosen:** Planned rules version 16; record kind 16 (the issuer's offer); two new stored record kinds (the offer, and one for each cycle with an offer); one bit on the approval record. No change to the engine. No run can switch into this version in mid-year. The rules text is being written on top of the interest text.
- **Rejected:** Using the free bytes of the existing records (not enough).
- **Rests on:** house rule with no source. The reviewer checked the engine claim in the code.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `rate/RULINGS-RATE.md`; `vfinal/ALLOCATION.md`; `sk-second-rate/REPORT.md` "Numbers"
- **Note:** The draft's report names version 15; the later rulings page says 16.

### Stand-in completed, and changing version in a running year (version 17)

#### D-390
- **Decision:** A running year may change its rules from version 5 to version 6 (stand-in: the network answers for a late issuer), with one rule that lines up the request numbers at the change (year-change question 1).
- **Chosen:** Allow it. At the first settlement step (the periodic batch run) after the change, the network's next expected request number is raised to at least the issuer's.
- **Rejected:** No change from 5 to 6 inside a year (the version 6 working reading).
- **Rests on:** house rule with no source; cases N1 to N4, worked by hand by the author and reviewer.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** cheap (stated for the first draft's question 13).
- **Detail in:** `year-change/RULINGS-YEAR-CHANGE.md`; `sk-standin-complete/REPORT.md`, section "Revision", `year-change.md` question 1
- **Note:** The rulings page says "the first step of the second part". The revision says the rule hangs on the first accepted TICK (time-signal record), whether or not it closes anything. A year cannot simply change into version 7: a purchase charged before the change has no part noted, so a repeated clearing would be charged twice. Changes 1 to 2, 2 to 3, 3 to 4, 7 to 8 and 15 to 16 are not worked through.

#### D-391
- **Decision:** The change from version 5 to 6 is offered only at a point where no account has an open processing window (the records between two settlement steps) (year-change question 2).
- **Chosen:** Yes. Every generated savepoint (saved state a run can start from) meets this.
- **Rejected:** A change in the middle of a window. There, an old request that a later one had overtaken could be approved, where a whole year of version 6 declines it (case N5).
- **Rests on:** house rule with no source; case N5, found by the reviewer.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `year-change/RULINGS-YEAR-CHANGE.md`; `sk-standin-complete/REPORT.md`, "Revision", finding 4a and `year-change.md` question 2

#### D-392
- **Decision:** Just after a change from version 5 to 6, a late repeat of an old request may use up some of the network's stand-in limit (year-change question 3).
- **Chosen:** Accept it in the first hour, and state it.
- **Rejected:** not stated in the pages read. The report says only a conversion of the saved state would avoid the related case N2.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `year-change/RULINGS-YEAR-CHANGE.md`; `sk-standin-complete/REPORT.md`, "Revision", `year-change.md` question 3 and "Not closed"

#### D-393
- **Decision:** How a change of version in a running year is built and proved: two manifests (settings files of a run), one accepted exception for saved state from the first part, and a landing with no rules version of its own (year-change questions 4 to 7; this project only).
- **Chosen:** A second "successor" manifest, with a copy of the first beside it. Exactly one saved state written under the first manifest is accepted, the one at the change point. One witness (a record the two versions treat differently) anywhere in the whole comparison is enough. It lands alone, after versions 6 and 7 are merged.
- **Rejected:** One manifest for the year (as for 4 to 5). A wider exception for old saved state. A witness in every stream. Landing together with stand-in completed.
- **Rests on:** house rule with no source (test design).
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** moderate for the two manifests (first draft's question 14); "cheap until the first lands" for the landing order (question 15).
- **Detail in:** `year-change/RULINGS-YEAR-CHANGE.md`; `sk-standin-complete/REPORT.md`, "Revision", `year-change.md` questions 4 to 7
- **Note:** Stated limits. A generated 4 to 5 year can never show by its bytes that version 4 ran. A forged record of the change is narrowed, not closed. The known case of a version 5 table handed to version 4 is closed only for years changed with a successor manifest; it stays open for version 5's own form, for `unchecked_change` and for a bare `assemble`.

#### D-394
- **Decision:** In stand-in (the network answers for a late issuer), the network's limits add up over a block of up to four days of issuer silence, not one day at a time (stand-in completed question 1).
- **Chosen:** Yes, as part of rules version 17.
- **Rejected:** Daily limits as in version 6.
- **Rests on:** Mastercard rule 2.2.2, read as text. The text lane notes that the debit tables over days 1 to 4 are printed for five places, and that all are floors (lowest limits an issuer may set).
- **Departs from the source?** yes: for credit the manual says "daily" limits. Limits over days appear in its debit tables. The review calls this the best argument against the recommendation.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** cheap in layout (first draft's question 1).
- **Detail in:** `sk-standin-complete/REPORT.md`, "Revision", `stand-in-complete.md` question 1; `standin2/RULINGS-STANDIN2.md`; `standin2/text/NOTES.md`
- **Note:** Where the page says version 16, the later rulings page says 17. At the end of a block a missing midnight settlement step still allows up to $1,250 less a cent on one day (case M2).

#### D-395
- **Decision:** Day 1 of a stand-in block is the day of the network's first approval in the silence (stand-in completed question 2).
- **Chosen:** Yes. The day of the block is stored.
- **Rejected:** not stated in the pages read.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page. The manual does not say how days are counted (review).
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** moderate (first draft's question 2, which also held question 3).
- **Detail in:** `sk-standin-complete/REPORT.md`, "Revision", question 2; `standin2/RULINGS-STANDIN2.md`

#### D-396
- **Decision:** When the issuer answers a request in time, the running stand-in count ends at the next midnight (stand-in completed question 3).
- **Chosen:** End it at the next midnight (option A5). It repairs two cases in which one slow day held down a later real outage (L4, L9).
- **Rejected:** The count runs on after the issuer is back (option A2, the first recommendation). Option A4, with its own fault (case L4).
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** moderate (first draft's question 2; the answer has since been reversed).
- **Detail in:** `sk-standin-complete/REPORT.md`, "Revision", question 3 and "For the coordinator" item 1
- **Note:** Stated price: an issuer that answers something each day gets daily limits, as in version 6.

#### D-397
- **Decision:** After day 4 of a block a fresh stand-in count starts, even if the issuer is still silent (stand-in completed question 4).
- **Chosen:** Yes.
- **Rejected:** Keep the last limit until the issuer is back (the review says many would).
- **Rests on:** house rule with no source (case L8).
- **Departs from the source?** not stated in the page.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** cheap (first draft's question 3).
- **Detail in:** `sk-standin-complete/REPORT.md`, "Revision", question 4

#### D-398
- **Decision:** The stand-in amount limits for days 1 to 4 of a block are $500, $750, $750 and $750 (stand-in completed question 5).
- **Chosen:** Those figures, as run parameters (settings of a run). Limits that fall from one day to the next are refused.
- **Rejected:** not stated as figures in the pages read.
- **Rests on:** invented figures; the shape is taken from the manual's debit tables, read as text.
- **Departs from the source?** not stated in the page. For US credit the manual requires limits at or above a default it does not print.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** cheap, settings (first draft's question 4).
- **Detail in:** `sk-standin-complete/REPORT.md`, "Revision", question 5; `sk-standin-complete/REVIEW.md` other findings 6 and 7
- **Note:** The review says the debit tables are floors, say nothing about a sensible upper limit, and that $500 may be below the US credit default. It calls the figures probably too low for credit. The text lane notes that one printed debit table (Canada) has a lower count on day 4 than on day 3, while this draft refuses falling limits.

#### D-399
- **Decision:** The stand-in limits on the number of approvals for days 1 to 4 of a block are 5, 8, 8 and 8 (stand-in completed question 6).
- **Chosen:** Those figures, as run parameters. The count is at most 31.
- **Rejected:** not stated as figures in the pages read.
- **Rests on:** invented figures; the shape is taken from the manual's debit tables, read as text.
- **Departs from the source?** not stated in the page.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** cheap, settings (first draft's question 4).
- **Detail in:** `sk-standin-complete/REPORT.md`, "Revision", question 6
- **Note:** The accepted range of the count shrinks from 0 to 255 down to 0 to 31, so a run with a higher count cannot change into this version.

#### D-400
- **Decision:** Stand-in tells apart only "the issuer never answered" and "the answer came too late", not the three causes the rules name (stand-in completed question 7).
- **Chosen:** Yes.
- **Rejected:** Three separate causes.
- **Rests on:** reasoning. Mastercard rule 2.4.2, read as text: it adds the three failure codes into one rate.
- **Departs from the source?** not stated in the page.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** cheap (first draft's question 5).
- **Detail in:** `sk-standin-complete/REPORT.md`, "Revision", question 7; `sk-standin-complete/REVIEW.md` other finding 4
- **Note:** The first draft cited the source the wrong way round; the review corrected it.

#### D-401
- **Decision:** The network's stand-in answer to the shop always stands, whatever the issuer says later (stand-in completed question 8).
- **Chosen:** It stands.
- **Rejected:** The issuer's late answer replaces it.
- **Rests on:** Mastercard rule 2.2.2 (the issuer is liable for every stand-in approval), read as text. The conflict between the two answers is not in the text.
- **Departs from the source?** not stated in the page.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** expensive (first draft's question 6).
- **Detail in:** `sk-standin-complete/REPORT.md`, "Revision", question 8; `standin2/RULINGS-STANDIN2.md`

#### D-402
- **Decision:** An issuer whose answer came too late is assumed to be told at once that it was late (stand-in completed question 9).
- **Chosen:** Assume yes. It is a fact still to be found out.
- **Rejected:** The issuer does not know. Then its late yes reserves credit whatever the network said, and the network would also have to report its refusals.
- **Rests on:** no source. No text read answers it, and the network's message guides look members-only (not opened). The review calls it general knowledge only.
- **Departs from the source?** not stated in the page.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page. The review says moving later to the other form adds a response code and a rule and takes nothing back.
- **Detail in:** `sk-standin-complete/REPORT.md`, "Revision", question 9 and "Not closed"; `standin2/RULINGS-STANDIN2.md`

#### D-403
- **Decision:** An issuer whose answer came too late is assumed to be told what the network answered (stand-in completed question 10).
- **Chosen:** Assume yes. It is a fact still to be found out.
- **Rejected:** The issuer is told only that it was late. Then the late yes is simply dropped and the late-answer record is not needed (option E1).
- **Rests on:** no source. Not opened: the network's message guides.
- **Departs from the source?** not stated in the page.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-standin-complete/REPORT.md`, "Revision", question 10 and "For the coordinator" item 6; `standin2/RULINGS-STANDIN2.md`

#### D-404
- **Decision:** When the issuer's "yes" arrives too late, credit is reserved (a hold is placed) only if the network had also approved (stand-in completed question 11, the draft's option E4).
- **Chosen:** Reserve only where the network approved. A late yes on a request the network refused is dropped.
- **Rejected:** Reserve on every late yes, with the network also reporting its refusals (option E3, the first recommendation): the cardholder could be refused for a purchase that never took place, for 7 days if the message was lost. Or drop the late answer altogether (option E1).
- **Rests on:** house rule with no source (case R1), and on the two unproven facts of questions 9 and 10.
- **Departs from the source?** not stated in the page.
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** "costly in results" (first draft's question 7, which recommended reserving on every late yes).
- **Detail in:** `sk-standin-complete/REPORT.md`, "Revision", question 11; `sk-standin-complete/REVIEW.md` finding 2; `standin2/RULINGS-STANDIN2.md`
- **Note:** A late no leaves no trace, and neither does a late yes to a refused request.

#### D-405
- **Decision:** A report from the network about a stand-in approval that names a different amount from the request is disregarded (stand-in completed question 12).
- **Chosen:** The amount is compared, and a report with another amount has no effect.
- **Rejected:** Act on it.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-standin-complete/REPORT.md`, "Revision", question 12 and item 117
- **Note:** Stated gap: a report that arrives before the request's record cannot be compared.

#### D-406
- **Decision:** When a block of stand-in days ends, the network's own count and sum are compared with the reports the issuer received, and an approval never reported is marked (stand-in completed question 13).
- **Chosen:** Compare once at the end of the block, count a break and mark the unreported approvals.
- **Rejected:** A comparison every day (during an outage no report can have come). No comparison, stated as an omission.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page. The room it needs has been given (`vfinal/ALLOCATION.md`); without it this becomes a stated omission and nothing else depends on it.
- **Detail in:** `sk-standin-complete/REPORT.md`, "Revision", question 13 and "For the coordinator" item 5; `standin2/RULINGS-STANDIN2.md`

#### D-407
- **Decision:** A stand-in approval found unreported at the end of a block is only marked; no credit is reserved for it (stand-in completed question 14).
- **Chosen:** Mark only, "for now".
- **Rejected:** Reserve credit for it.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-standin-complete/REPORT.md`, "Revision", question 14

#### D-408
- **Decision:** When the stand-in answer never reached the shop, the shop sends a reversal (a message taking the request back) (stand-in completed question 15).
- **Chosen:** Yes, using the reversal of version 7. The rules need no new message; the test data generator has to make the case.
- **Rejected:** No reversal in this case.
- **Rests on:** Mastercard rule 2.11.1 (the acquirer, the shop's bank, must support a reversal when it cannot deliver the answer), cited by the review as read as text.
- **Departs from the source?** not stated in the page.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-standin-complete/REPORT.md`, "Revision", question 15 and item 119; `standin2/RULINGS-STANDIN2.md`; `standin2/text/NOTES.md`
- **Note:** The rulings page states this as a need until version 7 is under the stand-in text.

#### D-409
- **Decision:** A stand-in approval that the shop took back still counts against the network's stand-in limit (stand-in completed question 16).
- **Chosen:** It still counts, and this is stated.
- **Rejected:** Give the limit back.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-standin-complete/REPORT.md`, "Revision", question 16 and item 119

#### D-410
- **Decision:** The issuer's late answer is a message of its own in the data, but no race between two messages is modelled (stand-in completed question 17).
- **Chosen:** A separate late-answer record (kind 17) beside the request's answer time. The issuer decides when it reads it. One record kind, no second decision log.
- **Rejected:** Answer and timer compete as two records (needs a second log and two record kinds). No late-answer record at all.
- **Rests on:** house rule: a run is a function of one finished input file.
- **Departs from the source?** not stated in the page. How networks report stand-in answers to issuers is covered by no source read.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** expensive (first draft's question 11).
- **Detail in:** `sk-standin-complete/REPORT.md`, "Revision", question 17; `standin2/RULINGS-STANDIN2.md`
- **Note:** The review says the proof gain is overstated: in a well-formed stream no saved-state comparison falls between a request and its late answer.

#### D-411
- **Decision:** A late answer that arrives after the next settlement step (the periodic batch run) has no effect (stand-in completed question 18).
- **Chosen:** No effect, stated.
- **Rejected:** Act on it: either keep about 8 more bytes on the account, or let the step decide from a mark on the approval (the review's cheaper way, which gives up the reservation within the window).
- **Rests on:** house rule (room on the account record). The review notes that with hourly steps an answer ten seconds late crosses a step about once in 360 times.
- **Departs from the source?** not stated in the page.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** moderate, about 8 bytes (first draft's question 12).
- **Detail in:** `sk-standin-complete/REPORT.md`, "Revision", question 18; `sk-standin-complete/REVIEW.md` other finding 1
- **Note:** Stated consequence: a late answer just before midnight can be lost, and the issuer can then lend more than it meant to, bounded by the stand-in limit (reviewer's case 7).

#### D-412
- **Decision:** When the issuer's late answer names a different amount from the request, the recorded amount of the request is what gets held, and the difference is counted as a reconciliation break (books that do not agree).
- **Chosen:** The amount the late answer names counts as reserved within the window; the hold placed is the request's recorded amount; the break counter (`recon_breaks`) rises by 1.
- **Rejected:** not stated in the pages read.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** coordinator's working reading, not yet seen by Julian (the rulings page takes the drafts as recommended; this is not one of the 18 numbered questions)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-standin-complete/REPORT.md`, "Revision", finding 3; `sk-standin-complete/REVIEW.md` finding 3
- **Note:** The review's damaged-data case: a late answer naming $1 for a $200 request. The report says that under option E4 it does nothing (that request was refused by the network).

### Accounts opened and changed during the year (version 18 and its neighbor)

#### D-413
- **Decision:** Accounts may open during the year, and the day of opening is stored (account openings question 1).
- **Chosen:** Yes, as a version of its own (planned as version 18).
- **Rejected:** All accounts open before the year starts, as built. Then, after missed settlement steps, a new account can get statements for days before it opened.
- **Rests on:** house rule; the fault was found by reading the design.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `openings/RULINGS-OPENINGS.md`; `sk-account-changes/REPORT.md`, "Revision", `account-openings.md` question 1

#### D-414
- **Decision:** An account is open from the day on which the settlement hour (the batch run's time step) containing its opening ends (account openings question 2).
- **Chosen:** That day. An opening after the midnight step counts for the next day.
- **Rejected:** not stated in the pages read.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `openings/RULINGS-OPENINGS.md`; `sk-account-changes/REPORT.md`, "Revision", question 2; `sk-account-changes/REVIEW.md` cases P1 and P2

#### D-415
- **Decision:** A new account's first statement is cut on a later day than the opening day, never on that day (account openings question 3).
- **Chosen:** Later.
- **Rejected:** not stated in the pages read.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `openings/RULINGS-OPENINGS.md`; `sk-account-changes/REPORT.md`, "Revision", question 3
- **Note:** The review says many issuers cut a short first statement, and that both ways are lawful.

#### D-416
- **Decision:** No check of the cardholder's ability to pay is made before an account is opened (account openings question 4).
- **Chosen:** Leave it out.
- **Rejected:** Model the check.
- **Rests on:** 12 CFR 1026.51(a), read as text.
- **Departs from the source?** yes: the rule asks for the check before an account is opened.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `openings/RULINGS-OPENINGS.md`; `sk-account-changes/REPORT.md`, "Revision", question 4; `sk-account-changes/REVIEW.md` section D

#### D-417
- **Decision:** An account's credit limit can be raised or lowered during the year (account changes question 1).
- **Chosen:** Yes, as a later version of its own, the first to drop if time runs short.
- **Rejected:** Limits fixed for the year.
- **Rests on:** no published rule needs it; it is there for the proof (the first message whose arrival order decides the result).
- **Departs from the source?** no
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-account-changes/REPORT.md`, "Revision", `account-changes.md` question 1; `vfinal/PLAN.md`, second issue; `openings/RULINGS-OPENINGS.md`
- **Note:** No text is being written yet.

#### D-418
- **Decision:** Limit changes are numbered, with eight numbered places per account for a run (account changes question 2).
- **Chosen:** Eight places; a ninth change is rejected.
- **Rejected:** not stated in the pages read.
- **Rests on:** a guess with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page. The number is a run parameter (a setting of a run).
- **Detail in:** `sk-account-changes/REPORT.md`, "Revision", question 2 and "Not closed"
- **Note:** The coordinator records that "eight" is a guess without a source.

#### D-419
- **Decision:** Of two limit changes, the one with the higher number holds, and a lower one that arrives late has no effect (account changes question 3).
- **Chosen:** Higher number wins.
- **Rejected:** The last to arrive wins.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-account-changes/REPORT.md`, "Revision", question 3

#### D-420
- **Decision:** A limit change is refused and marked when three or more numbers before it are missing (account changes question 4).
- **Chosen:** Refuse and mark; the run's report counts it.
- **Rejected:** Accept any higher number: one change arriving in the last place first would then end all changes for the year. Reject it as a dead letter (not possible: nothing at intake knows the highest number).
- **Rests on:** house rule; "three" is a guess with no source.
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-account-changes/REPORT.md`, "Revision", question 4 and "Two places where the instructions could not be followed"
- **Note:** The report calls it one of its least certain answers: it refuses some genuine changes.

#### D-421
- **Decision:** When one change number is used twice with different values, the first one holds and a mark records the contradiction (account changes question 5).
- **Chosen:** First holds, with a mark.
- **Rejected:** The first holds with no mark (the first draft).
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-account-changes/REPORT.md`, "Revision", question 5; `sk-account-changes/REVIEW.md` finding 9

#### D-422
- **Decision:** A changed credit limit applies from the next settlement step (the periodic batch run), not at once (account changes question 6).
- **Chosen:** From the next step.
- **Rejected:** At once, as an issuer would.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-account-changes/REPORT.md`, "Revision", question 6; `sk-account-changes/REVIEW.md` finding 17
- **Note:** With hourly time signals the old limit lends for up to an hour more; without them, until the next one. The loss is bounded by the credit still open under the old limit.

#### D-423
- **Decision:** A credit limit lowered below what is owed or approved cancels no approval and brings no fee (account changes question 7).
- **Chosen:** Change neither; no over-limit fee.
- **Rejected:** Cancel approvals. Charge a fee.
- **Rests on:** 12 CFR 1026.9(c)(2)(vi) and 1026.56(b)(2), read as text.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-account-changes/REPORT.md`, "Revision", question 7; `sk-account-changes/REVIEW.md` section C.4

#### D-424
- **Decision:** A credit limit of 0 is allowed (account changes question 8).
- **Chosen:** Allowed. A negative limit is rejected.
- **Rejected:** A limit must be above 0.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-account-changes/REPORT.md`, "Revision", question 8

#### D-425
- **Decision:** After a credit limit is cut, purchases approved before the cut do not block the payout of the cardholder's credit balance (money the issuer owes the cardholder) (account changes question 9).
- **Chosen:** They do not block it. One amount (the open holds at the cut) is stored for this.
- **Rejected:** Measure the payout against the new limit, so that a cut can reduce the payout to nothing. Judge each hold against the limit at its approval (no stored record has that fact).
- **Rests on:** 12 CFR 1026.11(a)(2), read as text.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-account-changes/REPORT.md`, "Revision", question 9; `sk-account-changes/REVIEW.md` finding 7
- **Note:** The report calls it one of its least certain answers: the issuer pays out what the old limit covered (case Y2). Checked with a toy model; several cuts were tried in one case only. After a cut the issuer refuses more often to give back a mistaken refund.

#### D-426
- **Decision:** No adverse-action notice under Regulation B (the US equal credit rule, 12 CFR 1002) is sent when a limit changes (account changes question 10).
- **Chosen:** Leave it out, stated.
- **Rejected:** Model the notice.
- **Rests on:** 12 CFR 1002.2(c) and 1002.9(a), read as text.
- **Departs from the source?** yes: the notice is not sent. The review adds that a change affecting all or nearly all of a class of accounts does not count, which the draft had not said.
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-account-changes/REPORT.md`, "Revision", question 10; `sk-account-changes/REVIEW.md` section D

#### D-427
- **Decision:** No check of the cardholder's ability to pay is made before a credit limit is raised (account changes question 11).
- **Chosen:** Leave it out, stated.
- **Rejected:** Model the check.
- **Rests on:** 12 CFR 1026.51(a), read as text.
- **Departs from the source?** yes: the rule asks for the check before a higher limit.
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-account-changes/REPORT.md`, "Revision", question 11; `sk-account-changes/REVIEW.md` section D

#### D-428
- **Decision:** The request limit (a cap on how many authorization requests an account may make per billing cycle) can also be changed during the year, by the same kind of message (account changes question 12).
- **Chosen:** Yes, only if credit limit changes are built.
- **Rejected:** The request limit is set once (versions 5 and later as built).
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-account-changes/REPORT.md`, "Revision", question 12

#### D-429
- **Decision:** A removed request limit (a cap on authorization requests per cycle) behaves as if there had never been one (account changes question 13).
- **Chosen:** It refuses nothing. This applies from the new version on; versions 5 and later stay as built.
- **Rejected:** Store the largest value as "no limit" and leave the test as it is: an overtaken request would then be refused "over the limit" on an account with no limit.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-account-changes/REPORT.md`, "Revision", question 13; `sk-account-changes/REVIEW.md` finding 6

#### D-430
- **Decision:** A request limit lowered below the number of requests already made in the cycle refuses requests until the next statement (account changes question 14).
- **Chosen:** Refuse until the next statement.
- **Rejected:** not stated in the pages read.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-account-changes/REPORT.md`, "Revision", question 14

#### D-431
- **Decision:** An account keeps the same statement closing day of the month (cycle day) for the whole run (account changes question 15).
- **Chosen:** It never moves; a stated omission. An issuer may move it (comment 7(b)(11)-7) and need not. The worked way to bridge a move is kept as an appendix.
- **Rejected:** A movable cycle day, with the next close waiting for the old due day and a new month (the first draft's recommendation).
- **Rests on:** comment 7(b)(11)-7, read as text; the rest is the project's cost. No source says how issuers bridge the gap.
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page. The review says it would change accepted text, checks and examples of several other areas.
- **Detail in:** `sk-account-changes/REPORT.md`, "Revision", question 15; `sk-account-changes/REVIEW.md` findings 1 to 4
- **Note:** The reviewer's case against moving: a move costs one cardholder $10.52 more interest, and cycles reach 61 days (87 after a statement cut late). The review notes that Julian asked for everything set aside to be covered and that this item names the cycle day.

#### D-432
- **Decision:** No interest rate changes during the year, and no protected balance (old debt kept at the old rate) is shown anywhere (account changes question 16).
- **Chosen:** Leave rate changes out: an issuer may change a rate and never must. The second-rate area shows a rate that ends and two balances with two rates.
- **Rejected:** Model a rise or a lowering of the rate. Variable rates that follow a public index, and the rise after a payment 60 days late, are left out with it.
- **Rests on:** 12 CFR 1026.55(b) and (c) and comments, read as text.
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page. The review says even a lowered rate would falsify statements already cut, as interest is stored now.
- **Detail in:** `sk-account-changes/REPORT.md`, "Revision", question 16; `sk-account-changes/REVIEW.md` finding 5
- **Note:** The reason is not that a rise would be unlawful: the first draft said so, and several rises are lawful in the first year. The review says a specialist will object that most cards have variable rates (general knowledge, no source opened).

#### D-433
- **Decision:** A token or virtual card (a stand-in card number) cannot be suspended and resumed (account changes question 17).
- **Chosen:** Leave suspension out, stated.
- **Rejected:** Suspend and resume by numbered messages.
- **Rests on:** 12 CFR 1026.12(b), read as text: no suspension is asked for.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-account-changes/REPORT.md`, "Revision", question 17; `sk-account-changes/REVIEW.md` sections C.1 and E
- **Note:** The review says cardholders commonly lock and unlock cards (general knowledge), so it should be named as common and left out.

### Acquirers, entry limits and card numbers (versions 19 to 21)

#### D-434
- **Decision:** Each merchant is bound to one acquirer (the merchant's bank) by formula, and a message from any other has no route.
- **Chosen:** One acquirer per merchant; another bank is answered with no route (response code 4).
- **Rejected:** Let merchants use several banks.
- **Rests on:** Transaction Processing Rules (Mastercard, 9 June 2026) 1.2 (an acquirer obtains authorizations for its merchants), read as text. The binding formula is a house rule.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** Moderate (first report).
- **Detail in:** `sk-entry-limits/REPORT.md` "The questions, final", `acquirers.md` question 1; `acquirers/RULINGS-ACQUIRERS.md` "Working" (all taken)
- **Note:** The reviewer: large merchants use several banks. Code 4 then has two causes, wrong issuer and wrong bank.

#### D-435
- **Decision:** The books keep a running position and a daily net per bank, without moving money.
- **Chosen:** A position and a net for each day, per bank.
- **Rejected:** Move money between banks.
- **Rests on:** Transaction Processing Rules (Mastercard, 9 June 2026) 2.18.1 (the daily net settlement advice), read as text.
- **Departs from the source?** not stated in the page. Interchange and real transfers are left out.
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** Cheap in rules; it changes the stored table (first report).
- **Detail in:** `sk-entry-limits/REPORT.md` "The questions, final", `acquirers.md` question 2; `acquirers/RULINGS-ACQUIRERS.md` "Working" (all taken)
- **Note:** The reviewer: a sum of zero over all banks proves little; the check is each bank's position added up again from the approvals.

#### D-436
- **Decision:** A charge sent by the wrong bank is refused until it is sent again by the right one.
- **Chosen:** Refuse the charge.
- **Rejected:** Accept it.
- **Rests on:** Transaction Processing Rules (Mastercard, 9 June 2026) 2.18.1 on rejected messages, read as text; nothing read covers this case itself.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** Cheap in layout, costly in results (first report, for the old combined question).
- **Detail in:** `sk-entry-limits/REPORT.md` "The questions, final", `acquirers.md` question 3; `acquirers/RULINGS-ACQUIRERS.md` "Working" (all taken)
- **Note:** A right charge arriving after the hold has ended is posted in full and marked late.

#### D-437
- **Decision:** A refund sent by the wrong bank is credited to the cardholder and marked.
- **Chosen:** Credit it, book it to the bank of the merchant it names, and mark it.
- **Rejected:** Refuse it (the first version): a cardholder could then pay a late fee for goods returned in time.
- **Rests on:** 12 CFR 1026.12(e)(2) and Transaction Processing Rules (Mastercard, 9 June 2026) 2.13.2, read as text.
- **Departs from the source?** no
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-entry-limits/REPORT.md` "The questions, final", `acquirers.md` question 4; `acquirers/RULINGS-ACQUIRERS.md` "Working" (all taken)
- **Note:** Changed after the review.

#### D-438
- **Decision:** A reversal sent by the wrong bank takes effect.
- **Chosen:** Release the hold.
- **Rejected:** Refuse it, keeping the hold until it expires.
- **Rests on:** Transaction Processing Rules (Mastercard, 9 June 2026) 2.11.2, read as text: release within 60 minutes of matching; the sender's bank is not among the things matched.
- **Departs from the source?** no
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-entry-limits/REPORT.md` "The questions, final", `acquirers.md` question 5; `acquirers/RULINGS-ACQUIRERS.md` "Working" (all taken)
- **Note:** Changed after the review.

#### D-439
- **Decision:** When a charge names another merchant than the approved one, the cardholder is charged and the approved merchant's bank is owed.
- **Chosen:** The bank of the approval's own merchant, written at the first posting.
- **Rejected:** Owe the bank of the merchant named in the charge (the first draft, which could pay the wrong bank and drop the right claim).
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-entry-limits/REPORT.md` "The questions, final", `acquirers.md` question 6; `acquirers/RULINGS-ACQUIRERS.md` "Working" (all taken)
- **Note:** New after the review. Not closed: a charge under another merchant's name can carry a wrong amount, and the true claim is then dropped as a repeat.

#### D-440
- **Decision:** A charge that names another merchant than the approved one is marked.
- **Chosen:** Mark it. A byte of the approval record (`42`) is given for the mark.
- **Rejected:** No mark.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-entry-limits/REPORT.md` "The questions, final", `acquirers.md` question 7; `vfinal/ALLOCATION.md`
- **Note:** The author recommended it "if room is made"; the coordinator gave the room. A charge that arrives before its record cannot be marked.

#### D-441
- **Decision:** Purchases without proof of presentation (swiped, typed, on file) have a ceiling per entry method.
- **Chosen:** A ceiling per unproven entry method; the figures given are 500, 200, 1,000 and 500 dollars.
- **Rejected:** Approve them on credit alone (D-157).
- **Rests on:** Invented figures, no source. The manual prints no figure for United States credit; its nearest comparisons are debit stand-in figures.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** Cheap (first report).
- **Detail in:** `sk-entry-limits/REPORT.md` "The questions, final", `entry-limits.md` question 1; `entry-limits/RULINGS-ENTRY-LIMITS.md` "Working" (all taken)
- **Note:** Overtakes D-157 for the version that carries it (20 in the plan). The reviewer says the figures bound little: a thief picks the method with the highest ceiling. Limits for contactless without verification are in a spreadsheet that was not opened.

#### D-442
- **Decision:** Unproven purchases also use points in each billing cycle, and an account that reaches the maximum gets no more of them until the cycle closes.
- **Chosen:** 1 point per request and 1 per full 100 dollars, 100 points a cycle.
- **Rejected:** A count of 40 requests a cycle (the first version). Counting amounts, which does not fit one byte.
- **Rests on:** Invented figures, no source.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** Cheap (first report, for the earlier count).
- **Detail in:** `sk-entry-limits/REPORT.md` "The questions, final", `entry-limits.md` question 2; `entry-limits/RULINGS-ENTRY-LIMITS.md` "Working" (all taken)
- **Note:** Stated weakness: anyone with the bare card number can lock out all unproven purchases, subscriptions included, with 100 requests. The most 100 points allow is below 10,000 dollars.

#### D-443
- **Decision:** Points are used up even when the request is declined for credit.
- **Chosen:** Count declined requests too.
- **Rejected:** Count only approved ones.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** Expensive (first report). The reviewer agrees: the issuer has no free byte.
- **Detail in:** `sk-entry-limits/REPORT.md` "The questions, final", `entry-limits.md` question 3; `entry-limits/RULINGS-ENTRY-LIMITS.md` "Working" (all taken)
- **Note:** It feeds the same lock-out.

#### D-444
- **Decision:** These limits do not bind the network when it answers for a late issuer.
- **Chosen:** Late requests are outside these limits; stand-in has its own.
- **Rejected:** Apply them to the network too (the first draft).
- **Rests on:** Transaction Processing Rules (Mastercard, 9 June 2026) 2.2.2, United States addition, read as text: for all programmes except debit, stand-in limits must be at or above the network's defaults.
- **Departs from the source?** no
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-entry-limits/REPORT.md` "The questions, final", `entry-limits.md` question 4; `entry-limits/RULINGS-ENTRY-LIMITS.md` "Working" (all taken)
- **Note:** The first draft reported the debit exception and not the rule for credit. The network's default figures were not read.

#### D-445
- **Decision:** A virtual card gets its spending limit back when the purchase is reversed or the final charge is lower.
- **Chosen:** Give it back, by rule for every later change of held plus posted.
- **Rejected:** What was approved stays used up (D-166).
- **Rests on:** House rule. No source on what real virtual cards do was read.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** Cheap in layout (first report).
- **Detail in:** `sk-entry-limits/REPORT.md` "The questions, final", `entry-limits.md` question 5; `entry-limits/RULINGS-ENTRY-LIMITS.md` "Working" (all taken)
- **Note:** Overtakes D-166 for version 20. Stated as still wrong: contradicting halves of a request can leave 15,000 or 18,900 cents on a card of 10,000.

#### D-446
- **Decision:** A virtual card also gets its limit back when the hold expires, although a late charge can then take it over the limit.
- **Chosen:** Give it back at expiry.
- **Rejected:** Keep it used up (D-166).
- **Rests on:** Transaction Processing Rules (Mastercard, 9 June 2026) 2.8, read as text: the issuer must release the hold when the period ends. No source on real virtual cards.
- **Departs from the source?** no
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** Cheap in layout (first report).
- **Detail in:** `sk-entry-limits/REPORT.md` "The questions, final", `entry-limits.md` question 6; `entry-limits/RULINGS-ENTRY-LIMITS.md` "Working" (all taken)
- **Note:** Stated figure: up to 5,200 dollars a year on a card sold as capped at 100 dollars. The reviewer infers that such late charges can be charged back; the guide was not read.

#### D-447
- **Decision:** The card transaction counter (a chip's count of its own transactions, to spot a copied chip) is dropped, and the documents say that a copied chip is not detected.
- **Chosen:** Drop it and state it; proposed for the never list.
- **Rejected:** Build the counter (the first draft recommended it last, and first to give up).
- **Rests on:** The manual, read as text and searched, never mentions a chip's counter. EMV books not opened; how a chip counter works is general knowledge. The keyed value already catches replays.
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page. It would need payload `22..24` and record bytes `46..48`, which are free again and held.
- **Detail in:** `sk-entry-limits/REPORT.md` "The questions, final", `entry-limits.md` question 7; `vfinal/ALLOCATION.md`; `vfinal/NEVER.md` proposed item 10
- **Note:** Julian has not confirmed the proposed never-list item. It catches only a copy that holds the key, and one forged high count would disable the real chip for the run. D-161 said a counter had become close to impossible to add; the draft found two bytes for it.

#### D-448
- **Decision:** A card number is turned into its account by the card year's own record source, before the engine looks up the account, as an area of its own after tokens.
- **Chosen:** A list of card numbers kept by the record source (version 21 in the plan). No engine change.
- **Rejected:** Only check the number against the account named beside it (the reviewer's choice, D-163). Change the engine. A separate program in front of the run, which shows the proof nothing.
- **Rests on:** The reviewer read the engine's code and found the place for it, and the author checked it in the code; nothing was built or tried.
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** The reviewer: moderate work, all in the card year's own code.
- **Detail in:** `sk-entry-limits/REPORT.md` "The questions, final", `card-numbers.md` question 1; `vfinal/ALLOCATION.md`
- **Note:** The author's first report said this needs an engine change; that was false. `vfinal/TRIAGE-DESIGN.md` and the tokens draft said the same and are overtaken. The reviewer would have kept check only, because tokens already bring the same kind of failure. The stream still names the request number.

#### D-449
- **Decision:** A card's number no longer contains its account number: the account cannot be read from the number.
- **Chosen:** The eight account digits are drawn at random and the account is found through a list.
- **Rejected:** A number that contains its account, checked against the account the data stream names (the tokens text).
- **Rests on:** house rule with no source (all numbers are invented).
- **Departs from the source?** no
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `card-numbers/RULINGS-CARD-NUMBERS.md` "Working"; `sk-entry-limits/REPORT.md` "Revision", `card-numbers.md` question 2

#### D-450
- **Decision:** The list of card numbers is kept in a side file that a restart must restore.
- **Chosen:** A file `numbers.bin` in the run directory, with its saved length.
- **Rejected:** Rebuild the list by reading the input again.
- **Rests on:** House rule; the engine already saves a length for such a file.
- **Departs from the source?** no
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-entry-limits/REPORT.md` "The questions, final", `card-numbers.md` question 3; `vfinal/ALLOCATION.md`
- **Note:** A kill can lose the file, which is the failure the area is meant to put to the proof. A wrong restore would send a purchase to another account or reject it.

#### D-451
- **Decision:** A record with an unknown card number is rejected.
- **Chosen:** It is set aside as a dead letter (a rejected record), kept exactly as it came.
- **Rejected:** Write an account number outside the table (the reviewer's suggestion).
- **Rests on:** House rule.
- **Departs from the source?** no
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-entry-limits/REPORT.md` "The questions, final", `card-numbers.md` question 4; `card-numbers/RULINGS-CARD-NUMBERS.md` "Working" (all taken)

#### D-452
- **Decision:** Numbers, order and documents for acquirers, entry limits and card numbers (one entry for all numbering questions of this draft).
- **Chosen:** Three documents and three versions (19, 20, 21 in the plan): acquirers first, entry limits after stand-in, front of the path and tokens, card numbers after tokens. Response code 11 for the entry-limit decline; acquirer number at approval bytes `40..42`, mark at `42`. No engine change for any of the three.
- **Rejected:** One version for acquirers and entry limits together (the plan's earlier version 17).
- **Rests on:** house rule with no source. Acquirers before chargebacks is a convenience, not forced.
- **Departs from the source?** no
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** Cheap until the first lands (first report).
- **Detail in:** `sk-entry-limits/REPORT.md` "For the coordinator" and "Revision"; `vfinal/ALLOCATION.md`; `vfinal/PLAN.md` second issue
- **Note:** Order of least loss if something must go, as first stated: slot per number, counter, giving back, entry limits, acquirers. Who may write approval bytes `40..48` is settled by the first text that lands there.

#### D-453
- **Decision:** Under the limits for purchases without proof of presentation, a request numbered lower than the highest one already seen is refused and costs no points.
- **Chosen:** Refuse it, so that a repeat or a descending run of numbers cannot evade the limits. The tests run in this order: route, credential, open account, presentation, request limit, entry limit, the virtual card's own controls, credit.
- **Rejected:** not stated in the page.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `entry-limits/RULINGS-ENTRY-LIMITS.md` "Working"

### Statement completeness and fee correction (version 22)

#### D-454
- **Decision:** A later rules version (a numbered set of the card year's rules), expected 22, prints a statement page with most of what Regulation Z asks for that was left off.
- **Chosen:** A page for each statement: each payment with its day, the repayment warning and estimates, and an explanation of the balance. Seller names and the billing-error address stay off.
- **Rejected:** Keep the omissions of D-008, D-009 and D-117.
- **Rests on:** 12 CFR 1026.7(b), 1026.8 and appendices M1 and M2, read as text.
- **Departs from the source?** yes for the items still left off (D-456, D-458, D-459, D-480).
- **Who decided:** Julian, by accepting the recommendation on 30 Dec 2026 (the plan for the final version, "go")
- **Cost to reverse:** not stated in the page
- **Detail in:** `vfinal/PLAN.md`; `sk-statement/REPORT.md`; `statement/RULINGS-STATEMENT.md`
- **Note:** The stored place for each payment moved to the payments completed area; the page depends on it. Earlier versions keep their short printed line.

#### D-455
- **Decision:** The statement page explains in words how the balance that bears interest was worked out, uses the regulation's prescribed terms, and dates a late fee the day after the due day.
- **Chosen:** Two sentences of explanation in place of a telephone number; "Balance Subject to Interest Rate" and "Interest Charge"; the fee's day is the due day plus one.
- **Rejected:** The bare sum with no explanation (D-117); the fee printed on the due day.
- **Rests on:** 12 CFR 1026.7(b)(5), (b)(6)(ii), (b)(8) and (b)(12)(i)(D), read as text in the review and revision.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-statement/REPORT.md` "The nine findings", findings 10 to 12; `sk-statement/REVIEW.md` findings 10 to 12

#### D-456
- **Decision:** A statement shows each merchant by number and category, with no name or place.
- **Chosen:** Numbers, for good in generated streams.
- **Rejected:** Invented names; real names.
- **Rests on:** 12 CFR 1026.7(b)(2) and 1026.8(a)(1)(ii), read as text.
- **Departs from the source?** yes: the regulation asks for the seller's name and place.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** cheap for invented names, expensive for real ones
- **Detail in:** `sk-statement/REPORT.md` question 2
- **Note:** The reviewer's likely specialist view: a statement without a seller's name is useless to a cardholder.

#### D-457
- **Decision:** The statement carries the minimum-payment warning and the repayment estimates, worked by the account's own minimum formula.
- **Chosen:** Yes, with exactly half a cent rounded up.
- **Rejected:** Leave them off (D-008). The first draft's month, which took the 1% before interest.
- **Rests on:** 12 CFR 1026.7(b)(12) and appendices M1 and M2, read as text. The estimate's method leaves some freedom; the revision tables what is required, permitted and a house rule.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** cheap
- **Detail in:** `sk-statement/REPORT.md` question 3 and finding 7
- **Note:** The first method was outside the regulation's tolerance ($5,000 at 24%: 234 months where the account's formula gives 231). Part of the figures were computed by the author's script alone.

#### D-458
- **Decision:** A statement gives no address for billing errors.
- **Chosen:** Left out for good.
- **Rejected:** An invented address.
- **Rests on:** 12 CFR 1026.7(b)(9) and comment 7(b)(9)-2, read as text.
- **Departs from the source?** yes
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** cheap
- **Detail in:** `sk-statement/REPORT.md` question 4

#### D-459
- **Decision:** A statement gives no telephone number for credit counselling and names no counselling organizations.
- **Chosen:** Left out for good.
- **Rejected:** An invented number.
- **Rests on:** 12 CFR 1026.7(b)(12)(i)(E) and (iv), read as text.
- **Departs from the source?** yes
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** cheap
- **Detail in:** `sk-statement/REPORT.md` question 5

#### D-460
- **Decision:** A payment still counts as received where it stands in the input stream, whatever time it is stamped.
- **Chosen:** A stamp never moves money; only a correction record from the issuer gives a fee back.
- **Rejected:** Reverse fees from the payment's own time stamp.
- **Rests on:** 12 CFR 1026.10, read as text; that position is receipt is a house rule (D-006).
- **Departs from the source?** yes where late crediting happens and the issuer does not admit it (1026.10(c)).
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** expensive
- **Detail in:** `sk-statement/REPORT.md` question 7
- **Note:** D-020 (the fee stands for an overtaken payment) stays: only a correction gives that fee back.

#### D-461
- **Decision:** A late fee can now be given back, by a record the issuer sends, either as a waiver or as a correction where late crediting caused the charge.
- **Chosen:** From this version on, the rules "no waiver" and "no reversal" fall.
- **Rejected:** A late fee is never waived or reversed (D-006, D-017).
- **Rests on:** for corrections, 12 CFR 1026.10(c), read as text. For waivers, no source: that issuers waive on request is general knowledge, and issuer practice was not searched for.
- **Departs from the source?** no (it removes most of an earlier departure). The issuer's word that there was a mistake is not checked.
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** moderate for the correction, cheap for the waiver (stated for the two first questions)
- **Detail in:** `statement/RULINGS-STATEMENT.md`; `sk-statement/REPORT.md` question 8
- **Note:** This overturns earlier rulings. The coordinator proceeded on the recommendation and told Julian it is a reversal he can veto; no answer yet. D-006 was Julian's own acceptance. This register marks D-017 as an author's fork, although the rulings page calls both Julian's. The plan Julian approved with "go" lists "fee waiver and reversal" in this version.

#### D-462
- **Decision:** A correction of a wrongly charged late fee also undoes the later fees that the wrong one caused.
- **Chosen:** Later fees are judged again without the wrong one, by one judgement shared with disputes.
- **Rejected:** Give back only the one fee, or one correction record from the issuer for each fee.
- **Rests on:** 12 CFR 1026.10(c) ("charges imposed") and comment 52(b)(2)(ii)-1.i, read as text.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-statement/REPORT.md` question 9 and finding 1
- **Note:** Without it a cardholder who never paid late lost 4,100 cents. The author's script compared 200,000 random accounts at a rate of 0 and found no difference from a world where the payment came in time.

#### D-463
- **Decision:** A correction may also give back interest, in an amount the issuer states, up to a bound.
- **Chosen:** The amount given back for a statement and all after it is at most the interest billed after that statement.
- **Rejected:** Recompute the interest. The first draft's bound, which could be used twice. The reviewer's bound, which refused a rightful amount.
- **Rests on:** 12 CFR 1026.10(c) ("finance or other charges"), read as text; the bound is a house rule.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** moderate
- **Detail in:** `sk-statement/REPORT.md` question 10 and finding 4
- **Note:** Inside the bound nothing checks the amount. The reviewer's likely specialist view: recompute, do not state an amount.

#### D-464
- **Decision:** After a correction, the interest of the billing cycle still running is not given back.
- **Chosen:** It stays with the cardholder's account as charged.
- **Rejected:** Replay the cycle or work the grace period out again.
- **Rests on:** house rule with no source.
- **Departs from the source?** yes: 12 CFR 1026.10(c) asks for finance charges caused by late crediting to be credited back, and part of them stays. The page states it as given up.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `statement/RULINGS-STATEMENT.md`; `sk-statement/REPORT.md` "Not closed"
- **Note:** Stated cases: 733 cents in one, 110 cents too much in another. Whether 12 CFR 1026.5(e) covers a mistake found later is for the specialist.

#### D-465
- **Decision:** A correction can give back interest even where no late fee was charged.
- **Chosen:** Yes; a correction does not wait for a fee.
- **Rejected:** Wait for a fee that never comes, so the interest is never returned (the first draft).
- **Rests on:** 12 CFR 1026.10(c), "finance or other charges", read as text.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-statement/REPORT.md` question 11 and finding 3

#### D-466
- **Decision:** A correction is still taken after the same fee has been waived.
- **Chosen:** It gives back the interest and the later fees; the fee itself only once. With nothing left to give it is marked.
- **Rejected:** The first record stands and the correction does nothing.
- **Rests on:** 12 CFR 1026.10(c), read as text.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-statement/REPORT.md` question 12 and finding 6

#### D-467
- **Decision:** A waiver always gives back the whole late fee.
- **Chosen:** Whole fee only, for waivers.
- **Rejected:** A waiver of part of the fee, or of interest alone.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** moderate
- **Detail in:** `sk-statement/REPORT.md` question 13
- **Note:** Partial waivers are left out of this version and could be added later.

#### D-468
- **Decision:** A waiver that arrives before the late fee has been charged waits for it.
- **Chosen:** The waiver is kept until the fee comes, since a returned payment can bring the fee later.
- **Rejected:** Drop it.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** moderate
- **Detail in:** `sk-statement/REPORT.md` question 14 and finding 3
- **Note:** The reviewer says a waiver before its fee does not happen in practice; it is a test of record order. Records carry no signature, so a hostile stream can waive every fee in advance.

#### D-469
- **Decision:** A returned late fee is also taken out of the minimum payment of the statement that billed it.
- **Chosen:** The ordinary minimum formula applied to balance, fee and interest less what was given back.
- **Rejected:** Leave the printed minimum, fee included.
- **Rests on:** house rule; comment 52(b)(2)(ii)-1.i speaks to it in part, read as text by the reviewer.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** cheap in bytes, changes fees
- **Detail in:** `sk-statement/REPORT.md` question 15 and finding 5
- **Note:** No source was sought for how issuers treat a printed minimum after a fee is returned.

#### D-470
- **Decision:** Returned interest is also taken out of the minimum payment of the statement that billed it.
- **Chosen:** Yes.
- **Rejected:** Lower what is left but not the minimum (the first draft).
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-statement/REPORT.md` question 16 and finding 5
- **Note:** Without it a cardholder could be past due over 466 cents of interest already returned.

#### D-471
- **Decision:** The next late fee is never more than the minimum payment actually required after a fee was given back.
- **Chosen:** Capped by the reduced required amount, applied once.
- **Rejected:** Cap by the printed minimum.
- **Rests on:** comment 52(b)(2)(i)-1, read as text.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-statement/REPORT.md` question 17 and finding 2

#### D-472
- **Decision:** A waived late fee still counts as a violation, so the next one is charged at the higher repeat amount.
- **Chosen:** Yes, against the cardholder.
- **Rejected:** Treat a waived fee as never charged.
- **Rests on:** comment 52(b)(1)(ii)-1.i, read as text: a waived fee counts as imposed.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** cheap in bytes, changes fees
- **Detail in:** `sk-statement/REPORT.md` question 18
- **Note:** The reviewer's likely specialist view: many issuers would not count it.

#### D-473
- **Decision:** A corrected late fee does not count towards the higher repeat amount.
- **Chosen:** It counts as no violation.
- **Rejected:** Keep the raised repeat amount.
- **Rests on:** 12 CFR 1026.52(b)(1)(ii)(B) needs a violation that occurred, read as text.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** cheap in bytes, changes fees
- **Detail in:** `sk-statement/REPORT.md` question 19

#### D-474
- **Decision:** After a correction the past-due mark stays on the statement already cut, but that statement counts as paid on time for every later rule.
- **Chosen:** A cut statement never changes; every rule that asks treats a corrected statement as met.
- **Rejected:** Remove the mark from the stored statement.
- **Rests on:** comment 5(b)(2)(ii)-2, read as text.
- **Departs from the source?** yes: the comment would not want the payment treated as late, and the mark remains on the page already delivered.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** expensive for lifting the mark; the "counts as met" rule costs no stored byte
- **Detail in:** `sk-statement/REPORT.md` question 20 and finding 8; `sk-statement/REVIEW.md` finding 8
- **Note:** Chargebacks reads "past due" and must use this rule instead of the mark.

#### D-475
- **Decision:** Interest already charged on a waived fee is not given back.
- **Chosen:** It stays, against the cardholder.
- **Rejected:** Give it back with the fee.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-statement/REPORT.md` question 21; `sk-statement/REVIEW.md` finding 16
- **Note:** 59 cents on a 3,000 cent fee over 30 days in the reviewer's figure.

#### D-476
- **Decision:** The statement's year-to-date total of fees still includes a fee that was given back.
- **Chosen:** The total keeps the fee.
- **Rejected:** Take it out of the total.
- **Rests on:** comment 7(b)(6)-5, read as text.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** cheap
- **Detail in:** `sk-statement/REPORT.md` question 22

#### D-477
- **Decision:** A corrected statement still counts as paid on time if its payment later comes back unpaid.
- **Chosen:** It is not tested again.
- **Rejected:** Test the minimum again after the return.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `sk-statement/REPORT.md` question 23; `sk-payments/REPORT.md` question 24

#### D-478
- **Decision:** The default late fees stay at $30 and $41, after the three yearly agency notices were read.
- **Chosen:** Keep them, without a claim that they are today's limits.
- **Rejected:** Change the defaults to the printed $8, $32 and $43 (D-007).
- **Rests on:** 12 CFR 1026.52(b)(1)(ii) as of 1 May 2024, read as text; 89 FR 95080, 90 FR 57890 and 91 FR 80837, the credit-card parts read and the rest searched. They adjust only the minimum interest charge threshold and do not name 1026.52.
- **Departs from the source?** yes against the current printed text (see D-007).
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** cheap
- **Detail in:** `sk-statement/REPORT.md` "The three notices" and question 24
- **Note:** Which amounts apply today is still not established. The notices are now opened, so D-217 can be closed.

#### D-479
- **Decision:** A run whose late-fee settings exceed a ceiling set in the run's own settings is refused at the start.
- **Chosen:** Two run settings give a house ceiling.
- **Rejected:** No ceiling, with a stated omission (the reviewer's view).
- **Rests on:** house rule with no source. It is not claimed as a legal ceiling.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page. (The reviewer calls it harmless and cheap.)
- **Detail in:** `sk-statement/REPORT.md` question 25; `sk-statement/REVIEW.md` section 6; `vfinal/ALLOCATION.md`
- **Note:** The rulings page words this as "a ceiling on waivers and corrections by two run settings". The draft's report and the allotment say a ceiling on the late-fee amounts.

#### D-480
- **Decision:** The statement also leaves out the bold heading, the front-page layout and type, likeness to the regulation's samples and the yearly billing rights statement, and models no reason for a waiver and no late crediting the issuer does not admit.
- **Chosen:** Each left out with its paragraph stated; proposed for the list of things left out for good.
- **Rejected:** Model them.
- **Rests on:** 12 CFR 1026.7(b)(6), (b)(12), (b)(13), 1026.9(a) and 1026.10(c), read as text. The sample forms G-18(A) to (D) are pictures and were not read.
- **Departs from the source?** yes for the layout, heading, billing rights statement and unadmitted late crediting.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `statement/RULINGS-STATEMENT.md` "Working"; `sk-statement/REPORT.md` "`NEVER.md`, corrected proposal"
- **Note:** Julian has not confirmed these additions.

#### D-481
- **Decision:** The project's own choices of files, checking and numbering for the statement and fee correction.
- **Chosen:** A page of its own only from this version on, so older printed output does not move; the second program checks figures, not wording; planned rules version 22; record kind 22; one new stored record kind (a place for each statement); two run settings; no engine change; no run can switch into this version in mid-year.
- **Rejected:** Changing what older versions print; a second program that writes the pages too.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** cheap for the page and the checking
- **Detail in:** `statement/RULINGS-STATEMENT.md`; `sk-statement/REPORT.md` questions 1 and 6; `vfinal/ALLOCATION.md`

### Chargebacks (version 23)

#### D-482
- **Decision:** The full Mastercard Chargeback Guide is not public and was not read; the time limits and reason-code conditions of the network's dispute cycle stay invented numbers, except what the public overview and the two rule manuals say.
- **Chosen:** Rest on the Chargebacks Made Simple Guide (July 2025, 16 pages, which says it is not the Chargeback Guide), the Mastercard Rules and the Transaction Processing Rules. Nobody is asked to look further.
- **Rejected:** Wait for the full guide.
- **Rests on:** documents Julian saved as text; each lane reads the passage it rests on and grades it "read as text".
- **Departs from the source?** not stated in the page.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `vfinal/SOURCES.md`
- **Note:** `vfinal/OWNERS.md` had listed the current Chargeback Guide as holding chargebacks up. `vfinal/SOURCES.md` settles it.

#### D-483
- **Decision:** In chargebacks (the network's side of a dispute, between the card issuer and the merchant's bank), the books keep a running position for every bank.
- **Chosen:** A position per bank, on the bank records the acquirer version adds. An order raises the issuer's and lowers the acquirer's (the merchant's bank); an answer reverses it.
- **Rejected:** One total of the issuer against the whole network (the first draft).
- **Rests on:** The full Chargeback Guide is not public and was not read. The report grades it "settled" by published texts but names no passage for it. The reason for the change is the review: the card year has four issuers.
- **Departs from the source?** no, as far as stated
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-chargebacks/REPORT.md` section "Revision", question 1; `chargebacks/RULINGS-CHARGEBACKS.md` "Working" (all taken)
- **Note:** Needs the acquirer version to land first. No money moves between real banks.

#### D-484
- **Decision:** Each account has 16 places for chargebacks; one beyond the last is rejected, and the issuer bears its cost.
- **Chosen:** 16 places (`K`).
- **Rejected:** No ceiling (implied by the reviewer's note that no issuer has one).
- **Rests on:** The full Chargeback Guide is not public and was not read. House number. house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-chargebacks/REPORT.md` section "Revision", question 2; `chargebacks/RULINGS-CHARGEBACKS.md` "Working" (all taken)
- **Note:** The review adds: 16 worthless orders first would use up the places and a real one would be lost. It also gives an extreme case (a purchase of 3,199,999,968 cents) that needs 32.

#### D-485
- **Decision:** The chargeback is an instruction from the issuer's staff that arrives as a record in the input; the books do not raise it by themselves.
- **Chosen:** A message in the input. It goes to the network only when the books apply it.
- **Rejected:** The books raise it themselves (the reviewer names this the fallback if the text grows too large). The processing path writes the record itself, which needs an engine change.
- **Rests on:** The full Chargeback Guide is not public and was not read. house rule with no source; no published text bears on it.
- **Departs from the source?** no
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-chargebacks/REPORT.md` section "Revision", question 3; `chargebacks/RULINGS-CHARGEBACKS.md` "Working" (all taken)
- **Note:** Stated weakness: it does not prove that the issuer sends one for every credit it gives. The reviewer calls it a named house simplification.

#### D-486
- **Decision:** A purchase that arrives late is charged to the account first and contested with the merchant's bank afterwards.
- **Chosen:** Post in full, then contest.
- **Rejected:** Refuse the late purchase. (The plain opposite of the choice; the page names no other.)
- **Rests on:** The full Chargeback Guide is not public and was not read. The report grades it "settled". The late time frame is in rule 3.15.1 of the Transaction Processing Rules (Mastercard, 9 June 2026), read as text.
- **Departs from the source?** no
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-chargebacks/REPORT.md` section "Revision", question 4 (old 4, split); `chargebacks/RULINGS-CHARGEBACKS.md` "Working" (all taken)
- **Note:** The first report said the source covers late claims only. The declined case is now its own question (5).

#### D-487
- **Decision:** A purchase the issuer had declined is also charged first and contested afterwards.
- **Chosen:** Post, then contest.
- **Rejected:** Refuse it at the door (the review says issuers can do that).
- **Rests on:** The full Chargeback Guide is not public and was not read. A network rule that nothing published states (graded "open"); the answer is the card year's own.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-chargebacks/REPORT.md` section "Revision", question 5 (old 4, split); `chargebacks/RULINGS-CHARGEBACKS.md` "Working" (all taken)

#### D-488
- **Decision:** A purchase claimed after its time limit is contested only if the account is past due and has no room to take it.
- **Chosen:** Contest only when both hold. "Late" means the term has run out, not only that the hold is gone. "Good standing" is read as: the last statement whose due day has passed was not missed.
- **Rejected:** Contest every late claim. Judge the account when the chargeback is sent instead of when the claim arrived (the reviewer says this breaks 3.15.1). Drop late claims from this version.
- **Rests on:** The full Chargeback Guide is not public and was not read. Transaction Processing Rules (Mastercard, 9 June 2026) 3.15.1, read as text; the manual never defines good standing, so that reading is the card year's (graded "in part").
- **Departs from the source?** not stated in the page. The reading of good standing is the card year's own.
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-chargebacks/REPORT.md` section "Revision", question 6 (old 5); `chargebacks/RULINGS-CHARGEBACKS.md` "Working" (all taken)
- **Note:** Stated by the kinds of authorization page: three kinds of claim are wrongly marked late although the manual calls them in time, and this area must not contest them. The reviewer calls this the weakest part and would drop it first. An account that has paid everything a day late still counts as not in good standing.

#### D-489
- **Decision:** An amount up to 30% above the approval is left alone; above that the whole excess is contested.
- **Chosen:** 30% tolerance for every purchase; above it, all of the excess.
- **Rejected:** Contest only the part above 30%.
- **Rests on:** The full Chargeback Guide is not public and was not read. Transaction Processing Rules (Mastercard, 9 June 2026) 3.3.1, United States section, read as text; it names only some kinds of purchase (graded "in part").
- **Departs from the source?** yes: the rule's 30% is for named kinds of purchase; the card year applies it to all.
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-chargebacks/REPORT.md` section "Revision", question 7 (old 6); `chargebacks/RULINGS-CHARGEBACKS.md` "Working" (all taken)
- **Note:** The reviewer notes that the 30% on every purchase falls on the cardholder unless he complains. One cent over the line makes the whole excess contestable.

#### D-490
- **Decision:** A purchase approved by stand-in (the network answering for a late issuer) is never contested once the issuer knows of the approval.
- **Chosen:** Never contested.
- **Rejected:** not stated in the page.
- **Rests on:** The full Chargeback Guide is not public and was not read. Transaction Processing Rules (Mastercard, 9 June 2026) 2.2.2, read as text (graded "settled").
- **Departs from the source?** no
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-chargebacks/REPORT.md` section "Revision", question 8 (old 7); `chargebacks/RULINGS-CHARGEBACKS.md` "Working" (all taken)
- **Note:** The stand-in flag alone gives no right to a chargeback: until the network's report arrives the approval is unknown to the books.

#### D-491
- **Decision:** A part of a purchase that arrives after the part marked as final is contested.
- **Chosen:** A ground of its own, unless the part may only have been overtaken on the way.
- **Rejected:** Treat it only as a late claim, or do not contest it.
- **Rests on:** The full Chargeback Guide is not public and was not read. Transaction Processing Rules (Mastercard, 9 June 2026) 2.10.1.1, read as text: no further part may follow a final one (graded "in part").
- **Departs from the source?** no, as far as stated
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-chargebacks/REPORT.md` section "Revision", question 9; `chargebacks/RULINGS-CHARGEBACKS.md` "Working" (all taken)
- **Note:** New in the revision. It needs one stored bit, which `vfinal/ALLOCATION.md` gives.

#### D-492
- **Decision:** Without a complaint from the cardholder, the cardholder is credited only when the exchange with the merchant's bank ends in the issuer's favour.
- **Chosen:** Credit at the end.
- **Rejected:** Credit at once, or not at all. (The plain opposite of the choice; the page names no other.)
- **Rests on:** The full Chargeback Guide is not public and was not read. A network rule that nothing published states (graded "open"). house rule with no source; what issuers do in practice is unknown.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-chargebacks/REPORT.md` section "Revision", question 10 (old 8); `chargebacks/RULINGS-CHARGEBACKS.md` "Working" (all taken)
- **Note:** The reviewer expects many issuers would do otherwise.

#### D-493
- **Decision:** While an exchange is still open when a payment falls due, the contested amount is not asked for in the past-due test.
- **Chosen:** Left out of the test only if the exchange is open at the due test.
- **Rejected:** Leave it out if the exchange was opened by the due day and had not ended when the statement was cut (the rule of the disputes text).
- **Rests on:** The full Chargeback Guide is not public and was not read. house rule with no source; no published text bears on it.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-chargebacks/REPORT.md` section "Revision", question 11 (old 9); `chargebacks/RULINGS-CHARGEBACKS.md` "Working" (all taken)
- **Note:** Worked case: with the merchant answering before the due day, the cardholder pays a fee of 2,500 cents, loses grace and owes 62,500. Before the review the draft's table showed no fee in that case. While an exchange is open the printed statement asks for more than is required, and nobody is told.

#### D-494
- **Decision:** Interest charged on a contested purchase before the cardholder is credited stays.
- **Chosen:** Interest stays unless the issuer's staff return it.
- **Rejected:** Return the interest with the credit, as a complaint under 1026.13 does.
- **Rests on:** The full Chargeback Guide is not public and was not read. house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-chargebacks/REPORT.md` section "Revision", question 12 (old 10); `chargebacks/RULINGS-CHARGEBACKS.md` "Working" (all taken)
- **Note:** At 24.99% on 60,000 cents: 1,232 for 30 days, 1,848 for 45, 3,697 for 90. A cardholder who complains is better off than one who does not.

#### D-495
- **Decision:** A late fee that only the contested purchase caused stays by the rules.
- **Chosen:** The fee stays; the issuer's staff may return fee and interest with the fee credit used for corrected statements.
- **Rejected:** Credit the fee automatically, as a dispute does. (The plain opposite of the choice; the page names no other.)
- **Rests on:** The full Chargeback Guide is not public and was not read. house rule with no source. The reviewer says keeping it is lawful, since no billing error was claimed (12 CFR 1026.13(e)(1), read as text).
- **Departs from the source?** no, according to the review
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-chargebacks/REPORT.md` section "Revision", question 13; `chargebacks/RULINGS-CHARGEBACKS.md` "Working" (all taken)
- **Note:** New from the review. In its example the cardholder is left with a fee of 2,500 cents, the past-due mark and the lost grace for something never approved.

#### D-496
- **Decision:** When the merchant wins the exchange, the cardholder keeps the credit.
- **Chosen:** The credit stays; the issuer takes the loss.
- **Rejected:** Charge the cardholder again in time. The page says this is lawful and, the author believes, common.
- **Rests on:** The full Chargeback Guide is not public and was not read. House rule. The reviewer points to comment 13(c)-2 to 12 CFR 1026.13, read as text, as the best support. No source for practice.
- **Departs from the source?** no
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** The reviewer: higher once credit balances are paid out.
- **Detail in:** `sk-chargebacks/REPORT.md` section "Revision", question 14 (old 11); `chargebacks/RULINGS-CHARGEBACKS.md` "Working" (all taken)
- **Note:** Belief, marked as such: issuers often take a provisional credit back when the merchant wins. For the specialist.

#### D-497
- **Decision:** The issuer decides the cardholder's dispute first and charges it back to the merchant's bank afterwards.
- **Chosen:** Decide first, contest after.
- **Rejected:** Contest first and use the merchant's answer as evidence for the finding.
- **Rests on:** The full Chargeback Guide is not public and was not read. Mastercard Rules, 1 December 2026, 6.2.3, cited from the text copy (graded "in part, against us after day 60").
- **Departs from the source?** yes: 6.2.3 has the issuer charge back within 60 days of the cardholder's notice if the dispute is not resolved. Claims decided after day 60 break that.
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-chargebacks/REPORT.md` section "Revision", question 15; `chargebacks/RULINGS-CHARGEBACKS.md` "Working" (all taken)
- **Note:** New departure found after the review. The page says the cardholder loses nothing.

#### D-498
- **Decision:** The issuer has 60 days to send a chargeback.
- **Chosen:** 60 days, a run parameter (`SEND_DAYS`), provisional.
- **Rejected:** Not stated in the page.
- **Rests on:** The full Chargeback Guide is not public and was not read. House number, no source. The published 60 days in Mastercard Rules 6.2.3 are about another thing (graded "open").
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** It is a setting of the run.
- **Detail in:** `sk-chargebacks/REPORT.md` section "Revision", question 16 (old 12); `chargebacks/RULINGS-CHARGEBACKS.md` "Working" (all taken)

#### D-499
- **Decision:** The merchant's side has 30 days to answer a chargeback.
- **Chosen:** 30 days, a run parameter (`ANSWER_DAYS`), provisional.
- **Rejected:** Not stated in the page.
- **Rests on:** The full Chargeback Guide is not public and was not read. House number, no source (graded "open"). The 30 days of silence in the network's pre-arbitration step are about another thing.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** It is a setting of the run.
- **Detail in:** `sk-chargebacks/REPORT.md` section "Revision", question 17 (old 13); `chargebacks/RULINGS-CHARGEBACKS.md` "Working" (all taken)
- **Note:** The review says a longer time would often span two due days and double the price of not asking for the amount.

#### D-500
- **Decision:** If the merchant's side says nothing in time, it loses the chargeback.
- **Chosen:** Silence means the merchant's side loses.
- **Rejected:** Let the exchange lapse with no effect (not spelled out in the page). (The plain opposite of the choice; the page names no other.)
- **Rests on:** The full Chargeback Guide is not public and was not read. House rule (graded "in part").
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-chargebacks/REPORT.md` section "Revision", question 18 (old 14); `chargebacks/RULINGS-CHARGEBACKS.md` "Working" (all taken)

#### D-501
- **Decision:** One answer ends the exchange; there is no second round and no arbitration.
- **Chosen:** One answer ends it, and the issuer accepts it.
- **Rejected:** Model the further stages of the network's cycle.
- **Rests on:** The full Chargeback Guide is not public and was not read. The report says published documents settle that an issuer may accept an answer and bear the loss.
- **Departs from the source?** yes in what is left out: the network's cycle goes on after the answer.
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-chargebacks/REPORT.md` section "Revision", question 19 (old 15); `chargebacks/RULINGS-CHARGEBACKS.md` "Working" (all taken)
- **Note:** The reviewer asks that the text say plainly that the issuer then loses to any answer.

#### D-502
- **Decision:** The merchant's side may answer for part of the amount.
- **Chosen:** Partial answers are allowed. The cardholder's credit is what the merchant's side finally gave up, less what was already credited, never below zero.
- **Rejected:** Whole answers only. (The plain opposite of the choice; the page names no other.)
- **Rests on:** The full Chargeback Guide is not public and was not read. A network rule that nothing published states (graded "open").
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-chargebacks/REPORT.md` section "Revision", question 20 (old 16, split); `chargebacks/RULINGS-CHARGEBACKS.md` "Working" (all taken)
- **Note:** The review found that the first formula could cost the issuer 30,000 cents it need not lose; the formula was changed.

#### D-503
- **Decision:** When the merchant's side answers for only part, the rest counts as accepted by it.
- **Chosen:** The unanswered rest is accepted.
- **Rejected:** Keep the rest open. (The plain opposite of the choice; the page names no other.)
- **Rests on:** The full Chargeback Guide is not public and was not read. A network rule that nothing published states (graded "open").
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-chargebacks/REPORT.md` section "Revision", question 21 (old 16, split); `chargebacks/RULINGS-CHARGEBACKS.md` "Working" (all taken)

#### D-504
- **Decision:** A chargeback for more than it may claim is refused whole, not cut down.
- **Chosen:** Refuse the whole order.
- **Rejected:** Accept it up to the allowed amount. (The plain opposite of the choice; the page names no other.)
- **Rests on:** The full Chargeback Guide is not public and was not read. A network rule that nothing published states (graded "open"). house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-chargebacks/REPORT.md` section "Revision", question 22 (old 17); `chargebacks/RULINGS-CHARGEBACKS.md` "Working" (all taken)

#### D-505
- **Decision:** Money that the merchant's side has taken back cannot be charged back a second time.
- **Chosen:** No second chargeback of the same money.
- **Rejected:** Allow another reason to be raised after an answer.
- **Rests on:** The full Chargeback Guide is not public and was not read. A network rule that nothing published states (graded "open"). house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-chargebacks/REPORT.md` section "Revision", question 23 (old 18); `chargebacks/RULINGS-CHARGEBACKS.md` "Working" (all taken)
- **Note:** The review says the network may allow a second chargeback for another reason.

#### D-506
- **Decision:** If the merchant refunds after the issuer has already credited the cardholder, the issuer takes its credit back in the same step.
- **Chosen:** A debit of the issuer's credit, in the same settlement step (the periodic batch run) that books the refund.
- **Rejected:** Leave both credits, so the cardholder is credited twice.
- **Rests on:** The full Chargeback Guide is not public and was not read. The report grades it as with no published text. The review cites comment 13(c)(2)-2 to 12 CFR 1026.13, read as text, which makes an exception for a double credit.
- **Departs from the source?** no, according to the review
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-chargebacks/REPORT.md` section "Revision", question 24; `chargebacks/RULINGS-CHARGEBACKS.md` "Working" (all taken)
- **Note:** New in the revision. The review showed a case where the issuer loses 60,000 cents otherwise. What issuers do in practice has no source; for the specialist. A refund that names no purchase cannot be told apart.

#### D-507
- **Decision:** If the issuer holds more from the merchant's bank than it has credited, it pays the excess back.
- **Chosen:** The excess goes back to the merchant's bank.
- **Rejected:** The issuer keeps it.
- **Rests on:** The full Chargeback Guide is not public and was not read. Transaction Processing Rules (Mastercard, 9 June 2026) 2.20, correction of errors, read as text (graded "in part").
- **Departs from the source?** no; keeping it would have departed from 2.20.
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-chargebacks/REPORT.md` section "Revision", question 25; `chargebacks/RULINGS-CHARGEBACKS.md` "Working" (all taken)
- **Note:** New in the revision.

#### D-508
- **Decision:** A chargeback order that comes before there is anything it can claim is refused.
- **Chosen:** Refuse the early order.
- **Rejected:** Keep it waiting, as an early dispute chargeback does.
- **Rests on:** The full Chargeback Guide is not public and was not read. house rule with no source; no published text bears on it.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-chargebacks/REPORT.md` section "Revision", question 26; `chargebacks/RULINGS-CHARGEBACKS.md` "Working" (all taken)
- **Note:** The review says the refused order still uses up one of the account's places, and that the difference from the dispute case should be a stated choice.

#### D-509
- **Decision:** Refunds, dispute credits and chargebacks all read one figure for a purchase, "what is left of it", so that the same money never comes off twice.
- **Chosen:** One figure, in six rules. A dispute ends with at most what is left when it ends.
- **Rejected:** Each area keeps its own limit.
- **Rests on:** The full Chargeback Guide is not public and was not read. House rule. It closes review findings 2, 3 and 5; a scratch model of one purchase found no case of a credit beyond the purchase.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-chargebacks/REPORT.md` section "Revision" (choice G); `v11/RULINGS-V11.md` "Working", last bullet
- **Note:** Disputes, refunds and payouts must be written to fit: four assumptions about disputes are listed to recheck against its rewrite. A refund for another fault than the dispute credit cannot be told apart.

#### D-510
- **Decision:** Numbers and storage for chargebacks, and that both kinds of chargeback land as one version (one entry for all numbering questions of this draft).
- **Chosen:** One version, version 23 in the plan (question 27). Two record kinds (18, 19), a stored record kind of its own, bytes `36..40` and one flag bit of the approval record, four bytes of the refund record. No engine change. No run can change into it in mid-year.
- **Rejected:** Two versions. A single position of the issuer in the run-wide record.
- **Rests on:** house rule with no source. The claim of no engine change was checked by the reviewer in the code.
- **Departs from the source?** no
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-chargebacks/REPORT.md` section "Revision", question 27 and "Room"; `vfinal/ALLOCATION.md`; `vfinal/PLAN.md` second issue
- **Note:** The draft says 19 as the version; the later `vfinal/PLAN.md` says 23. The reviewer says the text could be cut into the two kinds if it grows long. Room shows as given by the coordinator; the answers to questions 1 to 26 are not shown as taken.

### Test tooling and the outside reader

#### D-511
- **Decision:** The project's README was corrected to say only what had been run and shown (test tooling and publication, not a payments rule).
- **Chosen:** It lists the open known faults (breaks), says the killed process sends the kill signal to itself, says that equal fingerprints of two runs do not prove the year's results right, and shows the line with the 61 requests that got no decision. The attack suites were run again and recorded, the outside-kill suite included.
- **Rejected:** Leave the older claims.
- **Rests on:** the project's own runs and break list. The outside reader's items 4 to 8.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian (the branch went onto the card-year line with the move Julian accepted on 28 Dec 2026, D-196)
- **Cost to reverse:** not stated in the page
- **Detail in:** `readme-truth/PLAN.md` sections 1 and 2; `readme-truth/RUNS.md`; `results-29-dec/RUNS.md`
- **Note:** The silent decline itself is still undecided (see OPEN).

#### D-512
- **Decision:** The design sentence "no verdict depends on speed" about the tests was replaced by two points on time limits.
- **Chosen:** Two bullets on limits in place of the sentence, in the proof design section 15.
- **Rejected:** Keep the sentence. The outside reader had also offered a limit on time without progress.
- **Rests on:** house rule with no source
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `land-fix-export/NOTES.md` "Merge", row for section 15; `cold-reader/REPORT.md` item 15
- **Note:** `vfinal/BACKLOG-NOTES.md` item 93 and its cold-reader table say the sentence was not changed. No branch was opened to settle it. Break B-090 (a suite fails on a loaded machine) stays open.

#### D-513
- **Decision:** Test tooling: the export command refuses to write over anything a run directory leads to, through links, at any depth.
- **Chosen:** Links inside a run directory protect what they lead to at any depth. A link back to a directory that holds the run makes every output path there refused. An unreadable place ends the command with exit code 74. Other run directories are not searched.
- **Rejected:** Follow only the names at the top of the run directory. Exempt links that point back.
- **Rests on:** house rule with no source
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian (the fix landed as its own small job, which Julian accepted, D-197)
- **Cost to reverse:** not stated in the page. Exempting back links would need one more rule.
- **Detail in:** `fix-export/REPORT.md` "Decisions for Julian to look at"; `vfinal/BACKLOG-NOTES.md` item 42
- **Note:** The search has no size limit, so a link to a very large directory makes export slow. Losses through a file bind mount or an overlay mount are stated as not repaired.

#### D-514
- **Decision:** Test tooling: a run checks an output file's length before every write, not only when it syncs, and refuses to start beside leftover files.
- **Chosen:** Compare the length before every write. Without a settings file, `run` refuses beside a leftover output or fingerprint file, as `generate` does. The requirement lines are marked met.
- **Rejected:** Compare at syncs only, which leaves a known fault open.
- **Rests on:** house rule with no source
- **Departs from the source?** no
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian (lane merged, `card-year-next/REPORT.md`)
- **Cost to reverse:** not stated in the page
- **Detail in:** `fix-files/REPORT.md` "Decisions for Julian to look at"; `vfinal/BACKLOG-NOTES.md` item 43
- **Note:** Stated open: bytes changed without a change of length are not found; a file cut between the check and the write is not seen if the run dies before its next commit.

#### D-515
- **Decision:** Test tooling: when an attack test case is refused, older evidence that was set aside is brought back.
- **Chosen:** A refused case brings back the older evidence, not the half-made working files. One power-cut case command may lose its new working files in one error path, stated as a claim that does not hold.
- **Rejected:** Leave the killed replay's working files, which nobody can tell from finished evidence.
- **Rests on:** house rule with no source
- **Departs from the source?** no
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian (lane merged, `card-year-next/REPORT.md`)
- **Cost to reverse:** not stated in the page
- **Detail in:** `fix-life/REPORT.md` "Decided for Julian"; `vfinal/BACKLOG-NOTES.md` item 44

#### D-516
- **Decision:** Test tooling: when a run of a generated data set ends with an error, the comparison test reports the error alone.
- **Chosen:** No checkpoint number and no count of saved states beside the error. Two requirement lines were reworded to say so, and one design row was renamed.
- **Rejected:** Report the count so far. Name the first checkpoint the run did not reach.
- **Rests on:** house rule with no source
- **Departs from the source?** no
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian (lane merged, `card-year-next/REPORT.md`)
- **Cost to reverse:** not stated in the page
- **Detail in:** `oracle-year/REPORT.md` "Decisions for Julian"; `vfinal/BACKLOG-NOTES.md` item 45

---

## Open, with no decision yet

### Waiting on Julian, or marked for him, with no working answer

1. **The lost saved state after a failed directory sync (B-072).** The ruling (D-191) was given on a smaller description of the loss. It was found larger on 29 December and "put to Julian again". No answer is recorded. `rulings/RULINGS-LIST.md` 1.2; `b072-followup/INSPECT.md`, `INSPECT-2.md`. (Engineering.)
2. **Line L8's two halves** (D-088): is a purchase counted once per approval, or once per settlement step that posts to it? The text counts per step, and the inspector says to ask him to confirm the rule (D-237).

### Has a working answer, and waits for Julian's yes or no

3. **The reversal of his late-fee ruling** (D-461, against D-006 and D-017). No answer yet.
4. **The refund authorization is dropped** although the plan he approved named it for version 13. The reviewer says this is his choice (D-282).
5. **A mid-year change from version 5 to 6.** The first issue's working reading was "no"; the later one is "yes, as a landing of its own" (D-390, D-391).
6. **The five-minute limit on the quick test tier** is left as written until it is measured on the main machine (D-233). (Engineering.)
7. **Code formatting of all files**, offered to him as a clean-up after the last version (`vfinal/OWNERS.md`). (Engineering.)
8. **The list of changes only the shared engine can make** goes to him after the last version (D-226).

### Proposed for the "never" list, not confirmed

Proposed by the coordinator on 30 December (`vfinal/NEVER.md`). Each is open. Until confirmed, the final documents state it as left out. The seven confirmed lines are D-220.

9. The talk between card and terminal: authentication messages, offline approval, PIN and signature, magnetic stripe data.
10. Real cryptography: real keys, real chip values, authentication codes on messages.
11. Fraud detection: scores, blocks on ranges of cards, other stand-in providers, spotting a stolen card that is genuine.
12. Claims and defences against the merchant (12 CFR 1026.12(c)).
13. State law and days of courtesy.
14. Time zones and leap seconds.
15. Money between banks beyond the positions: interchange, real transfers, surcharges, cash back, currency differences in refunds.
16. Other charges and gifts: a minimum interest charge, rewards, goodwill credits.
17. Real data and conformance: real or foreign messages, certification, conformance to a message standard.
18. A card transaction counter (D-447).
19. From the statement draft: sellers' names, the address for billing errors, the credit-counselling number. The statement rulings page adds headings, type and likeness to the regulation's samples, the billing rights statement, why a cardholder asks for a waiver, and late crediting the issuer does not admit (`statement/RULINGS-STATEMENT.md`).

### Not finished: the state of the texts and drafts

20. **Version 7 text:** the inspector's verdict is DO NOT MERGE; no requirement line says when a hold period starts (D-030). No page read says it was added. (`v7/text-inspect/INSPECT.md`.)
21. **Versions 6 and 7 together:** no rule yet for a reversal or a part on a stand-in approval the issuer has not been told of.
22. **Version 6 text:** first verdict DO NOT MERGE; a fix round followed, and no page read shows the fix was checked. **Version 8 text:** not inspected.
23. **Payments completed:** the interest rule after a returned payment is in a second revision (D-352 to D-355, D-362, D-363). As first revised, 4 of 50,000 random streams were charged more than without the returned payments, at worst $1.53.
24. **Payments completed and account changes have no rulings page.** Apart from the coordinator's calls, their questions are proposals.
25. **Later rules texts** (front of the path, merchant refunds, disputes, tokens and others) were still being written. Choices they listed after this issue was made are not entered.

### For the specialist (a working answer may exist, but the pages say a specialist, or a source not opened, should settle it)

26. **Which rule of the card network's manual holds for US refund authorization** (D-282).
27. **Whether any issuer splits old and new refunds** as D-285 does.
28. **Other law** on a late fee charged when little or nothing is owed: state law, unfair-practices rules and card agreements were not checked. `sk-refunds/REVIEW.md` section 4.
29. **Chargebacks:** time limits, partial answers, a second chargeback and what silence means are published nowhere; what issuers do in practice has no source. Those parts stay house numbers unless the full guide is read.
30. **Stand-in:** is an issuer told at once that its answer was late, and what the network answered? The network's default limits and message timers look members-only and must not be brought in.
31. **Statement:** which late-fee amounts apply today; whether 12 CFR 1026.5(e) covers a mistake found later; the regulation's sample forms were not read; issuer practice on waivers was not searched.
32. **Credit balance:** state and unclaimed-property law, any notice required on a take-back, and current cardholder agreements were not looked at.
33. **Returned payments:** the US bank-transfer network's rules on return time frames were not opened.

### Questions the pages leave unanswered

34. **Tokens:** three of the first issue's four points were settled by the coordinator (D-262 to D-265). Whether the last free block of the authorization record is worth more kept is not answered.
35. **Wire edge** (`wire-edge/REPORT.md`): how finely ATICA states time and how it writes cents; which elements are mandatory; which function code a presentment has; which ATICA element holds what remains after a partial reversal; whether an ISO 8583 1240 carries DE 37 at all.
36. **Two areas together:** the disputes text is to settle disputes with clearing in parts and with interest; no page read gives the combined order of a closed day under expiry, interest and disputes.
37. **Kinds of authorization:** a claim under an extension's own number before its record; a cancellation whose first record never arrives; late marks on claims the manual calls in time (`sk-auth-kinds/REPORT.md`, "Not closed").
38. **Entry limits, acquirers, card numbers:** contradicting halves of a request can raise a virtual card's remaining amount; a charge under another merchant's name can carry a wrong amount; 100 one-cent requests by a stranger lock out unproven purchases; no card number resolver has been tried.
39. **Credit balance:** a purchase charged after its hold ended can post over the limit after a payout; left to chargebacks (D-330).
40. **Second rate:** a dispute opened after a payment of the same cycle was placed is left to the disputes area.
41. **Account changes:** "three missing numbers" and "eight places" for limit changes are guesses without a source (D-420, D-418).
42. **Changing version in a running year** is not worked through for 1 to 2, 2 to 3, 3 to 4, 7 to 8 and 15 to 16.

### Possible later areas, set aside

Overtaken: the first issue listed these as set aside, and Julian then asked for all of them to be covered (D-219). Most are now planned versions, a few are not.

| Set aside in the first issue | Now |
|---|---|
| Two hold periods by kind of authorization | version 13, D-291 |
| The extending preauthorization | version 13, D-292 |
| A refund authorization before the refund clears | **not** planned: left out, D-282 |
| Payout of a credit balance | version 14, D-314 |
| A second interest rate and payment allocation | version 16, D-365 |
| Limits by entry method | version 20, D-441 |
| A card transaction counter | **not** planned: dropped, D-447 |
| A separate slot per card number | version 21, card numbers found in front of the engine, D-448 |
| Giving back what a virtual card had spent | version 20, D-445 |
| Acquirers | version 19, D-434 to D-440 |
| A successor manifest | part of the version change work, D-393 |
| A separate answer record | version 17, D-410 |
| A message converter | planned as work of its own, not a rules version (D-221) |
| A live network listener | **never** (D-220) |

### The outside reader's list, now checked

The first issue did not check the "Ask Julian" items of `cold-reader/REPORT.md` (25 December). Item numbers are that report's. "Backlog" numbers are those of `vfinal/BACKLOG-NOTES.md`, whose sweep of 30 December is the "later page" meant here. Items answered since are D-511 to D-516 or are named below.

- Cold reader 1: decide on marking only changed data after a time step (or the block directory) before work on growth, and state the commit's share of run time. Not answered. Placed on the engine list for Julian (`vfinal/OWNERS.md`).
- Cold reader 2: say what the card year proves about several processing stages. Partly: version 5 adds a second writing stage; no wording in the high-level design.
- Cold reader 3: narrow the high-level design's crash-safety claim. Partly: the README half is done, B-072 repaired on the main branch, breaks B-003 and B-088 open.
- Cold reader 5, second half: is a recorded suite run of the merged version a condition for merging to the main branch? Runs were recorded; the condition was not answered in the pages read.
- Cold reader 8 (backlog 86): a seventeenth authorization request in an hour gets no decision (in force: a house rule, the log holds 16; D-048). Not decided whether that is acceptable or whether the design's criterion C4 should read "partial". Only a README line was added. No page gives a recommendation.
- Cold reader 9: claims intended and not met have no open or deferred requirement line. Not answered. Given to a docs lane at the end.
- Cold reader 10 (backlog 88): a rule in the project's working rules on who may edit the oracle (the second program), and a third reading of the rules. Not decided; the README work left it. Later versions add independent models.
- Cold reader 11 (backlog 89): no document says who the adversary is (accident, careless operator or hostile local program). Not answered.
- Cold reader 12 (backlog 90): one request numbered far ahead can end an account's decisions for the run (in force: as the rules define it; the tests only jump by 16 to 31). Not decided. No page gives a recommendation.
- Cold reader 13: answered (D-184, D-205).
- Cold reader 14: wording answered (D-204). A check of the settlement index in release builds: not decided, placed in the hardening package after the last version.
- Cold reader 16: the high-level design says the fast tests attack every claim at reduced scale; they do not. Not answered.
- Cold reader 17 and 18: one requirement line allows two outcomes for a partial last record (WIRE-121), and one says "shall accept" for a range one program partly refuses (WIRE-008). Not answered.
- Cold reader 19 and 20: two permissions that let a checker or program do less; code line numbers, size, people-like reviewer names and process notes in design pages. Not answered. Given to the docs lane at the end.
- README work, question 2: whether all of the long test tier is owed before a result line is recorded, as the proof design says. No ruling seen; not checked further. `readme-truth/PLAN.md` section 6.
