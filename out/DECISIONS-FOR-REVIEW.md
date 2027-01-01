# Card year: register of design decisions, for review

Date: 1 January 2027. **Sixth issue, the last made on the laptop: covers 02:37 on 1 January 2027 to 08:41, pages committed up to commit `a83aac03` and the page written at the cut as it stood, not yet committed.** What was written later is not here.

## What this is

The "card year" is a synthetic year of US credit card accounts, generated from a seed and processed by the project's own software. No real cardholder, issuer or network is involved. Its rules come in numbered rules versions. 1 and 2 are the base; then 3 the late fee and payments out of turn, 4 expiry of a hold, 5 a request limit added in mid-year, 6 stand-in (the card network answers for a late card issuer), 7 reversal and clearing in parts, 8 interest, 9 merchant refunds, 10 how a card was presented ("front of the path"), 11 disputes, 12 tokens and virtual cards, 13 kinds of authorization, 14 paying out a credit balance and taking a refund back, 15 payments completed, 16 a second interest rate, 17 stand-in completed, 18 accounts opened during the year, 19 acquirers (the merchants' banks), 20 limits by entry method, 21 card numbers, 22 a complete statement and late-fee correction, 23 chargebacks, 24 changes to an account's limits during the year. Numbers past 7 are not fixed until a text is accepted, and older pages give other numbers (disputes as 9 or 10, chargebacks as 19, account changes as 18).

Versions up to 5 are built or being built. Later ones are rules texts, most of them written on 30 December. Many have had one inspection that said "do not merge yet" and a fix round with no outcome recorded. None of them is built and no program has run them joined. An entry that speaks of a later version describes what is planned, not what runs. By 31 December most of those texts had passed a later inspection, and versions 6 to 10, 12, 17, 20 and 21 were joined into one line of text; the fourth issue says which. By the first hours of 1 January every one of those texts had passed, and the line also holds versions 11 and 13 to 16; 18, 19 and 22 to 24 are still to be joined.

This page lists the design calls made so far. It is for the project owner, Julian, to go through with a card-payments specialist. The per-version pages hold the detail. Paths below are relative to the folder `out/` of the notes repository.

**Issues.** The first issue is D-001 to D-218. The second (30 December, later the same day) adds D-219 to D-516. An old entry that a later decision changes carries one added line, "Overtaken by D-nnn"; nothing else in it was altered. Where it says overtaken "from version N", the old entry still describes the versions before N. The third (30 December, evening) adds D-517 to D-784: the choices of the rules texts and what their inspections found. "Outcome pending" means a decision was sent to an author and no page shows the result. The fourth (31 December) adds D-785 to D-879: what was decided from the evening of 30 December, after the third issue, to 31 December, 17:21, with the calls that had stood only in messages. Its own short list, "For the owner first", stands just below the list of words. The fifth (1 January 2027) adds D-880 to D-937: calls 34 to 40, the last rounds of the rules texts, the joining of versions 11 and 13 to 16, and the code of versions 4 and 5, from 17:21 on 31 December to 02:37 on 1 January. Its list now stands first there, above the fourth's. The sixth and last of the laptop adds D-938 to D-971: calls 41 and 42, the code of versions 4 and 5 up to the cut, the move off the laptop, and three things Julian said that morning. Its list stands above the fifth's.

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
  - "coordinator, 31 December, not seen by Julian": the same, made on 31 December.
  - "coordinator, 1 January, not seen by Julian": the same, made after midnight, on 1 January 2027.
  - "inspector's call, not yet seen by Julian": a verdict or a reading an inspector (an AI session that checks another's work without having seen it before) gave and that was acted on.
  - "author's fork, not yet seen by Julian" (an author is an AI session that wrote a draft, a text or code and had to pick one reading). With the words "a recommendation; no page read says it was taken", the choice is a draft's proposal and may still change.
- **Cost to reverse**: what would have to change.
- **For a specialist** (fourth issue on): whether a specialist in card payments should see the entry. "Yes, a page asks for one" where a page says so; "yes" where the compiler judged so.
- Amounts in the fourth issue are in dollars where not said otherwise; the pages often state them in cents.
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

## For the owner first (sixth issue)

What was decided or found on the last morning on the laptop. The rulings of call 40, unwritten when the fifth issue was made, are written on the joined line now. Your questions from the fifth and fourth lists still stand unless an entry says otherwise.

1. **D-953**: you said to keep `main` up to date. At 08:41 neither `main` nor `cc/card-year` had received version 4: its gate's last three legs were still running. Check the remote, or the page written at the cut, for whether it was done after. A session on the main PC does not push until you tell it so yourself.
2. **D-939**: two refunds that only together return what was disputed, one then taken back: as the rules stand, 1,000.00 are owed where 500.00 is right. A cure is ruled and not carried out, and with two claims on one purchase some drawn runs stay wrong.
3. **D-940**: a claim won before two refunds, one then taken back: 500.00 against the cardholder or 1,000.00 against the issuer. The cure is ruled to be tried first; if it fails this becomes a named limit.
4. **D-941, D-942**: a returned payment on a disputed account does not always leave no trace: 3.29 against the cardholder in the smallest case of one kind, 0.60 to 1.40 in the other. For the first there is another way out, which changes version 11 against the cardholder; that choice is yours.
5. **D-938, D-944**: the money rulings of calls 41 and 42 are new to you, and call 42 is not carried out: until it is, the joined line charges 20.21 of interest that is not owed in one case, among others.
6. **D-943, D-947**: beside a running offer, a refund taken back a day later gives back 4.00 too little (named, not cured), and a returned payment has no place left to be stored.
7. **D-960, D-957**: on your word to push and merge, version branches were moved before their inspections ended; both passed. Still owed: 27 planted defects of the whole-version inspection never ran, and the third merge into version 5 has no inspector.
8. **D-955**: at version 4 settlement looks at every approval at each step that closes a day: about 28 ms a day against 0.4 ms before, about 10 s over the year. Accepted by ruling L6; say if it is not.
9. **D-956**: your own design pages: proposed text and one further sentence that is no longer quite true wait for you.

## For the owner first (fifth issue)

What a specialist should see of what was decided or found since the fourth issue. The first six are the money rulings of calls 38 to 40 and the one of them that could not be carried out; the rest are ordered by the compiler's judgement. The rulings of call 40 (items 2 in part, 3, 4 and 5) were not yet written into the rules when this issue was made.

1. **D-880**: charges that no hold covers are posted in full, also after the credit has been paid out. Call 38 gives the hole to chargebacks; nothing is designed and no rule is written until you have seen it. In one case 50,000.00 are owed on a limit of 1,000.00; on one account in a year up to 52,224,000.00 where a merchant reverses each hold.
2. **D-897, D-898**: what a dispute can still credit after a refund is now capped, in bytes given for it. Without the cap the day of the verdict decides, and in the worked case the cardholder gets the refund and a credit of 1,000.00 as well. The line written with the cap charges 12.00 too much in one case and is to be corrected.
3. **D-910, D-911**: a payment that comes back on a disputed account is to count as never made, for interest and for the late fee: 0.34 of interest instead of 4.57, and a fee of 20.00 instead of none, as an exception to one fee a cycle.
4. **D-909**: a dispute decided while the purchase stood refunded is judged again when the merchant takes the refund back; as first joined, a cardholder who won a claim of 600.00 owed 600.00, with a late fee and no second claim.
5. **D-914**: what the network may have approved for a silent issuer is kept back from a payout; without that, 200.00 instead of 100.00 are owed on a limit of 100.00.
6. **D-903**: the ruling that the end of a block of stand-in compares the recorded amounts could not be carried out: no free place for the amount was found. Four ways and their prices stand in the approval-kinds design, section 17, question 6; until one is taken, every extension that joins outside its block counts as a break.
7. **D-884, D-886**: after a cut of the limit, holds from before it keep the old limit: 1,000.00 are paid out after a cut to 0 and owed later; and an extended approval can let 500.00 more go out than is right.
8. **D-921**: a returned payment or a dispute on an account with a running offer has no rule at all.
9. **D-922**: interest saved up on a deferred offer stays charged on goods that went back: 59.57 on 600.00.
10. **D-900**: kept as first joined: a late fee stays when the refund comes after the due test, and the minimum after a refund of disputed money stays 150.00 where 50.00 would be kinder.

## For the owner first (fourth issue)

What a specialist should see before any code is built on it, most costly first. The order is the compiler's judgement: the largest sum a page states, then loss of service, then what a stranger can learn. (Since this list was made, D-838 and D-845 have changed: see their entries and the fifth issue's list above.)

1. **D-838**: a charge that comes after its hold has ended is posted in full after the credit has been paid out, and each of the two texts leaves it to the other. One payout turns 0 owed into 50,000.00 owed; over a year on one account the pages give up to 52,224,000.00 where a merchant reverses each hold.
2. **D-845**: a payment that comes back after 60 days is refused, and the loss has no bound: in the inspector's case an account with a limit of 500.00 leaves the issuer 999,999.99 short.
3. **D-863**: a late yes uses no daily points: with a slow issuer a thief who only types the number gets up to 25,499.90 in a 31-day cycle, and the same purchase is refused when the issuer is quick. A specialist would likely expect the other reading.
4. **D-862, D-792**: a stranger with the bare card number can still end an account for the rest of the run, chip included, with 16 requests (256 request numbers) or 128 (2,048); sixteen failed tries also silence an honest cardholder's typed purchases.
5. **D-857**: from which day a new account is open. Three readings: the one taken loses 5 of 2,219 first statements (all 5 owed), the one before lost 154 (150 owed). Its three costs: a date a few hours early bills the opening day (16 of 148 added statements), 12 accounts pay more late fees, and "owed" says a little too much for 3 of 145.
6. **D-815**: the surplus rule: in one case the cardholder gets back 600.00 where the other reading gives 400.00; where the refund answered the same fault as the claim, the cardholder keeps both.
7. **D-525**: ruling A at the joining of version 7: a first part that overtakes the network's report ends the approval, and the account can end 180.00 above its limit. The joined models now give the figures.
8. **D-760, D-761, D-877**: interest and an earlier late fee stay on a purchase that is contested and credited, also after a denied or withdrawn claim (132.07 against 0 in one case). The inspector finds this hard to defend to a customer.
9. **D-825**: the late reversal stays narrow: under a used-up request number an old reversal can still take from a later purchase, 150.00 held where the merchant was told 250.00.
10. **D-848**: deferred interest: an offer purchase posted in the last two cycles can cost the whole accrued interest, 62.66 against 0 by the other permitted method, in an ordinary stream.
11. **D-821, D-866**: what a sender without the key learns by claiming: whether a virtual card or a token is good (version 12), and at version 21 also whether a wallet token was ever issued.

## Look at these first

At most twelve, chosen by what a wrong call would cost a cardholder or a rule of the regulation. Covers pages up to 19:45 on 30 December (third issue; D-688 has since changed, and the statement rule of D-739 has since been written). The longer lists by kind are at the end of this page.

1. **D-461**: a late fee can now be waived or corrected, which reverses your own earlier ruling (D-006, D-017) and waits for your yes or no.
2. **D-549**: a stranger can still silence or lock out a real cardholder with typed or swiped requests, and nothing limits how often the card proof can be guessed.
3. **D-632**: a cardholder who paid a statement in full and on time can still be charged interest on it, which one paragraph of Regulation Z may forbid.
4. **D-634**: a cardholder who keeps paying the old minimum after a returned payment is charged one more late fee.
5. **D-644**: deferred interest placed in the next minimum payment can make a customer who never missed a payment late, with a fee.
6. **D-651**: an ordinary purchase that posts late can cost the cardholder the whole accrued interest of an offer.
7. **D-553**: how a returned purchase changes what a statement asks for decides late fees, and it rests on help pages of one company.
8. **D-688**: a new account can lose a statement that Regulation Z asks for after one missed time signal.
9. **D-739**: it decides whether the issuer keeps interest that its own late crediting caused; the exact rule is taken but not yet written.
10. **D-616**: money that arrives within the seven business days of a refund request is not paid out until the cardholder asks again.
11. **D-571**: a past-due mark can stay beside a balance of zero, which the inspector reads as forbidden to report under 12 CFR 1026.13(d)(2).
12. **D-592**: a lost card cannot be blocked, so a stranger who types its number is approved and the cardholder is charged.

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
- **Overtaken by D-568**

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
- **Overtaken by D-576**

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
- **Overtaken by D-517**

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
- **Overtaken by D-549**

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
- **Overtaken by D-550**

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
- **Overtaken by D-549**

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
- **Overtaken by D-549** (only as to who refuses)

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
- **Overtaken by D-591**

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
- **Overtaken by D-574**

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
- **Overtaken by D-557**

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
- **Overtaken by D-608** (only as to: only estimates can be extended)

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
- **Overtaken by D-628**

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
- **Overtaken by D-630**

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
- **Overtaken by D-630**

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
- **Overtaken by D-630**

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
- **Overtaken by D-630**

#### D-356
- **Decision:** A return that arrives more than 60 days after the payment is refused (payments completed question 18).
- **Chosen:** Refuse. The 60 days are a run parameter (a setting of a run).
- **Rejected:** Accept a return at any age.
- **Rests on:** a house number. The bank-network rules on return time frames (Nacha) were not opened. The review notes that 12 CFR 1005.6 and 1005.11 name 60 days.
- **Departs from the source?** not stated in the page.
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `sk-payments/REPORT.md`, "Revision", question 18 and "Not closed"
- **Overtaken by D-638**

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
- **Overtaken by D-633**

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
- **Overtaken by D-630**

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
- **Overtaken by D-680** (only as to the landing order)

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
- **Overtaken by D-884** (only as to how it is worked out and what is stored)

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
- **Overtaken by D-699**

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
- **Overtaken by D-739**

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
- **Overtaken by D-739**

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

### Third issue: numbering, joining and code lanes

#### D-517
- **Decision:** The last rules version numbers are: 18 accounts opened during the year, 19 acquirers (the merchants' banks), 20 entry limits, 21 card numbers, 22 statement completeness, 23 chargebacks, 24 account changes (credit limit and request limit).
- **Chosen:** Account changes goes last, so that no number already given to a text moves.
- **Rejected:** The order of D-221, with one version for accounts that open and change at number 18.
- **Rests on:** house rule with no source (project numbering).
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `vfinal/ALLOCATION.md` "The last version number"
- **Note:** The group heading in this register that says "version 18 and its neighbor" covers versions 18 and 24.

#### D-518
- **Decision:** Names and numbers shared between the texts are settled (engineering and numbering only).
- **Chosen:** House rules: statement completeness takes HR-W, acquirers HR-Q with checks VQ, the change of version in a running year HR-X; payments completed keeps HR-Y. The three version placeholders become 15, 16 and 22. Accounts opened during the year alone takes the four ledger bytes for the opening day; account changes takes none. Card numbers gets an error name for a missing or torn side file.
- **Rejected:** The series the coordinator first gave (VB and HR-M for statements, VP for acquirers), which were already in use.
- **Rests on:** a search over every text branch (engineering).
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** A rename in one text's fix round, before its merge.
- **Detail in:** `vfinal/ALLOCATION.md` sections from 16:45 on; `vfinal/join/MERGE-ORDER.md` "Decided by the coordinator", point 4
- **Note:** The page records two mistakes of the coordinator in giving names.

#### D-519
- **Decision:** The eighteen finished texts are joined into one line in a set order: first 6, the year change, 7, 8, 9 and 10; then two groups side by side; then one last join.
- **Chosen:** Group one is 12, 17, 20, 21; group two is 11, 13, 14, 15, 16, 18, 19, 22, 23, 24. A fresh reader who has both groups' rulings pages reads the last join. Step 7 is done first and timed. A missing line of version 7 is repaired on its own branch and reaches the others through the line.
- **Rejected:** One line of 18 merges. Two groups from the year change on.
- **Rests on:** a trial run of the merges in a scratch copy (engineering). No conflict was settled for meaning.
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page. The page's judgement: the whole join is 60 to 120 agent-hours.
- **Detail in:** `vfinal/join/MERGE-ORDER.md`
- **Note:** The price stated: everything between the two groups (a refund of a virtual card, a dispute after a stand-in approval) is judged in the last join alone. 72 old requirement lines are ended by two or more texts, and git shows no conflict where two new lines ask for two things. No program has run the joined rules.

#### D-520
- **Decision:** The whole join does not fit the 24 hours Julian asked about, so the aim is cut to: every text written, inspected and through its fix round, and the line joined through version 10.
- **Chosen:** The rest of the join is listed for the handoff.
- **Rejected:** Join all versions in the sprint.
- **Rests on:** the estimate of the joining page (judgement from counted conflicts; nobody has done a step by hand).
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `vfinal/join/MERGE-ORDER.md` "Decided by the coordinator", point 6
- **Note:** Versions 11 to 24 would then exist as separate texts that are not one rule book.

#### D-521
- **Decision:** Fix rounds for the texts of versions 9, 16, 17, 18 and 22 were started before the inspectors' Rust runs had finished (engineering only).
- **Chosen:** Start from the pages as they stood at 19:05 to 19:15; anything a later run shows goes to the author as a second item.
- **Rejected:** Wait for the queued machine runs.
- **Rests on:** house rule with no source (work order).
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** A second fix item.
- **Detail in:** `vfinal/join/MERGE-ORDER.md` "Decided by the coordinator", point 5

#### D-522
- **Decision:** How the proof work for version 4 (expiry of a hold) is divided, with nine points taken as recommended (engineering only).
- **Chosen:** Bring in the last commits of version 3 first; one rule for marking lines about tables; two proof lines are repaired in text with no code change; the release test of the missed-clearing rule counts as its guard; the inspector's proposed sentence on which version counts for a line is declined; the lane writes its own command-line tests; a break becomes B-107; a digest of the expiry run is pinned. Point 7 changed: the closing lane of version 3 finishes the 23 lines it had started, for version 3.
- **Rejected:** Each point's other reading, for example closing about 20 lines by the preamble sentence without new evidence.
- **Rests on:** house rule with no source (engineering).
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v4/L4.md` section 6 and "Decided by the coordinator"

#### D-523
- **Decision:** When the checker does not yet follow a run's rules version, it evaluates no invariant, names each as skipped and exits with code 2, not 0 (engineering only).
- **Chosen:** Exit 2 (or 1 when another check fails). Ten requirement lines that do not hold at version 4 are reopened.
- **Rejected:** Keep "exit 0 also with skipped invariants" for such a run.
- **Rests on:** the project's own requirement lines.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v4/v3-merge/FOR-INSPECTOR.md` "Fix round"

#### D-524
- **Decision:** Choices of the joining step of version 5 (the command line for a change of rules in mid-year; engineering only).
- **Chosen:** A first part is recorded by a line in the run's epoch file; an unchecked change prints the usual summary and is not held to the manifest's expected numbers; in a kill run that flag is accepted and not passed on; an unknown version with four partitions exits 65 and no longer 64; the kill schedule at version 5 was done here.
- **Rejected:** Print the applied version instead of the manifest's. Leave the kill work to the proof lanes.
- **Rests on:** house rule with no source (engineering).
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v5/join/FOR-INSPECTOR.md` "Decisions, for DECISIONS-FOR-REVIEW.md"
- **Note:** Stated weakness: the engine part of the code was written before its tests, against the order of the workflow.

#### D-525
- **Decision:** When a part of a purchase, or a reversal of it, reaches the issuer before the card network's report (the advice) of a stand-in approval, the part ends the approval and the reversal waits in the slot.
- **Chosen:** A for both. A first part that overtakes the advice is posted, ends the approval and is marked `NO_APPROVAL`; a reversal that overtakes it waits for the advice. Each gets a requirement line and an example in the joined line, and B is recorded as the other reading with a question for a specialist.
- **Rejected:** For the part: B, the first part counts as the news and the rest stays held (180.00 in the case); C, the part waits for the advice. For the reversal: ending the approval at once.
- **Rests on:** the two texts as they stand (house rule with no source). The amounts are worked by hand; no program has run them.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** going from A to B later touches one rule, two examples, the models and the invariants that speak of `response` 6.
- **Detail in:** `vfinal/join/steps/7-RULING-NEEDED.md`
- **Note:** Case: limit 500.00, stand-in approval of 300.00, part of 120.00 before the advice, then a request for 380.00: approved, and the account ends 180.00 above the limit. It needs a silent issuer, a purchase in parts and a part that overtakes the advice. In the reversal case the network's count for the day is not given back. Question for a specialist: does an issuer that posts a first partial clearing with no authorization on file, and then receives the advice, place a hold for the rest?

#### D-526
- **Decision:** The texts for credit balances, acquirers and chargebacks are written on top of the refunds and disputes texts before those were inspected.
- **Chosen:** Write now; credit balances and acquirers on the version 9 text, chargebacks on the version 11 text; other versions reach them by later merges.
- **Rejected:** Wait until the base texts are accepted.
- **Rests on:** House rule with no source.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `credit-balance/RULINGS-CREDIT-BALANCE.md`, `acquirers/RULINGS-ACQUIRERS.md` and `chargebacks/RULINGS-CHARGEBACKS.md`, "Working", first bullet
- **Note:** Both base texts were then not merged as inspected. The chargebacks base takes money claimed again off twice.

### Third issue: clearing in parts, interest and stand-in texts (versions 6 to 8)

#### D-527
- **Decision:** The text of rules version 6 (stand-in: the network answers for a late issuer) was first refused, was repaired, and was then accepted for code and later texts.
- **Chosen:** First look DO NOT MERGE (2 blocking findings, 17 others). Second look MERGE (all 19 closed, 2 small new ones, since fixed). No rule changed.
- **Rejected:** Merging the first text as it was.
- **Rests on:** the inspection: the inspector's own model, and 1,134 Rust tests passed with 4 ignored (engineering).
- **Departs from the source?** not stated in the page.
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v6/text-inspect/INSPECT.md`; `v6/text/FOR-INSPECTOR.md` "Fix round" and "After the second look"
- **Note:** The two blocking faults were old lines: one made the test data copy the issuer's answer time onto clearings, which the rules reject; one made the checker report a fault for the lawful "no approval" flag (a clearing that arrives before the advice, the report of what the network approved). Stated weaknesses: some repairs are guarded by reading alone; no Rust of version 6 exists; both of the author's models come from one author.

#### D-528
- **Decision:** The version 6 text grades the two network rules on stand-in as read in full text, not as a summary.
- **Chosen:** Grade rules 2.2.2 and 2.3 and the definition of the service as text; everything else on the network rules stays a summary. No value rests on the manual.
- **Rejected:** "Read in summary", the coordinator's working instruction, given before the text was at hand.
- **Rests on:** Mastercard Transaction Processing Rules, 9 June 2026, read as text by the coordinator, the author and the inspector.
- **Departs from the source?** no. It departs from the rulings page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v6/text/FOR-INSPECTOR.md` "What reading the card-network manual changed"; `v6/text-inspect/INSPECT.md` "The card-network manual"; `v6/RULINGS-V6.md`
- **Note:** The inspector says the grade is honest. The author's notes record the coordinator saying that the manual is readable as text.

#### D-529
- **Decision:** The text of rules version 7 (reversal, and one purchase cleared in parts) is not to be merged until a lost rule is restored: when the hold period starts at the confirming step.
- **Chosen:** DO NOT MERGE, with 1 blocking and 8 non-blocking findings. The missing line is added on version 7's branch only, and texts built on it get it through the merge.
- **Rejected:** Merging without the line, or repairing it separately in each text built on version 7.
- **Rests on:** the inspection (engineering). The rules themselves agree across three models.
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page. The inspector says no second inspection of the rules is needed once the line is there.
- **Detail in:** `v7/text-inspect/INSPECT.md` finding 1; `vfinal/join/MERGE-ORDER.md` "Decided by the coordinator" item 3
- **Note:** Outcome pending. The hold period counts from that moment (D-030), so expiry depends on it. Other findings are wording and test gaps, among them: an old line would count two parts posted by one step as two purchases; no example has a part or reversal dated outside the run; the design omits some reversal cases of the manual, including a reversal for a request sent in error (in force 1 July 2026).
- **Overtaken by D-809**

#### D-530
- **Decision:** The text of rules version 8 (interest) passed inspection, on condition that version 7's missing line is restored first.
- **Chosen:** MERGE, with no blocking finding and 11 non-blocking ones. A fix round was sent.
- **Rejected:** DO NOT MERGE.
- **Rests on:** the inspection: the inspector's own model, exact-fraction checks of 10,840 statements, and 1,134 Rust tests passed with 4 ignored (engineering).
- **Departs from the source?** not stated in the page.
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v8/text-inspect/INSPECT.md`; `vfinal/join/MERGE-ORDER.md`
- **Note:** Outcome pending. Also found: what the text says a later "returned payments" version needs from interest is too thin (finding 2); one Regulation Z comment on treating balances as one is cited without its condition, which matters for a second rate (finding 4); no script holds a requirement line to a model.

#### D-531
- **Decision:** The design calls the interest method "average daily balance", although the rules never form an average; the inspector wants the regulation's "daily balance" method named, or a reason given.
- **Chosen:** As the text stands: "average daily balance (including new purchases)".
- **Rejected:** Name it "daily balance" (12 CFR 1026.60(g)(4)), which describes what the rules do.
- **Rests on:** 12 CFR 1026.60(g)(1)(i) and (g)(4), read as text.
- **Departs from the source?** The name in use is defined by dividing by the days of the cycle, which the rules do not do. Both give the same interest.
- **Who decided:** author's fork, not yet seen by Julian (the change is a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page. No amount changes, and version 8 prints no name.
- **Detail in:** `v8/text-inspect/INSPECT.md` finding 3
- **Note:** Outcome pending: a fix round was sent. D-116 records the average name as the choice for the statement.
- **Overtaken by D-810**

#### D-532
- **Decision:** With a minimum payment of 1% plus interest, a debt paid at the minimum still rises once, in the first cycle that is charged.
- **Chosen:** Keep the minimum rule (D-106). The inspector asks only that the decision page say the debt falls once its statements carry the interest.
- **Rejected:** not stated in the page.
- **Rests on:** house rule; shown with the inspector's model.
- **Departs from the source?** not stated in the page.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026 (the rule; this consequence is not in that entry)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v8/text-inspect/INSPECT.md` finding 9
- **Note:** The decision page says an account that pays every minimum "owes less each month", which is false for the first charged cycle. Outcome pending for that sentence. Case: 2,000 dollars at 24%, every minimum paid on the 20th: the statements are 2,000.00, 2,015.25, 1,992.84 and 1,975.05 dollars.

#### D-533
- **Decision:** A billing cycle that began charged is charged to its end after payment in full; the inspector agrees and names a third way that the author did not.
- **Chosen:** Interest on old balance and new purchases to the end of the cycle ("trailing interest").
- **Rejected:** Let the grace period (interest-free time) cover new purchases from the day of payment. Or charge no trailing interest at all.
- **Rests on:** 12 CFR 1026.54(a) and comment 54(a)(1)-2.ii.A, read as text: the regulation's own example does this.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** A second running sum of eight bytes, which the account record lacks. The inspector calls this the dearest fork to reverse.
- **Detail in:** `v8/text-inspect/INSPECT.md` fork 2
- **Note:** Adds to D-241. Case: 1,000 dollars at 20%, minimum paid, 400 dollars bought on 25 February, second statement paid in full on 3 February: next interest is 1.85 dollars as written, 0.54 under the first other way, 0 under the second. The inspector says a specialist will object only if the cardholder is not told, and the statement does tell.

#### D-534
- **Decision:** Keeping the grace period (interest-free time) needs the whole new balance paid, which is stricter than the regulation's own worked example, and one cent short loses it.
- **Chosen:** Whole balance, fee and interest included.
- **Rejected:** Require the purchase balance only, as in the example of comment 54(a)(1)-1.
- **Rests on:** 12 CFR 1026.54, comment 54(a)(1)-1, read as text: the conditions are left to the issuer.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** A second amount on the statement record, which is full (from D-242).
- **Detail in:** `v8/text-inspect/INSPECT.md` fork 3 and finding 10
- **Note:** Adds to D-242. Case: 991.56 dollars due, of which 16.56 is interest; paying 975.00 costs interest on a later 400-dollar purchase that paying in full would not. A specialist may ask whether anybody loses grace for a few cents; by design, yes. No worked example shows an unpaid late fee costing grace; one is proposed. Outcome pending for that example.

#### D-535
- **Decision:** The inspector opened the credit-balance refund section of Regulation Z, which the interest author had not opened, and confirmed what the design says of it.
- **Chosen:** The statement stands: a credit balance is refunded on written request within seven business days, and a good-faith effort is made after six months.
- **Rejected:** not stated in the page.
- **Rests on:** 12 CFR 1026.11(a), read as text by the inspector.
- **Departs from the source?** no. No interest value rests on it.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v8/text-inspect/INSPECT.md` finding 5 and "Statements about sources"
- **Note:** Section 1026.9 is still not opened; whoever takes up a variable rate must read it first.

#### D-536
- **Decision:** When accounts can be opened during the year, a new account counts as open for interest from its opening day, not on every day closed by the step that opened it.
- **Chosen:** An account is open on a closed day when that day is the opening day or later.
- **Rejected:** The interest text as it stands: an account opened in a window whose step closes several days is open on all of them.
- **Rests on:** house rule with no source (the account openings text).
- **Departs from the source?** not stated in the page.
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v8/FOR-FIX-ROUND.md`; `openings/text-inspect/INSPECT.md` finding 6; `openings/text/FOR-INSPECTOR.md`
- **Note:** Outcome pending. Case: example E49's sum of daily balances drops from 3,000 to 1,000 cent-days, since only 5 January counts. A requirement line states the old rule too and must change.

#### D-537
- **Decision:** Interest after "paid in full but the statement before was not" and interest after a returned payment are one question, and a changed answer changes both.
- **Chosen:** The interest text is to say so: one fork, not two.
- **Rejected:** Two separate forks that could be answered differently.
- **Rests on:** 12 CFR 1026.5(b)(2)(ii)(B)(1)(ii) and 1026.54(a)(1)(ii) and (b)(2), named by the page as the words that bear on it.
- **Departs from the source?** not stated in the page.
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v8/FOR-FIX-ROUND.md` item 1; `payments/RULINGS-PAYMENTS.md`
- **Note:** Outcome pending.

#### D-538
- **Decision:** Repairs the interest text owes to later versions (engineering only).
- **Chosen:** End about two dozen lines below the payments version; keep the day's balance even below zero from that version on; have the recount skip a returned payment; remove a contradiction between two world lines about version 8.
- **Rejected:** Leave the lines as they are.
- **Rests on:** needs raised by the payments and second-rate authors (engineering).
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `v8/FOR-FIX-ROUND.md`; `rate/text-inspect/INSPECT.md` finding 6
- **Note:** Outcome pending.

### Third issue: front of the path text and its fix round (version 10)

#### D-539
- **Decision:** The text of rules version 10 (how a card was presented: chip, stripe or typed number) passed inspection and may be merged once version 6 is brought in and the clashing numbers are changed.
- **Chosen:** MERGE, with no blocking finding and 15 non-blocking ones. A fix round was sent.
- **Rejected:** DO NOT MERGE.
- **Rests on:** the inspection: the inspector's own model, the author's commands run again, and 1,134 Rust tests passed with 4 ignored (engineering).
- **Departs from the source?** Two sentences about the card network's rules are wrong as written (findings 2 and 3); they are to be reworded.
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `fop/text-inspect/INSPECT.md`; `fop/text/FOR-INSPECTOR.md`; `vfinal/join/MERGE-ORDER.md`
- **Note:** Outcome pending. Stated weaknesses: no program holds a requirement line to the models (33 of 33 wrong sentences passed); the cost of the keyed check is not measured; one printed key serves all cards. For swipe, typed, on file and unconfirmed checkout the key does not cover the entry method, so a forger chooses which entry limit he is counted under (finding 11).

#### D-540
- **Decision:** A request whose card proof fails (the keyed check, a house-made value the software recomputes) is to move no request number and to use none of the account's request limit (cap on requests per period).
- **Chosen:** Make that change, if the processing steps (operators) as they are can do it.
- **Rejected:** The text as inspected: every refused request counts toward the limit and moves the next expected request number. The inspector would keep that rule and only say in the text that a forger can lock the cardholder out.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** For the limit, the author states: one more byte read by the limit step, two requirement lines and example F19. For the request number: not stated in the page.
- **Detail in:** `fop/text-inspect/INSPECT.md` finding 1 and fork 1; `fop/text/FOR-INSPECTOR.md` fork 2
- **Note:** The fix round then carried out the change in another form: see D-549. Case: limit of 2, two forged requests, then the cardholder: declined at the limit as inspected, approved under the call. Case: one forged request with the last request number of the run makes all the cardholder's lower numbers ignored after the next settlement (the periodic batch run). Weaknesses the inspector states: two typed requests above the credit still use up the limit; with no count of failures the number of guesses needs a second bound. The call's words do not name a third lock-out: sixteen refused requests fill the decision log, and the cardholder's next request gets no answer.

#### D-541
- **Decision:** A forger whose chip request is refused can swipe the same card for the same amount and be approved.
- **Chosen:** A swiped or typed card is believed and approved on credit alone.
- **Rejected:** Decline every swipe, which the network's manual orders for some other regions.
- **Rests on:** ruling F3 of 28 December; Mastercard Transaction Processing Rules 2.2, read as text. In the United States an issuer may approve such a swipe.
- **Departs from the source?** no for the United States.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026 (ruling F3; the worked case is from the author's text)
- **Cost to reverse:** One row of a table in the design.
- **Detail in:** `fop/text/FOR-INSPECTOR.md` fork 3; `fop/text-inspect/INSPECT.md` fork 3 and finding 2
- **Note:** Case: chip for 50 dollars refused, swipe for 50 dollars approved; an online checkout with no authentication result gets 900 dollars on credit alone. The inspector says a specialist will object that an issuer would score such a request and that liability moves with the entry method; both are left to later areas. Finding 2: in Asia/Pacific the manual makes the issuer decline some of these swipes, which the design did not say.

#### D-542
- **Decision:** A request that says nothing about how the card was presented is malformed at version 10, so older data streams cannot run at 10 and no running year can change into it.
- **Chosen:** Malformed.
- **Rejected:** Read it as "claimed" (no proof), which would allow a change in mid-year and would let a program forget the field unnoticed.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** Costly once data streams exist: one requirement line, a test set-up and the data generator change.
- **Detail in:** `fop/text/FOR-INSPECTOR.md` fork 4; `fop/text-inspect/INSPECT.md` "View on the forks"
- **Note:** Adds to D-258. The inspector says this is the smaller choice that costs most later. Case: one purchase of 50 dollars, cleared: versions 5 and 6 approve it; version 10, given the same old records, gives no answer, posts the same 50 dollars and flags it "no approval".

#### D-543
- **Decision:** One refusal code stands for a failed card proof, whether the issuer or the network refuses and whatever the reason.
- **Chosen:** Code 8 for all. The answer time shows who answered.
- **Rejected:** A second code, which would cost one of the six response codes left.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** One more response code.
- **Detail in:** `fop/text/FOR-INSPECTOR.md` fork 6; `fop/text-inspect/INSPECT.md` fork 2
- **Note:** Adds to D-255. The inspector says a specialist may object that a network would answer with a different code from the issuer's.
- **Overtaken by D-550**

#### D-544
- **Decision:** A request that contradicts itself (a swipe that carries a chip value) is declined with the refusal code, not rejected without an answer.
- **Chosen:** Answer it with code 8, because the shop is waiting.
- **Rejected:** A dead letter (a record the software sets aside with no answer).
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page.
- **Detail in:** `fop/text/FOR-INSPECTOR.md` fork 7
- **Overtaken by D-550**

#### D-545
- **Decision:** The card proof covers the request number, which a real card would not know.
- **Chosen:** Cover it. The outcome is right; the reason is not how a real card works.
- **Rejected:** A transaction counter kept by the card, left to a later version.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page. Two bytes of the message are kept for a counter.
- **Detail in:** `fop/text/FOR-INSPECTOR.md` fork 8
- **Note:** The inspector notes that the later allocation dropped the card counter (D-447), so the record bytes kept for it are only free and held (finding 10).

#### D-546
- **Decision:** The keyed card proof covers more than the decision draft did: also the authentication result, the second card number and two kept bytes.
- **Chosen:** Put them under the key. The authentication result is there so that a checkout "without a result" cannot be turned into a confirmed one.
- **Rejected:** The draft's message: label, entry method, account, approval, amount and merchant.
- **Rests on:** house rule with no source. The second card number was asked for by the ruling of 28 December (D-161).
- **Departs from the source?** not stated in the page. It departs from the decision draft.
- **Who decided:** author's fork, not yet seen by Julian (the second card number: Julian accepted it on 28 December)
- **Cost to reverse:** not stated in the page.
- **Detail in:** `fop/text/FOR-INSPECTOR.md` "Changed against the source, and why"
- **Note:** Merchant category, issuer and time stay outside the key. The inspector showed that a changed category is approved and stored.

#### D-547
- **Decision:** The eight-byte card proof is shorter than the standard for keyed hashes recommends; the inspector reads the recommendation as sixteen bytes, not ten.
- **Chosen:** Eight bytes.
- **Rejected:** Sixteen bytes, or at least the standard's floor of ten.
- **Rests on:** RFC 2104 section 5, read as text: at least half the hash output, and never fewer than 80 bits.
- **Departs from the source?** yes: shorter than both figures. The design says it falls short.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** A longer value needs record bytes that are kept for tokens.
- **Detail in:** `fop/text-inspect/INSPECT.md` "The cryptogram" and "Outside sources"
- **Note:** The author's page says "ten bytes or more". The inspector's later reading is taken here.

#### D-548
- **Decision:** Test-data and test-run choices for version 10 (engineering only).
- **Chosen:** Five requests in a thousand are forged by default, one in seven in the special test set, and 25 more test cells run before each merge.
- **Rejected:** No forged requests by default, so that a stream could be made without one by oversight. Running the 25 cells only at release.
- **Rests on:** house rule with no source (test design).
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** If the merge gate is too slow, the 25 cells move to release first.
- **Detail in:** `fop/text/FOR-INSPECTOR.md` forks 9 and 10

#### D-549
- **Decision:** A request whose card proof fails (a keyed check value the software recomputes) is now rejected at intake as a dead letter (a rejected record, with no answer), before anything counts it.
- **Chosen:** The first processing step (`card.edge`) rejects the leg, whatever the answer time, issuer or account, with reason 11, the one for malformed records.
- **Rejected:** The first text (answer with code 8 and count it); dropping the record without trace; passing it on with a mark that later steps ignore.
- **Rests on:** house rule with no source. The inspector showed that sixteen wrong values silence an account until the next settlement step (the periodic batch run).
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 30 December, not seen by Julian (the call was sent to the author; the form is the author's fix round)
- **Cost to reverse:** not stated in the page
- **Detail in:** `fop/text/NOTES.md` "Decided, with the reason" and "Later decisions"; `fop/text/parts/engine11.md` 11.1; `fop/text/parts/proof17.md`
- **Note:** Outcome of the call in D-540, which was pending. Given up: the stored table does not show the try, nothing bounds guessing, and reason 11 is shared with malformed legs. Refused requests are counted nowhere, and a well-formed test stream now has two dead letters for each. Still open: a typed or swiped request above the credit does the same three lock-outs (examples F20, F34, F35). A missing proof result is now stored as a value that a check reports, where D-254 said it reads as refused. No inspection of the fix round was read.

#### D-550
- **Decision:** A shop gets no answer to a request whose card proof fails or whose entry details contradict each other, and response code 8 is no longer used.
- **Chosen:** No answer; code 8 is free.
- **Rejected:** Decline with code 8, because the shop is waiting.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 30 December, not seen by Julian (a fix-round page)
- **Cost to reverse:** not stated in the page
- **Detail in:** `fop/text/parts/engine11.md` 11.4; `fop/text/parts/world15.md` (the altered streams); `fop/text/parts/proof17.md` claim F1
- **Note:** Follows D-543 and D-544, which describe the text before the fix round. Case: a swipe that carries a chip value was declined with code 8 and is now a rejected record.

### Third issue: merchant refunds text (version 9)

#### D-551
- **Decision:** The rules text for merchant refunds (money a shop gives back) is not merged as inspected: 3 blocking and 8 other findings, with the refund rules themselves found sound.
- **Chosen:** Do not merge; fix three places in the engine and world requirement files that still say no rules version above 7 exists. A fix round was sent.
- **Rejected:** Merge as it stands.
- **Rests on:** An independent inspection with its own model (read as text).
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian (fix round sent)
- **Cost to reverse:** not stated in the page. The page says each of the three fixes is a few words and the rules need no second inspection.
- **Detail in:** `v9/text-inspect/INSPECT.md` "Verdict" and findings 1 to 11
- **Note:** Outcome pending. The report is interim: one check is still marked RUNNING and the Rust run was waiting. It also notes a fault of the version 7 base (no line says when an approval's term starts) that must be closed there.
- **Overtaken by D-811**

#### D-552
- **Decision:** A refund for an order charged partly before and partly after the statement date gives back the oldest charge first; the inspector agrees and adds a case where this is odd.
- **Chosen:** Oldest charge first, as in the rules text.
- **Rejected:** Newest charge first (the decision draft).
- **Rests on:** House rule. Checked by the author's two models and the inspector's own model.
- **Departs from the source?** no source to depart from
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian (the credit-balance rulings page takes it)
- **Cost to reverse:** One formula and no stored byte, but every recorded late fee around such a refund changes.
- **Detail in:** `v9/text-inspect/INSPECT.md` "The hard places" and fork 1
- **Note:** Case: a first parcel paid for long ago and a second one returned: the refund comes off a statement that had nothing to do with the order, by 12,000 cents. Returning the second parcel passes over a due day with 12,000 owed, but only once.

#### D-553
- **Decision:** A refund is not a payment but lowers what the statement asks for; the author now puts this first for a specialist, and the inspector thinks usual practice may differ.
- **Chosen:** A refund of something on the statement comes off it and the minimum is due up to what is left; a refund of something bought since does not help.
- **Rejected:** A refund never changes the minimum (charges a 25.00 late fee to an account that owes nothing). A refund counts as a payment (buying and returning could replace every payment).
- **Rests on:** Help pages of one company and no card agreement; the "up to what is left" half is the project's own reading.
- **Departs from the source?** no source to depart from
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** Cheap in bytes and dear in results.
- **Detail in:** `v9/text/FOR-INSPECTOR.md` fork 3; `v9/text-inspect/INSPECT.md` fork 3 and "The hard places"
- **Note:** Inspector: the usual practice may well be that a refund changes nothing, bounded by what the account owes; the text never charges more than that. Case: statement 600.00, 580.00 returned: the text asks 20.00 and a miss costs 20.00, not 25.00.

#### D-554
- **Decision:** A late fee charged before the refund arrived stays, and the rules text rates this as cheap to change later.
- **Chosen:** The fee stays.
- **Rejected:** Give it back when the refund shows that nothing was left, which needs a second look at a closed test and a credit of its own.
- **Rests on:** Follows from the closed due-day test.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** "Can be added later as a version"; the inspector calls it the cheaper choice to reverse. D-148 had rated it expensive.
- **Detail in:** `v9/text/FOR-INSPECTOR.md` fork 4; `v9/text-inspect/INSPECT.md` fork 4
- **Note:** Case: a merchant that waits one day too long costs the cardholder 25.00.

#### D-555
- **Decision:** How much of a refund is "new" (bought since the last statement) is fixed and stored when the refund is credited, not worked out again at the due-day test.
- **Chosen:** Store the split (`new_part`). A refund credited before its purchase has posted counts against the last statement for good.
- **Rejected:** Compute it at the test, where a later posting of the same approval would change the split.
- **Rests on:** House rule; worked cases.
- **Departs from the source?** no source to depart from
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v9/text/FOR-INSPECTOR.md` "Changed against the source"; `v9/text/NOTES.md` cases H21, H22
- **Note:** Case: statement 8,000 cents, a refund of 10,000 arrives a day before its purchase clears: the statement asks for nothing although 8,000 are owed.

#### D-556
- **Decision:** Within one settlement step, refunds are credited before closed days are judged, so a refund taken in by the step that tests the due day counts.
- **Chosen:** Order: approvals, payments, refunds in ascending number, then closed days. Behind missing TICKs (time-signal records) a late refund counts, as a payment does.
- **Rejected:** Credit refunds after the closed days.
- **Rests on:** House rule.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v9/text/FOR-INSPECTOR.md` "Claims to check" 3; `v9/text/NOTES.md` cases H6, H7, H19; `v9/text-inspect/INSPECT.md` "Order in one step"
- **Note:** Case: no TICK from 24 January 12:00 to 26 January 06:00, refund on 26 January: it counts and no fee is charged. With TICKs running, a refund at 00:30 on 25 January is too late and the fee of 2,500 cents stands.

#### D-557
- **Decision:** The data generator's refund rates are invented: 30 of 1,000 purchases refunded, 100 of 1,000 refunds naming no purchase, 20 of 1,000 with shipping, up to 30 days.
- **Chosen:** These settings; the small test world uses 850 of 1,000 purchases refunded, because the refunds that decide something are rare.
- **Rejected:** not stated in the page
- **Rests on:** Invented, no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** Changing them is a setting.
- **Detail in:** `v9/text/FOR-INSPECTOR.md` fork 7; `v9/text-inspect/INSPECT.md` fork 2
- **Note:** The inspector calls 100 in 1,000 for refunds with no link probably high. No source was found for how often a link is missing or how many purchases are refunded.

#### D-558
- **Decision:** Joined with interest, a purchase and its refund taken in by one step that closes several days would be subtracted twice from those days; the fix is left to the joining of versions 8 and 9.
- **Chosen:** Not yet changed: the text as it stands states only what interest needs.
- **Rejected:** The inspector's change: take the new parts of refunds first off the sum that the late step already leaves out, and add the case as an example.
- **Rests on:** Inspector's worked case (inferred from the two texts).
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page
- **Detail in:** `v9/text-inspect/INSPECT.md` finding 7
- **Note:** Case: 30,000 cents owed, a purchase of 20,000 and its refund of 20,000 in one step: each closed day counts 10,000 instead of 30,000. None of the ten pair examples has it.

#### D-559
- **Decision:** With interest, a purchase and its refund taken in by one late settlement step (the periodic batch run) are not subtracted twice from the closed days.
- **Chosen:** Each closed day counts the right balance; two worked examples (RI11, RI12) pin it.
- **Rejected:** Subtracting both, which makes the sum of daily balances 60,000 cent-days too small in RI11.
- **Rests on:** hand-worked values; the interest model agreed at the first run.
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian (a fix-round page)
- **Cost to reverse:** not stated in the page
- **Detail in:** `v9/text/NOTES.md` section 6, RI11 and RI12
- **Note:** Outcome of D-558, which left this to the joining of versions 8 and 9. Case: sum of daily balances 2,700,000 cent-days as it should be, 2,640,000 if taken off twice. The notes do not say which requirement lines changed.

#### D-560
- **Decision:** A refund that names no purchase uses up no purchase, and new examples also pin the edges of which refunds are accepted.
- **Chosen:** RF57 to RF61: a later refund that names the purchase still finds all of it; a refund stamped the day before the range is credited in the first cycle; the greatest amount and a refund from another issuer are accepted; a second refund that takes the total above the purchase is marked, the first is not.
- **Rejected:** Counting an unnamed refund against the purchase, which raises the late fee in RF57 from 20.00 to 25.00.
- **Rests on:** hand-worked values; both of the author's models agreed at the first run.
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian (a fix-round page)
- **Cost to reverse:** not stated in the page
- **Detail in:** `v9/text/NOTES.md` section 6; `v9/text-inspect/INSPECT.md` findings 4 and 6
- **Note:** Follows D-551 (inspector's findings 4 and 6). The notes say nothing about the three blocking findings, so their outcome stays pending.

### Third issue: disputes text (version 11)

#### D-561
- **Decision:** The disputes rules text (cardholder complaints to the issuer) is not merged as inspected, and code work should not start from it: 2 blocking and 11 other findings.
- **Chosen:** Do not merge; fix round sent. The second blocking finding is that four older requirement lines contradict the new version, although the author's page said none did.
- **Rejected:** Build from the text as it stands.
- **Rests on:** An independent inspection with its own model; Regulation Z read as text at the eCFR.
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian (fix round sent)
- **Cost to reverse:** not stated in the page
- **Detail in:** `v11/text-inspect/INSPECT.md` "Blocking", B2 and N1 to N11
- **Note:** Outcome pending. The report is interim (some results are still placeholders). Also: 13 wrong programs pass every invariant, and seven planted errors leave all 61 examples right.
- **Overtaken by D-820**

#### D-562
- **Decision:** Money disputed, denied, then disputed again under another reason is taken off twice by the text, and this blocks the merge.
- **Chosen:** Repair it: the second claim is meant to take the earlier dispute's place, not stand beside it (fix round sent).
- **Rejected:** The text as written, which does this only when both claims count for the same statement. Also rejected earlier: holding the money twice.
- **Rests on:** Inspector's case, run on all three models; the author's invariants are silent.
- **Departs from the source?** no source to depart from
- **Who decided:** coordinator, 30 December, not seen by Julian (fix round sent)
- **Cost to reverse:** not stated in the page. The inspector gives a two-part change that keeps all 61 examples.
- **Detail in:** `v11/text-inspect/INSPECT.md` B1 and fork 8; `v11/text/FOR-INSPECTOR.md` fork 8
- **Note:** Outcome pending. Case: 100,000 and 50,000 cents bought, nothing paid; the 100,000 is claimed, denied, claimed again and upheld: the late fee of 2,500 and interest of 3,140 on the undisputed 50,000 come back. Anybody can repeat it. The chargebacks text is written on the faulty base (`vfinal/FOR-FIX-ROUNDS.md`).
- **Overtaken by D-817** (only as to how re-claimed money is taken off once)

#### D-563
- **Decision:** When a statement is judged again after a dispute credit, payments made in the whole cycle count for the interest-free period (grace) as well as for the late fee.
- **Chosen:** Count them for both.
- **Rejected:** Count them for the fee only, so the account would owe interest on the late-paid rest.
- **Rests on:** The ruled reading for the fee (D9) and one payment total per cycle in the table; the regulation is silent.
- **Departs from the source?** no; the inspector says it is more than 13(e)(1) asks.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** Needs four bytes on the statement record, which has none.
- **Detail in:** `v11/text/FOR-INSPECTOR.md` fork 1; `v11/text-inspect/INSPECT.md` fork 1
- **Note:** Case (cents): 100,000 disputed beside 50,000, the 50,000 paid six days late: all 9,040 of interest comes back, the fee of 2,500 stays; strictly 2,800 of interest would be owed. Inspector: keep, but Julian should see the price; the late payer gains from having had a dispute. The statement text must change to judge grace the same way.

#### D-564
- **Decision:** An account that had the interest-free period when it complained pays no interest on the disputed amount, even if it does not pay the rest.
- **Chosen:** No interest on the disputed amount.
- **Rejected:** Charge it when the rest goes unpaid (an account that had no such period goes on paying until a credit).
- **Rests on:** Comments 13(d)(1)-3 and 13(g)(2)-1 to 12 CFR 1026.13, read as text.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** One bit less, and the interest section of the design is written again.
- **Detail in:** `v11/text/FOR-INSPECTOR.md` fork 2; `v11/text-inspect/INSPECT.md` fork 2
- **Note:** Inspector: keep; the cost is real. Case: 100,000 cents claimed on 5 January, denied on 31 March and paid on 24 April costs the cardholder nothing, about 7,805 cents of interest forgone.

#### D-565
- **Decision:** After a denial, the amount is free of interest to the next due day also for a cardholder who then does not pay.
- **Chosen:** Free to the next due day without condition.
- **Rejected:** Charge from the statement cut, as version 8 (interest) would.
- **Rests on:** 12 CFR 1026.13(g)(2), which gives the time without a condition, read as text.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** One requirement line and a few examples.
- **Detail in:** `v11/text/FOR-INSPECTOR.md` fork 3 (example E23)
- **Note:** The inspector agrees. The free time after a denial itself was already decided (D-273).

#### D-566
- **Decision:** A late fee that was held back while a dispute was open is never charged later, even if the statement with that fee would then have been missed.
- **Chosen:** A credit never raises a charge.
- **Rejected:** Charge what each past due test would have found, which needs a memory of those results.
- **Rests on:** House rule; the regulation is silent.
- **Departs from the source?** no source to depart from
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** Needs a memory of what each test would have found.
- **Detail in:** `v11/text/FOR-INSPECTOR.md` fork 4; `v11/text-inspect/INSPECT.md` fork 4
- **Note:** Case (cents): 60,000 disputed beside 1,500, fee 2,500; 1,500 are paid and the claim is upheld: 1,000 of the fee come back and 1,500 stay. Inspector: keep; without the purchase the account would have ended at 4,000, not 1,500.

#### D-567
- **Decision:** Where part of a late fee is not asked for during a dispute, the interest that this part would build up is not asked for either.
- **Chosen:** The held-back fee takes its interest with it, so the minimum asked can be 0.
- **Rejected:** Hold back only the interest the disputed item put in, which left a cardholder owing a minimum of 40 cents and able to be charged for missing it.
- **Rests on:** House rule found by a hand-worked case (inferred).
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v11/text/NOTES.md` section 3, case I7

#### D-568
- **Decision:** A claim or a verdict (the issuer's finding) counts on the day of its own timestamp, not on the last day of the settlement step that takes it in.
- **Chosen:** Its own day, moved into the step, so an answer in time stays in time when TICKs (time-signal records) are missing.
- **Rejected:** The day of the step, which credited amounts that had been denied in time.
- **Rests on:** House rule; backlog item 186.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** One definition in the requirement file and four examples (E37 to E40).
- **Detail in:** `v11/text/FOR-INSPECTOR.md` "Claims to check" 6, "Changed against the source text" and fork 5
- **Note:** A program that backdates a verdict within one step is not found. The inspector says keep, and notes that the day which ends the holding back of a withdrawn dispute after a missing TICK is stated only indirectly.

#### D-569
- **Decision:** Of two equal payments made on one day and neither credited, the second claim is refused as the same error.
- **Chosen:** Refuse the second claim.
- **Rejected:** Give the claim a field that tells the two apart (two bytes are free).
- **Rests on:** A payment that nobody credited has no number.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** One field in the record.
- **Detail in:** `v11/text/FOR-INSPECTOR.md` fork 6; `v11/text-inspect/INSPECT.md` fork 6
- **Note:** The inspector differs: change it when a record is next touched, because the money is missing although the claim is refused.

#### D-570
- **Decision:** A withdrawn claim still counts for the statement that was open when it was made, and gets no further free time.
- **Chosen:** It counts for that statement only.
- **Rejected:** not stated in the page
- **Rests on:** It keeps an honest cardholder from a late fee; 13(g) speaks of a creditor's finding.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v11/text/FOR-INSPECTOR.md` fork 7; `v11/text-inspect/INSPECT.md` fork 7
- **Note:** Inspector: keep; it is one of the ways into the double deduction (B1).

#### D-571
- **Decision:** The past-due mark stays after a dispute credit, and the inspector says it must not reach any report before the statement-completeness version corrects it.
- **Chosen:** Keep the mark, as ruled (D13); the area on complete statements can change it.
- **Rejected:** Clear the mark in the disputes version.
- **Rests on:** Julian's accepted answer D13; 12 CFR 1026.13(d)(2) as the inspector reads it.
- **Departs from the source?** not stated in the page. The inspector says 13(d)(2) forbids reporting such a mark.
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** not stated in the page
- **Detail in:** `v11/text/FOR-INSPECTOR.md` fork 10; `v11/text-inspect/INSPECT.md` fork 10
- **Note:** A mark can stand beside a balance of 0. It matters only once something reports from it.

#### D-572
- **Decision:** The 60 days to claim a billing error are counted, for each part of a purchase, from the day the first statement that shows it was cut and sent, not from its closing day.
- **Chosen:** From the cut day.
- **Rejected:** From the closing day of the cycle.
- **Rests on:** 12 CFR 1026.13(b)(1), read as text at the eCFR (issue of 22 December 2026).
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v11/text/FOR-INSPECTOR.md` "Claims to check" 5 and "What outside sources changed"
- **Note:** The inspector tried the 59th, 60th and 61st day for every cycle day and found no difference from the regulation by calendar dates.

#### D-573
- **Decision:** The issuer must end a dispute by the close of the second complete billing cycle after receiving it, and at the latest after 90 days; silence past that day credits the cardholder.
- **Chosen:** The earlier of the two limits, with the last day itself in time.
- **Rejected:** Two complete cycles with no 90-day cut.
- **Rests on:** 12 CFR 1026.13, read as text at the eCFR.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v11/text/NOTES.md` section 4 "Last day"; `v11/text/FOR-INSPECTOR.md` "What outside sources changed"
- **Note:** Case: a claim received on 2 July 2028 would have until 1 October, which is 91 days, so the last day is 30 September.

#### D-574
- **Decision:** A dispute credit is meant never to leave the account owing more than a year without the purchase would, and six named cases make it owe less.
- **Chosen:** One rule over the cut statements; six inexact cases, all in the cardholder's favour. That the account never owes more was tried on 1,224 paired runs and not proved.
- **Rejected:** An exact replay of the year without the purchase.
- **Rests on:** House rule; tried on models, not proved.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v11/text/FOR-INSPECTOR.md` "Claims to check" 2; `v11/text-inspect/INSPECT.md` N1 and hard places 2 and 3
- **Note:** The inspector found the claim false when the repeat late fee is set below the first fee: with fees 4,100 and 500 an account ends 3,100 cents higher than without the purchase. He proposes to refuse such a pair of settings or limit the sentence; no page says which was taken.

#### D-575
- **Decision:** In a data stream that is not well formed, claims on separate parts can hold back more than was ever posted.
- **Chosen:** The text as it stands, which says such a claim is bounded by the whole approval.
- **Rejected:** The inspector's change: bound what is held for a statement by what the approval has posted (or correct the sentence).
- **Rests on:** Inspector's worked case.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page
- **Detail in:** `v11/text-inspect/INSPECT.md` N2
- **Note:** Case (cents): parts of 60,000 and 40,000 beside another 50,000; 140,000 end up held and the first statement asks for 10,000 instead of 50,000.

#### D-576
- **Decision:** The printed statement's text names the dispute credits.
- **Chosen:** Name them in the statement text.
- **Rejected:** Show them on no statement (the earlier state).
- **Rests on:** Backlog item 185.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v11/text/FOR-INSPECTOR.md` "The rulings and the backlog", item 185

#### D-577
- **Decision:** A cardholder's claims and defences against the issuer about a merchant (12 CFR 1026.12(c)) are left out for good by the disputes text.
- **Chosen:** Left out, with the reason in the design.
- **Rejected:** Model them later.
- **Rests on:** Backlog item 162; a place, a distance or a talk with the merchant would be needed.
- **Departs from the source?** yes: 1026.12(c) is not modelled.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v11/text/FOR-INSPECTOR.md` "The rulings and the backlog", item 162; `vfinal/NEVER.md` proposed addition 4
- **Note:** `vfinal/NEVER.md` lists this only as a proposed line that Julian has not confirmed.

#### D-578
- **Decision:** What is left of a purchase (posted amount less refunds, dispute credits and chargeback credits) must be checked when a dispute ends, not only when it is claimed; the disputes text does not yet do it.
- **Chosen:** The chargebacks text (the card network's side of a dispute) states the rule it needs, in words the disputes text can take at its fix round, and writes none of that text.
- **Rejected:** The disputes text as written, which applies the limit only when the claim is taken in.
- **Rests on:** House rule; hand-worked cases; no program joins the texts.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `chargebacks/text/NEED-OF-DISPUTES.md` 1; `chargebacks/text/NOTES.md` "The four things"; `chargebacks/RULINGS-CHARGEBACKS.md` "Working"; `v11/text-inspect/INSPECT.md` hard place 4
- **Note:** Outcome pending. Case: 60,000 cents disputed, 60,000 refunded meanwhile, upheld: without the rule 120,000 come back. The inspector asks for the same rule. Of the draft's four assumptions about disputes, one does not hold, two hold and one holds in part.

#### D-579
- **Decision:** A refund that arrives after the issuer has credited a dispute leaves the cardholder paid twice until a rule joins refunds and disputes; a ruling is needed.
- **Chosen:** Stated in the text and left to the joining of versions 9 and 11; the fees and interest come back on the whole amount found wrong, whoever returned the money.
- **Rejected:** Write the rule now.
- **Rests on:** House rule.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v11/text/FOR-INSPECTOR.md` fork 11; `v11/text-inspect/INSPECT.md` hard place 4; `vfinal/join/MERGE-ORDER.md`
- **Note:** Open. The inspector proposes three merge rules: check what is left again at each ending, take refunds off a due test first, and take the issuer's credit back in the step that credits a later refund.
- **Overtaken by D-815**

#### D-580
- **Decision:** The refunds text and the disputes text disagree on what a refund of another part of a purchase does to an open dispute.
- **Chosen:** Not settled. Refunds text: the dispute takes off only the rest of the disputed amount. Disputes text: it takes off the whole disputed amount.
- **Rejected:** Neither is yet rejected; the inspector recommends the disputes text's reading.
- **Rests on:** Hand-worked case; the inspector cites 13(d)(1), that such a refund does not end the dispute.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken)
- **Cost to reverse:** not stated in the page
- **Detail in:** `v11/text-inspect/INSPECT.md` hard place 4 (case RD3)
- **Note:** Case (cents), 30,000 in dispute: the first statement asks for 110,000 under the refunds text and 80,000 under the disputes text.
- **Overtaken by D-816** (only as to the figure of the worked case)

### Third issue: tokens and virtual cards text (version 12)

#### D-581
- **Decision:** The inspection of the version 12 text (tokens, which are stand-in card numbers, and virtual cards, which are extra card numbers with their own limit) says do not merge.
- **Chosen:** Do not merge as it stands: 4 blocking and 10 non-blocking findings.
- **Rejected:** Let code work start from this text.
- **Rests on:** An inspector's own model written from the text alone: it agrees with every worked example, every vector and both of the author's models.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the reviewer, taken by the coordinator, not yet seen by Julian (a later page keeps items for this text's fix round, which had not started)
- **Cost to reverse:** not stated in the page
- **Detail in:** `tokens/text-inspect/INSPECT.md` "Verdict" and B1 to B4; `vfinal/FOR-FIX-ROUNDS.md`
- **Note:** Outcome pending. The page says no payment rule has to change. B1 to B3: pairs of requirement lines ask for different things (a bad token in time; the order of a record stream; a credential record in the wrong slot). B4: the test that replaces a lost engine check cannot see the error it is there for.
- **Overtaken by D-823**

#### D-582
- **Decision:** From version 12 the engine no longer catches some wrong writes into outcome fields of approvals and ledgers, and tests must catch them instead.
- **Chosen:** Widen the engine's write masks for this version only, and replace the lost check with a test, single steps and a defective program for each mask.
- **Rejected:** Keep the engine guarding those bytes (the page follows the accepted answer T2, which took the full authorization record).
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian (T2 itself was accepted on 28 Dec; see D-164)
- **Cost to reverse:** not stated in the page
- **Detail in:** `tokens/text/FOR-INSPECTOR.md` "T2, the masks"; `tokens/text-inspect/INSPECT.md` B4
- **Note:** The engine falls silent on an approval's state, response, hold and posted amount and on a ledger's late fee. The inspector: the replacement test as written misses a faulty program, and the design's list of lost bytes leaves some out. A triage page notes this reverses the choice of one chain of operators for all versions.

#### D-583
- **Decision:** A token or virtual card number is a 16-digit number that contains its account number and ends in a check digit; an account has two tokens and one virtual card.
- **Chosen:** Numbers that contain the account, checked against the account the data stream (the ordered file of records) names.
- **Rejected:** not stated in the page
- **Rests on:** house rule with no source. The networks' token framework was not opened.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `tokens/RULINGS-TOKENS.md` "Working"; `tokens/text/REVIEW-OF-DRAFT.md` finding 20
- **Note:** Stated weakness: the account can be read off any number, and every number of an account can be computed from any one. From version 21 the number no longer contains its account (D-449).

#### D-584
- **Decision:** There are three kinds of token (device wallet, card kept on file by a merchant, online checkout), and a virtual card is reusable or single use, either of which may be locked to one merchant.
- **Chosen:** Those kinds.
- **Rejected:** not stated in the page
- **Rests on:** Mastercard Rules 9.2.4 and 9.3.1, read as text. Which entry method belongs to which kind is a house rule.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `tokens/RULINGS-TOKENS.md` "Working"; `tokens/text-inspect/INSPECT.md` "Outside sources"
- **Note:** The inspector: rule 9.2.4 covers device wallets only, and no source was found for online checkout. The inspector also found that rule 6.6 knows single-use virtual numbers and asks the issuer to mark its answer with merchant advice code 41; the design calls single-use controls "not in the text".

#### D-585
- **Decision:** The card network checks a token, and the card issuer checks and spends a virtual card.
- **Chosen:** The network refuses a bad token before the timer of stand-in (the network answering for a late issuer). The issuer alone reads the virtual card's limit.
- **Rejected:** not stated in the page
- **Rests on:** Mastercard Rules 6.1.4 (the network holds the token mapping), read as text; the split for virtual cards is a house rule.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `tokens/RULINGS-TOKENS.md` "Working"; `tokens/text-inspect/INSPECT.md` "Outside sources"
- **Note:** So a late virtual card is declined whether it is good or not (D-165).

#### D-586
- **Decision:** A virtual card is used up at the moment of the decision, and only by an approval.
- **Chosen:** Only a recorded approval lowers the amount left and ends a single-use card, and nothing gives it back in this version. A declined, repeated or unanswered request uses nothing.
- **Rejected:** not stated in the page (the draft was silent on requests past the number the run keeps a place for)
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `tokens/RULINGS-TOKENS.md` "Working"; `tokens/text/REVIEW-OF-DRAFT.md` findings 1 to 5 and 33
- **Note:** A reusable card with 0 left stays active and declines. From version 20 the amount can come back (D-445).

#### D-587
- **Decision:** The state of a token or virtual card only moves forward, and only a settlement step (the periodic batch run) ends a number whose month has passed.
- **Chosen:** Issue and end only move forward. No date on a request ends a number.
- **Rejected:** End a number by the date of a request.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `tokens/RULINGS-TOKENS.md` "Working"; `tokens/text/FOR-INSPECTOR.md` "Claims to check" 5 and 6; `tokens/text-inspect/INSPECT.md` non-blocking 9
- **Note:** Stated prices: an end that arrives before the issue loses the number for the year, and an expired number stays usable until the next settlement step. The inspector: no example holds that numbers of accounts that are not open expire too.

#### D-588
- **Decision:** Several things a real token service does are left open and stated.
- **Chosen:** No credential is replaced or suspended; numbers hide nothing; a clearing (the merchant's later charge) carries no number, so two tokens cannot be cleared against each other; run settings that need a ninth account digit are refused.
- **Rejected:** not stated in the page
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `tokens/RULINGS-TOKENS.md` "Working"; `tokens/text/FOR-INSPECTOR.md` "Faults" and design summary; `tokens/text-inspect/INSPECT.md` non-blocking 1
- **Note:** A run with such settings is accepted at version 10 and refused at 12. The inspector says the design text names the wrong exception there.

#### D-589
- **Decision:** A record that names the card's own number class (class 0) on a credential field is malformed.
- **Chosen:** Malformed.
- **Rejected:** Read it the same as "no number" (the draft).
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `tokens/text/REVIEW-OF-DRAFT.md` finding 32; `tokens/text/FOR-INSPECTOR.md` "Changed against the source"

#### D-590
- **Decision:** Engineering and layout choices of the version 12 text (one entry for all).
- **Chosen:** New record kind 12 (`CREDENTIAL`, which issues or ends a number), response codes 9 (number not good here) and 10 (refused by the owner's controls), 99,999,999 where a credential has no limit, and the document checks listed in the page.
- **Rejected:** not stated in the page
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `tokens/text/FOR-INSPECTOR.md` "Numbers taken"; `tokens/text/NOTES.md`; `tokens/text-inspect/INSPECT.md` "What will collide"
- **Note:** The inspector planted 24 wrong facts in the documents and the author's checks found one. Ids collide with the texts of versions 7, 8, 9, 11 and 13.

#### D-591
- **Decision:** An instruction to issue or end a token or virtual card for an account that is not open takes effect.
- **Chosen:** It takes effect, as a new credit limit or a payment does for such an account.
- **Rejected:** No effect and counted (the launch decision, D-264). The tree has no such rule, and the network cannot read whether an account is open.
- **Rests on:** house rule with no source. The author searched every rules document for the rule that D-264 cites and found the opposite.
- **Departs from the source?** no (it departs from the first rulings page, which was mistaken about the tree)
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** One rule line and one test in the issuer step; for tokens the network would need the issuer's byte, or a second engine rule.
- **Detail in:** `tokens/RULINGS-TOKENS.md` "Corrected after the text"; `tokens/text/FOR-INSPECTOR.md` fork 1; `tokens/text/REVIEW-OF-DRAFT.md` R1 and R2
- **Note:** Case: a virtual card of 100 is issued at 23:00, the account opens at 23:10, a purchase of 60 the next day is approved; the other way the card never exists. The inspector agrees, but notes that with a late issuer the network approves such a token even before the account opens, and that a stranger who can write this record can end or issue a number first.

#### D-592
- **Decision:** A card's own number cannot be ended or issued again, so a lost card cannot be blocked.
- **Chosen:** Not in this version.
- **Rejected:** Let the card's own number be ended and reissued.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** A word of storage on the account, where the authorization record is full: a new slot, and a test on every request without a number.
- **Detail in:** `tokens/text/FOR-INSPECTOR.md` fork 2; `tokens/text-inspect/INSPECT.md` "The forks"
- **Note:** Case: a card is lost and a stranger types its number for 80: approved. The inspector agrees for this version and says a specialist will call it the largest gap, since blocking a lost card is the first thing an issuer does.

#### D-593
- **Decision:** A request with no token or virtual card number is a request by the card itself, so leaving the number out avoids all virtual card controls.
- **Chosen:** As stated.
- **Rejected:** Every authorization must carry a number, which makes every stream of versions 1 to 10 malformed.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** One rule line, class 0 allowed on records, and the data generator.
- **Detail in:** `tokens/text/FOR-INSPECTOR.md` fork 3; `tokens/text/REVIEW-OF-DRAFT.md` finding 8
- **Note:** Case: a virtual card has 50 left; the holder's account is read off its number and 500 is asked without the number: approved. The inspector: the controls stop only someone who uses the number as it stands.

#### D-594
- **Decision:** A virtual card request that the network declines for a late issuer gets code 7, the same as a late request over the network's limit.
- **Chosen:** Code 7. The cause can be told only from the data stream.
- **Rejected:** A code of its own.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** One of the codes 11 to 14, which belong to other areas.
- **Detail in:** `tokens/text/FOR-INSPECTOR.md` fork 4; `tokens/RULINGS-TOKENS.md` "Decided by the coordinator at launch"
- **Note:** This corrects D-265 and the rulings page, which say the cause can be read from the approval and the stand-in mark. It cannot: the approval keeps no number. (Stand-in is the network answering for a late issuer.) Case: 20 on a good virtual card and 200.01 on the card itself both get 7.

#### D-595
- **Decision:** What a virtual card was approved for stays used up, even when the charge is lower.
- **Chosen:** Gone (answer T4), for version 12.
- **Rejected:** Give the unused part back.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** Julian, by accepting the recommendation on 28 Dec 2026
- **Cost to reverse:** A mark on the approval.
- **Detail in:** `tokens/text/FOR-INSPECTOR.md` fork 5; `tokens/text-inspect/INSPECT.md` "The forks"
- **Note:** Case: limit 100, a petrol pump approves 100 and charges 40: 0 left, not 60. The inspector: safe and unlike life, where the rest comes back; reopen with reversals. D-445 changes it from version 20.

#### D-596
- **Decision:** The limit of a virtual card binds approvals and not the amounts charged.
- **Chosen:** A charge above its approval is posted in full.
- **Rejected:** Hold the charge against the limit.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** A card number on the clearing (the merchant's later charge).
- **Detail in:** `tokens/text/FOR-INSPECTOR.md` fork 6; `tokens/text/REVIEW-OF-DRAFT.md` finding 7
- **Note:** Case: approval 100, clearing 250: 250 is posted. The inspector agrees: the remedy in life is a dispute.

#### D-597
- **Decision:** A virtual card works only typed in, kept on file by a merchant, or online.
- **Chosen:** Those three entry methods; a terminal cannot read it.
- **Rejected:** Let a terminal read it (the draft).
- **Rests on:** Mastercard Rules 6.6 (a virtual account cannot be read electronically), read as text. The list of three is a house rule.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `tokens/text/FOR-INSPECTOR.md` fork 7; `tokens/text/REVIEW-OF-DRAFT.md` finding 27
- **Note:** The author says "typed in" may be too much. The inspector agrees with it: it covers telephone orders.

#### D-598
- **Decision:** A token (stand-in card number) and a virtual card number are tested in one order, before the open account and before the proof of presentation.
- **Chosen:** In time: route, number, open account, presentation, request limit, owner's controls, funds.
- **Rejected:** Test a token before the open account and a virtual card after it (the draft).
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian (the order of tests in general was accepted on 28 Dec)
- **Cost to reverse:** not stated in the page
- **Detail in:** `tokens/text/FOR-INSPECTOR.md` fork 8 and "Claims to check" 1; `tokens/text/REVIEW-OF-DRAFT.md` finding 26
- **Note:** No money differs. A bad number on an account that is not open gets 9, not 3. The inspector agrees.

#### D-599
- **Decision:** A card number with a wrong check digit gets no answer.
- **Chosen:** The record is rejected (a dead letter) and no reply is sent.
- **Rejected:** Decline it.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page (the page says a real network declines)
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** Cheap in the rules, but one more cause for code 9.
- **Detail in:** `tokens/text/FOR-INSPECTOR.md` fork 9; `tokens/text-inspect/INSPECT.md` "The forks"
- **Note:** Case: a mistyped number for 30 gets no reply. The inspector: a specialist will object.

#### D-600
- **Decision:** A token kept on file by a merchant carries no keyed proof value, so whoever has the number can use it as that merchant.
- **Chosen:** The request is approved as claimed, without proof.
- **Rejected:** Require a value there too, which would change version 10's table.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `tokens/text/FOR-INSPECTOR.md` fork 10; `tokens/text/REVIEW-OF-DRAFT.md` finding 22
- **Note:** Case: a stranger with the number asks for 30 as that merchant: approved. Only the merchant number protects it, and that is a claim of the record. The author and the inspector both say: ask a specialist about this one first.

#### D-601
- **Decision:** No running year changes into version 12 or out of it.
- **Chosen:** No change during a year.
- **Rejected:** Define the change from 10 to 12 (possible, but nothing would judge it).
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `tokens/text/FOR-INSPECTOR.md` fork 11; `vfinal/FOR-FIX-ROUNDS.md`
- **Note:** The inspector agrees. A later page says the year-change text now calls such a change possible but not offered, and this text's section 11 is to be updated in its fix round. Outcome pending.

#### D-602
- **Decision:** A request refused for its card number still counts against the account's request limit (the cap on how many requests an account may make).
- **Chosen:** It counts, as a request with a failed proof of presentation does.
- **Rejected:** Not count it.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `tokens/text/FOR-INSPECTOR.md` fork 12; `tokens/text-inspect/INSPECT.md` "The forks"; `vfinal/FOR-FIX-ROUNDS.md`
- **Note:** Outcome pending for the related front-of-path fix. Case: limit 4, four guesses by a stranger, and the holder's 1.00 is declined. The inspector agrees but says it lets a stranger lock out a cardholder.

### Third issue: kinds of authorization text (version 13)

#### D-603
- **Decision:** In the written text of kinds of authorization (estimates that hold credit and can be extended), an estimate is held for 90 days in all at most.
- **Chosen:** 90 days; a later claim is posted in full and marked late.
- **Rejected:** No limit.
- **Rests on:** Invented number, no source: the card network's manual names none.
- **Departs from the source?** not stated in the page. The network would call such a claim in time.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** A run setting for another number; for no limit, one rule, the invariants that rest on it and two bytes of the approval record.
- **Detail in:** `v13/text/FOR-INSPECTOR.md` "Forks taken" 1; `v13/RULINGS-V13.md`
- **Note:** For the specialist. Case: a guest stays 100 days, extends each month and pays on day 101; the hold ended on day 90 and the claim is marked late.

#### D-604
- **Decision:** A request that extends a hold is not checked against the merchant of the first request.
- **Chosen:** The merchant is not compared.
- **Rejected:** Let another merchant's extension stand by itself; an honest extension by a sister shop then leaves two holds.
- **Rests on:** Transaction Processing Rules (Mastercard) 2.9, read from a text copy: it matches by identifiers. A clearing's merchant is not compared either.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** One condition in the joining rule.
- **Detail in:** `v13/text/FOR-INSPECTOR.md` "Forks taken" 2
- **Note:** For the specialist. Case: shop B names shop A's request by mistake and adds 100; A's hold rises by 100 for up to the longest life.

#### D-605
- **Decision:** An extension that arrives after the final part of a purchase holds nothing and is marked.
- **Chosen:** Nothing held, marked, although the merchant was told "approved".
- **Rejected:** Hold the amount as a new purchase that nothing will claim.
- **Rests on:** Transaction Processing Rules (Mastercard) 2.10.1.1 (no part after the final one), read from a text copy.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** One rule.
- **Detail in:** `v13/text/FOR-INSPECTOR.md` "Forks taken" 3; `v13/RULINGS-V13.md`
- **Note:** For the specialist. Case: the merchant is told "approved" for 50 and nothing is held.

#### D-606
- **Decision:** An extension for zero is not tested against the available credit.
- **Chosen:** Approved, since it asks for nothing new.
- **Rejected:** Decline it, which frees credit the merchant still claims.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** One condition at intake.
- **Detail in:** `v13/text/FOR-INSPECTOR.md` "Forks taken" 4
- **Note:** For the specialist. Case: an account over its limit keeps a hotel's hold for another 30 days.

#### D-607
- **Decision:** An extension counts against the account's request limit (the cap on how many requests an account may make).
- **Chosen:** It counts, or the extension mark would be a way around the limit.
- **Rejected:** Do not count it.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** One condition at intake.
- **Detail in:** `v13/text/FOR-INSPECTOR.md` "Forks taken" 5

#### D-608
- **Decision:** A final-amount request can be raised by a further request, and it keeps its hold period.
- **Chosen:** It can be raised; the period does not start again.
- **Rejected:** Only estimates can be changed by a further request (the draft's question 9, D-292).
- **Rests on:** house rule; the author says the card network's manual speaks of preauthorizations (estimates) only.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** One condition.
- **Detail in:** `v13/text/FOR-INSPECTOR.md` "Forks taken" 6
- **Note:** This disagrees with D-292, which says only estimates can be extended.

#### D-609
- **Decision:** An extension that finds nothing open stands by itself for its amount.
- **Chosen:** It stands, because the answer has already gone out.
- **Rejected:** Hold nothing, so that "approved" means nothing is held.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** One rule.
- **Detail in:** `v13/text/FOR-INSPECTOR.md` "Forks taken" 7

#### D-610
- **Decision:** A run is on version 13 from start to end; no change into it in mid-year.
- **Chosen:** One version for the whole run.
- **Rejected:** Allow the change, with a rule for records marked as estimates that arrived before it.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** A rule for marked records that came before the change.
- **Detail in:** `v13/text/FOR-INSPECTOR.md` "Forks taken" 9 and "Claims to check" 8; `v13/RULINGS-V13.md`

#### D-611
- **Decision:** Three kinds of claim carry a late mark that the card network would not give, and the later chargebacks area must not dispute them on the mark alone.
- **Chosen:** Keep the marks and state the need on the chargebacks area.
- **Rejected:** not stated in the page
- **Rests on:** house rule; the three kinds are a late record, a late advice and the 90-day limit.
- **Departs from the source?** yes in effect: a claim the manual calls in time is marked late.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v13/text/FOR-INSPECTOR.md` "Claims to check" 7; `v13/RULINGS-V13.md` "Working"

#### D-612
- **Decision:** Engineering choices of the version 13 text (one entry for all).
- **Chosen:** Older lines are bounded to "4 to 12" and "7 to 12" on the assumption that versions 8 to 12 leave them alone; an extending request may have the amount 0; the step that counts requests now also writes two bytes of the approval.
- **Rejected:** not stated in the page
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v13/text/FOR-INSPECTOR.md` "Shared-file changes" and "Not verified"
- **Note:** No Rust was run. Both models, the judge, the examples and the text come from one author.

### Third issue: credit balance text (version 14)

#### D-613
- **Decision:** A credit made by a payment that can still bounce is paid out up to one credit limit, not held back entirely as the rulings page says.
- **Chosen:** State what the payments draft does (it takes held money off the unused limit first) and write no rule here.
- **Rejected:** Pay out none of it, so someone who overpaid by mistake waits up to 60 days.
- **Rests on:** The payments draft at its then state; house rule.
- **Departs from the source?** not stated in the page (D-358 records the departure for the part that is held back)
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page. It belongs to the payments-completed version.
- **Detail in:** `credit-balance/text/FOR-INSPECTOR.md` item 1 and fork 9; `credit-balance/text/NOTES.md` point 4; `credit-balance/RULINGS-CREDIT-BALANCE.md` "Working"
- **Note:** Case (cents): 99,999,999 paid into an account with limit 50,000 that owes nothing; 50,000 go out, the payment bounces, 50,000 are owed. "A payout causes no late fee" holds only until payments completed lands.

#### D-614
- **Decision:** An account can still end over its limit after a payout by more ways than the rulings page names: every charge posted without a hold that covers it.
- **Chosen:** Leave it open, state it in one sentence (what is owed beyond the limit was charged without a covering hold, or is a late fee), and leave late charges to chargebacks.
- **Rejected:** Name only a purchase charged after its hold has ended.
- **Rests on:** The author's list of ways, written before any model; house rule.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `credit-balance/text/FOR-INSPECTOR.md` item 2 and fork 10; `credit-balance/text/NOTES.md` rows 9 to 11
- **Note:** A hold the merchant reverses, a charge above its approval and a charge with no approval do the same, and with a reversal nobody has to wait. A credit of 50,000.00 can become a debt of 50,000.00.

#### D-615
- **Decision:** The payout adds nothing to what one account can be made to owe in a year, but that figure is already huge in the rules before it.
- **Chosen:** State it; change nothing in this version.
- **Rejected:** not stated in the page
- **Rests on:** The author's two models, one account for a year.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `credit-balance/text/FOR-INSPECTOR.md` item 3; `credit-balance/text/NOTES.md` "9 for one account and a year"
- **Note:** Weakness, present from version 7: on a limit of 100,000 cents one account can owe 229,600,000 cents when holds run out, and 5,217,400,000 when a merchant reverses each hold.
- **Overtaken by D-882** (only as to the payout adding nothing: where a merchant reverses each hold it does add)

#### D-616
- **Decision:** A credit that arises after the payout day but before the seventh business day after the request is not paid until the cardholder asks again.
- **Chosen:** Pay the balance of the fifth calendar day and no more.
- **Rejected:** Pay on the seventh business day itself, which would cover it, needs a list of holidays and is later for everybody.
- **Rests on:** Comment 11(a)-2 to 12 CFR 1026.11, read as text: it takes the amount at the time the refund has to be made, which is the seventh business day. The draft had read it as the day of the payout.
- **Departs from the source?** not stated in the page; the author calls it against the cardholder.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `credit-balance/text/FOR-INSPECTOR.md` item 4 and fork 4; `credit-balance/text/NOTES.md` "Days"
- **Note:** Case: asked Monday 3 January, paid for Saturday 8 January; 50.00 more come in on 10 January; the seventh weekday is 12 January. With TICKs (time-signal records) missing, a payout can also be one day late.

#### D-617
- **Decision:** A merchant can take back exactly the amount of its refund, although the network manual speaks of the amount of the purchase or less.
- **Chosen:** Exactly the refund, kept as ruled and listed as a departure.
- **Rejected:** The amount of the purchase, or less.
- **Rests on:** Transaction Processing Rules 2.11.1 and 2.13, read as text.
- **Departs from the source?** yes: a refund with shipping taken back is more than the manual allows, and the manual's day zero is the day of clearing, not of crediting.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `credit-balance/text/FOR-INSPECTOR.md` item 5 and fork 5; `credit-balance/text/NOTES.md` points 1 and 2
- **Note:** Case: 100.00 bought, 40.00 refunded by mistake: 40.00 come back. 400.00 refunded where 40.00 was meant: 400.00 come back and 40.00 are refunded anew.

#### D-618
- **Decision:** A payout request whose pay day lies before the first closed day ends on the first closed day at or after it, instead of waiting for ever.
- **Chosen:** The first closed day not before the pay day.
- **Rejected:** The draft: the step that closes that very day, which with a 0-day setting never comes and blocks the account's only place.
- **Rests on:** A fault found in the draft; house rule.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `credit-balance/text/FOR-INSPECTOR.md` item 6; `credit-balance/text/NOTES.md` "A fault in the draft"

#### D-619
- **Decision:** Take-backs of refunds are judged before the closed days of a settlement step, so a payout of the same step already sees the balance without the refund.
- **Chosen:** Order: approvals, payments, refunds, take-backs, then closed days; a take-back after a payout is refused by a stored mark, never by comparing days.
- **Rejected:** Judge take-backs after the closed days, which would miss a payout of the same step.
- **Rests on:** House rule.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `credit-balance/text/FOR-INSPECTOR.md` "Claims to check" 3; `credit-balance/text/NOTES.md` "Found while the text was made"

#### D-620
- **Decision:** The credit-balance text uses the later refund rule (oldest charge first), and an accepted take-back does not rework the split of refunds credited before it.
- **Chosen:** Follow the refunds text; leave earlier refunds as they were, in the cardholder's favour.
- **Rejected:** The draft's refund rule; it did not say what a take-back does to earlier splits.
- **Rests on:** House rule.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian (for the refund rule; the split of earlier refunds is the author's choice)
- **Cost to reverse:** not stated in the page
- **Detail in:** `credit-balance/RULINGS-CREDIT-BALANCE.md` "Working", last bullet; `credit-balance/text/FOR-INSPECTOR.md` "Changed against the source" (examples CB38, CB39)

#### D-621
- **Decision:** After a payout, a take-back is refused and the merchant bears the loss, also for a small honest duplicate that the cardholder could have owed.
- **Chosen:** Refuse after any payout since the refund.
- **Rejected:** Refuse only when the account would end over its limit, which the author calls kinder to the merchant in this case and as safe in the large one.
- **Rests on:** The manual's condition that the issuer has to agree; house rule.
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** One condition; balances and fees change.
- **Detail in:** `credit-balance/text/FOR-INSPECTOR.md` fork 1
- **Note:** Case (limit 1,000.00): an honest duplicate of 300.00 is paid out and the merchant loses 300.00. A mistaken 50,000.00 is refused under either rule. The author asks a specialist about this first.

#### D-622
- **Decision:** Approved purchases not yet charged are set against the unused limit before a payout, and only what goes beyond it is kept back.
- **Chosen:** Keep back the excess.
- **Rejected:** Pay the whole credit, which departs from nothing in the regulation and lets 50,000.00 leave twice.
- **Rests on:** House rule; the regulation says "any part of the remaining credit balance".
- **Departs from the source?** yes: some of the credit is kept back.
- **Who decided:** recommended by the reviewer, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `credit-balance/text/FOR-INSPECTOR.md` fork 2
- **Note:** Case: limit 1,000.00, credit 500.00. With 200.00 of open purchases all 500.00 are paid; with 1,400.00 only 100.00, and the cardholder can ask again.

#### D-623
- **Decision:** After a refund is taken back, nothing more is due by the current due day; the amount comes on the next statement, also when the merchant and cardholder arrange it.
- **Chosen:** The lower minimum stays.
- **Rejected:** Ask for the original amount, which charges a late fee to someone who paid all that was asked.
- **Rests on:** House rule; no source was found.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `credit-balance/text/FOR-INSPECTOR.md` fork 3
- **Note:** Case: statement 100.00, refund 80.00, the cardholder pays 20.00, then the take-back: the 80.00 come on the next statement. The price is a minimum passed over for a month (example CB40).

#### D-624
- **Decision:** A credit balance on an account that is not open is not paid, and the request ends.
- **Chosen:** Do not pay.
- **Rejected:** Pay it: the regulation knows no such exception.
- **Rests on:** House rule. No such account exists up to version 14.
- **Departs from the source?** not stated in the page; the author says the regulation has no such exception.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page. The version that blocks or closes accounts has to decide it again.
- **Detail in:** `credit-balance/text/FOR-INSPECTOR.md` fork 6

#### D-625
- **Decision:** A payout request that finds nothing to pay ends and leaves only a count.
- **Chosen:** The request ends.
- **Rejected:** A request that waits for a credit, which would be a standing order that the comments do not ask for.
- **Rests on:** Official comments to 12 CFR 1026.11, read as text.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `credit-balance/text/FOR-INSPECTOR.md` fork 7
- **Note:** Case: asked on the 3rd, the credit comes on the 20th: the cardholder has to ask again.

#### D-626
- **Decision:** Of several take-backs of one refund in a day, the first is judged, and after a refusal another may come.
- **Chosen:** The first is judged.
- **Rejected:** The last one counts, which lets a wrong second record undo a right first one.
- **Rests on:** House rule.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `credit-balance/text/FOR-INSPECTOR.md` fork 8 (examples CB29, CB30)

### Third issue: payments completed (version 15)

#### D-627
- **Decision:** All 26 questions of the payments-completed draft are taken as it recommends, except where the rulings page says otherwise.
- **Chosen:** As recommended; for the specialist first: questions 14, 15, 16, 19, 20 and 25.
- **Rejected:** The other option of each question (D-340 to D-364).
- **Rests on:** the draft after review and two revisions; nobody but its author had read the revisions.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `payments/RULINGS-PAYMENTS.md` "Working"
- **Note:** The area now has a rulings page. This changes the decider for the entries that said no page read showed they were taken (D-341, D-343 to D-353, D-355, D-360 to D-362, D-364). No inspection report yet.

#### D-628
- **Decision:** A payment that cannot be credited, because its number was already used with another amount or because it is beyond the account's last payment place, is counted and summed on the account.
- **Chosen:** Count and sum both kinds; one extra stored place per account takes every number beyond the last.
- **Rejected:** Reject numbers beyond the last place as dead letters (listed rejections), as the draft said. Dead-letter a used number: only the first stage may reject and it cannot read stored places.
- **Rests on:** house rule; an engine rule on which stage may reject.
- **Departs from the source?** yes: 12 CFR 1026.10(a) and (c). The cardholder still owes the money and late fee and interest can follow.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** a rule for giving such a payment a number of its own.
- **Detail in:** `payments/RULINGS-PAYMENTS.md`; `payments/text/parts/inspector.tpl` departure 2 and fork 6; `payments/text/parts/payments-design.tpl` sections 5 and 16.1
- **Note:** No generated stream has such a payment. A second payment with the same number, amount and exact time stamp is taken as one record delivered twice.

#### D-629
- **Decision:** A returned-payment record names the payment by its number, amount and exact time stamp.
- **Chosen:** All three.
- **Rejected:** The draft's number and amount only.
- **Rests on:** house rule: two minimum payments of the same amount are common.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `payments/text/parts/inspector.tpl` departure 1; `payments/text/NOTES.md` item 1
- **Note:** With number and amount alone, the return of a refused second payment would take back the good one (example P36), and a stray return that waits could take back a later good payment.

#### D-630
- **Decision:** A returned payment has repaid nothing: interest for every cycle since it was credited is worked out again by the interest rules, and the shortfall is added at the return.
- **Chosen:** The result equals, to the cent, the same records with that payment credited as 0, with late fees held as charged. One division per cycle.
- **Rejected:** The earlier rules: interest from the day of the return only; or also charging the days the payment had covered, at the amount owed on the day of the return.
- **Rests on:** 12 CFR 1026.54(b)(2) (exception for a returned payment), read as text; 57,000 random streams with 373,871 returns on the author's model, all equal.
- **Departs from the source?** not stated in the page (the doubt on a later statement is D-632).
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `payments/RULINGS-PAYMENTS.md`; `sk-payments/REPORT.md` "Revision 2"; `payments/text/parts/payments-design.tpl` section 8
- **Note:** The old rule overcharged 4 streams in 50,000. A bad cheque every second month no longer gets those months free. A cheque that still stands at the end of the run has kept its interest away. Refunds, payouts, disputes and offers were not in the model. Nothing is ever taken off: no cycle costs less after a return.

#### D-631
- **Decision:** To work interest out again, each account keeps two figures for each of 92 days and for four statements.
- **Chosen:** A new stored slot kind (HISTORY), 24 per account.
- **Rejected:** Keep less and use the earlier rule, which was not exact.
- **Rests on:** house rule; the author's proof that 92 days and four statements are enough for 60 days.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** 1.5 MB in the `year` data set, 1.2% more.
- **Detail in:** `sk-payments/REPORT.md` "Revision 2"; `payments/RULINGS-PAYMENTS.md` "Numbers"
- **Note:** A program that keeps these figures in memory instead is right only until a restart.

#### D-632
- **Decision:** A statement paid in full and on time with good money still bears interest on its purchases when the statement before it turns out unpaid because its payment came back.
- **Chosen:** Same as for an account that never paid the earlier statement. It is one question with version 8's rule "a cycle that began charged stays charged", and turns with it.
- **Rejected:** The kinder reading: purchases of a statement paid in time stay free of interest.
- **Rests on:** 12 CFR 1026.54(b)(2) for charging, 1026.5(b)(2)(ii)(B) against, both read as text. The author did not settle the legal doubt.
- **Departs from the source?** not under the chosen reading of 1026.54(b)(2); yes if 1026.5(b)(2)(ii)(B) is read the kinder way, since 1026.54(b)(2) lifts only 1026.54.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** one mark, in version 8; no payments line changes.
- **Detail in:** `payments/RULINGS-PAYMENTS.md`; `payments/text/parts/inspector.tpl` fork 1; `payments/text/parts/payments-design.tpl` section 8.4
- **Note:** Case: the January payment of $300 bounces on 3 February; February's $500 was paid in full and in time. The next cycle costs $11.89 by the rule and $5.98 in the kinder reading. In the strictest reading even the bad cheque kept its own statement free.

#### D-633
- **Decision:** Interest saved up on a no-interest-if-paid-in-full offer is charged whenever the payment that completed it is returned within 60 days.
- **Chosen:** The same rule and the same 60 days as for other interest.
- **Rejected:** Charge it only if the return falls in the offer's last cycle or the next.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `payments/RULINGS-PAYMENTS.md`; `sk-payments/REPORT.md` "Revision 2"; `payments/text/parts/payments-design.tpl` section 14
- **Note:** Stated as a need on the second-rate area; no offer is modelled and no model has run it. Case: a $600 purchase, a cheque that comes back after the offer ends, $75.74 of interest.

#### D-634
- **Decision:** The interest a return adds is asked for in the next minimum payment.
- **Chosen:** Keep it in the minimum. The rulings page asked to leave it out if that removed the dearer years without opening a cheaper way to carry debt; the test did not meet that.
- **Rejected:** Leave the added interest out of the minimum. Leave out the interest and the return's late fee (no dearer year, but carrying debt gets cheaper).
- **Rests on:** the author's year runs, 6,000 years with 28,975 returns.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian (the rule for what to do; the author ran the test)
- **Cost to reverse:** one term of a formula; the amount is already stored.
- **Detail in:** `payments/RULINGS-PAYMENTS.md`; `payments/text/parts/inspector.tpl` departure 3 and fork 2; `payments/text/parts/passes.md`
- **Note:** A cardholder who goes on paying the old minimum misses the new one and pays a late fee more: the account with returns owes more at year end in 639 of 6,000 years with the interest in the minimum, 180 with it left out, by up to $401.84. Most of those (596 of 2,000) are cardholders who pay what an account without bad payments would ask. The page before the text gave 10 of 5,000 years and up to $25.49.

#### D-635
- **Decision:** Interest added because a payment came back is its own line on the next statement and is not part of the balance that bears interest.
- **Chosen:** A separate line naming the payment; where several came back at once it is booked on the lowest-numbered one credited before the running cycle.
- **Rejected:** Divide it among the returned payments; show it inside the cycle's interest.
- **Rests on:** comment 14(c)-5.ii.B (a cheque returned unpaid is named as a case), read as text.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `payments/text/parts/payments-design.tpl` sections 8.1, 10 and 17; `v8/FOR-FIX-ROUND.md`
- **Note:** The judge found the first form of the rule put the amount on the wrong payment; balances were never affected.

#### D-636
- **Decision:** When the minimum payment is tested again after a return, a payment made after the due day does not help, and a test that was never made is not made later.
- **Chosen:** Count only on-time payments that still stand; test again only in the cycle of the credit and the next one.
- **Rejected:** Count later payments; test a statement that was cut too late to be tested; test again after two or more closes.
- **Rests on:** comment 52(b)(2)(ii)-1.vii, read as text; the limits are house rules.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `payments/text/parts/payments-design.tpl` section 7.1; `payments/text/parts/inspector.tpl` claim 7
- **Note:** This differs from the disputes and correction rule, which counts payments after the due day (D-740).

#### D-637
- **Decision:** There is no returned-payment fee and late fees are held as charged, so a cardholder who sends bad cheques pays far fewer fees than one who pays nothing.
- **Chosen:** Keep, stated with its figures.
- **Rejected:** A returned-payment fee in place of the late fee (the regulation allows it).
- **Rests on:** house rule; the confirmed "never" list leaves out every fee beyond the late fee.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** a setting and a few lines.
- **Detail in:** `payments/RULINGS-PAYMENTS.md` "Given up"; `payments/text/parts/inspector.tpl` fork 3
- **Note:** Case: $300 owed, a bad cheque for all of it each month costs $27.08 in late fees in a year; paying nothing costs $469.55; a bad cheque every second month $229.77. The author says a returned-payment fee would take most of the gap back, although D-359 records Julian accepting none.

#### D-638
- **Decision:** A payment can be returned for 60 days from the day it was credited, and the 60 days are fixed in the rules.
- **Chosen:** A constant.
- **Rejected:** A run setting.
- **Rests on:** house rule; no source read gives a number, and the bank-network rules on returns were not opened.
- **Departs from the source?** not stated for card payments; 1005.6(b)(3) counts 60 days from the bank's statement, so a debit disputed late is accepted elsewhere and not here.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** a smaller number is one constant; a larger one needs more stored history.
- **Detail in:** `payments/text/parts/inspector.tpl` fork 4; `payments/text/NOTES.md` item 4
- **Note:** The stored history is proved for 60 days.

#### D-639
- **Decision:** Money a payment brings beyond the balance and open holds is held for 60 days and gives no spending room above the credit limit.
- **Chosen:** Hold the excess, worked out once at the credit; an open approval counts as owed.
- **Rejected:** No hold; or capping a young payment's room at the limit, which lets each hourly step refill it.
- **Rests on:** house rule; the author's proof that an account never owes more than the limit times one plus the number of returned payments.
- **Departs from the source?** yes: 12 CFR 1026.11(a)(2), for the part above the credit limit.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** one term of the room.
- **Detail in:** `payments/RULINGS-PAYMENTS.md`; `payments/text/parts/inspector.tpl` fork 5; `payments/text/parts/payments-design.tpl` section 9
- **Note:** Honest cardholders who pay ahead are held too: with a $500 limit and nothing owed, a $200 payment leaves $500 to spend, not $700. A replacement cheque that also pays the added interest is held by that part ($6.11 in one example).

#### D-640
- **Decision:** In one settlement step, returned payments are taken back first, new payments are then credited, and returns of those new ones are taken back after.
- **Chosen:** Take back, credit, take back.
- **Rejected:** Credit new money first, so that a replacement cheque meets no debt and is held whole.
- **Rests on:** house rule.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `payments/text/NOTES.md` item 6; `payments/text/parts/payments-design.tpl` section 6.1

#### D-641
- **Decision:** A payment's day of credit is the day of the settlement step that credits it, and it is in time when that day is not after the due day.
- **Chosen:** The step's day, also when time signals are missing; the whole time stamp of the payment is stored.
- **Rejected:** The day of the payment's time stamp, with extra marks for "after the test" and "grace lost".
- **Rests on:** house rule: it is the day on which version 8 lets the money count.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `payments/text/NOTES.md` items 2 and 5; `payments/text/parts/payments-design.tpl` sections 2 and 17

#### D-642
- **Decision:** Payments completed project matters: version number 15, the new record and slot kinds, and what the account's old payment bytes now hold.
- **Chosen:** Version 15 written into the documents; record kind 20; slot kinds PAYMENT and HISTORY; account bytes 32 to 39 hold the interest added by returns in the cycle; no run changes into the version in mid-year; old requirement lines bounded, two more than the draft listed.
- **Rejected:** A placeholder in place of the number.
- **Rests on:** house rule (number allotment).
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `payments/RULINGS-PAYMENTS.md` "Numbers"; `payments/text/NOTES.md` items 10 and 15; `vfinal/ALLOCATION.md`
- **Note:** This settles the disagreement noted at D-364 about those bytes. Ids collide with the second-rate text on the same base and are renumbered at the merge.

### Third issue: second interest rate text (version 16)

#### D-643
- **Decision:** The text of the second interest rate was inspected and was not to be merged until three faults in its requirement lines are closed.
- **Chosen:** Do not merge yet. A fix round was sent for three blocking findings: a planted test program that the named test does not catch, a test line that selects nothing, and five old lines that contradict the new mark on a purchase inside an offer.
- **Rejected:** Merge as it stood.
- **Rests on:** inspection by a second reader with a third model: 1,160 random streams, 60 vectors and 34 examples gave the same results. Outside sections read as text; five cardholder agreements, the 2014 agency bulletin and the 2017 report not opened.
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian (fix round sent)
- **Cost to reverse:** not stated in the page
- **Detail in:** `rate/text-inspect/INSPECT.md` findings 1 to 7
- **Note:** Outcome pending. The inspector found the rules of the money sound and says no second inspection of the rules is needed after the three changes. Weaknesses stated: where a surplus or a credit went among new purchases cannot be told from a saved table, nor can a cent that is wrong only inside one settlement step; the statement texts are stored nowhere; the models, judge and examples of the author come from one person. No Rust was written or run by the author.
- **Overtaken by D-853**

#### D-644
- **Decision:** Deferred interest (counted during an offer, charged only if the offer is not paid off) that falls due enters the next minimum payment in full.
- **Chosen:** In full.
- **Rejected:** Leave it out of the minimum. The inspector also names a third form: only the interest of the month alone in the minimum.
- **Rests on:** no source settles it. Comment 53-1 leaves the minimum to the issuer; sections read as text.
- **Departs from the source?** no. Nothing read forbids it. The late fee cap of 1026.52(b)(2)(i)(A) is the minimum missed, so it rises too.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** one term of a formula and one sentence on the statement.
- **Detail in:** `rate/text/FOR-INSPECTOR.md` fork 1; `rate/text-inspect/INSPECT.md` "The forks" 1
- **Note:** Case (example T20): $300 bought, $25 paid each month, $150 left on the last day, $48.17 accrued. The next minimum is $50.15, the usual $25 is short and a late fee of $30 follows. Left out, the minimum is $25 and the payment is in time. The inspector would keep it and put it first for the specialist, who may object that a customer who never missed a payment is made delinquent by the formula. The text answers with a warning on the two statements before.

#### D-645
- **Decision:** The interest-free period (grace) is judged for each of the two balances by itself.
- **Chosen:** Ordinary purchases keep grace when their own part is paid, although the offer balance is carried.
- **Rejected:** The whole statement must be paid, as in the practice of the 2014 agency bulletin.
- **Rests on:** comment 54(a)(1)-1 allows either (read by the inspector as text).
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** two lines, no stored byte, and the result of most accounts with an offer.
- **Detail in:** `rate/text/FOR-INSPECTOR.md` fork 2; `rate/text-inspect/INSPECT.md` "The forks" 2
- **Note:** Case: $1,000 at a 0% offer, $99.99 of new purchases a month, $124.99 paid. As chosen the total interest by October is $36.27. If the whole statement had to be paid it would be $52.66. The inspector agrees, also because a wrong division of a payment then shows in the interest.

#### D-646
- **Decision:** In the last two cycles of a deferred-interest offer, a credit on the account is used first by new purchases of the offer.
- **Chosen:** The offer's debits first in the last two cycles; outside them the ordinary debit first.
- **Rejected:** The higher-rate debit always, as the draft had it.
- **Rests on:** author's reading of the purpose of 1026.53(b) (money not used belongs on the deferred balance then). A credit is not a payment, so the rule itself does not reach it.
- **Departs from the source?** no. It departs from the draft.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** one line.
- **Detail in:** `rate/text/FOR-INSPECTOR.md` fork 3 and "Changed against the source"; `rate/text-inspect/INSPECT.md` finding 4
- **Note:** Case (36.50%): $300 deferred on 10 January, $360 paid on 20 February, then an ordinary purchase of $50 and an offer part of $120 posted on 14 July, $60 paid on 29 July. As chosen no accrued interest is charged; the other order charges $14.15. The inspector agrees it is kinder but found no example that tests either order, and no stream has the case inside the last two cycles. Outcome pending.

#### D-647
- **Decision:** What is left of an offer at its end takes the interest-free status of the ordinary balance.
- **Chosen:** The kinder reading: it takes that status.
- **Rejected:** The joined money has no grace.
- **Rests on:** house rule with no source.
- **Departs from the source?** no. The inspector names no rule against it.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** one mark.
- **Detail in:** `rate/text/FOR-INSPECTOR.md` fork 4; `rate/text-inspect/INSPECT.md` "The forks" 4

#### D-648
- **Decision:** An offer that is refused is refused for good, and no later offer on the same account counts.
- **Chosen:** Refused for good.
- **Rejected:** A later offer may count.
- **Rests on:** house rule with no source. The page's reason: otherwise whether a second offer counts would depend on when the first was judged.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** one state.
- **Detail in:** `rate/text/FOR-INSPECTOR.md` fork 5 (example T31)

#### D-649
- **Decision:** An account whose ordinary rate is 0 gets no offer, deferred interest included.
- **Chosen:** No offer unless its rate is lower than the account's rate; an offer named at the ordinary rate is refused too.
- **Rejected:** Allow a deferred-interest offer on an account at rate 0.
- **Rests on:** house rule; comment 53-4 would treat equal rates as one balance (author's reading).
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** one comparison.
- **Detail in:** `rate/text/FOR-INSPECTOR.md` fork 6; `rate/text/NOTES.md` section 1 rows 14 and 15

#### D-650
- **Decision:** Where a time-signal record (TICK, which drives the settlement steps) is missing, the card year's order of work departs from the payment allocation rule against the cardholder.
- **Chosen:** Accept three cases: a payment made in the last two cycles counts in the cycle before; a late statement makes the two-cycle turn start a cycle late; a late step counts what the offer posted since as left on it.
- **Rejected:** A rule that avoids them. The inspector says no cheap one exists: the running payment total keeps no dates, and a late cut cannot be foreseen.
- **Rests on:** 12 CFR 1026.53(b)(1)(i) and comment 53(b)-2, read as text.
- **Departs from the source?** yes: in the first two cases, against the cardholder. No stream with a TICK at every midnight reaches them.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `rate/text/FOR-INSPECTOR.md` departures 1 and 2 and the paragraph after them (T26); `rate/text-inspect/INSPECT.md` "The hard places" 3
- **Note:** Inspector's cases at 24%: $225 paid on the first day of the last two cycles costs $53.54 more interest (late fees $107 against $25). A statement cut on 4 July costs $47.66 more (late fees $67.56 against $25). Part of the late fees in the first case is not the offer's doing.

#### D-651
- **Decision:** A purchase of the offer that posts in the last two cycles is not reached by the division of payments, which reads the last statement's balances.
- **Chosen:** By the last statement's balances: the payment covers the ordinary part first.
- **Rejected:** By the balances of the day the payment is credited, which would give it all to the offer.
- **Rests on:** comments 53-2 and 53-2.ii, read as text, which allow both.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `rate/text/FOR-INSPECTOR.md` case 3 (T23); `rate/text-inspect/INSPECT.md` end of "The forks"
- **Note:** It can cost the whole accrued interest, and it happens in ordinary streams. Inspector's case: $600 deferred, $150 more posting on 14 July, $500 paid on 20 July. $150 of the offer stay unpaid and $62.66 accrued interest is charged; by the day-of-crediting reading it is 0. The inspector says this deserves more weight than the page gives it.

#### D-652
- **Decision:** The minimum payment goes to the balance with the lowest rate first.
- **Chosen:** Lowest rate first.
- **Rejected:** Dearer balance first.
- **Rests on:** comment 53-1 leaves the minimum to the issuer. Practice rests on agreements of 2016 to 2019 that neither the text's author nor the inspector opened.
- **Departs from the source?** no. It is the least favourable order by rate that the section allows. The design leaves out the comment's words "consistent with applicable law and regulatory guidance"; the general rules page has them.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `rate/text/FOR-INSPECTOR.md` case 4 (T3); `rate/text-inspect/INSPECT.md` "The forks" and "Outside sources"
- **Note:** Inspector's case: $1,000 at 0%, the cardholder pays only the $99.99 of new purchases. The first $25 goes to the offer, the purchases lose grace and interest is $65.44; dearer first it is $42.55. It surprises, since the cardholder has paid "all purchases"; the interest-free amount on the statement is what protects them. The inspector asks the specialist for a present agreement.

#### D-653
- **Decision:** A purchase requested on the evening before an offer's period, whose amount arrives inside it, gets no offer.
- **Chosen:** Dated by the request.
- **Rejected:** Dated by the day the amount arrives.
- **Rests on:** comment 55(b)-4, read as text, which dates it by the amount.
- **Departs from the source?** yes: the comment would date it by the amount.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `rate/text/FOR-INSPECTOR.md` paragraph after case 4; `rate/text-inspect/INSPECT.md` "Outside sources"

#### D-654
- **Decision:** The statement at the end of a deferred offer shows an offer balance of 0 and the accrued interest charged, and does not show the balance on which that interest was computed.
- **Chosen:** As the text stood: the figure is not shown.
- **Rejected:** Show it.
- **Rests on:** comment 7(b)-1.ii, read as text. Comments 7(b)-1.ii and -1.iii also want the deferred balance and its accrued interest under names of their own, which the text follows.
- **Departs from the source?** yes, on the inspector's reading: the comment wants the deferred balance included in the balance subject to interest in the cycle the interest is charged.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `rate/text-inspect/INSPECT.md` finding 7, last point
- **Note:** The inspector's smallest change is only that the design say the figure is not shown (examples T33 and T17). Not blocking. Outcome pending.

#### D-655
- **Decision:** Interest already accrued on goods that are later returned is not settled in the second-rate text, because no refund exists yet under it.
- **Chosen:** Leave it to the refunds work; the design names the choice and recommends giving the interest back.
- **Rejected:** Decide it in this text, as the working reading (give it back) would suggest.
- **Rests on:** Regulation Z is silent.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `rate/text/FOR-INSPECTOR.md` fork 8; `rate/text-inspect/INSPECT.md` "The forks" 8
- **Note:** Case from the decision draft: $600 for 151 days carries $59.57. The inspector agrees it is rightly left to refunds.

#### D-656
- **Decision:** Engineering choices of the second-rate text: how offer days, records and test data are laid out (this project only).
- **Chosen:** Offer days counted as calendar (epoch) days; status bytes placed by the author; a first offer statement record for the closing day before the period; one combined invariant (check) for the statement amounts; invented generator settings; no run may change into or out of this version.
- **Rejected:** Days of the run; three single invariant lines, which accept a wrong table; not stated for the rest.
- **Rests on:** house rule with no source (engineering).
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `rate/text/FOR-INSPECTOR.md` "Changed against the source", "Claims to check", fork 7
- **Note:** Two floors of the offer test set rest on one case each, so a change of the generator can empty them. The inspector found that new ids must all move at the merge.

### Third issue: stand-in completed text (version 17)

#### D-657
- **Decision:** The text of stand-in completed (the card network answering for a late card issuer, over several days and with late answers) was inspected and was not to be merged until two requirement lines change.
- **Chosen:** Do not merge yet; a fix round was sent. B1: an old line and a new one disagree on whether a report naming a wrong amount marks the approval as reported. B2: one check does not say as of when an amount is taken, so it can fail a correct program.
- **Rejected:** Merge as it stood.
- **Rests on:** inspection with a third model that agrees with every example, the author's 100 vectors and both models; rule books read as text; no statement contradicted by a source.
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian (fix round sent)
- **Cost to reverse:** not stated in the page
- **Detail in:** `standin2/text-inspect/INSPECT.md` B1, B2, N1 to N8; `vfinal/FOR-FIX-ROUNDS.md`
- **Note:** Outcome pending. The inspector would have chosen none of the twelve forks differently. Weaknesses: 16 of the author's 55 planted wrong programs pass every invariant; seven more errors of the inspector in the late answer pass every example (N2); the inspector proposes a cheap extra invariant (N3). The inspector says one invariant does see a late yes that reserves nothing, against the text (N1). No Rust was written or run by the author.
- **Overtaken by D-854**

#### D-658
- **Decision:** In stand-in the network's limits add up over up to four days of issuer silence, not afresh each day (the case and price of the written text).
- **Chosen:** Add up over a block of days.
- **Rejected:** Limits that start again each midnight.
- **Rests on:** the printed four-day tables for debit cards in Mastercard Transaction Processing Rules 2.2.2, read as text. Against it: the global text calls the limits daily and covers credit.
- **Departs from the source?** yes: for credit the manual says "daily".
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** cheap; three bits fall free.
- **Detail in:** `standin2/text/FOR-INSPECTOR.md` fork 1; `standin2/text-inspect/INSPECT.md` "The twelve forks" 1
- **Note:** Case: four silent days, three requests of $200 a day: $1,600 allowed with daily limits, $600 here. For the specialist (inspector): do the stand-in limits of a US credit card start again each day?

#### D-659
- **Decision:** One answer from the issuer in time ends the running stand-in count at the next midnight.
- **Chosen:** End at the next midnight.
- **Rejected:** The count runs on; or it ends at once.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** moderate; no stored byte, other results.
- **Detail in:** `standin2/text/FOR-INSPECTOR.md` fork 2; `standin2/text-inspect/INSPECT.md` fork 2
- **Note:** Case: Monday the issuer is slow twice ($400), then answers; silent Tuesday to Thursday. Those three days have $600 here and $200 if the count ran on. If it ended at once, four requests on a slow day could come to $800 instead of $400. For the specialist: does contact with the issuer reset the count?

#### D-660
- **Decision:** After day 4 of a silence a new stand-in count starts although the issuer is still silent.
- **Chosen:** Start again.
- **Rejected:** No new start.
- **Rests on:** nothing read; the printed tables end with day 4.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** cheap.
- **Detail in:** `standin2/text/FOR-INSPECTOR.md` fork 3
- **Note:** Case: ten silent days allow $1,800 for requests of $200 here, and $600 without the new start. Safer for the cardholder without it, worse for the issuer. For the specialist: what happens on day 5?

#### D-661
- **Decision:** Stand-in limits never fall from one day of a block to the next, and all their figures stay invented.
- **Chosen:** A run with falling limits is refused; this is recorded as a house rule against one printed table.
- **Rejected:** Allow a lower day, as Canada's printed debit table has (6 approvals on day 3, 5 on day 4).
- **Rests on:** Mastercard Transaction Processing Rules 9 June 2026, read as text. Debit tables for days 1 to 4 are printed for the United States, Asia/Pacific, Canada, Europe and Latin America, as lowest limits; nothing is printed for a US credit card.
- **Departs from the source?** yes: from Canada's debit table.
- **Who decided:** coordinator's working reading, not yet seen by Julian (rulings page, corrected 30 December 17:50)
- **Cost to reverse:** not stated in the page
- **Detail in:** `standin2/RULINGS-STANDIN2.md` "Corrected after the stand-in text"; `standin2/text/FOR-INSPECTOR.md` first section
- **Note:** An earlier page of the coordinator said the tables were printed for the United States only. That was wrong and is corrected.

#### D-662
- **Decision:** The issuer is assumed to be told at once that its answer came too late.
- **Chosen:** It is told.
- **Rejected:** It is not told and believes in its own yes.
- **Rests on:** nothing read; no source.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** one more response code, 13, and a rule that frees the credit.
- **Detail in:** `standin2/text/FOR-INSPECTOR.md` fork 5
- **Note:** If it is not told, it reserves credit also for purchases the network refused, until a report corrects it. The author puts this and the next fact first, since they decide whether the late-yes rule can stand. For the specialist: is the issuer told, and by which message?

#### D-663
- **Decision:** The issuer is assumed to be told, at the same time, what the network answered.
- **Chosen:** It is told.
- **Rejected:** Told only that it was late, so it must hold on every late yes or on none.
- **Rests on:** nothing read; no source.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `standin2/text/FOR-INSPECTOR.md` fork 6; `standin2/text-inspect/INSPECT.md` "Hard places" 3
- **Note:** Case: $500 of credit left, a late request, then $400. Holding on every late yes refuses the $400 for a $250 purchase that never took place (network no, issuer yes). Holding on none approves $400 after a $200 that both approved, $100 over the limit when the report comes. If the issuer is told only of lateness and holds on none, the late-answer record is not needed.

#### D-664
- **Decision:** A late yes from the issuer holds credit at once only where the network had also approved.
- **Chosen:** Hold where the network said yes, nothing where it said no.
- **Rejected:** Hold on every late yes, or on none.
- **Rests on:** house rule, resting on the two unproven facts that the issuer is told it was late and what the network answered.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** cheap in the layout, costly in results.
- **Detail in:** `standin2/text/FOR-INSPECTOR.md` fork 7; `standin2/text-inspect/INSPECT.md` fork 7
- **Note:** Case: $500 left. $200 approved by both, then $400 is refused, rightly. $250 refused by the network and approved late, then $400 is approved, rightly. No other option gives both. The inspector: right if the two facts are true.

#### D-665
- **Decision:** A network report that names another amount than the request counts for nothing.
- **Chosen:** No hold is made, and the purchase is marked as unreported when the count ends.
- **Rejected:** Hold the reported amount.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** cheap.
- **Detail in:** `standin2/text/FOR-INSPECTOR.md` fork 8 and claim 6; `standin2/text-inspect/INSPECT.md` fork 8
- **Note:** Case: $150 reported for a $200 purchase; the other way holds $200 and hides the difference. Price: a damaged message costs the hold until then. Where the two halves of one request disagree, the network's correct report is disregarded as well, which the draft did not name (version 6's example S39 changes). The inspector: a specialist may say a bank would post what the report says and query it.

#### D-666
- **Decision:** When a stand-in count ends, the issuer compares number and sum with the network's, marks what it was never told and repairs nothing.
- **Chosen:** Compare and mark only; a difference does not fail the run; the mark stays even if the report arrives later.
- **Rejected:** Also reserve credit for the unreported approval.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** cheap.
- **Detail in:** `standin2/text/FOR-INSPECTOR.md` fork 9, claim 5 and "Changed against the draft"; `standin2/text-inspect/INSPECT.md` fork 9 and "Hard places" 7
- **Note:** Case: $200 and $100 approved, the report of the $200 lost: one difference, one mark, and $200 of credit stays unreserved until the charge arrives. The page says a bank would probably hold it; the inspector says most banks would, and that repair would hide the failure under test. A difference can also arise with no report lost (a late report, a long silence).

#### D-667
- **Decision:** A late answer has no effect once the next hourly settlement step has passed.
- **Chosen:** No effect; the credit is held only when the report comes.
- **Rejected:** Act on it.
- **Rests on:** the hourly step of the card year, not any payment system.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** moderate, a mark on the approval.
- **Detail in:** `standin2/text/FOR-INSPECTOR.md` fork 10
- **Note:** Case: a request at 09:59:55 answered at 10:00:04. With answers ten seconds late this meets about one in 360.

#### D-668
- **Decision:** The network reports its stand-in refusals to the issuer as well as its approvals.
- **Chosen:** Report them; the report marks the declined request and changes no credit figure.
- **Rejected:** Report approvals only, as the draft had it.
- **Rests on:** nothing read; no source.
- **Departs from the source?** not stated in the page. It departs from the draft.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** cheap.
- **Detail in:** `standin2/text/FOR-INSPECTOR.md` fork 11 and "Changed against the draft"; `standin2/text/NOTES.md`
- **Note:** It costs no stored byte, and it is what would be needed if the two unproven facts turn out otherwise.

#### D-669
- **Decision:** An issuer whose account stands at its limit on the number of requests gives a late no, also for the last request it would have allowed.
- **Chosen:** A late no; the credit is held when the report comes.
- **Rejected:** A late yes for that last request.
- **Rests on:** room on the account record: the count does not say which request was the last.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** expensive.
- **Detail in:** `standin2/text/FOR-INSPECTOR.md` fork 12 and claim 4; `standin2/text-inspect/INSPECT.md` fork 12
- **Note:** Case: a limit of one request, and that one is late: in time a yes, late a no. The draft said the approximation errs both ways; the author says it errs one way only, never turning a refused request into a yes. The inspector calls it the least natural of the twelve and the dearest to reverse, with small harm.

#### D-670
- **Decision:** An answer in time counts as the issuer being back only when it is not a repeat or an overtaken request.
- **Chosen:** Only a request number the network has not yet passed marks the block.
- **Rejected:** Every answer in time marks it.
- **Rests on:** house rule: the network cannot tell a repeat from an overtaken request, and a repeat changes nothing.
- **Departs from the source?** not stated in the page. The draft left this open.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `standin2/text/FOR-INSPECTOR.md` claim 3 (example S94); `standin2/text/NOTES.md`
- **Note:** An overtaken request in time is answered by the issuer and does not mark the block.

#### D-671
- **Decision:** The text offers no change from version 6 to stand-in completed inside a running year, although one looks possible.
- **Chosen:** Not offered; the text states what a text that offers it must state.
- **Rejected:** Offer it; or call it impossible, as the draft did.
- **Rests on:** inferred: the changed account byte is 0 at a midnight barrier (a saved point between records) later than the first one.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `standin2/text/FOR-INSPECTOR.md` claim 7; `standin2/text/NOTES.md`; `standin2/text-inspect/INSPECT.md` N6
- **Note:** The inspector: the year-change text's condition that a byte keep its meaning is not met by the layout, only by the value 0. The year-change fix round has since widened that condition; the sentence at design line 302 was sent to this text's fix round. Outcome pending.

#### D-672
- **Decision:** A card-verification check that fails on a late request never ends a silence; the text also says so for a request in time.
- **Chosen:** As written: an open block is not marked by such a refusal, whatever the answer time.
- **Rejected:** In time, the issuer's refusal counts as an answer and marks the block, as the text's own house rule and the card-presentation text say.
- **Rests on:** inferred from the two texts.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `standin2/text-inspect/INSPECT.md` N4
- **Note:** The inspector's smallest change is to limit both sentences to late requests. Outcome pending.
- **Overtaken by D-855**

#### D-673
- **Decision:** A run that raises only one stand-in limit, for day 1, is refused.
- **Chosen:** Limits not named keep their defaults, and a later day lower than an earlier one is refused.
- **Rejected:** Carry the raised figure to the later days.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `standin2/text-inspect/INSPECT.md` N7
- **Note:** Case: a user who sets only the day-1 sum to $800 is refused over a $750 figure never given. The inspector asks for one sentence in the design. Outcome pending.

#### D-674
- **Decision:** Engineering choices of the stand-in completed text (this project only).
- **Chosen:** New files beside version 6's instead of extending them; eleven older lines that compare a whole mark byte keep their text, with one paragraph saying how to read them; lists of versions extended by one sentence.
- **Rejected:** Extend version 6's files; edit the eleven lines; edit some 70 lines in each of ten lanes.
- **Rests on:** house rule with no source (engineering).
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `standin2/text/FOR-INSPECTOR.md` "Changed against the draft"; `standin2/text/NOTES.md`
- **Note:** The inspector calls the two devices unusual and says they work.

#### D-675
- **Decision:** Two wrong ways of treating the card issuer's late answer pass every test the stand-in text has, and the inspector asks for five more worked examples.
- **Chosen:** Add five short example streams (E1 to E5) that together catch all seven errors no example shows.
- **Rejected:** The examples as they stand.
- **Rests on:** the inspector's fourteen planted errors, run on the author's second model; the five streams played on three models, not worked by hand.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian (a recommendation of the inspector; no page read says it was taken)
- **Cost to reverse:** not stated in the page
- **Detail in:** `standin2/text-inspect/INSPECT.md` N2, "Hard places" 1, "What I ran", "Not verified"
- **Note:** Adds to D-657. Case: a place in the request log read modulo 16 lets a stale late answer confirm a newer purchase and hold credit for it; nothing catches it. A late answer stamped as in time but ignored is caught by nothing either. Also stated: nothing was built in Rust from the engine and proof parts, and the kill suites were run by nobody.
- **Overtaken by D-856**

### Third issue: changing version in a running year

#### D-676
- **Decision:** The text for changing version in a running year was inspected, was not to be merged as first written, and has had its fix round.
- **Chosen:** B1 (at least 20 old requirement lines untrue or saying the opposite of new ones, 16 of them for behaviour already held and tested) and N1 to N10 taken by the author. No rule of an account or of the network changed; one new line refuses a third version in one year.
- **Rejected:** Merge at the first head.
- **Rests on:** inspection with its own model: all values of examples J01 to J27 and 400 streams agreed. The area rests on no outside source.
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian (fix round sent)
- **Cost to reverse:** not stated in the page
- **Detail in:** `year-change/text-inspect/INSPECT.md`; `year-change/text/FOR-INSPECTOR.md` "Fix round"
- **Note:** This was the verdict on the first head. The second look at the fixed text says merge (D-685). The author's two models and examples come from one person. N9's extra invariant was refused as a repeat of an existing check; the inspector calls that sound.

#### D-677
- **Decision:** A running year may change from version 5 to 6 (stand-in), and the text now says exactly what the change keeps.
- **Chosen:** Offer it: the credit limit and the network's daily limits are kept in every case.
- **Rejected:** Leave the pair out.
- **Rests on:** house rule with no source; examples J02, J12, J31.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** low; take the pair out of a list.
- **Detail in:** `year-change/text/FOR-INSPECTOR.md` fork 1; `year-change/text-inspect/INSPECT.md` N1 and fork 1
- **Note:** In the first hour a repeated request that the issuer answers late can use up to $500 and five approvals of the network's daily limit, so a purchase may be declined, and a later one may pass that a whole year of version 6 declines. The first text claimed that nothing is approved that a whole year declines; the inspector showed this false with a $300 limit case, and it was corrected. Inspector: a real network would be given the open requests at the start.

#### D-678
- **Decision:** The change from 5 to 6 is offered only when no request waits for settlement (price of reversing now stated).
- **Chosen:** Only at such a point.
- **Rejected:** A change in the middle of a processing window.
- **Rests on:** house rule with no source (examples J06).
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** low; the rules already say what would happen.
- **Detail in:** `year-change/text/FOR-INSPECTOR.md` fork 2
- **Note:** Case: the network could otherwise approve a request the issuer has already passed over, and the purchase would reach the merchant.

#### D-679
- **Decision:** How the second part of a changed year learns the network's next request number.
- **Chosen:** At the first accepted time-signal record (TICK), even one that is ignored for settlement, the network's number is set to the issuer's.
- **Rejected:** Only "at least" the issuer's number (rulings page, "the greater of the two" in the draft), or only at a TICK that does settlement work.
- **Rests on:** house rule; the network's number can never be above the issuer's there, so the two forms give one result (the inspector confirmed it).
- **Departs from the source?** no. It differs in wording from the rulings page.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `year-change/text/FOR-INSPECTOR.md` departures 1 and 2 (example J09)
- **Note:** Tied to a TICK that does work, the step would never happen after an ignored one.

#### D-680
- **Decision:** The change of version in a running year lands directly on version 6, before reversal and clearing in parts.
- **Chosen:** Order of the line: 5, 6, the year change, 7, then the rest.
- **Rejected:** Land after versions 6 and 7 are merged, as the draft had it.
- **Rests on:** project order; no source.
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `year-change/text/FOR-INSPECTOR.md` "Changed against the source"; `vfinal/join/MERGE-ORDER.md`

#### D-681
- **Decision:** The pairs 1 to 2, 2 to 3 and 3 to 4 are judged: no other change of version than 4 to 5 and 5 to 6 is offered.
- **Chosen:** 3 to 4 meets the conditions and is not offered; 1 to 2 and 2 to 3 each fail a stated condition.
- **Rejected:** Offer 3 to 4.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** low, but test streams would have to be written.
- **Detail in:** `year-change/text/FOR-INSPECTOR.md` fork 9 and claim 6
- **Note:** The inspector agrees; it shows nothing new.

#### D-682
- **Decision:** Later areas mostly cannot come into a running year, and the rules now tell a possible change from an offered one.
- **Chosen:** A version whose saved state has no room for the new data cannot be changed into. Stand-in completed, tokens and kinds of authorization are possible, not offered; accounts opened in the year and limits by entry method are not possible.
- **Rejected:** Convert saved states, which gives up the claim that they are never converted.
- **Rests on:** house rule; the plan and drafts as they stood on 30 December.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian (table revised in the fix round)
- **Cost to reverse:** high.
- **Detail in:** `year-change/text/FOR-INSPECTOR.md` fork 10 and "which versions a year may change between"; `year-change/text-inspect/INSPECT.md` N8; `vfinal/FOR-FIX-ROUNDS.md`
- **Note:** The inspector's second look finds the table right except that stand-in completed is let in too easily (D-686). The fix round widened one condition: it now asks only that every value that can stand at the change point mean the same in the newer version. Sentences in four other texts become untrue; fixes sent to openings and stand-in completed, waiting for entry limits and tokens. Inspector: real portfolios always change mid-year; the answer is that this needs converted saved states.

#### D-683
- **Decision:** A year changes rules version once only.
- **Chosen:** A first run that was already changed once cannot be changed again; the command refuses it.
- **Rejected:** Allow 4 to 5 to 6 in one year and say why.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian (made in the fix round)
- **Cost to reverse:** not stated in the page
- **Detail in:** `year-change/text/FOR-INSPECTOR.md` "N1 to N10", N6; `year-change/text-inspect/INSPECT.md` N6 and "Second look" S2
- **Note:** The inspector calls the refusal sound: the first manifest would claim one version for a part that had two. S2: it is missing in the rules section, the engine section and the refusal table, and the text does not say what happens when the first run has no record of its applied versions, in which case the refusal is lost. Outcome pending.

#### D-684
- **Decision:** Engineering and proof choices of the year-change text (this project only).
- **Chosen:** Two manifests (run settings files), the second naming the first; the older one-manifest form stays; exactly one saved state of the first part is accepted; no version number of its own; no fresh start or planned kills of the second part; old lines narrowed to the one-manifest form; three run parameters; one check bounded between the change point and the first TICK.
- **Rejected:** One manifest for the year; dropping the old form; a wider exception for old saved states; a generator that writes a record version 4 rejects, so that the bytes show version 4 ran.
- **Rests on:** house rule with no source (test design).
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** two manifests high once runs are recorded; old form medium; one saved state none worth naming; no version of its own low; no fresh start low; the rejected record medium.
- **Detail in:** `year-change/text/FOR-INSPECTOR.md` forks 3 to 8, departures 3 to 5, "Fix round"
- **Note:** Stated limits: for 4 to 5 the bytes of a generated year cannot show that version 4 ran; from 5 to 6 they do only where a decision stands before the change point. A program that saves the step at every TICK and loses nothing is found by no check. The inspector agrees with the forks and notes that fork 8 is where most of the B1 finding came from.

#### D-685
- **Decision:** On a second look the fixed year-change text may be merged, and code work may start from it.
- **Chosen:** Merge; four smaller points remain (S1 to S4), none of which stops a builder of the rules.
- **Rejected:** Another fix round before merging.
- **Rests on:** the inspector's model: 1,104 example values, 80 vectors and 300 new streams with no difference. No Rust test has run at either head.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian (a recommendation; no page read says it was taken; here the inspector's verdict)
- **Cost to reverse:** not stated in the page
- **Detail in:** `year-change/text-inspect/INSPECT.md` "Second look, at `14d2f2ed`"
- **Note:** The four points were closed afterwards on the branch (`79daa218`, `year-change/text/FOR-INSPECTOR.md` "Second look"). Ten errors the inspector put into the new sentences were noticed by none of the author's checks, so the new exit codes and refusals are held by reading alone until tests exist. S3: the list of sentences in other texts that become untrue is short (the reversal and parts text and its copies). S4: one error message is no longer stated for the usual case.

#### D-686
- **Decision:** Whether a year could change from version 6 into stand-in completed during an outage.
- **Chosen:** Only with a rule for an outage that spans the change; not offered. The author took the inspector's point after the second look.
- **Rejected:** "Possible, not offered", as the fixed text first stood, because the changed account value 0 means the same in both versions.
- **Rests on:** the inspector's reading of both texts: in version 6 a count of 0 says nothing was approved today, in stand-in completed the whole byte 0 says no silent days are running.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `year-change/text/FOR-INSPECTOR.md` "Second look"; `year-change/text-inspect/INSPECT.md` S1
- **Note:** Case: an outage spanning the change starts again on day 1, and approvals from before the change would be called wrong by one of stand-in completed's checks. Nothing offers this pair today.

### Third issue: accounts opened during the year (version 18)

#### D-687
- **Decision:** The inspection of the version 18 text (accounts opened during the year) says do not merge it yet.
- **Chosen:** DO NOT MERGE, with 3 blocking and 10 non-blocking findings. No rule and no stated value of version 18 is found wrong.
- **Rejected:** Merging the text as it stands.
- **Rests on:** the inspection: the inspector's own model agrees with all 37 examples, all 160 vectors and both of the author's models on 1,500 random streams.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the reviewer, taken by the coordinator, not yet seen by Julian (a later page shows a fix round)
- **Cost to reverse:** not stated in the page
- **Detail in:** `openings/text-inspect/INSPECT.md`; `vfinal/FOR-FIX-ROUNDS.md`
- **Note:** Outcome pending. Blocking: the line on when versions 7 and 18 agree (D-696), the price of the main choice (D-688), and an inherited gap from version 7 (no requirement line says when an approval's hold period starts). The inspector also says: the stated need on stand-in (the network answering for a late issuer) contradicts version 6, where an advice for an account not yet open makes an approval with a hold that counts from the opening; two wrong programs that matter (a wrong issuer not looked at until the account is found; a repeated opening that adds its limit) pass all 37 examples; 28 planted wrong facts in the documents went unnoticed by the scripts.
- **Overtaken by D-858**

#### D-688
- **Decision:** A new account counts as open from the day on which the settlement step (the hourly batch job that posts purchases and cuts statements) after its opening finds it, whatever date the opening message carries.
- **Chosen:** The day of the finding step. A statement that falls before that day is not cut.
- **Rejected:** The date on the opening message.
- **Rests on:** house rule: payments get their day of receipt the same way, and a wrong date on a message would go unnoticed. 12 CFR 1026.5(b)(2)(i) read as text.
- **Departs from the source?** yes: a statement that the regulation asks for can be left out.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** moderate (the author): the date needs two bytes on the record slot the opening reaches, and the only two left are held for something else.
- **Detail in:** `openings/text/FOR-INSPECTOR.md` fork 1; `openings/text-inspect/INSPECT.md` finding 2 and "The nine forks" 1
- **Note:** The author marks this for a specialist first. The author's page says the two readings differ only after a day or more without the job; the inspector says that is wrong: one missed midnight time signal is enough, and so is none, if a message stamped 23:59 is read at 00:01 (opened 9 January, cycle day 10: the 10 January statement is left out). By his count, if settlement stops in the hour of an opening, one lost hour skips an owed statement for 0.14% of openings, a lost day for 3.3%, three days for 9.8%. Author's case: opened 31 December, cycle day 3, $100 bought 2 January, job down to 5 January: first statement 3 February ($25 due 26 February) instead of 3 January ($25 due 26 January, then a $25 late fee). The time from the real opening to the first statement can also pass a quarter year (1026.2(a)(4)). Third reading, not in the decision page: the message's day, held inside the finding step's window (two bytes on the authorization record). The inspector adds that 1026.52(a)(1) does speak of the day an account is open, for the first-year fee limit only, which the text says the regulation does not. Outcome pending. The fix round has since rewritten the author's page: the reading is kept, the third one is added and the one-missed-run case is stated (`openings/text/FOR-INSPECTOR.md` fork 1); no inspection of the fix was read.
- **Overtaken by D-857**

#### D-689
- **Decision:** A new account's first statement is never cut on the opening day itself.
- **Chosen:** No statement on the opening day; the inspector agrees.
- **Rejected:** Cut one on the opening day when it is the account's cycle day (the day of the month on which its statement is cut).
- **Rests on:** house rule: the regulation leaves the length of the first cycle open.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** cheap, one comparison.
- **Detail in:** `openings/text/FOR-INSPECTOR.md` fork 2; `openings/text-inspect/INSPECT.md` "The nine forks" 2
- **Note:** Case: opened 10 January at 14:00, cycle day 10, buys $100. Taken: statement of 10 February after 31 days, $25 due 5 March. Otherwise: a statement for ten hours on 10 January, $25 due 5 February.

#### D-690
- **Decision:** The first billing cycle of a new account has no least length, so it can be one day long.
- **Chosen:** No least length.
- **Rejected:** A least length, for example seven days.
- **Rests on:** house rule: no source names a length.
- **Departs from the source?** no (the inspector: lawful).
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** cheap.
- **Detail in:** `openings/text/FOR-INSPECTOR.md` fork 3; `openings/text-inspect/INSPECT.md` "The nine forks" 3
- **Note:** Case: opened 9 January, cycle day 10, buys $100: statement on the 10th, $25 due 5 February. With a seven-day least length the first statement is 10 February. The inspector says issuers would usually carry such a short cycle into the next one. The due day stays 22 to 25 days after the cut.

#### D-691
- **Decision:** A short first cycle does not lower the first minimum payment or the first late fee.
- **Chosen:** Same amounts as after any statement.
- **Rejected:** Reduce them for a short cycle.
- **Rests on:** house rule: the due day is as far away as after any statement. The inspector adds that the cap of the fee at the missed minimum already protects small balances.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** cheap, but a second formula.
- **Detail in:** `openings/text/FOR-INSPECTOR.md` fork 4; `openings/text-inspect/INSPECT.md` "The nine forks" 4

#### D-692
- **Decision:** A purchase requested before the account opened stays declined, but a charge or a payment that arrives before the opening is booked and shown on the first statement.
- **Chosen:** Keep the decline; book the charge and the payment.
- **Rejected:** Refuse charges and payments that arrive before the opening, which could lose a claim because two messages changed places.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** cheap.
- **Detail in:** `openings/text/FOR-INSPECTOR.md` fork 5; `openings/text-inspect/INSPECT.md` "The nine forks" 5
- **Note:** The inspector agrees for the card year. A real issuer would hold such a charge in suspense and return such a payment.

#### D-693
- **Decision:** Versions 1 to 7 keep the fault that, after missed settlement steps, a new account can get a statement for a day before it opened.
- **Chosen:** Fix it from version 18 only; recorded results never change.
- **Rejected:** Change the earlier versions.
- **Rests on:** house rule (recorded results of earlier versions do not move).
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `openings/text/FOR-INSPECTOR.md` fork 6 and departure 3; `openings/text-inspect/INSPECT.md` hard place 1
- **Note:** The fault costs more than the draft said: in one example the account pays a $25 late fee on a statement for the day before it opened, two such statements can be cut at once, and a request limit's count can be set back so that a forbidden request is approved. The card year's generator opens all accounts before the year there, so only hand-made streams show it.

#### D-694
- **Decision:** A run that is already under way cannot change into version 18.
- **Chosen:** Refuse the change. A stored opening day of 0 means "no settlement step has found the account open yet", and an account open before the year holds 1.
- **Rejected:** Allow the change. With 0 read as "before the year" the old fault stays; to allow it the change would have to read earlier messages again.
- **Rests on:** house rule: an earlier table holds 0 for accounts open for months, and a statement owed would be lost.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** a design of its own (the author). The inspector: one spare mark on the authorization record would do it, at the cost of a byte not allotted, a changed intake, weaker checks for old accounts and one remaining gap.
- **Detail in:** `openings/text/FOR-INSPECTOR.md` departures 1 and 2 and fork 7; `openings/text-inspect/INSPECT.md` hard place 2
- **Note:** The year-change work agrees that the change is not offered (`year-change/text/FOR-INSPECTOR.md`). One sentence of this text that knows only the change from 4 to 5 went to its fix round (`vfinal/FOR-FIX-ROUNDS.md`); outcome pending.

#### D-695
- **Decision:** Version 18 leaves out the ability-to-pay check, the disclosures given at account opening, and closing or reopening an account.
- **Chosen:** Leave them out; each could be added later.
- **Rejected:** Model them.
- **Rests on:** 12 CFR 1026.51(a) and 1026.6, read as text. Closing an account is on the confirmed "never" list.
- **Departs from the source?** yes: 1026.51(a) asks for the check and 1026.6 for the disclosures.
- **Who decided:** author's fork, not yet seen by Julian (the ability-to-pay part is already the coordinator's working reading, D-416)
- **Cost to reverse:** each is an addition.
- **Detail in:** `openings/text/FOR-INSPECTOR.md` fork 8; `openings/text-inspect/INSPECT.md` "The nine forks" 8
- **Note:** The inspector says the limit on fees in the first year (1026.52(a)) belongs on this list too; late fees are exempt from it.

#### D-696
- **Decision:** The text states exactly when version 7 and version 18 give the same statements.
- **Chosen:** A condition wider than the draft's: the draft's (all accounts open before the first time signal, none missing) is enough but not needed.
- **Rejected:** The draft's condition.
- **Rests on:** the author's and the inspector's models.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `openings/text/FOR-INSPECTOR.md` departure 4; `openings/text-inspect/INSPECT.md` findings 1 and 8
- **Note:** The inspector says the requirement line as worded promises too much (false on 32 of 1,500 streams if read one way) and the design claims too much. The exact form is "no account has a cycle day that is its opening day, when a step closes it, or a day the finding step closes". Outcome pending.

#### D-697
- **Decision:** For interest, an account is open on a closed day when that day is its stored opening day or later.
- **Chosen:** Change version 8's section 6.2 and its example E49 to say so.
- **Rejected:** Version 8's present rule: an account opened in a window whose step closes several days counts as open on all of them.
- **Rests on:** version 18's opening day.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v8/FOR-FIX-ROUND.md`; `openings/text/FOR-INSPECTOR.md` "Needs"; `openings/text-inspect/INSPECT.md` findings 6 and 7
- **Note:** Outcome pending. The inspector says the requirement line `INTEREST-030` also states the old rule and was missed, and that other text branches carry the same lines. In E49 a sum of 3,000 becomes 1,000.

#### D-698
- **Decision:** Version 18 project matters: how the test world opens accounts, and which stored bytes and numbers the version takes.
- **Chosen:** One account in ten opens during the year and one in ten of those on or beside a hard day; no hard day is promised in each world; the opening day takes account-record bytes 30 and 31; no new record kind, slot kind or response code.
- **Rejected:** The draft's promise of an opening on every hard day, which would make one account's opening depend on the others.
- **Rests on:** house rule; the shares are invented defaults, not market figures.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** a setting, for the shares.
- **Detail in:** `openings/text/FOR-INSPECTOR.md` departures 6 and 7, fork 9 and "Numbers taken"; `vfinal/ALLOCATION.md` (the section on bytes 30 to 32)
- **Note:** The same ids are taken by many other text branches and must be renumbered at the merges. The text gives due days 22 to 25 days from the cut where the draft said 23 to 26; the author calls it the same count.

### Third issue: acquirers text (version 19)

#### D-699
- **Decision:** A charge that names another shop than the approved one is not marked on the approval; only the incoming file shows it.
- **Chosen:** No mark: the charge is posted, and the byte given for the mark goes back to free.
- **Rejected:** Give the operator that sees both shops two bytes held for a later area and move that area's field; or compare only the banks.
- **Rests on:** The write permissions in the code of the base (read as text): no permitted writer can both see the shop and write the byte.
- **Departs from the source?** no
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** A change of two write masks and one later page; cheap before that area's text is final and dear after it.
- **Detail in:** `acquirers/text/FOR-INSPECTOR.md` "First: who may write what" and fork 1; `acquirers/text/NOTES.md`; `vfinal/ALLOCATION.md` "Acquirers after its text"
- **Note:** Case: 100.00 approved at shop 77 and charged by shop 78 through its own bank: the cardholder pays, the bank of shop 77 is owed, and the table looks as if shop 77 had charged.

#### D-700
- **Decision:** For a charge that names another shop than the approved one, the approved shop's bank is owed the money, not the sender's bank.
- **Chosen:** The bank of the approved shop.
- **Rejected:** The bank that sent the charge.
- **Rests on:** The approval is the one record of who was meant; no source.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** One line of settlement and no byte; the bank positions around such charges move.
- **Detail in:** `acquirers/text/FOR-INSPECTOR.md` fork 2
- **Note:** Case: shop 78 charges 100.00, then shop 77's true charge comes and is dropped as a repeat: the approved shop's bank still gets the money. If only shop 78 charges, shop 77's bank is owed 100.00 it never asked for.

#### D-701
- **Decision:** A charge sent by the wrong bank is set aside as a rejected record until the right bank sends it.
- **Chosen:** Refuse it (the cardholder pays nothing if it never comes again, and the shop is not paid).
- **Rejected:** Post it at once and owe the sender or the right bank.
- **Rests on:** Transaction Processing Rules 2.18.1 (rejected clearing is corrected and sent again), read as text; nothing covers a wrong bank.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** One check.
- **Detail in:** `acquirers/text/FOR-INSPECTOR.md` fork 3
- **Note:** Case: 100.00 approved: never sent again, the cardholder pays 0; sent again in time, 100.00 go to the right bank. The author puts this and the next for a specialist first.

#### D-702
- **Decision:** A refund sent by the wrong bank is credited to the cardholder and marked.
- **Chosen:** Credit and mark it.
- **Rejected:** Refuse it, so the cardholder owes for goods that went back.
- **Rests on:** The regulation has the issuer credit a refund and names no such exception (12 CFR 1026.12(e)(2), taken as version 9 cites it).
- **Departs from the source?** no
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** One check and one bit.
- **Detail in:** `acquirers/text/FOR-INSPECTOR.md` fork 4
- **Note:** Case: 600.00 on the statement, all returned: credited, nothing is due; refused and never sent again, the cardholder owes 600.00 and a late fee of 25.00.

#### D-703
- **Decision:** A purchase request that comes through the wrong bank still counts toward the account's limit of requests a month.
- **Chosen:** It counts.
- **Rejected:** Do not count it, which lets a later right request through.
- **Rests on:** The order of the existing operators, and a request to the wrong card issuer already counts.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** The request limit's operator would have to know the shop's bank; its bytes stay.
- **Detail in:** `acquirers/text/FOR-INSPECTOR.md` fork 5
- **Note:** Case (limit 1): a first request through the wrong bank gets "no route"; a second, right one is then refused for the limit.

#### D-704
- **Decision:** A charge whose purchase request was never recorded is owed to an "unassigned" bank and stays there, even if the record arrives later.
- **Chosen:** Owed to no bank by name, for good. A refund is still booked to the bank of the shop the refund names.
- **Rejected:** Move the money when the record comes, which changes the net of a day that may be closed.
- **Rests on:** House rule.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian (the unassigned bank; "for good" and the refund rule are the author's)
- **Cost to reverse:** A second booking in settlement, which chargebacks would have to follow.
- **Detail in:** `acquirers/text/FOR-INSPECTOR.md` fork 6 and "Changed against the source"; `acquirers/RULINGS-ACQUIRERS.md` "Working"

#### D-705
- **Decision:** A bank's daily net belongs to the day of the settlement step that booked the money, not to the day stamped on the charge.
- **Chosen:** The step's day; the banks' days are closed as the last item of a step. When the midnight TICK is missing, the next step books the morning into the day before.
- **Rejected:** The stamped day, which opens closed days again.
- **Rests on:** House rule.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** More than one day per bank record.
- **Detail in:** `acquirers/text/FOR-INSPECTOR.md` fork 7 and "Claims to check" 7
- **Note:** Case: a charge stamped 23:50 that is read after midnight's step belongs to the next day. The missing-TICK effect is stated, not repaired.

#### D-706
- **Decision:** Smaller choices of the acquirers text (one entry for all).
- **Chosen:** Three banks by default with equal shares of the shops; each bank record stores its last closed day; the wrong-bank mark on a refund is a byte of its own; two added checks (on the last closed day, and that names, marks and nets do not move between barriers).
- **Rejected:** The draft: position and net only; a bit among the marks that settlement writes.
- **Rests on:** Invented (the bank count and shares); house rules.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** The bank count is a setting; the rest is not stated in the page.
- **Detail in:** `acquirers/text/FOR-INSPECTOR.md` fork 8 and "Changed against the source"

### Third issue: entry limits text (version 20)

#### D-707
- **Decision:** A virtual card (a second card number with its own limit) gets its amount back when a hold ends without a charge, and the stated price is corrected to 4,600 dollars a year on a card of 100.
- **Chosen:** Give it back. A merchant can get 46 approvals of 100 in a year, not 52, and the card never capped charges, only approvals.
- **Rejected:** Keep it used up.
- **Rests on:** Transaction Processing Rules (Mastercard) 2.8 (an approval counts as zero after its term), read as text. No source on real virtual cards.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** One condition in the settlement; needs a new rules version.
- **Detail in:** `entry-limits/RULINGS-ENTRY-LIMITS.md` "After the text"; `entry-limits/text/FOR-INSPECTOR.md` "differs" 1 and 2, fork 1
- **Note:** Case: card of 100, an order of 80 never ships. Giving back: 100 again after about a week; otherwise 20 left for the year. The author would ask a specialist about this first, with whether such a late charge can be sent back; the chargeback guide was not opened.

#### D-708
- **Decision:** Once reversals and clearing in parts (version 7) are in, the yearly figure for late charges on a virtual card is no bound at all.
- **Chosen:** State it: a merchant who reverses and later charges need not wait for a hold to end, and only the card's number of requests, the points and the credit limit remain.
- **Rejected:** The bound of 5,200 dollars a year that the rulings page and D-446 give.
- **Rests on:** house rule; worked in an example file against the version 7 text, by one program, not two.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `entry-limits/RULINGS-ENTRY-LIMITS.md` "After the text"; `entry-limits/text/FOR-INSPECTOR.md` "differs" 3

#### D-709
- **Decision:** Under the limits for purchases without proof of presentation, every such request that passes uses points, also when it is then declined for credit.
- **Chosen:** Points for every one.
- **Rejected:** Points only for approved ones.
- **Rests on:** house rule: there is no free byte where the issuer, who knows the answer, could record it.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** A byte in the issuer's part of the account; expensive.
- **Detail in:** `entry-limits/text/FOR-INSPECTOR.md` fork 2
- **Note:** Case: an account without credit gets 100 requests of 30 declined and its points are gone.

#### D-710
- **Decision:** The ceilings for one unproven purchase are 500 swiped, 200 typed, 1,000 on file and 500 dollars online, with 100 points a cycle.
- **Chosen:** These five values, as settings.
- **Rejected:** not stated in the page
- **Rests on:** Invented figures. The outside texts read (processing rules, security rules, a fact sheet on merchant minimums, 12 CFR 1026.12(b)) give no issuer's figure by entry method.
- **Departs from the source?** no
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** Settings.
- **Detail in:** `entry-limits/text/FOR-INSPECTOR.md` fork 3 and "What outside reading changed"
- **Note:** Case: a typed purchase of 250 is declined; ten purchases of 999.99 on file pass and the eleventh does not.

#### D-711
- **Decision:** Requests that stand-in answers (the card network, for a late issuer) stay outside the entry limits, so the most a thief can get in a cycle is 25,499.90 dollars.
- **Chosen:** Outside. The bound is 9,999.90 by points plus 500 a day on up to 31 days, and 19,999.80 within minutes across a cycle close.
- **Rejected:** Apply the limits to stand-in too. The earlier "below 10,000" was wrong.
- **Rests on:** Transaction Processing Rules (Mastercard) 2.2.2, United States part (a credit program's stand-in limits may not be below the network's defaults), read as text; the defaults were not opened.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** Cheap.
- **Detail in:** `entry-limits/RULINGS-ENTRY-LIMITS.md` "After the text"; `entry-limits/text/FOR-INSPECTOR.md` "differs" 8 and fork 4
- **Note:** Case: the points are used up, the issuer is silent, five typed purchases of 100 are all approved. Adds to D-444.

#### D-712
- **Decision:** A charge that arrives before the second half of its request (the record leg) stops the mark that lets a virtual card get money back.
- **Chosen:** No mark, so the card may keep a little used up.
- **Rejected:** Set the mark all the same: a merchant who charges first and asks afterwards would get the amount back every time.
- **Rests on:** house rule: better a cardholder loses a little than a merchant gains without end.
- **Departs from the source?** yes: a new rule beyond the source draft.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** One condition.
- **Detail in:** `entry-limits/RULINGS-ENTRY-LIMITS.md` "After the text"; `entry-limits/text/FOR-INSPECTOR.md` "differs" 4 and fork 5
- **Note:** Case: 40 approved, 10 charged, then the record arrives, all within one hour: 60 left, although 90 would be right.
- **Overtaken by D-864** (the mark is now read from the posted amount)

#### D-713
- **Decision:** When the two halves of a request say different things, the virtual card's amount is not repaired.
- **Chosen:** Defined but left wrong.
- **Rejected:** Keep what was taken, which no byte can hold.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** Four bytes of an approval.
- **Detail in:** `entry-limits/text/FOR-INSPECTOR.md` fork 6; `entry-limits/RULINGS-ENTRY-LIMITS.md` "Working"
- **Note:** Case: card of 100, one half says 1, the other 90, the hold ends: 189 left. The account's own credit still bounds each approval.

#### D-714
- **Decision:** A virtual card's amount left stops at 999,999.99 at the top and at the lowest value a 32-bit number can hold.
- **Chosen:** Two stops; the number never wraps around.
- **Rejected:** not stated in the page
- **Rests on:** house rule with no source.
- **Departs from the source?** yes: the upper stop is a new rule beyond the source draft.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** The page says there is nothing to gain by reversing it.
- **Detail in:** `entry-limits/text/FOR-INSPECTOR.md` "differs" 5 and fork 7; `entry-limits/RULINGS-ENTRY-LIMITS.md` "After the text"

#### D-715
- **Decision:** A charge on an account whose virtual card was never issued does not change the card's amount.
- **Chosen:** Nothing moves.
- **Rejected:** Count it, so that a card issued later starts with less than its limit.
- **Rests on:** house rule with no source.
- **Departs from the source?** yes: a new rule beyond the source draft.
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** One condition.
- **Detail in:** `entry-limits/text/FOR-INSPECTOR.md` "differs" 6 and fork 8; `entry-limits/RULINGS-ENTRY-LIMITS.md` "After the text"
- **Note:** Case: a wrong number, 5 charged all the same, a card of 100 issued afterwards: 100 left, not 95.

#### D-716
- **Decision:** Giving back to a virtual card is a rule of the version and has no on/off setting.
- **Chosen:** No switch.
- **Rejected:** A run setting "giving back: on", as the source draft lists.
- **Rests on:** house rule with no source.
- **Departs from the source?** yes: from the draft.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `entry-limits/text/FOR-INSPECTOR.md` "differs" 7

#### D-717
- **Decision:** While points are limited, a purchase overtaken on its way by a later-numbered one is refused, even when both are honest.
- **Chosen:** Refuse it, without using points.
- **Rejected:** Accept it: a thief then counts downwards and pays once.
- **Rests on:** house rule: there is no room for a list of request numbers already seen.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** A list of numbers seen, for which there is no room.
- **Detail in:** `entry-limits/text/FOR-INSPECTOR.md` fork 9; `entry-limits/RULINGS-ENTRY-LIMITS.md` "Working"; `vfinal/FOR-FIX-ROUNDS.md`
- **Note:** Case: request 8 arrives before request 7: 7 is declined. A pending front-of-path fix may change which requests move the request number. Outcome pending.

#### D-718
- **Decision:** No running year changes into version 20 or out of it.
- **Chosen:** No change during a year.
- **Rejected:** Define the step from version 12, with points from the first cycle close and open approvals without a mark. The step back would read a negative amount as a huge one.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `entry-limits/text/FOR-INSPECTOR.md` fork 10; `entry-limits/RULINGS-ENTRY-LIMITS.md` "Working"; `vfinal/FOR-FIX-ROUNDS.md`
- **Note:** A later page: the year-change table says no, because approvals of the first part lack their mark, and the reason is to stand in both texts at this text's fix round.

#### D-719
- **Decision:** A credit that the issuer gives (as in a dispute or chargeback) gives a virtual card nothing back.
- **Chosen:** Nothing back.
- **Rejected:** not stated in the page
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `entry-limits/RULINGS-ENTRY-LIMITS.md` "Working", later and neighbouring areas

#### D-720
- **Decision:** Engineering choices of the version 20 text (one entry for all).
- **Chosen:** Requirement lines marked as built (`[x]`) keep the mark although they now name a version no code has; giving back after a reversal is written as separate examples that wait for version 7.
- **Rejected:** Reset those marks to open, which the author says a strict reading of the marker rule would require, here and on the base.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `entry-limits/text/FOR-INSPECTOR.md` "Lines bounded or widened" and "Not verified"
- **Note:** 61 of 147 changed lines carry that mark. 18 of 56 planted misreadings pass every invariant. No Rust was run.

### Third issue: card numbers text (version 21)

#### D-721
- **Decision:** The text of card numbers (the record source turns a card number into its account) is written to build the lookup, and can be dropped whole if only checking is wanted.
- **Chosen:** Build it. The author read in the code that all of it can be done outside the engine; nothing was compiled.
- **Rejected:** Check only that the number belongs to the named account.
- **Rests on:** The engine's source code, read and not run.
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** Leave the branch out and keep the sentence that the pipeline never finds an account by a number; nothing else stands on version 21.
- **Detail in:** `card-numbers/text/FOR-INSPECTOR.md` "The point the coordinator has to decide"; `card-numbers/RULINGS-CARD-NUMBERS.md` "Working"
- **Note:** The author's page still asks for this decision; the rulings page records that the coordinator took it as an area to build. Adds to D-448.

#### D-722
- **Decision:** A second issue of the same token (stand-in card number) with another number has no effect: the first counts all year.
- **Chosen:** The first counts.
- **Rejected:** Let the later one replace it.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** Moderate: the number file would need entries that cancel others.
- **Detail in:** `card-numbers/text/FOR-INSPECTOR.md` "Forks taken" 1

#### D-723
- **Decision:** An instruction to end a token (a stand-in card number) ends it even when it names a different number of that token, and it leaves an entry without a number.
- **Chosen:** It ends the token.
- **Rejected:** Ignore an end with the wrong number; an end could then be lost unseen.
- **Rests on:** house rule with no source.
- **Departs from the source?** yes in part: the draft did not say what such an entry holds; a creation whose number is already taken leaves the same kind of entry.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** Small.
- **Detail in:** `card-numbers/text/FOR-INSPECTOR.md` "Forks taken" 2 and "Changed against the source"

#### D-724
- **Decision:** If one number is given to two accounts, the first account keeps it, and the second holder's purchases are charged to the first.
- **Chosen:** The first keeps it.
- **Rejected:** Reject the second creation (the program that rejects records cannot see the list).
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** Moderate.
- **Detail in:** `card-numbers/text/FOR-INSPECTOR.md` "Forks taken" 3 and "What no check sees"
- **Note:** Case: a purchase of 20.00 by the second holder is charged to the first. No check of the run sees it.

#### D-725
- **Decision:** A request with a card number nobody has uses nothing up and gets no answer.
- **Chosen:** The record is rejected (a dead letter) with no reply.
- **Rejected:** Answer "invalid card number", as a real issuer would.
- **Rests on:** house rule. The processing rules' section on declined card-not-present purchases was read as text; all of the list, file and refusals are house rules.
- **Departs from the source?** not stated in the page (the page says a real issuer answers)
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** Large: a response code and a place for strangers.
- **Detail in:** `card-numbers/text/FOR-INSPECTOR.md` "Forks taken" 4 and "The worked examples of version 12"
- **Note:** The author would ask a specialist about this first. Eight worked examples of version 12 come out otherwise, mostly because a number never issued gets no answer where version 12 answered code 9. Adds to D-451.

#### D-726
- **Decision:** A number file that is shorter than the last saved state says is refused at start, not rebuilt from the input.
- **Chosen:** Refuse to start.
- **Rejected:** Rebuild the list from the input.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** Small; no result changes.
- **Detail in:** `card-numbers/text/FOR-INSPECTOR.md` "Forks taken" 5

#### D-727
- **Decision:** No running year changes into version 21 or out of it.
- **Chosen:** Refused in both directions.
- **Rejected:** Allow it, giving every open account the number version 12 would compute (nothing would judge it).
- **Rests on:** house rule: accounts opened earlier would have no number.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `card-numbers/text/FOR-INSPECTOR.md` "Forks taken", last part; `card-numbers/RULINGS-CARD-NUMBERS.md` "Working"

#### D-728
- **Decision:** A card-number request that names an account is rejected, and a number leads to one account for the whole run.
- **Chosen:** A request is found by its number only; it gets no answer if it also names the account.
- **Rejected:** not stated in the page
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `card-numbers/RULINGS-CARD-NUMBERS.md` "Working"

#### D-729
- **Decision:** A request whose request number is past the run's last one is not looked up, whatever its card number.
- **Chosen:** Treat it as not found.
- **Rejected:** not stated in the page
- **Rests on:** house rule with no source.
- **Departs from the source?** yes: a change against the source draft.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `card-numbers/text/FOR-INSPECTOR.md` "Changed against the source"

#### D-730
- **Decision:** Card numbers resolved in front of the engine leave several things open, and the text says so.
- **Chosen:** Clearings, refunds and payments still name the account; numbers are not secret in the input; a number is never replaced; there is no limit or counter per number.
- **Rejected:** not stated in the page
- **Rests on:** house rule: a program step may not read a second slot.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `card-numbers/RULINGS-CARD-NUMBERS.md` "Working"; `card-numbers/text/FOR-INSPECTOR.md` "What no check sees"
- **Note:** No resolver has been built or tried.

#### D-731
- **Decision:** Engineering choices of the version 21 text (one entry for all).
- **Chosen:** The file's checksum covers the run and the entry's place; the source holds back records behind a checkpoint and restores after one pull; the start refuses a bad file before cutting outputs; one new error name (`CARD-E-NUMBERS`) outside the allotment; four earlier statements about the source and rejected records are opened again and said so.
- **Rejected:** The draft's "restore before the first record is asked for" and its reliance on the engine that nothing follows a checkpoint.
- **Rests on:** The engine's source code, read and not run.
- **Departs from the source?** yes: the checksum, the restore order and the holding back differ from the draft.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `card-numbers/text/FOR-INSPECTOR.md` "Changed against the source", "The four settled things", "Numbers taken"
- **Note:** No Rust was compiled and no cost was measured. The kill model is written from the engine's code and says nothing about the engine itself.

#### D-732
- **Decision:** The text of card numbers (the record source turns a card number into its account, in front of the engine) was inspected and is not to be merged as it stands, although no rule or example was found wrong.
- **Chosen:** DO NOT MERGE, with 4 blocking and 11 other findings. The four: 75 older test mutations have no meaning at version 21; a run component is now called twice where an old line says once; a second old line still says records pass unchanged; the new side file `numbers.bin` is missing from the lists of files of a run.
- **Rejected:** Merge as it stands.
- **Rests on:** an inspector's own model, which agrees with all 22 examples and both of the author's programs; engine code read; no Rust test run.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian (a recommendation of the inspector; no page read says it was taken)
- **Cost to reverse:** The page says all four repairs are changes of words; no rule, byte or example changes.
- **Detail in:** `card-numbers/text-inspect/INSPECT.md` "Verdict", B1 to B4, items 1 to 11
- **Note:** Outcome pending. Stated test gaps: nothing of the author's notices an issuer read modulo 100, only the low 32 bits of a number compared, or accounts mixed up beyond nine. The inspector found that kills and power cuts lose nothing, and that no engine change is needed. The text collides with the entry-limits text in 90 requirement ids.
- **Overtaken by D-869**

#### D-733
- **Decision:** An unknown card number gets no answer, and the inspector finds this less of a departure from real practice than the text says.
- **Chosen:** Keep the rejection without answer. The inspector's point: no declined request is ever answered on the outgoing feed here; what a stranger's request lacks is only the memory of it.
- **Rejected:** Answer "invalid card number" (value 14), which needs a place to remember it, a processing step that owns that place, the last free response code and an exception to one balance check.
- **Rests on:** network transaction rules of 9 June 2026: value 14 means invalid card number, and a merchant may not resend after it. The list and its refusals are house rules.
- **Departs from the source?** yes: a real issuer answers; here nothing is sent for any decline.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** The inspector: the most expensive of the four main decisions to reverse.
- **Detail in:** `card-numbers/text-inspect/INSPECT.md` "Hard places" 5 and "Forks"
- **Note:** Adds to D-725. What is lost: nobody sees how often numbers were tried.

#### D-734
- **Decision:** A message that ends a token (a stand-in card number) under another number of the same class ends it, and the inspector says a specialist would rather see the mismatch reported.
- **Chosen:** It ends the token, as written.
- **Rejected:** Report the mismatch; the inspector's cheap middle way is a count in the run's summary.
- **Rests on:** house rule; the message names both account and token.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `card-numbers/text-inspect/INSPECT.md` "Forks" 2
- **Note:** Adds to D-723. The inspector calls the choice defensible.

#### D-735
- **Decision:** The inspector would keep three other card-number choices, with the objection a specialist is likely to make.
- **Chosen:** A second issue of a token with another number is ignored; a number given to two accounts stays with the first; a side file that is too short stops the start.
- **Rejected:** Let a reissue replace the number; rebuild a short file from the input.
- **Rests on:** house rules.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** The inspector calls the short-file choice cheap to reverse.
- **Detail in:** `card-numbers/text-inspect/INSPECT.md` "Forks" 1, 3 and 5
- **Note:** Adds to D-722, D-724 and D-726. A specialist will object that a reissue normally replaces a number. The second holder's purchase charged to the first cannot happen at a real issuer and should be read as an attack, as the text says. Rebuilding a short file would hide a missing write to disk.

#### D-736
- **Decision:** The inspector proposes two more checks on the card-number list: one at start and one on the incoming records.
- **Chosen:** At start, the number of entries in the side file must equal the accounts and credentials in the table; and no accepted opening or credential record has a wrongly formed number.
- **Rejected:** The text's six invariants (checks) alone.
- **Rests on:** the inspector's runs: no false alarm on 11 streams.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian (a recommendation of the inspector; no page read says it was taken)
- **Cost to reverse:** not stated in the page
- **Detail in:** `card-numbers/text-inspect/INSPECT.md` "Hard places" 3, C1 to C3
- **Note:** A third check, that a refused record is kept as it came, is offered too. Sixteen of the author's 50 wrong programs pass his six checks.

#### D-737
- **Decision:** Two card-number requirement lines cannot both be met for a side file that is too long and also damaged, and the inspector says which should give way.
- **Chosen:** Read and check first, then cut the file.
- **Rejected:** Cut first and then read, as one line says; the other says a damaged file is left as it is.
- **Rests on:** reading of the text's own lines.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian (a recommendation of the inspector; no page read says it was taken)
- **Cost to reverse:** not stated in the page
- **Detail in:** `card-numbers/text-inspect/INSPECT.md` item 4
- **Note:** A normal start hides the clash; assembling the run without it does not. Outcome pending.
- **Overtaken by D-869**

### Third issue: statement completeness text (version 22)

#### D-738
- **Decision:** The inspection of the statement text (planned version 22) says do not merge it and do not start code from it.
- **Chosen:** DO NOT MERGE, with 5 blocking and 10 non-blocking findings. The arithmetic is right: all 68 examples worked from the text agree, and so do the models on 400 random streams.
- **Rejected:** Starting code from the text as it stands.
- **Rests on:** the inspection, with a model of its own written before the author's code was opened.
- **Departs from the source?** yes on two points it found (purchase date, and a sentence missing from one repayment notice).
- **Who decided:** recommended by the reviewer, taken by the coordinator, not yet seen by Julian (calls sent for the fix round)
- **Cost to reverse:** not stated in the page
- **Detail in:** `statement/text-inspect/INSPECT.md`
- **Note:** Outcome pending. B1 and B2 are in D-739 and D-740, B4 in D-741. B3 (two old requirement lines still give the old table size, so a generator built to them makes streams that do not start) and B5 (two lines and the drawn page disagree on the order of the page) are repairs of wording. Also asked: add the sentence that 1026.7(b)(12)(ii)(B) prescribes for the third repayment notice (needs a balance above ten million dollars), say that notices are shown even where exempt (b)(12)(v)(B), and name the one type of transaction the rate applies to. The Rust run was pending.
- **Overtaken by D-875**

#### D-739
- **Decision:** A correction of a wrongly charged late fee gives back exactly the interest the issuer's mistake caused, including the running cycle's, worked out by the program from the amount and the two days of the payment.
- **Chosen:** The exact rule, with its five needs: the stored statement holds the sums of the cycle after it; a moved payment is not counted twice; the amount and both days are stored; the sums are in the table at every restart point; a correction rewrites the account's running interest and interest-free state.
- **Rejected:** The draft's rule: the issuer names an interest amount within a bound, and the running cycle's interest stays with the cardholder.
- **Rests on:** 12 CFR 1026.10(c), read as text; the author's and the inspector's prototypes.
- **Departs from the source?** not stated in the page for the exact rule; the rule it replaces left part of the charges with the cardholder.
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** reversing to the exact rule later was put at two sums per cycle and another record layout. Carrying it out costs 16 bytes or more, and two repayment figures move off the stored statement.
- **Detail in:** `statement/FOR-FIX-ROUND.md` item 2; `statement/text/FOR-INSPECTOR.md` fork 1; `statement/text-inspect/INSPECT.md` B1
- **Note:** Outcome pending. Inspector: the rule is sound, equal to the cent in 348 of 348 cases against 95 of 380 for the old rule. Its limit: in cases where the account was in credit on some day, the cardholder sometimes owed less than without the mistake, by at most $71.97. The text must also settle a record whose second day has not come, an amount no payment had (the engine cannot see that) and a result below 0. No second model and no worked example yet. Case: $1,000 paid on time but entered two days late: the old rule leaves $7.33 with the bank. The record now rests on the bank's word for its dates.

#### D-740
- **Decision:** When a correction makes later late fees be judged again, the disputes rule applies: payments up to the next statement count, including late ones, and the interest-free period (grace) is given back.
- **Chosen:** The disputes rule in the same words (`DISP-090` to `-093`), with its trigger: judge again in the step that credits such a payment.
- **Rejected:** The text's own rule: count only what the original due test found, and do not give grace back.
- **Rests on:** house rule; Julian ruled this way for disputes (`rulings/RULINGS-LIST.md` 2.5, D9). The inspector: the regulation says nothing about which payments count.
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** changes the record, the stored layout, the judgement and about twenty examples (the inspector).
- **Detail in:** `statement/FOR-FIX-ROUND.md` item 3; `statement/text-inspect/INSPECT.md` B2; `statement/text/FOR-INSPECTOR.md` forks 2 and 5
- **Note:** Outcome pending. Without the trigger a fee that should fall later cannot be returned, and the checker reports faults. A corrected account then "owes no more" than without the mistake, not "the same"; the generosity applies to later fees only. Case: in one example a missing cent that came a day late would take $30 back under the disputes rule. Grace: because of a wrong fee the cardholder did not pay everything and lost the interest-free period; the old rule left $8.88. The coordinator expected the statement text to take the rule once the disputes text is finished.

#### D-741
- **Decision:** The statement page shows each purchase with the date the purchase was made, not the date it was posted.
- **Chosen:** The day of the request. The posting day still decides which statement the purchase is on.
- **Rejected:** The text's reading: show the posting day.
- **Rests on:** 12 CFR 1026.8(a)(1) and comment 8(a)-3.i, read as text.
- **Departs from the source?** no (the text's reading did; the posting day is allowed only for mail, internet, telephone and foreign purchases).
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page; the right date is already stored.
- **Detail in:** `statement/text-inspect/INSPECT.md` B4
- **Note:** Outcome pending. If both dates are printed, each must be named.

#### D-742
- **Decision:** A veto of the reversal of Julian's late-fee ruling would take out the correction and waiver machinery but keep the fuller statement page.
- **Chosen:** The waiver and correction record stays in version 22; the reversal is stated at the top of the decision page with the case against it.
- **Rejected:** Keep "a late fee is never waived or reversed" (D-006, D-017).
- **Rests on:** see D-461.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** a veto removes record kind 22, most of the new stored slot, the judgement of later fees and nine of its ten checks; the page and the repayment notices stay.
- **Detail in:** `statement/text/FOR-INSPECTOR.md` "First" item 1; `statement/RULINGS-STATEMENT.md`
- **Note:** Julian was told and has not answered. The text was written before the exact rule was taken, so the byte counts will change.

#### D-743
- **Decision:** A late fee that was waived still makes the next late fee the higher repeat fee, while a corrected one does not.
- **Chosen:** Waiver counts as a violation; correction does not.
- **Rejected:** The kinder rule: a waived fee does not count.
- **Rests on:** comment 52(b)(1)(ii)-1.i, read as text: it allows counting a waived fee and does not ask for it.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** one line and four examples.
- **Detail in:** `statement/text/FOR-INSPECTOR.md` fork 3; `statement/text-inspect/INSPECT.md` "Views on the forks" 3
- **Note:** Case: the next fee is $41 instead of $30. The inspector says a specialist may ask whether customers are told.

#### D-744
- **Decision:** Interest already charged on a waived late fee is not given back.
- **Chosen:** It stays; an issuer that wants to return it can send a correction.
- **Rejected:** Return it with the waiver.
- **Rests on:** house rule; a waiver is treated as a favour.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `statement/text/FOR-INSPECTOR.md` fork 4; `statement/text-inspect/INSPECT.md` "Views on the forks" 4
- **Note:** Case: 49 cents. The inspector calls it acceptable but says many banks would return it.

#### D-745
- **Decision:** The repayment estimates on a statement are worked from the account's own minimum-payment formula starting afresh, not from the minimum printed on that statement.
- **Chosen:** The formula. The figures are stored with the statement, so that every table comparison can find a wrong one.
- **Rejected:** Start from the printed minimum, which can contain a late fee. The draft stored no estimate.
- **Rests on:** 12 CFR 1026 Appendix M1, read as text.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `statement/text/FOR-INSPECTOR.md` departure 4 (second item) and fork 7; `statement/text-inspect/INSPECT.md` B1 item 3
- **Note:** Case: $1,000 gives 30 months at the minimum and $549.42 for the 36-month plan. The exact interest rule (D-739) needs the two stored repayment figures to move to the printed text, so they would no longer be checked in the table. Outcome pending.

#### D-746
- **Decision:** The 36-month payment shown on a statement is the least whole cent that repays the balance in 36 months.
- **Chosen:** The least cent that repays.
- **Rejected:** The nearest cent, as in Appendix M2 (same figure in 47 of 100 accounts).
- **Rests on:** Appendix M1's tolerance allows both; the choice is the house's.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `statement/text-inspect/INSPECT.md` non-blocking finding 7
- **Note:** The inspector asks for it to be named as a house rule.

#### D-747
- **Decision:** When a later fee or statement is judged again, what a correction found wrong counts as wrong from the start, and what a waiver or interest credit gave back counts only from the day it was given.
- **Chosen:** As stated; corrections and waivers are applied statement by statement, correction first, in the first step after the record arrives.
- **Rejected:** Treat the two the same way (four examples then fail).
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `statement/text/FOR-INSPECTOR.md` "Claims to check" 1 and 2; `statement/text-inspect/INSPECT.md` non-blocking finding 4
- **Note:** The inspector names two edges no example shows, both with money at stake: a waiver dated on the next statement's due day still counts (otherwise a $41 fee), and a credit given on a closing day counts in the amount then required (otherwise no fee where $30 should hold).

#### D-748
- **Decision:** Three points where the statement text corrects the draft's statements of fact: the "never repays" notice can occur, a negative 36-month saving is shown as 0, and the ceiling settings limit fee amounts only.
- **Chosen:** Keep the "never repays" notice for huge balances; show 0 for a negative saving; nothing limits how often an issuer waives.
- **Rejected:** The draft's claim that the notice cannot arise; the rulings page's wording of a ceiling on waivers and corrections.
- **Rests on:** the author's arithmetic; 12 CFR 1026.7(b)(12), read as text.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `statement/text/FOR-INSPECTOR.md` item 4
- **Note:** The "never repays" case starts at about $10.6 million at a 100% rate and $33 million at 24%, where the largest allowed amount cuts the minimum.

#### D-749
- **Decision:** The two run settings cap the late-fee amounts, not the number of waivers and corrections.
- **Chosen:** Ceilings on the fee amounts, confirmed.
- **Rejected:** A ceiling on waivers and corrections, as the statement rulings page words it.
- **Rests on:** the draft and the number allotment.
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `statement/FOR-FIX-ROUND.md` item 4
- **Note:** This settles the disagreement noted at D-479. `statement/RULINGS-STATEMENT.md` still has the old wording.

#### D-750
- **Decision:** Statement project matters: the house rules get their own series, and the test world's waiver and late-entry shares are invented.
- **Chosen:** House rules renamed from the request limit's series (HR-M) to HR-W; checks keep the name VM; examples lettered J.
- **Rejected:** Keep HR-M10 on.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `statement/FOR-FIX-ROUND.md` items 1 and 5; `statement/text/FOR-INSPECTOR.md` departure 2 and fork 9; `vfinal/ALLOCATION.md`
- **Note:** Item 5 of the fix page: most example tables were printed by one model and confirmed by the other, only about a third worked by hand first; the inspector later worked all 68 and all agreed.

### Third issue: chargebacks text (version 23)

#### D-751
- **Decision:** How much of its own credit the issuer takes back when the merchant refunds afterwards is not the same in two pages.
- **Chosen:** For chargebacks: only what refunds and credits together are above the posted amount.
- **Rejected:** The disputes inspector's rule: the lesser of the refund and the credit.
- **Rests on:** House rule, in the cardholder's favour; comment 13(c)(2)-2, read as text, speaks of a credit for the same error.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian (the chargebacks page says the surplus form is the one ruled, question 24)
- **Cost to reverse:** not stated in the page
- **Detail in:** `chargebacks/text/NEED-OF-DISPUTES.md` 4; `v11/text-inspect/INSPECT.md` hard place 4, rule 3
- **Note:** Case (cents): 60,000 posted, 30,000 credited after a dispute, then a refund of 40,000: the lesser rule takes 30,000 back and leaves the cardholder 40,000; the surplus rule takes 10,000 back and leaves 60,000. If the disputes text takes the other form, the two contradict each other at version 23.
- **Overtaken by D-815**

#### D-752
- **Decision:** Money that is in an open dispute is credited to the cardholder by the dispute, not by the chargeback exchange that ends first; a dispute that ends then credits at least what the merchant's side has given up.
- **Chosen:** The exchange credits at most what is left less what is in open disputes. A dispute ending with any verdict, denial or withdrawal included, credits at least what the merchant gave up and nobody was credited, up to the disputed amount.
- **Rejected:** The draft: the exchange credits at once and the dispute finds nothing left, so the amount is held back twice and the fee and interest that 13(e)(1) returns are lost.
- **Rests on:** House rule, argued from hand-worked orderings; 12 CFR 1026.13(e)(1).
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `chargebacks/text/NOTES.md` D2 and "Worked by hand"; `chargebacks/text/NEED-OF-DISPUTES.md` 3
- **Note:** Case (cents): chargeback and claim for 60,000, the merchant silent, then the claim denied: the cardholder is still credited 60,000. At the end the money lies where the draft would put it.

#### D-753
- **Decision:** The mark that a purchase cleared in parts is complete is set by any settlement step that finds the final part and no gap in the part numbers.
- **Chosen:** Any such step.
- **Rejected:** The draft: only the step that posts the final part (no table says which step that was).
- **Rests on:** House rule.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `chargebacks/text/NOTES.md` D3
- **Note:** The author calls the effect wider by one case and safe.

#### D-754
- **Decision:** The number of days the merchant's side has to answer a chargeback may be set from 1 to 50 only.
- **Chosen:** 1 to 50, so that at most three due-day tests can meet one exchange.
- **Rejected:** The draft's 1 to 366.
- **Rests on:** House rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `chargebacks/text/NOTES.md` D5

#### D-755
- **Decision:** A purchase charged over the limit after a payout cannot be contested by chargeback while the account is in good standing, so the cardholder owes the whole amount.
- **Chosen:** Keep the draft's rule and state what stays open.
- **Rejected:** not stated in the page
- **Rests on:** Transaction Processing Rules 3.15.1 (the issuer must accept a late claim on an account in good standing); "good standing" is the card year's own reading.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `chargebacks/text/NOTES.md` "The day after a credit balance was paid out"
- **Note:** This says that chargebacks do not close the hole that D-330 left to them. Case (cents): 5,000,000 paid in, approved, hold expired, balance paid out, then the claim: 5,000,000 owed. Had the account been past due, all of it could be contested.

#### D-756
- **Decision:** Engineering choices of the chargebacks text (one entry for all).
- **Chosen:** Days counted from the run's first day; what a due test left out is stored on the chargeback record; messages are in time under the payments day rule (claims and verdicts by their timestamp); a chargeback waiting for a lapsing dispute applies on the same closed day; as many places per account as the late-fee record needs.
- **Rejected:** The draft counted days from 1970. Alternatives to the others are not stated in the page.
- **Rests on:** House rules.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `chargebacks/text/NOTES.md` D1, D4, D6, D7, D8

#### D-757
- **Decision:** When the merchant's side lets a chargeback (the issuer taking the money back through the card network) lapse while the cardholder's claim is still open, the claim credits the cardholder, not the chargeback.
- **Chosen:** The dispute credits, together with the late fee and interest it caused.
- **Rejected:** The chargeback credits at once; the dispute then finds nothing to credit and the charges stay.
- **Rests on:** 12 CFR 1026.13(e)(1).
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** Two requirement lines, a new field on the dispute record and six examples.
- **Detail in:** `chargebacks/text/FOR-INSPECTOR.md` fork 1
- **Note:** Adds the case and cost to D-752. Case: 600 dollars contested 5 January, claimed 8 January, merchant silent 4 February, claim upheld 20 February: the cardholder is credited 16 days later than under the other reading.

#### D-758
- **Decision:** A claim that is denied still credits the cardholder when the merchant's side has let the money go.
- **Chosen:** The cardholder gets it.
- **Rejected:** The cardholder owes it, and the issuer holds money that belongs to nobody.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** One requirement line and a new rule for who keeps the money.
- **Detail in:** `chargebacks/text/FOR-INSPECTOR.md` fork 2
- **Note:** Case: 600 dollars, merchant silent, claim denied: the cardholder is credited 600.

#### D-759
- **Decision:** When the merchant's side wins against a purchase whose claim was already credited to the cardholder, the issuer bears the loss.
- **Chosen:** The issuer bears it.
- **Rejected:** Charge the cardholder again while the issuer's own deadline for the claim still runs.
- **Rests on:** comment 13(c)(2)-2 to 12 CFR 1026.13 allows a new charge only until that deadline; what issuers do has no source.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** Expensive: a new state on the dispute record and a second posting.
- **Detail in:** `chargebacks/text/FOR-INSPECTOR.md` fork 3
- **Note:** Adds the cost and the source limit to D-496. Case: 600 dollars credited 10 January, charged back 11 January, answered in full 8 February: the issuer bears 600. The author names this as one where a specialist is most useful.

#### D-760
- **Decision:** Interest charged on a contested purchase without a complaint is never given back by rule.
- **Chosen:** It stays.
- **Rejected:** Return it with the credit.
- **Rests on:** house rule; no published text says.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** Moderate: the interest recalculation built for disputes would have to run for chargebacks too.
- **Detail in:** `chargebacks/text/FOR-INSPECTOR.md` fork 4
- **Note:** Adds the cost to D-494. Case: 600 dollars at 24.99%, 30 days, no grace (interest-free) period: about 12.32 dollars the cardholder never gets back.

#### D-761
- **Decision:** A late fee on a purchase that is later contested and credited stays unless the issuer's staff return it.
- **Chosen:** It stays.
- **Rejected:** Return it with the credit.
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** Moderate, as for the interest.
- **Detail in:** `chargebacks/text/FOR-INSPECTOR.md` fork 5
- **Note:** Adds the cost to D-495. Case: statement 600 dollars, nothing paid, minimum 25, fee charged on the due day, purchase contested a week later and credited when the merchant is silent: the fee of 25 stays.

#### D-762
- **Decision:** The chargeback time limits (60 days to send, 30 to answer) and the 30% tolerance on a final amount are kept as invented numbers, set per run for the days.
- **Chosen:** 60, 30 and 30% for every kind of purchase.
- **Rejected:** not stated in the page
- **Rests on:** house rule with no source; the full chargeback guide of the network is not public and was not read.
- **Departs from the source?** not stated in the page (D-489 records that the 30% is applied wider than the rule names)
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** Changing the days is a run setting; going above 50 days to answer costs a change of stored layout.
- **Detail in:** `chargebacks/text/FOR-INSPECTOR.md` fork 6
- **Note:** Adds to D-489, D-498 and D-499. Case: approved 400 dollars, charged 520 is exactly 30% more and cannot be contested; at 520.01 all of the 120.01 excess can.

#### D-763
- **Decision:** A merchant's answer counts on the day of the settlement step that takes it in, as a payment does, not on the day of its own timestamp as a cardholder's claim does.
- **Chosen:** The step's day.
- **Rejected:** The timestamp's day.
- **Rests on:** house rule.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** One definition and four examples.
- **Detail in:** `chargebacks/text/FOR-INSPECTOR.md` fork 7 and claim 6
- **Note:** Case: an answer stamped 4 February 23:59 whose time-signal record (`TICK`) is missing until 6 February still counts. A lost time signal favours the sender. D-756 lists this among engineering choices; it decides who keeps the money.

#### D-764
- **Decision:** A later refund takes back none of the issuer's earlier credit as long as credits and refunds together do not pass the purchase amount.
- **Chosen:** Take back only what is above the purchase.
- **Rejected:** Take back the lesser of the refund and the credit, as the disputes inspection proposes.
- **Rests on:** house rule, in the cardholder's favour.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** One requirement line (`CHARGEBACK-110`).
- **Detail in:** `chargebacks/text/FOR-INSPECTOR.md` fork 8; `chargebacks/text/NEED-OF-DISPUTES.md` 4
- **Note:** Adds the cost to D-751. Case: 600 posted, 300 credited after a dispute, then a refund of 300: nothing taken back here; under the other rule 300 is, and the cardholder has 300. The two texts have to agree before both are merged.

#### D-765
- **Decision:** A purchase that the network approved for a late issuer, but that nobody reported to the issuer, can still be contested as not approved.
- **Chosen:** Contestable, since the issuer's table shows no approval; a later report ends the ground.
- **Rejected:** not stated in the page
- **Rests on:** house rule: the issuer knows no better.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `chargebacks/text/FOR-INSPECTOR.md` fork 9 (example RB22) and "Not verified"
- **Note:** Adds the case to D-490. Case: the network approved 200 dollars and the report was never received: the 200 can be contested. Only one example shows that a reported approval cannot.

#### D-766
- **Decision:** A late part of a purchase that had already been marked final can be contested in full, unless it may only have been overtaken by the final part on the way.
- **Chosen:** Contestable in full, with that exception.
- **Rejected:** not stated in the page
- **Rests on:** house rule in this page; D-491 cites the rule that no part may follow a final one.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** Two requirement lines (`CHARGEBACK-045`, `-046`).
- **Detail in:** `chargebacks/text/FOR-INSPECTOR.md` fork 10
- **Note:** Adds the cost to D-491.

#### D-767
- **Decision:** When one purchase is both contested by chargeback and disputed by the cardholder, the due-day test leaves out the larger of the two amounts, not their sum.
- **Chosen:** The larger of contested and held, at most the part on the old statement, less what the dispute already takes off; the figure is stored.
- **Rejected:** The sum of the two.
- **Rests on:** house rule.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `chargebacks/text/FOR-INSPECTOR.md` claim 3 (example RB55)
- **Note:** RB55 is the smallest case where sum and larger differ. The values of RB54 to RB56 were wrong by hand and were corrected to what the models gave, so no independent hand result checks them.

#### D-768
- **Decision:** A merchant's answer that names another purchase is kept and marked, not rejected.
- **Chosen:** Keep and mark it.
- **Rejected:** Reject it as a dead letter (a rejected record), as the source text of the draft did.
- **Rests on:** house rule.
- **Departs from the source?** yes: a change against the decision draft.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `chargebacks/text/FOR-INSPECTOR.md` "Changed against the source text"

#### D-769
- **Decision:** Until the statement-completeness version, whether an account is in good standing (which decides whether a late purchase can be contested) is read from its past-due mark.
- **Chosen:** Read the mark now; a line waiting for version 22 changes it.
- **Rejected:** Ask whether a statement counts as missed, as the rulings page asks of the later version.
- **Rests on:** house rule; "good standing" is the card year's own reading of Transaction Processing Rules 3.15.1.
- **Departs from the source?** not stated in the page. It differs for now from the rulings page and from D-488's reading.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `chargebacks/text/FOR-INSPECTOR.md` "The rulings, where each stands"; `chargebacks/RULINGS-CHARGEBACKS.md` "Working"
- **Note:** Elsewhere the past-due mark stays after a dispute credit shows the minimum was met (D-133, D-571).

#### D-770
- **Decision:** The chargebacks text leaves out for good any second round or arbitration, every ground but two, and a duty to charge back within 60 days.
- **Chosen:** Left out for good, and stated.
- **Rejected:** Model them later.
- **Rests on:** house rule; the public overview of the dispute cycle and two rule manuals.
- **Departs from the source?** yes: the network's general rules 6.2.3 have the issuer charge back within 60 days (D-497).
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `chargebacks/text/FOR-INSPECTOR.md` "The rulings, where each stands"
- **Note:** Adds "for good" to D-501. Julian asked for every set-aside item to be covered by the final version (`chargebacks/RULINGS-CHARGEBACKS.md` "Ruled"), and `vfinal/NEVER.md` names no chargeback item.

#### D-771
- **Decision:** A purchase has at most one chargeback order at a time that is not yet judged.
- **Chosen:** One at a time, stated in the data generator and in `CHARGEBACK-090`.
- **Rejected:** Let the issuer's staff ask again while an order waits, which in random runs made two orders hold more than the dispute had left.
- **Rests on:** a fault found by the author's runs.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `chargebacks/text/FOR-INSPECTOR.md` "What was run"

#### D-772
- **Decision:** Engineering choices of how the chargebacks text sits beside the other texts, and what it has not shown (this project only).
- **Chosen:** One paragraph at the head of each new section says that a line naming version 11 holds for 23 too; 24 dispute lines end at version 22 and have counterparts; chargeback is the last kind of stored record.
- **Rejected:** Longer version lists in every line, as other branches did, which conflict at every merge.
- **Rests on:** house rule with no source (engineering).
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `chargebacks/text/FOR-INSPECTOR.md` "Existing lines changed", "Not verified"
- **Note:** Stated weaknesses: no Rust written or run; models, checks and examples all by one author; the worked pairs with refunds and acquirers are joined by no program; that no order of events gives money twice was argued and tried, not proved.

### Third issue: account changes (version 24)

#### D-773
- **Decision:** All 17 questions of the account-changes draft (limits changed during the year by numbered messages) are taken as the draft recommends.
- **Chosen:** As recommended; the author is least certain of question 4 (refusing a change after a gap) and question 9 (payout after a cut).
- **Rejected:** The other option of each question (D-417 to D-433).
- **Rests on:** the revised draft; nobody but its author had read the revision when this was taken.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `account-changes/RULINGS-ACCOUNT-CHANGES.md` "Working"
- **Note:** This changes the decider for D-418, D-419, D-421 to D-430 and D-433, which said no page read showed they were taken. A rules text now exists on its own branch; no inspection report yet.

#### D-774
- **Decision:** Account changes is planned as rules version 24, the last one.
- **Chosen:** Version 24, so that no number already given to another text moves; a new record kind (21), a new stored slot kind for changes, one run setting; no run can change into this version in mid-year.
- **Rejected:** Giving it a number earlier in the landing order.
- **Rests on:** house rule (number allotment).
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `account-changes/RULINGS-ACCOUNT-CHANGES.md` "Working"; `vfinal/ALLOCATION.md` "The last version number"
- **Note:** Accounts opened during the year keeps version 18. The text is written on version 7's text; other areas reach it through merges as stated needs.

#### D-775
- **Decision:** A limit change may run ahead of at most two missing change numbers; with more missing it is refused for good.
- **Chosen:** Two, fixed by the version.
- **Rejected:** A larger number, which believes a wrong message sooner; a smaller one, which loses more good changes when messages are lost.
- **Rests on:** house rule, a guess with no source.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** one constant, but under a new version number, since the version says which messages are believed.
- **Detail in:** `account-changes/text/FOR-INSPECTOR.md` fork 1 and "Claims to check"
- **Note:** Case: limit $900 by change 0; changes 1 to 3 lost; change 4 ($800) is refused and the limit stays $900 until the issuer repeats one of 1 to 3. So the result can depend on the order of arrival: two runs with the same three records and one time signal in a different place differ.

#### D-776
- **Decision:** An account can take eight limit changes in a run.
- **Chosen:** Eight, a run setting.
- **Rejected:** Another number.
- **Rests on:** house rule, a guess with no source.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** a setting; another number costs 64 bytes for each account and place.
- **Detail in:** `account-changes/text/FOR-INSPECTOR.md` fork 2

#### D-777
- **Decision:** A limit change refused because of a gap stays refused even when the missing numbers arrive later.
- **Chosen:** Stays refused.
- **Rejected:** Let it wait and apply it when the gap fills, which could apply it months later.
- **Rests on:** house rule with no source.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** a rule of one line, and four examples.
- **Detail in:** `account-changes/text/FOR-INSPECTOR.md` fork 3

#### D-778
- **Decision:** A refused change number does not count as a missing number, and it does not raise the highest number taken.
- **Chosen:** Not empty, and not the new highest.
- **Rejected:** Count it as empty, so that three refused changes would block an account for good.
- **Rests on:** house rule; the draft left it open.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `account-changes/text/FOR-INSPECTOR.md` "What changed against the draft"

#### D-779
- **Decision:** When a credit limit is cut below what the account already owes or has approved, the approvals stand, no fee is charged, and nothing can be spent until the debt is below the new limit.
- **Chosen:** The approval stands and the cut takes hold at once.
- **Rejected:** Hold the cut back until debt and holds fit (a cardholder avoids it by spending). Take the approval back (the merchant has it all the same).
- **Rests on:** 12 CFR 1026.56(b)(2) for going over the limit without a fee; the rest is a house rule.
- **Departs from the source?** no
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `account-changes/text/FOR-INSPECTOR.md` fork 4
- **Note:** Case: owes $600 and holds $200 under a $1,000 limit; the limit becomes $700; $800 is owed after clearing. No past-due mark depends on it, since the minimum payment follows from the balance alone.

#### D-780
- **Decision:** A limit cut takes effect at the next hourly settlement step, not at once.
- **Chosen:** At the next step, up to an hour later.
- **Rejected:** At once.
- **Rests on:** house rule; a stored-byte limit.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** at once would need the change in the account's own record, where two bytes are left.
- **Detail in:** `account-changes/text/FOR-INSPECTOR.md` fork 5 and "What changed against the draft"
- **Note:** A purchase in between is approved under the old limit (example L9). The stored day of a change is the one in which that window ends, the rule used for payments.

#### D-781
- **Decision:** After a limit cut, a payout of a credit balance (money the issuer owes the cardholder) measures holds opened before the cut against the old limit.
- **Chosen:** The old limit for those holds. The text writes it as a need on the credit-balance work.
- **Rejected:** The limit in force, under which the cardholder can get nothing.
- **Rests on:** 12 CFR 1026.11(a)(2) and comment 11(a)-2 (a refund is measured when it is due; debits that have arrived by then count), read as text.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `account-changes/text/FOR-INSPECTOR.md` departure 2 and fork 6; `account-changes/RULINGS-ACCOUNT-CHANGES.md`
- **Note:** Case: limit $1,000, $50 in credit, $200 held, cut to $100: the limit in force pays $0, the taken rule pays $50. The price: with $50,000 in credit, $50,000 held and a cut to 0, $1,000 is paid and later owed. The author is least sure of this one. Comment 11(a)-2 was in neither the draft nor the rulings page.
- **Overtaken by D-884** (only as to which holds the old limit covers)

#### D-782
- **Decision:** A removed request limit (cap on authorization requests per cycle) declines no request at all, including when the old message type set it by writing the largest value.
- **Chosen:** Any stored 65,535 means "no limit" from version 24.
- **Rejected:** Treat only a numbered removal that way; an old record that wrote 65,535 would keep the version 7 behaviour.
- **Rests on:** house rule: the stored value does not say who wrote it.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `account-changes/text/FOR-INSPECTOR.md` departure 6, fork 7 and "What changed against the draft"
- **Note:** So an account whose old record set 65,535 behaves otherwise at version 24 than at version 7. A request numbered below the current window still counts as a repeat, whatever the limit.

#### D-783
- **Decision:** The test for a used-up request limit must be "count below the limit", not "count equal to the limit".
- **Chosen:** Test with below and at-or-above.
- **Rejected:** Version 5's equality test (the draft's), which lets every request through once a limit is lowered below the count.
- **Rests on:** the text's two models; found when one of them used version 5's test.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `account-changes/text/FOR-INSPECTOR.md` departure 4; `account-changes/text/NOTES.md` "Readings taken"
- **Note:** The second program (the oracle) already tests this way; the pipeline's operator has to be looked at. A trap for the builders.

#### D-784
- **Decision:** Two regulation passages found while writing the account-changes text change no rule.
- **Chosen:** Comment 52(a)(1)-3.ii (fees above 25% of a lowered limit given back in the first year) changes nothing, because the late fee is the only fee and is exempt. 1026.55(b)(7) (an index is replaced) is one more lawful rate rise; rate changes stay left out.
- **Rejected:** Model either.
- **Rests on:** 12 CFR 1026.52(a) and 1026.55(b), read as text.
- **Departs from the source?** no
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page; a later version with another fee would have to look at the first one.
- **Detail in:** `account-changes/text/FOR-INSPECTOR.md` departures 1 and 3

### Fourth issue: joining the texts into one line

#### D-785
- **Decision:** Streams in which a network approval is cleared in parts or taken back, and one joined model of all versions.
- **Chosen:** Both are made before anyone builds version 7: a stream set `standin-parts`, and two joined models with a check over the two ruled examples P24 and B19.
- **Rejected:** Build version 7 with the two examples alone.
- **Rests on:** the step 7 reader: five plausible wrong programs passed everything generated for version 7.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `vfinal/CALLS-IN-MESSAGES.md` call 10; `vfinal/join/steps/7-READER.md` findings 1 and 2; `vfinal/join/model-task/PART-1.md`
- **For a specialist:** no
- **Note:** Part 1 of the joined model is done (both models agree on every worked example and on 312,000 records, one author for both); the stream set is drafted and is in part 2. The amounts of D-525 (ruling A) were worked by hand when it was entered; both joined models now give them.

#### D-786
- **Decision:** Where the fault in the start of an approval's term is repaired.
- **Chosen:** Once, on the joined line; the other branches that show it are not repaired.
- **Rejected:** Repair it on each branch.
- **Rests on:** several texts rest on the same missing line (`LIFE-117`).
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `vfinal/CALLS-IN-MESSAGES.md` call 11
- **For a specialist:** no
- **Note:** Version 13's own line with that number collides and has to move at its join.

#### D-787
- **Decision:** The eleven examples of a virtual card after a reversal or a part (W01 to W11).
- **Chosen:** They become suite cases before version 20 is built, reversing the joining agent's reading, on the fresh reader's advice (`PROOF-2439`).
- **Rejected:** Leave them outside the suite.
- **Rests on:** otherwise a program that gives a virtual card too much back passes every case, and the card could be spent twice.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `vfinal/CALLS-IN-MESSAGES.md` call 22; `vfinal/join/steps/12-21-READER.md` reading 20-6; `vfinal/join/steps/12-21-FIXES.md`
- **For a specialist:** no
- **Note:** Their streams are still to be worked, so the line cannot be met today.

#### D-788
- **Decision:** How the older mutation kinds act on a request that names a card number (version 21).
- **Chosen:** The edit is made on the resolved leg and the number is worked out again (`WORLD-1805`, added by the joining agent with no source in either text).
- **Rejected:** These kinds have no target at version 21, so 46 kinds would do nothing at the last version.
- **Rests on:** by reading alone; no model has them.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `vfinal/CALLS-IN-MESSAGES.md` call 24; `vfinal/join/steps/21.md` question 5; `vfinal/join/steps/12-21-READER.md`
- **For a specialist:** no
- **Note:** Stays marked until the version 21 author confirms it and a model plays each kind once.

#### D-789
- **Decision:** A virtual card whose issuer is silent.
- **Chosen:** The network declines it (code 7), and no late yes follows.
- **Rejected:** The network approves within its own limits and the late yes takes the amount from the card.
- **Rests on:** the network lacks the card's lock, limit and state, which only the issuer may read.
- **Departs from the source?** possibly; the reader says a specialist may expect stand-in here.
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `vfinal/CALLS-IN-MESSAGES.md` call 17; `vfinal/join/steps/17.md` question 2; `vfinal/join/steps/12-21-READER.md` 17-2
- **For a specialist:** yes
- **Note:** A cardholder with a fresh single-use number and enough credit is declined because his issuer is slow. No money is lost.

#### D-790
- **Decision:** The other meetings of stand-in completed with tokens.
- **Chosen:** The network's own refusal of a bad token in time does not end a silence; a late answer and the report to the issuer name no card number; a late request that was refused or had a bad token still gets a late answer that changes nothing; stand-in applies the account's limits and a token has none of its own.
- **Rejected:** Each the other way: the refusal counts as news of the issuer; the report carries the number.
- **Rests on:** the reading that changes least, each time.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `vfinal/CALLS-IN-MESSAGES.md` call 17; `vfinal/join/steps/17.md` "Questions left open"; `vfinal/join/steps/12-21-READER.md` 17-1, 17-3 to 17-5
- **For a specialist:** yes
- **Note:** The issuer is never told of a network refusal in time; the reader says a specialist would expect the token in the report.

#### D-791
- **Decision:** What the entry limits of version 20 do to stand-in when a request is refused or out of reach.
- **Chosen:** A refusal by the limits (code 11) given in time counts as the issuer being back and can end a silence; a late request beyond the reach of sixteen is dropped before anything reads it, so it opens no silence and is reported to nobody.
- **Rejected:** The refusal leaves the silence as it is; the network answers the far-ahead request with code 7.
- **Rests on:** the reading that changes least.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** the first: a line of its own and one check needs the limits.
- **Detail in:** `vfinal/join/steps/20.md` questions 1 and 3; `vfinal/join/steps/12-21-READER.md` 20-1, 20-3
- **For a specialist:** yes
- **Note:** A thief's over-limit request can end a silence, after which the next one starts from the first day's smaller sum; he gains nothing by it. A shop whose late request is dropped hears nothing and nobody can count it; the reader would add a count for the operator.

#### D-792
- **Decision:** Whether tries that become rejected records count towards the leap of sixteen request numbers (versions 20 and 21 together).
- **Chosen:** They count, as lost requests do.
- **Rejected:** Take them out of the gap, which needs a count in the account's record or a message.
- **Rests on:** the network step never sees rejected records.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `vfinal/join/steps/21.md` question 1; `vfinal/join/steps/12-21-READER.md` 21-1
- **For a specialist:** yes
- **Note:** Sixteen failed tries of his own, and a cardholder who only types his number hears nothing until a proven request arrives; a specialist would expect "invalid number" and no gap. A well-formed generated stream may hold such a gap (question 2).

#### D-793
- **Decision:** Changing rules version in a running year into the joined versions.
- **Chosen:** None is offered to or from version 10 or 12, and none into version 17 from any version (it would need a rule for an outage that spans the change).
- **Rejected:** Define the changes.
- **Rests on:** the slots of those versions hold values that no rule can fill from an older table.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** each is a design of its own.
- **Detail in:** `vfinal/join/steps/10.md` and `vfinal/join/steps/12.md` "Decisions taken"; `vfinal/join/steps/17.md` "The word left to this step"
- **For a specialist:** no

#### D-794
- **Decision:** Two admissions added to the card year's design: request numbers can be used up, and the card-number list is state outside the slot table.
- **Chosen:** State both among the project tenets that the design strains: a stranger with the bare card number can end an account (version 20); the list is an append-only file beside the table (version 21).
- **Rejected:** Leave the table of strains as it was.
- **Rests on:** the first follows from the tenet of bounded memory; the second strains state identity and bounded memory.
- **Departs from the source?** none; these are this project's own tenets.
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `vfinal/join/steps/12-21-FIXES.md` "Section 9 of card-year-design.md" and "What the two project-level pages should say"
- **For a specialist:** no
- **Note:** The project-level design pages are not changed yet (see D-807).

#### D-795
- **Decision:** The five sets of test vectors made before the versions were joined.
- **Chosen:** Mark them in their headers as not true of the joined line; do not use them as expected values until they are made again.
- **Rejected:** Use them as they are.
- **Rests on:** the reader's count: up to 100 of 100 streams of one file have slots or legs that are wrong on the line.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** nothing.
- **Detail in:** `vfinal/join/steps/12-21-READER.md` finding 7; `vfinal/join/steps/12-21-FIXES.md`
- **For a specialist:** no
- **Note:** Engineering.

#### D-796
- **Decision:** Engineering choices of the joining steps 8 to 10 and of the generator settings changed at steps 20 and 21.
- **Chosen:** The test sets for interest run without late answers; the recount of refunds works from the ingress; one set's share of number use lowered from 900 to 700 and another's early numbers raised from 300 to 500, so that empty floors are filled; the stream kinds of the front-of-path attack set are those its floor was found with.
- **Rejected:** Other settings.
- **Rests on:** the floors, counted by a model without some of the features; the oracle decides.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** settings.
- **Detail in:** `vfinal/join/steps/8.md`, `vfinal/join/steps/9.md` and `vfinal/join/steps/10.md` "Forks taken"; `vfinal/join/steps/12-21-READER.md` "The joining agent's own acts"; `vfinal/join/steps/8-10-FIXES.md`
- **For a specialist:** no
- **Note:** Engineering. Built lines were narrowed where the joined line made them false (no marker changed; `vfinal/join/steps/LINE-REPAIRS.md`).

### Fourth issue: versions 3 to 5: code lanes

#### D-797
- **Decision:** Whether rules version 3 (late fees) is closed with three gaps in its tests and one form of the regulation left out.
- **Chosen:** Closed and merged on the inspector's verdict, the gate and four test programs on the merge result; the gaps stay open (a new worked-case sentence in no list goes unnoticed, report lines are held to stated text in three cases only, its planted faults ran against six test programs); the rules text is to say that the "Fees" heading and itemizing are left out.
- **Rejected:** Close the gaps first.
- **Rests on:** all are gaps in tests, not in the program; the inspector's 37 plants all turned a test red.
- **Departs from the source?** yes: the printed line does not use the heading and itemizing that 12 CFR 1026.7(b)(6)(iii) asks for; the two findings that do not block are carried to version 4's proof work.
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v3/L6/FOR-INSPECTOR.md` "The owner's items", "After the final inspection", "Merged"; `v3/L6/INSPECT.md`
- **For a specialist:** no
- **Note:** The same page says the two agency notices of D-217 were read by another lane and say nothing on late fee amounts, so D-217 can be closed.

#### D-798
- **Decision:** Version 4's comparison lane starts before the checker lane is inspected, and on top of it.
- **Chosen:** Start it from the checker lane's head and always pass the check flag; merge any change of the inspection under it; do not move the version branch until the inspection says merge.
- **Rejected:** Two lanes side by side from one commit, as the plan had it, and wait for the inspection.
- **Rests on:** the checker lane ran alone and finished first.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** a merge under the lane if the inspection changes the checker.
- **Detail in:** `vfinal/CALLS-IN-MESSAGES.md` call 29; `v4/L4.md`
- **For a specialist:** no
- **Note:** The inspection has since said MERGE (next entries).

#### D-799
- **Decision:** A behaviour of version 4's test suite that a test held but no design sentence or requirement line said: an image that no invariant judged fails the suite.
- **Chosen:** Add one design sentence and one new line, marked done on the existing test and the inspector's plant; do not reword the old line.
- **Rejected:** Reword `PROOF-197`, or leave it unsaid.
- **Rests on:** under the project's method a behaviour held by a test has a line.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** nothing.
- **Detail in:** `vfinal/CALLS-IN-MESSAGES.md` call 32; `v4/L4a/INSPECT.md` finding 5
- **For a specialist:** no

#### D-800
- **Decision:** Choices in the first part of version 4's checker lane.
- **Chosen:** The usage text says "rules version 2 or higher"; there is no list of responses by version; `WIRE-013` is marked on the manifests and the line `rules`; tests and code are one commit so that each commit passes.
- **Rejected:** Name 2 or 3; a list by version now; failing tests committed alone (which the later parts now do).
- **Rests on:** the list only changes at version 5; less to change at the merge.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** nothing.
- **Detail in:** `vfinal/CALLS-IN-MESSAGES.md` call 27; `v4/L4a/FOR-INSPECTOR.md` "Decided by the author" 1 to 4
- **For a specialist:** no
- **Note:** Engineering. The audit of the method counts tests and code in one commit as a gap (`vfinal/LID-CHECK.md`).

#### D-801
- **Decision:** Further choices of version 4's checker and comparison lanes.
- **Chosen:** A state above the manifest's version is counted as unknown; the digest of the expiry run is left unpinned until the closing step; the hold-ends-by-time invariant allows two checkpoints further apart than the term; one violation per approval is reported; version 3's streams run at 3 and 4 in the same tests; all three fixtures can be run by hand; a helper that adds late fees raises a lower version and leaves 4.
- **Rejected:** Each the other way.
- **Rests on:** the plan and the requirement lines.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v4/L4a/FOR-INSPECTOR.md` "Decided by the author, part 2" and "part 3"; `v4/L4b/FOR-INSPECTOR.md` "Decided by the author"
- **For a specialist:** no
- **Note:** Engineering.

#### D-802
- **Decision:** Whether version 4's checker lane goes into the version branch with seven findings that do not block.
- **Chosen:** Yes: MERGE at `feaac24e` and pushed; the findings (first: two tests for one invariant in the case it exists for) go to the comparison lane and step 2.
- **Rejected:** Fix them first.
- **Rests on:** no blocking finding, no line reopened, 42 of 49 plants red; the whole leg was run by the author alone and no gate.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v4/L4a/INSPECT.md`; `v4/L4a/FOR-INSPECTOR.md` "Merged"
- **For a specialist:** no
- **Note:** Steps 0 and 0b of version 4 (bringing version 3 in) also passed inspection; at step 0 lines that version 3 had closed but version 4 has no evidence for were left open (19).

### Fourth issue: how the work was run (coordinator's orders, 30 and 31 December)

#### D-803
- **Decision:** How version 3 goes into the card year's branch.
- **Chosen:** By a side branch, keeping every recorded run of both sides (90 attack rows); the branch moves only after the full gate, the four test programs that read the clashing files and the inspector's final verdict. Merged on 31 December (`84593f62`).
- **Rejected:** Merge directly and drop one side's figures.
- **Rests on:** the two branches clash in the card year's `README.md` and `RESULTS.md`.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** nothing.
- **Detail in:** `vfinal/CALLS-IN-MESSAGES.md` calls 8 and 19; `vfinal/RESUME-31-DEC.md`
- **For a specialist:** no
- **Note:** Two findings of that inspection that do not block go to version 4's proof work.

#### D-804
- **Decision:** A figure printed in the project's pages that nobody ran.
- **Chosen:** It does not stay: the lane that closes runs it or takes it out (January at version 3 against the oracle, printed on two pages).
- **Rejected:** Leave it.
- **Rests on:** only what was run is claimed.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** nothing.
- **Detail in:** `vfinal/CALLS-IN-MESSAGES.md` call 9
- **For a specialist:** no

#### D-805
- **Decision:** Orders that shorten the waiting between inspection and repair.
- **Chosen:** A fix round starts from the inspector's page as soon as its findings are written, without that inspector's Rust run; a second-rate script that could undo that text's fix round is switched off; every remaining fix round is told of one class of fault (a built line with no version, or "or higher", that forbids what the new version does) and states how many it held against the examples by script and by eye.
- **Rejected:** Wait for each Rust run.
- **Rests on:** the Rust runs are document tests only and wait hours for the machine lock.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** a finding of a later Rust run goes to the author as a second item.
- **Detail in:** `vfinal/CALLS-IN-MESSAGES.md` calls 12, 13 and 14
- **For a specialist:** no

#### D-806
- **Decision:** How many agents work at once and how much is checked twice.
- **Chosen:** Two or three agents at a time (about six from the afternoon of 31 December, after the owner allowed double); one fresh reader for two or three joining steps instead of one each; second looks sample and reuse runs on disk; fix rounds rerun streams once, at the end.
- **Rejected:** One reader per step and full reruns at every look.
- **Rests on:** the owner asked for slow, steady use after the weekly limit.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** some faults may be found later; a second look that samples says what it did not rerun.
- **Detail in:** `vfinal/CALLS-IN-MESSAGES.md` call 21; `vfinal/RESUME-31-DEC.md`
- **For a specialist:** no
- **Note:** The number of agents is the owner's own choice; how the checking is thinned is the coordinator's.

#### D-807
- **Decision:** What changes after the check of how the project's intent-driven method was followed.
- **Chosen:** The text brief and the inspection brief gain four rules (one behaviour in each new line; the house-rule id or rule number where a value rests on one; a check of the high-level design for each version; an audit of edge cases under that name); in version 4's checker lane failing tests are committed alone before the code from part 3 on; the two project-level design pages are brought up to date when version 4 closes, and the change is shown to the owner then.
- **Rejected:** Repair the lines already written; change the project-level pages now.
- **Rests on:** the audit of 31 December: requirement lines often hold paragraphs (385 of 2,225 built lines over 60 words), tests and code were committed together, the high-level design had fallen behind.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** the old long lines stay.
- **Detail in:** `vfinal/CALLS-IN-MESSAGES.md` call 26; `vfinal/LID-CHECK.md`
- **For a specialist:** no
- **Overtaken by D-956** (only in that the proposed text is written and waits for Julian)

#### D-808
- **Decision:** Free bytes of the stored records given out on 31 December.
- **Chosen:** Byte 1 of the approval record is whole (bits 0 to 6 the card presentation of version 10, bit 7 the entry limits of version 20); two bytes of the other approval record go to version 18 as the stated day; four bytes of the dispute record are used by disputes itself.
- **Rejected:** Keep any of them for later areas.
- **Rests on:** no two texts may claim one byte.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** version 18's two bytes are free again if the owner takes the stored day.
- **Detail in:** `vfinal/ALLOCATION.md`, the sections of 31 December; `vfinal/CALLS-IN-MESSAGES.md` call 30
- **For a specialist:** no
- **Note:** Engineering.

### Fourth issue: versions 6 to 9 (stand-in, clearing in parts, interest, merchant refunds)

#### D-809
- **Decision:** The text of version 7 (reversal, and one purchase cleared in parts) has a written passing verdict; until 31 December it had been counted final on the author's fix alone.
- **Chosen:** MERGE: the lost rule on when a hold period starts is restored (`LIFE-117`), the findings that did not block are taken but one, and the second look covers the text and the ruling for a part or reversal that overtakes a stand-in advice.
- **Rejected:** Counting it final on the author's fix commit (what had happened), or holding it at "fixed, not yet passed" as the call of 31 December did until a second look reported.
- **Rests on:** the inspector's model: 47 of 47 examples, 170 vectors (without stand-in), 150 new streams with no difference.
- **Departs from the source?** not stated in the page
- **Who decided:** inspector's call, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v7/text-inspect/INSPECT.md` "Second look"; `vfinal/CALLS-IN-MESSAGES.md` call 25; `vfinal/LID-CHECK.md` gap 6
- **For a specialist:** no
- **Note:** The call of 31 December (version 7 is "fixed, not yet passed" though on the joined line) is closed by the verdict. No example has a partial reversal before the advice; scripts check no requirement line's words.

#### D-810
- **Decision:** The interest text's fix round changed no requirement line: it names the method "daily balance" and writes out what the returned-payments version needs from interest.
- **Chosen:** Name it "daily balance" after 1026.60(g)(4); keep the interest rules as they are and list, per closed day, statement and cycle, what has to be kept to work interest out again.
- **Rejected:** Keep the name "average daily balance", although the rules never form an average; change the interest rules now for returned payments.
- **Rests on:** 12 CFR 1026.60(g), read as text; all 11 findings of the inspection checked and taken.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v8/text/FOR-INSPECTOR.md` "Fix round"; `v8/FOR-FIX-ROUND.md`
- **For a specialist:** no
- **Note:** In example E24 the text charges 602 cents on the strength of comment 54(a)(1)-2.ii.A, which describes an issuer that charges so and does not require it; the returned-payments rule relies on the same comment. An unpaid late fee costs the interest-free period (example E69: 629 cents).

#### D-811
- **Decision:** The merchant-refunds text may be merged; its fix round changed no refund rule.
- **Chosen:** MERGE at `0a0e6de1`: all three blocking findings closed. Two points found on the second look are left open and do not block.
- **Rejected:** Holding the text until the two points are taken.
- **Rests on:** the inspector's model: 67 of 67 examples, 130 vectors, 101 new streams with no difference. The three Rust test programs had not run.
- **Departs from the source?** not stated in the page
- **Who decided:** inspector's call, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v9/text-inspect/INSPECT.md` "Second look"; `v9/text/FOR-INSPECTOR.md` "Fix round"; `vfinal/FOR-FIX-ROUNDS.md` "Version 9 is final"
- **For a specialist:** no
- **Note:** Open point with money: a late settlement step that posts a purchase, refunds it, cuts a statement and closes further days still takes the refunded money twice off those days; in the inspector's case the next cycle is charged 40 cents too little. Also noted: an account whose refunds carry no link escapes the minimum only while they cover what is left of each statement.

### Fourth issue: front of the path (version 10)

#### D-812
- **Decision:** A request whose card proof fails is a dead letter (a rejected record with no answer), in time or late, before anything about the account is read; this is now the ruled reading, the second look having passed it.
- **Chosen:** Reject it at the first processing step: no log entry, no request number moved, none of the request limit used; response code 8 is free. It replaces the ruled order of decline tests wherever that order declined and logged such a request.
- **Rejected:** The first text: answer with a decline, which takes a log entry, moves the request numbers and counts toward the request limit. Dropping it without trace, or passing it on with a mark that later steps ignore.
- **Rests on:** house rule with no source; the inspector confirmed from the code that no engine change is needed.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** the first processing step marks instead of rejecting; the first text (`8834ce61`) has every line of the other side.
- **Detail in:** `fop/RULINGS-FOP.md` "After the fix round and its second look"; `fop/text/FOR-INSPECTOR.md` "Fix round" point 1 and fork 1; `fop/text-inspect/INSPECT.md` "Second look" S1
- **For a specialist:** yes
- **Note:** Confirms D-549 and D-550. Price, not stated before: a genuine card whose proof value arrives damaged gets no answer at all, which the shop cannot tell from a lost message. Case: a chip purchase of 50.00 with one damaged bit, cleared the next day: two dead letters, posted as never approved; before, it was declined and the approval kept the amount and merchant. A second try with the same number is answered. Given up: the table does not show the try and nothing limits guessing (a guess is right once in 2^64). A real issuer counts failed card proofs apart and blocks the card.

#### D-813
- **Decision:** A forger with no key can no longer lock a cardholder out with a wrong proof value, but still can with a request that only claims to be typed or swiped and asks for more than the credit; version 10 does not close this.
- **Chosen:** Believe the claim, decline it for lack of funds, log and count it.
- **Rejected:** A limit on claims that stops the request before the log, the request numbers and the request count are touched (the entry-limits text was asked whether it can).
- **Rests on:** house rule with no source.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `fop/text/FOR-INSPECTOR.md` "Fix round" point 1, fork 1, examples F20, F34, F35; `fop/text-inspect/INSPECT.md` "Second look" S2
- **For a specialist:** yes
- **Note:** Any high request number kills all lower ones after the next settlement step (the periodic batch run), not only the last number of the run. Cases, credit 1,000.00, twenty request numbers in the run, each forged request asks for 1,000.01: sixteen silence the account until the next step; one with number 19 leaves 0 of 19 genuine requests approved; one with number 5 loses numbers 0 to 5. With a request limit of 2, two of them use it up until the cycle closes.

#### D-814
- **Decision:** The version 10 text, after its change of rule, may be merged.
- **Chosen:** MERGE on the second look, with no blocking and five small findings, all closed in a last round (`7d730d73`).
- **Rejected:** Another fix round before merging.
- **Rests on:** the inspector's own model, the author's two models, 35 examples and 40 vectors agree; no Rust program of version 10 exists.
- **Departs from the source?** not stated in the page
- **Who decided:** inspector's call, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `fop/text-inspect/INSPECT.md` "Second look"; `fop/text/FOR-INSPECTOR.md` "Last small round"
- **For a specialist:** no
- **Note:** Held by reading alone: of twenty false conditions the inspector planted in requirement lines, the author's document check notices two. Two later branches cite request-line numbers that no longer exist (the fix round's table lists the sentences of four texts).

### Fourth issue: disputes (version 11)

#### D-815
- **Decision:** A dispute credit and a later merchant refund on one purchase: the refund is credited in full, and the dispute credit is taken back only by what refunds and dispute credits together are above the posted amount (the surplus rule).
- **Chosen:** The surplus rule, ruled on 30 December for both the refunds-and-disputes join and chargebacks. It gives the same total whichever of the two arrives first.
- **Rejected:** The lesser of refund and dispute credit (proposed by the first disputes inspection, which has since withdrawn it): it takes a refund to answer the disputed matter, as a merchant saying "credit already issued" would argue.
- **Rests on:** house rule; the reason is that the cardholder's money must not depend on which arrived first. No second model has run the joined texts.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** changes what one later line takes back; no refund record exists on the disputes branch yet, so it stands there as a need.
- **Detail in:** `vfinal/FOR-FIX-ROUNDS.md` "Contradictions found while the register's third issue was compiled"; `v11/text/FOR-INSPECTOR.md` "Fix round" and fork 11
- **For a specialist:** yes
- **Note:** Case: 600.00 posted, 300.00 credited after a dispute, then a refund of 400.00: 100.00 is taken back and the cardholder has 600.00 back in all; the lesser rule takes 300.00 and leaves 400.00. Price of the surplus rule: where the refund was for the same fault as the claim, the cardholder keeps both.

#### D-816
- **Decision:** In the worked case where the refunds and disputes texts differ (example RD3, a refund while part of the purchase is in dispute), the account is asked for 800.00.
- **Chosen:** 800.00, under the surplus rule. The refunds text's sentence that gives 1,100.00 is to change when the two texts are joined.
- **Rejected:** 1,100.00, what the lesser rule leaves; it would ask, while the claim is open, for 300.00 that are in dispute.
- **Rests on:** the disputes inspector's and the version 9 inspector's own workings.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** one sentence of the refunds design.
- **Detail in:** `vfinal/FOR-FIX-ROUNDS.md` "Open figures between texts"; `v9/text-inspect/INSPECT.md` "Second look" 4; `v11/text/FOR-INSPECTOR.md` "Second fix round" 4; `vfinal/CALLS-IN-MESSAGES.md` call 5
- **For a specialist:** no
- **Note:** A join need stays: where a refund left less than was found wrong, the stored dispute record needs the amount found wrong beside the amount credited.

#### D-817
- **Decision:** Money claimed again, or claimed twice at once, is kept out of a balance once: several disputes about one money count as the most they stood for at one time, and which takes over from which is read from a stored order number.
- **Chosen:** The rule of the third fix round (`df5829d6`): each dispute slot stores its place in the order of opening (`turn`) and the one open beside it (`beside`), a later dispute takes over from an earlier one that was not open beside it, and a withdrawal stores its own day.
- **Rejected:** The first text, which took re-claimed money off twice; reading the order from days, seconds and marks (rounds one and two); the inspector's mark that another dispute was open.
- **Rests on:** engineering of the house rule of D-562; worked by hand and run in two models. Both models had followed the same wrong line twice.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** four of the eight bytes of the dispute record that were kept free.
- **Detail in:** `v11/text/FOR-INSPECTOR.md` "Fix round", "Second fix round" and "Third fix round"; `vfinal/CALLS-IN-MESSAGES.md` call 4
- **For a specialist:** no
- **Note:** The call of 30 December: the case must end at 556.40, not 525.00, and every way two or three claims can overlap is worked by hand. Case: 1,600.00 and 500.00 bought, two claims of 600.00 open at once, then the whole upheld: the old text ends at 525.00, the right figure is 556.40. The chargebacks branch still carries the old layout. The fourth inspection later passed it.

#### D-818
- **Decision:** When a payment that was not credited is made good by a dispute, the judging of later fees starts with the statement before the first one that shows it.
- **Chosen:** It begins with the first statement whose asked amount changes, which for a payment not credited is the one before; what is left over after the last cut statement is nothing.
- **Rejected:** Judge from the statement that shows the payment.
- **Rests on:** house rule (the dispute rules for later fees and grace).
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v11/text/FOR-INSPECTOR.md` "Second fix round" 2; `v11/text-inspect/INSPECT.md` "Second look"
- **For a specialist:** no
- **Note:** Case: 500.00 bought and the payment of 20 January lost: the fee of 25.00 and 31.40 of interest come back and the account ends at 0.

#### D-819
- **Decision:** A payment that was credited late and is moved to another billing cycle by a correction is not handled by the disputes rule alone.
- **Chosen:** Left open for the join with the statement-completeness text: both the cycle of entry (for the amount) and the cycle of correction (for the charges) are needed, and the payment must leave the cycle it entered.
- **Rejected:** Apply the correction in one of the two cycles only; either gives a wrong balance.
- **Rests on:** the authors' worked case, not designed.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v11/text/FOR-INSPECTOR.md` "Third fix round" 3; `vfinal/FOR-FIX-ROUNDS.md` "Statement (22) passed its second look"; `v11/text-inspect/INSPECT.md` "Third look" 4
- **For a specialist:** yes
- **Note:** The statement inspector adds: late payments on a corrected statement count in disputes and not in the statement text; one rule for the late sum and an order between another correction and disputes are needed.

#### D-820
- **Decision:** The text of disputes (version 11) is final, after three inspections that said do not merge.
- **Chosen:** MERGE on the fourth look (`df5829d6`); three mends of wording then made (`d7646ce1`) and not inspected again.
- **Rejected:** Another look.
- **Rests on:** the inspector's model agrees on all 94 examples and 630 streams, and all 82 planted wrong programs are shown by a stream and by their example.
- **Departs from the source?** not stated in the page
- **Who decided:** inspector's call, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v11/text-inspect/INSPECT.md` "Second look", "Third look" and "Fourth look"; `v11/text/FOR-INSPECTOR.md` "After the fourth look"
- **For a specialist:** no
- **Note:** Adds to D-561. One case is left open for the join with the statement text: a correction about money that is in dispute has no place in the order of disputes. Three wrong programs still pass every invariant and have their own examples. No Rust run since `d68ac8cf`.

### Fourth issue: tokens and virtual cards (version 12)

#### D-821
- **Decision:** Someone who has a card number and no key can learn by claiming whether a virtual card, a token kept in a merchant's file, or a checkout token used without a confirmation is good.
- **Chosen:** Leave it: the approval or the refusal is the answer, and the cardholder's request limit is what the guesser spends. A wallet token and a wrong proof value now tell him nothing.
- **Rejected:** Make every use of a number prove itself, which ends virtual cards typed by telephone.
- **Rests on:** house rule with no source; each cell asked of the model.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** every use of a number would need a proof value.
- **Detail in:** `tokens/text/FOR-INSPECTOR.md` fork 13; `tokens/text-inspect/INSPECT.md` "Second look"
- **For a specialist:** yes
- **Note:** Case: a stranger types a virtual card's number for 0.01: never issued or ended gives code 9; good gives an approval (one cent gone) or code 10 at another merchant. Under version 10's earlier rule a wrong value also told him; now it is a dead letter. A genuine virtual-card confirmation with a damaged value gets no answer; the same request sent again whole is approved once. Refused numbers that are not good still count, so a stranger who types numbers can lock the cardholder out (T28).

#### D-822
- **Decision:** A token or virtual card that is declined by the network for a late issuer gets stand-in's own refusal code, and only the data stream shows the cause.
- **Chosen:** Code 7, the same as a late refusal of the card itself; the ruled page's earlier wording (cause readable from the stored approval) is corrected.
- **Rejected:** A code of its own; one of the codes kept for others.
- **Rests on:** house rule; response codes are nearly used up.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** one of the codes 11 to 14, which belong to others.
- **Detail in:** `tokens/RULINGS-TOKENS.md`; `tokens/text/FOR-INSPECTOR.md` fork 4
- **For a specialist:** no
- **Note:** Confirms D-594 and settles the contradiction reported with the third issue. Case: 20.00 on a good virtual card with a silent issuer and 200.01 on the card itself both get code 7.

#### D-823
- **Decision:** The text of version 12 may be built from, but only once it is joined over the final version 10.
- **Chosen:** MERGE on the second look: the four blocking findings are closed (one clause of the fourth is left for the proof leaf, and the author's later commit states it).
- **Rejected:** Code lanes starting from the text's own branch, where the old lines of version 10 contradict version 12.
- **Rests on:** the inspector's own model: 40 examples, 40 vectors and 150 streams with no difference. No Rust test ran.
- **Departs from the source?** not stated in the page
- **Who decided:** inspector's call, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `tokens/text-inspect/INSPECT.md` "Second look"; `tokens/text/FOR-INSPECTOR.md` "Fix round" and "After the second look"
- **For a specialist:** no
- **Note:** 583 older requirement lines that name something version 12 touches have not been read (listed in `tokens/text/UNREAD-LINES.md`); a sample of 60 held.

### Fourth issue: kinds of authorization (version 13)

#### D-824
- **Decision:** Call of 31 December, later withdrawn: "a late reversal takes nothing from a later approval" was meant also where the ended request number had been used up (reversed or cleared), not only where it had expired.
- **Chosen:** The wider rule; the author was told to use it, to work hand cases first and to stop if it broke something.
- **Rejected:** The narrow rule, only after an expiry.
- **Rests on:** the inspector's case G4: the rule as written held 150.00 where the merchant had been told 250.00.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** not taken; see the next entry.
- **Detail in:** `vfinal/CALLS-IN-MESSAGES.md` call 31
- **For a specialist:** no
- **Note:** Withdrawn the same day by call 33, after the author tried it and stopped. Kept here as the record of what was said.
- **Overtaken by D-825**

#### D-825
- **Decision:** A reversal that arrives after its approval has ended takes nothing from a later request only where that approval expired; under a request number that was used up (reversed or cleared) it can still take from a later request.
- **Chosen:** The narrow rule (`LIFE-164`): "a number that has expired". This is the standing rule.
- **Rejected:** The wider rule of the entry before (withdrawn): it breaks an invariant (the requests of a purchase add up to what was approved) in every hand case, and can keep 50.00 held beside a purchase already claimed in full.
- **Rests on:** the author's hand cases and both models; the inspector agrees and would put this reading first.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** one condition in `LIFE-164`, and the invariant VK10, which the inspector says could be weakened to bounds rather than dropped.
- **Detail in:** `vfinal/CALLS-IN-MESSAGES.md` calls 1 and 33; `v13/text/FOR-INSPECTOR.md` "Fix round", "Second fix round" and fork 12; `v13/text-inspect/INSPECT.md` "Third look" 2
- **For a specialist:** yes
- **Note:** Call 1 of 30 December gave the rule for an expired estimate: 300.00 expires, the full reversal comes late, the merchant asks 300.00 anew; as first written the old reversal took the whole new hold, so the merchant was told "approved" and nothing was held. Price of the narrow rule (case G4): 300.00 estimated, 100.00 claimed, 200.00 taken back, total raised to 300.00, then 250.00 asked and approved: 150.00 are held. No slot rule can be right for both this case and its twin. The slot can also not tell the order of a reversal and a new request in one window: the hold then stays.

#### D-826
- **Decision:** An estimate that has expired is marked as claimed above its approval only in a settlement step that posts something to it.
- **Chosen:** Mark only on posting.
- **Rejected:** Mark whenever a late reversal makes the earlier claim exceed what was left.
- **Rests on:** house rule; needed by the changed late-reversal rule (example R6).
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v13/text/FOR-INSPECTOR.md` "Fix round"
- **For a specialist:** no
- **Note:** Price: a reversal after the end of an estimate that also takes back claimed money is not flagged. On a final request it still is. Case: 100.00 claimed in time, the other 200.00 taken back after the end.

#### D-827
- **Decision:** A final-amount request can be raised by a further request and cannot be extended; the call to allow raising for estimates only was not carried out as first given.
- **Chosen:** Keep raising for final amounts; both readings stand in the fork, as the call allowed where the author shows the case that needs the other.
- **Rejected:** Only an estimate can be raised (the call of 30 December, after the draft's answer to its question 9); or, the inspector's view, such a request stands by itself.
- **Rests on:** house rule; seven days have to stay seven days (example E17).
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** one condition.
- **Detail in:** `v13/text/FOR-INSPECTOR.md` fork 6 and "Fix round"; `vfinal/CALLS-IN-MESSAGES.md` call 2
- **For a specialist:** yes
- **Note:** Keeps D-608 (which stands against D-292). Case: 100.00 final on 1 January, one cent more on 3 January, claim on 20 January: raised, the hold ends on 9 January and the claim is late; standing alone, the cent keeps the purchase open to 2 February and the claim is not late. No page records whether the coordinator accepted the author's case.

#### D-828
- **Decision:** A part claimed against a request whose record never arrived closes that purchase, also when the part is not the final one.
- **Chosen:** Close it and free the whole hold.
- **Rejected:** Only a final part closes, and the rest stays held (the inspector would show this to a specialist).
- **Rests on:** house rule; the record that may still come writes the requested amount, and the account of what was moved between numbers would be lost.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** one condition.
- **Detail in:** `v13/text/FOR-INSPECTOR.md` fork 11
- **For a specialist:** yes
- **Note:** Case: 400.00 held under an extension, the first request's record lost, a first part of 100.00 claimed under its number: the whole hold is freed and the next part is late; the other reading keeps 300.00 held. No claim is lost either way.

#### D-829
- **Decision:** An extension that can only be joined or converted after its first approval ends is applied one settlement step later, not in a second pass of the same step.
- **Chosen:** Keep the order of the settlement rules; the debug check exempts the two rules that may be left due.
- **Rejected:** A second pass in the same step, which gives another table at the barrier between the two steps and saves no money.
- **Rests on:** engineering; the inspector found that the first line made a debug build stop on a valid stream.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v13/text/FOR-INSPECTOR.md` "Second fix round" point 1; `v13/text-inspect/INSPECT.md` "Second look" and "Third look" 1
- **For a specialist:** no

#### D-830
- **Decision:** The text of version 13 (kinds of authorization) has passed and is final.
- **Chosen:** MERGE on the third look (`e26ff640`), after a first DO NOT MERGE and a second held for one line.
- **Rejected:** Holding it for the two sentences that could be more exact.
- **Rests on:** the inspector's own model; 82 examples; no Rust test ran.
- **Departs from the source?** not stated in the page
- **Who decided:** inspector's call, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v13/text-inspect/INSPECT.md` "Third look"; `vfinal/FOR-FIX-ROUNDS.md` "Version 13 passed its third look"
- **For a specialist:** no
- **Note:** For the join: 87 of 223 new ids are taken on the joined line, and on this branch alone no line says when a term starts. About 600 older proof lines were not read; a script checks no requirement line's words.

### Fourth issue: credit balance: payouts and take-backs (version 14)

#### D-831
- **Decision:** A merchant wants a refund back after the money has been paid out to the cardholder.
- **Chosen:** The take-back is refused in every case and the merchant bears it; fix round open.
- **Rejected:** Refuse only when the account would end above its limit (the inspector leans to this: it stops the same fraud and lets an honest duplicate be owed).
- **Rests on:** the source's words that the issuer has to agree; that the merchant bears it is an inference.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** one condition; balances and fees change.
- **Detail in:** `credit-balance/text/FOR-INSPECTOR.md` "Forks taken" 1; `credit-balance/text-inspect/INSPECT.md` 7 (1)
- **For a specialist:** yes
- **Note:** In cents on the pages: with a limit of 1,000.00, 50,000.00 refunded by mistake and paid out stays with the merchant either way; an honest duplicate of 300.00 that was paid out is the merchant's loss under the text's rule, and one paid-out cent is enough to block a take-back.

#### D-832
- **Decision:** A payout is asked for while approved purchases are not charged yet.
- **Chosen:** Set them against the unused limit and keep back only what goes beyond it.
- **Rejected:** Pay "any part of the remaining credit balance", as the regulation says.
- **Rests on:** fraud arithmetic: paying everything lets the same 50,000.00 leave twice.
- **Departs from the source?** yes, by the author's own reading of 12 CFR 1026.11.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `credit-balance/text/FOR-INSPECTOR.md` "Forks taken" 2
- **For a specialist:** yes
- **Note:** With a limit of 1,000.00 and a credit of 500.00, open purchases of 200.00 leave all 500.00 to be paid; open purchases of 1,400.00 leave 100.00.

#### D-833
- **Decision:** What must be paid by the due day after a refund was taken back.
- **Chosen:** The lower amount stays for that month.
- **Rejected:** Ask for the taken-back sum at once, which charges a late fee to somebody who paid all that was asked.
- **Rests on:** no source found.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `credit-balance/text/FOR-INSPECTOR.md` "Forks taken" 3
- **For a specialist:** no
- **Note:** A minimum is passed over for a month, which two people can arrange; the loss stays within the limit.

#### D-834
- **Decision:** A credit that arises after the payout and before the seventh business day.
- **Chosen:** Not paid until it is asked for again.
- **Rejected:** Pay what stands on the seventh business day, which needs a list of holidays and is later for everybody.
- **Rests on:** the regulation's comment names the day on which the refund has to be made.
- **Departs from the source?** yes, from comment 11(a)-2, as the page says.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `credit-balance/text/FOR-INSPECTOR.md` item 4 and "Forks taken" 4; `credit-balance/text-inspect/INSPECT.md` 3 (1c)
- **For a specialist:** yes

#### D-835
- **Decision:** How much a merchant can take back of a refund it sent by mistake.
- **Chosen:** Exactly the refund.
- **Rejected:** At most the purchase, as the network's manual says.
- **Rests on:** the earlier working reading (the whole amount of the refund), kept.
- **Departs from the source?** yes, where the refund was larger than the purchase; the manual counts its days from the clearing and the text from the credit.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `credit-balance/text/FOR-INSPECTOR.md` item 5 and "Forks taken" 5; `credit-balance/text-inspect/INSPECT.md` 7 (5)
- **For a specialist:** yes
- **Note:** A purchase of 100.00, refunded with 120.00 and taken back whole, leaves 0 owed; the manual's rule would leave the cardholder 20.00. The inspector: a specialist should confirm it.

#### D-836
- **Decision:** The smaller rules of payouts and take-backs.
- **Chosen:** An account that is not open is not paid and the request ends; a request with nothing to pay ends and leaves a count; the first of several take-backs of one refund on a day is judged and another may come after a refusal; a payout and a take-back use three reasons, one waiting request, five days, six statements and one cent as the draft recommended.
- **Rejected:** Each the other way: a standing order, the last take-back winning.
- **Rests on:** the draft's recommendations; the regulation knows no exception for a closed account.
- **Departs from the source?** possibly, for the account that is not open.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `credit-balance/text/FOR-INSPECTOR.md` "Forks taken" 6 to 8
- **For a specialist:** no
- **Note:** The version that blocks or closes accounts has to decide the first again. Six statements are 151 to 184 days, not the draft's 152 to 184.

#### D-837
- **Decision:** Money that was paid in by a payment that can still return.
- **Chosen:** Up to one credit limit of it may be paid out.
- **Rejected:** Pay none of it, which leaves somebody who overpaid by mistake waiting up to 60 days (the rulings page says none is paid).
- **Rests on:** the payments draft takes held money off the unused limit; the inspector holds the two texts right and the rulings page to be corrected.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `credit-balance/text/FOR-INSPECTOR.md` item 1 and "Forks taken" 9; `credit-balance/text-inspect/INSPECT.md` 3 (1a)
- **For a specialist:** yes
- **Note:** The rulings page on its own branch still says otherwise.

#### D-838
- **Decision:** A charge that comes after its hold has ended or been reversed, above its approval or without one, is posted in full, also after the credit has been paid out.
- **Chosen:** Left to the charge, that is to chargebacks; the credit-balance text records it as the one open hole.
- **Rejected:** Close it in the payout rules or in the chargeback rules.
- **Rests on:** it has been there since version 4.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `credit-balance/text/FOR-INSPECTOR.md` item 2 and "Forks taken" 10; `credit-balance/text-inspect/INSPECT.md` findings 11 and 12 and 7 (10); `vfinal/FOR-FIX-ROUNDS.md` (16:59)
- **For a specialist:** yes
- **Note:** Nobody owns it: the chargeback text plays the same case and says that the rules of credit balances are to prevent it, and the credit-balance text leaves it to chargebacks. For the owner and the last joining step. Figures on the pages: one stream turns 0 owed into 50,000.00 owed by one payout; over a year, on one account, 2,296,000.00 when holds run out (the same without a payout) and, when a merchant reverses each hold with 1,024 approvals, 52,174,000.00 without a payout and 52,224,000.00 with one. The inspector's blocking finding is that the author's "a payout adds nothing" is false for the second figure.
- **Overtaken by D-880** (only as to which area owns it: chargebacks; it is still not designed)

#### D-839
- **Decision:** The text of version 14 may not yet be built from.
- **Chosen:** DO NOT MERGE: the rules are sound (the inspector's own model agrees on 74 examples, 120 vectors and 400 streams); older requirement lines still end at version 7 or 9 and one figure about cash is wrong. A fix round was sent.
- **Rejected:** Build from it now.
- **Rests on:** the inspector's model.
- **Departs from the source?** not stated in the page
- **Who decided:** inspector's call, not yet seen by Julian
- **Cost to reverse:** a few words in the places named; no rule, example or model changes.
- **Detail in:** `credit-balance/text-inspect/INSPECT.md`; `vfinal/FOR-FIX-ROUNDS.md` (16:59)
- **For a specialist:** no
- **Note:** No fix round is recorded yet, so this stands open.
- **Overtaken by D-881**

### Fourth issue: payments completed: payments that come back (version 15)

#### D-840
- **Decision:** A statement paid in time still bears interest when the payment for the statement before it comes back.
- **Chosen:** Charge it, exactly as for a cardholder who never paid the first one.
- **Rejected:** Spare the second statement (the kinder reading).
- **Rests on:** 12 CFR 1026.54(b)(2) set against 1026.5(b)(2)(ii)(B); it is version 8's own fork, so the two turn together.
- **Departs from the source?** possibly; the strictest reading of 1026.5(b)(2)(ii)(B) would keep even the statement of the bad payment free of interest, as the design says.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** one mark, in version 8.
- **Detail in:** `payments/text/FOR-INSPECTOR.md` "Forks taken" 1 and "What reading the sources changed"
- **For a specialist:** yes
- **Note:** The page's example, in cents: the next cycle costs 1,189 (11.89) against 598 under the kinder reading, on 300.00 and 500.00 statements.

#### D-841
- **Decision:** The interest and the fee that a returned payment adds, late fees as charged, and the lack of a returned-payment fee.
- **Chosen:** Put the added interest and fee into the next minimum; hold late fees as charged; no returned-payment fee.
- **Rejected:** Leave the added sums out of the minimum (tried: the dearer years remain); a returned-payment fee in place of the late fee.
- **Rests on:** the draft's recommendations; the regulation allows a returned-payment fee.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** one term of a formula; a parameter and a few lines for the fee.
- **Detail in:** `payments/text/FOR-INSPECTOR.md` "Forks taken" 2 and 3 and item 3
- **For a specialist:** yes
- **Note:** Over a year in the drawn cases a cardholder who goes on paying the old minimum can be charged up to 401.84 more in late fees; one who sends a bad cheque for all of 300.00 each month pays 27.08 in fees, one who sends nothing 469.55.

#### D-842
- **Decision:** How long a payment can come back, and what money beyond what was owed may do meanwhile.
- **Chosen:** 60 days from the credit, a fixed number; money beyond what was owed waits those 60 days before it can be spent, for honest cardholders too.
- **Rejected:** Another number of days (no source gives one); let a prepayment be spent at once, as 12 CFR 1026.11(a)(2) would have it.
- **Rests on:** house rule; it is what bounds the loss.
- **Departs from the source?** yes: 1026.11(a)(2) by the author's own reading; 1005.6(b)(3) counts its 60 days from the bank statement, not from the transfer.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** one constant for a smaller number; more history slots for a larger one; one term of the unused limit.
- **Detail in:** `payments/text/FOR-INSPECTOR.md` "Forks taken" 4 and 5
- **For a specialist:** yes
- **Note:** With a limit of 500.00 and nothing owed, a payment of 200.00 leaves 500.00 to spend, not 700.00.

#### D-843
- **Decision:** A second payment under a number already used.
- **Chosen:** Not credited; it is only counted.
- **Rejected:** Credit it under a number of its own.
- **Rests on:** no generated stream has one, and the count shows it.
- **Departs from the source?** yes, 12 CFR 1026.10, by the author's reading.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** a rule for giving it a number.
- **Detail in:** `payments/text/FOR-INSPECTOR.md` "Forks taken" 6
- **For a specialist:** no

#### D-844
- **Decision:** How a returned payment finds its payment, and a number beyond the last place.
- **Chosen:** A return names the time stamp as well as number and amount; a number beyond the last place is counted on the account, not rejected.
- **Rejected:** Match on number and amount (the draft); a rejected record for the number.
- **Rests on:** a refused duplicate can have the amount of the good payment, which a return would then take back.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `payments/text/FOR-INSPECTOR.md` "Where my reading differs" 1 and 2
- **For a specialist:** no

#### D-845
- **Decision:** What the issuer can lose to a payment that comes back.
- **Chosen:** The text says at most one credit limit.
- **Rejected:** Say "within the 60 days": after them the return is refused and the loss has no bound.
- **Rests on:** the inspector's run.
- **Departs from the source?** not stated in the page
- **Who decided:** inspector's call, not yet seen by Julian
- **Cost to reverse:** one sentence.
- **Detail in:** `payments/text-inspect/INSPECT.md` finding 3
- **For a specialist:** yes
- **Note:** Case: limit 500.00; a payment of 999,999.99 is credited, its hold ends on day 60, the account spends 1,000,499.99 and the payment then comes back: the issuer has lost 999,999.99.
- **Overtaken by D-890**

#### D-846
- **Decision:** A case the payment text and the statement text both leave open: a corrected payment comes back.
- **Chosen:** Both authors are to write it as an open question; neither text says what happens to interest given back.
- **Rejected:** not yet worked.
- **Rests on:** the two inspections of 31 December.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `vfinal/FOR-FIX-ROUNDS.md` (17:13)
- **For a specialist:** yes
- **Note:** The same note: the history of days is too short once a payment has moved three days or more.

#### D-847
- **Decision:** The text of version 15 may not yet be built from.
- **Chosen:** DO NOT MERGE: the rules are right, but two older built lines are false at version 15 and have to be bounded first; a fix round was sent.
- **Rejected:** Build from it now.
- **Rests on:** the inspector's own model: 55 examples, 128 vectors, 2,250 streams.
- **Departs from the source?** not stated in the page
- **Who decided:** inspector's call, not yet seen by Julian
- **Cost to reverse:** one clause in each of two lines; no rule or figure changes.
- **Detail in:** `payments/text-inspect/INSPECT.md`
- **For a specialist:** no
- **Note:** No fix round is recorded yet, so this stands open.
- **Overtaken by D-889**

### Fourth issue: second interest rate (version 16)

#### D-848
- **Decision:** An offer purchase (deferred interest) that is posted in the last two billing cycles of the offer: which balances a payment is divided by.
- **Chosen:** The balances of the last statement, as the regulation's comment permits.
- **Rejected:** The balances of the day the payment is credited, which would give the offer the money.
- **Rests on:** comment 53-2 permits both and asks for one method from cycle to cycle; the inspector finds no comment on this case.
- **Departs from the source?** no, by both author and inspector: within comment 53-2; whether 53-2 is meant to reach the case is the question for a specialist.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** more than the other rate forks: no slot keeps whether a purchase posted before or after a payment.
- **Detail in:** `rate/text/FOR-INSPECTOR.md` fork 9 and "Where the division leaves the regulation" 3; `rate/text-inspect/INSPECT.md` "Second look" 5
- **For a specialist:** yes
- **Note:** One account: 60,000 deferred, 15,000 more posted on 14 July, 50,000 paid on 20 July (cents on the page): 6,266 (62.66) of accrued interest are charged, against 0 by the other method. It needs no missing clock record. The inspector asks for one sentence on the decision page that says so.

#### D-849
- **Decision:** Whether interest accrued on a deferred balance goes into the next minimum payment in full.
- **Chosen:** In full.
- **Rejected:** Only the interest of the month.
- **Rests on:** no source settles it; one formula.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** one term of a formula and one sentence on the statement.
- **Detail in:** `rate/text/FOR-INSPECTOR.md` fork 1 and "The forks, both views"
- **For a specialist:** yes
- **Note:** An account that never missed a payment becomes late by the formula: in the example, 2,500 a month that were enough before are short of 5,015 and a late fee of 3,000 follows (cents). The inspector would keep it and puts it first on the specialist's list.

#### D-850
- **Decision:** Grace with two balances, the order of the minimum, and a credit in the last two cycles.
- **Chosen:** Grace for each balance by itself; the minimum goes to the lower rate first; a credit used in the last two cycles goes to the offer first; what is left at the end of an offer takes the grace of the standard balance.
- **Rejected:** Grace lost on both (the practice of a 2014 bulletin); the minimum to the higher rate; standard first.
- **Rests on:** the draft's recommendations; comment 53-1 for the minimum, and agreements of 2016 to 2019.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** two lines for grace; one line or one mark for each of the others.
- **Detail in:** `rate/text/FOR-INSPECTOR.md` forks 2 to 4 and "Where the division leaves the regulation" 4
- **For a specialist:** yes
- **Note:** The inspector: the minimum to the lower rate is lawful but surprises (6,544 against 4,255 of interest in one account); ask for a present agreement.

#### D-851
- **Decision:** The smaller rules of an offer, and returned goods.
- **Chosen:** A refused offer is refused for good; an account at a rate of 0 has no offer; the generator's settings are invented; interest accrued on goods that are returned is not decided here.
- **Rejected:** A later offer may count; give the accrued interest back on returned goods (recommended there).
- **Rests on:** no refunds exist on this text's base.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** one state, one comparison.
- **Detail in:** `rate/text/FOR-INSPECTOR.md` forks 5 to 8
- **For a specialist:** no
- **Note:** Returned goods stay open: with the draft's example, 60,000 for 151 days accrues 5,957.

#### D-852
- **Decision:** Cases in which the division leaves the cardholder worse off and departs from the regulation when a clock record is missing.
- **Chosen:** State them: a payment on the first day of the last two cycles with no clock record between is credited to the standard part first; a statement cut so late that it is due after the offer ends does not turn early.
- **Rejected:** Change the step so that it closes before it credits.
- **Rests on:** stated in design section 14.1.
- **Departs from the source?** yes, 12 CFR 1026.53(b)(1)(i) and comment 53(b)-2, both only with a missing clock record.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `rate/text/FOR-INSPECTOR.md` "Where the division leaves the regulation" 1 and 2
- **For a specialist:** no

#### D-853
- **Decision:** The text of version 16 (second rate) may be built from.
- **Chosen:** MERGE on the second look: the three blocking faults are closed and no rule of money changed.
- **Rejected:** Another round.
- **Rests on:** the inspector's model and 66 plus 7 planted wrong programs; the Rust run at the head passed 1,134 tests with none failed.
- **Departs from the source?** not stated in the page
- **Who decided:** inspector's call, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `rate/text-inspect/INSPECT.md` "Second look"
- **For a specialist:** no
- **Note:** One sentence on the decision page is still asked for; one floor of the test set rests on a single case.

### Fourth issue: stand-in completed (version 17)

#### D-854
- **Decision:** The text of stand-in completed is final after one phrase was changed.
- **Chosen:** MERGE: the second look said do not merge for one phrase and, with it changed, merge without a third look; the coordinator changed the phrase itself instead of sending it to the author, to save a round.
- **Rejected:** Send the phrase back to the author and look a third time.
- **Rests on:** the two blocking findings are closed and the inspector's model agrees at the new head.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** nothing.
- **Detail in:** `vfinal/CALLS-IN-MESSAGES.md` call 18; `standin2/text/FOR-INSPECTOR.md` "After the second look"; `standin2/text-inspect/INSPECT.md` "Second look"
- **For a specialist:** no
- **Note:** One word on the change from version 6 to 17 is left to the joining step. No Rust was written or run.

#### D-855
- **Decision:** A card check that fails on a late request now needs no rule of its own.
- **Chosen:** The request is a rejected record, in time or late, under version 10's rule; nobody answers it and it marks no silence block.
- **Rejected:** Limit two sentences of the text to late requests (the inspector's earlier proposal).
- **Rests on:** version 10's changed rule (D-629); no requirement line of version 17 speaks of the check and no value changed.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** four places in the text and waiting examples depend on it, if version 10's rule changes again.
- **Detail in:** `standin2/text/FOR-INSPECTOR.md` "Fix round" N4
- **For a specialist:** no

#### D-856
- **Decision:** What closes the wrong programs that passed every test of the late answer.
- **Chosen:** Five more worked examples and four more invariants (`STANDIN-175` to `-178`); one condition more than the inspector proposed for the first of them, without which a right program is reported.
- **Rejected:** The examples as they stood.
- **Rests on:** the inspector's planted errors.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `standin2/text/FOR-INSPECTOR.md` "Fix round" N2, N3 and "How many misreadings pass every invariant"
- **For a specialist:** no
- **Note:** Still 13 of 62 wrong programs pass every invariant (8 of the first 55, 5 of the 7 added); each breaks an example.

### Fourth issue: accounts opened during the year (version 18)

#### D-857
- **Decision:** From which day a new account counts as open, so which statements it gets.
- **Chosen:** The day that the opening message states, held inside the hour, or the gap between two runs of the hourly job, in which the message was read (the third reading, taken on 31 December; the day is stored in two new bytes of the approval-side account record).
- **Rejected:** The day of the step that finds the account (the reading taken until then); or the message's day wherever it falls.
- **Rests on:** keeps nearly every statement the regulation says is owed, and a wrong date can harm one window only; the inspector ranks it first.
- **Departs from the source?** in part: 12 CFR 1026.5(b)(2)(i) wants a statement for each cycle that ends with more than 1.00; with a wrong or late date in a gap the rule also goes below the floor of 1026.52(a)(1).
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** the other reading drops the two bytes again; moderate.
- **Detail in:** `vfinal/CALLS-IN-MESSAGES.md` calls 28 and 30; `openings/text/FOR-INSPECTOR.md` "Second round", "Leftovers" and "Forks taken" 1; `openings/text-inspect/INSPECT.md` "Second look", "Third look"; `vfinal/ALLOCATION.md`
- **For a specialist:** yes
- **Note:** The three readings, on 2,219 accounts in hostile made streams: held day, 5 lose their first statement (all 5 owed), latest first close 32 days after the message; finding-step day, 154 lose it (150 owed), 63 days; bare message day, none by definition, 256 dated ahead get it later. Its three costs: a date only hours early, across a midnight in a gap, bills the day of the opening itself (16 of 148 added statements); 12 accounts pay more late fees and none fewer; "owed" says a little too much for 3 of the 145 kept, which had 1.00 or less on the account by the closing day. A wrong date also stays: a second message does not correct it. Figures that differ: the owed accounts lost by the earlier reading were first given as 25, which is what the owner was told on 30 December, and are 150 by both author and inspector; the statements the held day keeps are 137 of 150 in call 28 (the inspector's window began at the first day of the range) and 145 in the author's second round and the third look; the third cost is 9 in the third look before its correction and 3 after. These are no rates of a real year. In a well-formed year the three readings never differ.

#### D-858
- **Decision:** The text of version 18 may be built from, once the version 7 text is part of its branch.
- **Chosen:** MERGE (third look) on that condition.
- **Rejected:** Building from the branch as it stands, where a needed line of version 7 is missing.
- **Rests on:** the inspector's own model; no Rust was built or run.
- **Departs from the source?** not stated in the page
- **Who decided:** inspector's call, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `openings/text-inspect/INSPECT.md` "Second look" and "Third look"; `openings/text/FOR-INSPECTOR.md` "Leftovers"
- **For a specialist:** no
- **Note:** Three points of the third look were taken in words; lines with two behaviours were left. A change of version into 18 in a running year stays impossible (D-694); a condition of D-696 was reworded, and interest now counts an account open from the held day (D-697).

### Fourth issue: acquirers (version 19)

#### D-859
- **Decision:** The approval carries no mark when a charge or a request comes through the wrong merchant's bank, for want of room, not because a mark is impossible.
- **Chosen:** No mark: the charge is posted, the approved shop's bank is owed, and only the input shows that another bank sent it.
- **Rejected:** A mark, which needs another cut of the bytes the issuer's processing step may write or another layout of a byte that versions 10 and 20 fill.
- **Rests on:** engineering: approval byte 1 is taken whole by versions 10 and 20; byte 0 bits 6 and 7 are held by kinds of authorization and bit 2 by stand-in.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** a change to the layout of version 10 or 20, or to which bytes a step may write.
- **Detail in:** `vfinal/CALLS-IN-MESSAGES.md` calls 3 and 20; `vfinal/ALLOCATION.md` "APPROVAL byte 1, stated"; `acquirers/text/FOR-INSPECTOR.md` "Fix round" N1 and fork 1
- **For a specialist:** no
- **Note:** Keeps D-699; its stated reason changes. The call of 30 December allowed a mark if a bit were free on every text branch; none is. No invariant notices the case.

#### D-860
- **Decision:** A one-cent final charge from another shop against an approved purchase takes the claim of the true charge that follows with the same part number.
- **Chosen:** As the rules stand: the cardholder pays 0.01, the approved shop's bank is owed 0.01, and the true charge of 100.00 is lost with no rejected record.
- **Rejected:** Owe the sending bank; or refuse a charge that names another shop than the approved one.
- **Rests on:** house rule; the card network's rule that a party enriched by an error repays the one who bore the loss is named by the inspector (rule 2.20, read as text).
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** one line of settlement for who is owed; no byte.
- **Detail in:** `acquirers/text/FOR-INSPECTOR.md` fork 2; `acquirers/text-inspect/INSPECT.md` N3, N7 and "Hard places"
- **For a specialist:** yes
- **Note:** Adds to D-700. The inspector says a specialist should see this row. Objection he expects to the whole rule: in practice the bank that presents is paid and errors are put right between the banks.

#### D-861
- **Decision:** The text of version 19 (acquirers) may be built from, with four things to do before it is joined.
- **Chosen:** MERGE on the second look: both blocking findings closed; a ninth invariant (the first accepted request of an approval named the right issuer and came from the right bank) and seven examples added, no rule changed.
- **Rejected:** Holding it until every requirement line that names no version has been read (623 proof lines have not).
- **Rests on:** the inspector's own model; 45 examples. No Rust was run.
- **Departs from the source?** not stated in the page
- **Who decided:** inspector's call, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `acquirers/text-inspect/INSPECT.md` "Second look"; `acquirers/text/FOR-INSPECTOR.md` "Fix round" and "Leftovers"
- **For a specialist:** no
- **Note:** The new invariant sees nothing without the input, and misses a wrong-bank request that would have been declined anyway. Three lines of the joined line are false from version 9 or later and go to the joining agent; lines that say "19" alone need forms for versions 20 and 21. A change of a running year into version 19 is not possible.

### Fourth issue: entry limits and virtual cards (version 20)

#### D-862
- **Decision:** A request without proof of presentation whose request number is sixteen or more ahead of the expected one is dropped: no answer, no rejected record, nothing changes.
- **Chosen:** Drop it (the working reading given on 30 December and carried out in the fix round, `3282300a`); proven requests may carry any number.
- **Rejected:** Take any number (one request then ends an account and nobody is shut out by lost messages); charge a point for each number leapt over and move no number on a refusal (the inspector's fork); state the weakness and leave it.
- **Rests on:** house rule with no source (HR-E12); the inspector confirmed the engine needs no change.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** one condition in the network's step, two requirement lines, five examples.
- **Detail in:** `vfinal/CALLS-IN-MESSAGES.md` calls 7 and 16; `entry-limits/text/FOR-INSPECTOR.md` "Fix round", "Last round" and fork 0; `entry-limits/text-inspect/INSPECT.md` "Second look" 1
- **For a specialist:** yes
- **Note:** A stranger with the bare card number still ends the account, chip included: 16 requests for a run of 256 request numbers, 128 for 2,048; he need not know where the account stands or spend a point. Sixteen in an hour silence that hour. Honest price: after sixteen of the cardholder's own requests are lost in a row, typed, striped and on-file purchases get silence until a proven one arrives; an account that never proves anything stays dead. Measured on 400 accounts: a 48-hour outage brings 17 to the drop, 96 hours 162, and with nothing ever proven 372 are dead. The inspector's own draws give 13, 139 and 379: the two differ because the random draws differ.

#### D-863
- **Decision:** A late approval from the card issuer (the network had not approved; the issuer answered after the time limit) uses none of the daily points for unproven purchases and meets no ceiling.
- **Chosen:** Keep it so at the joining of version 20; kept for the owner.
- **Rejected:** Late approvals count towards the points once the issuer knows of them (which a specialist would more likely expect).
- **Rests on:** the reading that changes least where stand-in completed meets entry limits; no source.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `vfinal/CALLS-IN-MESSAGES.md` call 23; `vfinal/join/steps/12-21-READER.md`; `vfinal/join/steps/20.md` reading 20-2; `entry-limits/text/FOR-INSPECTOR.md` fork 8
- **For a specialist:** yes
- **Note:** With a slow issuer a thief who only types the number gets up to 25,499.90 in a cycle of 31 days, and the same purchase is refused when the issuer is quick and approved when it is slow. The same 25,499.90 is the author's bound for stand-in approvals (D-711): 9,999.90 by points and 500.00 a day on up to 31 days.

#### D-864
- **Decision:** A charge that has merely arrived no longer stops a virtual card's purchase being marked; only a charge that a settlement step has already posted does.
- **Chosen:** Read the mark rule from the posted amount (the last round, `97918035`).
- **Rejected:** The first rule: any charge that has arrived before the second half of its request prevents the mark.
- **Rests on:** the author's and the inspector's count over 1,092 orders of records.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** one condition before code is built; after that, stored bytes. A checker needs the settlement steps between the two records.
- **Detail in:** `vfinal/CALLS-IN-MESSAGES.md` call 15; `entry-limits/text/FOR-INSPECTOR.md` "Last round" and fork 5; `entry-limits/text-inspect/INSPECT.md` "Second look" 3
- **For a specialist:** no
- **Note:** Exact on 762 of 1,092 orders against 444, nearer in 318, farther in none; it leaves too much on the virtual card in 165 orders instead of 324, never by more than 15 dollars.

#### D-865
- **Decision:** The text of version 20 may be built from, but only once it is joined with the final tokens text.
- **Chosen:** MERGE on the second look: the two blocking faults of the text are closed; the third is closed only at the join.
- **Rejected:** Building from the text's own branch, where one old line still contradicts version 20.
- **Rests on:** the inspector's own model; 45 examples; the Rust run was on the first head only.
- **Departs from the source?** not stated in the page
- **Who decided:** inspector's call, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `entry-limits/text-inspect/INSPECT.md` "Second look"; `entry-limits/text/FOR-INSPECTOR.md` "Fix round" and "Last round"
- **For a specialist:** no
- **Note:** 92 of the 168 new requirement lines are held by reading alone. The waiting examples of version 12 have one program and nobody owns a second.

### Fourth issue: card numbers (version 21)

#### D-866
- **Decision:** At version 21 a sender without the key learns by claiming that a wallet token was issued; at version 12 he learns nothing about it.
- **Chosen:** Left as it is: an issued token gets code 9 and a number nobody has gets no answer.
- **Rejected:** Make the two answer alike, which "no account, no answer" does not allow; the inspector asks for one sentence saying why the two texts differ.
- **Rests on:** follows from the rule that an unknown number is not answered; house rule.
- **Departs from the source?** not stated in the page
- **Who decided:** inspector's call, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `card-numbers/text-inspect/INSPECT.md` "Second look"
- **For a specialist:** yes
- **Note:** He cannot use the token. Whoever reads the rejected records sees which account a tried number belongs to; the inspector would keep that, since the bank then sees whose card is being tried.

#### D-867
- **Decision:** A request whose number leads to an account but whose card proof fails is a rejected record that names the account; a number that leads nowhere is tested first.
- **Chosen:** The number is judged before the proof; both give the same reason, told apart only by the record's account field.
- **Rejected:** Judge the proof first, which cannot be done: there is no account to compute a value from.
- **Rests on:** follows from version 10's rule that a failed proof is a dead letter.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `card-numbers/text/FOR-INSPECTOR.md` "Fix round" 7a (`NUMBER-050`); `card-numbers/text-inspect/INSPECT.md` "Second look"
- **For a specialist:** no
- **Note:** Carries D-548 into version 21. The number of rejected records that a good run expects is no longer 0.

#### D-868
- **Decision:** Requests that find no account, or are refused for their proof, take a request number that the entry-limit count of version 20 never sees.
- **Chosen:** Left for the joining step to decide, first whether to accept the price: sixteen such requests in a row would put the account's next honest typed request out of reach until a proven one arrives.
- **Rejected:** Count them for the reach.
- **Rests on:** the two texts meeting (versions 20 and 21).
- **Departs from the source?** not stated in the page
- **Who decided:** inspector's call, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `card-numbers/text-inspect/INSPECT.md` "Second look", for the joining step
- **For a specialist:** yes

#### D-869
- **Decision:** The text of version 21 (card numbers) may be built from, but only once it is joined over the final versions 10 and 12.
- **Chosen:** MERGE on the second look: the four blocking findings are closed; the 75 older mutation kinds are given a reading each.
- **Rejected:** Building from the text's own branch, where the older version 12 still answers a wrong value with a code.
- **Rests on:** the inspector's own model: 23 examples, 421 values with no difference. No Rust of version 21 exists.
- **Departs from the source?** not stated in the page
- **Who decided:** inspector's call, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `card-numbers/text-inspect/INSPECT.md` "Second look"; `card-numbers/text/FOR-INSPECTOR.md` "Fix round"
- **For a specialist:** no
- **Note:** One sentence and two renumberings are owed at the join. The fork above all the others, whether to build the area or only to check it, stands for the owner (see D-721).

### Fourth issue: statement completeness (version 22)

#### D-870
- **Decision:** From which disputes rule the statement text takes the judging of late fees again after a correction.
- **Chosen:** From the disputes text's lines `DISP-090` to `-093`, and not from `DISP-144` as it stood at `d68ac8cf`, which had a fault (a statement whose payment was late was skipped).
- **Rejected:** Take `DISP-144` as it stood.
- **Rests on:** the inspector's finding on the disputes text.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 30 December, not seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `vfinal/CALLS-IN-MESSAGES.md` call 6; `statement/text/FOR-INSPECTOR.md` "Call 3, B2"; `statement/text-inspect/INSPECT.md` "Second look" 2
- **For a specialist:** no
- **Note:** The fix round then took the repaired disputes rule, `DISP-144` included; the second look finds that it does not carry the fault. The disputes branch has moved since, so the joining step has to compare the lines again.

#### D-871
- **Decision:** Three places where the statement text judges a corrected fee otherwise than the disputes text.
- **Chosen:** A statement that asked the right amount is judged by the payments that count by its due day, not by later ones; a payment that was moved leaves the cycle it entered; a fee that has gone back never comes to hold again.
- **Rejected:** The disputes rule in all three (all payments up to the next cut count).
- **Rests on:** disputes move no payment; the statement asked for the right amount.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** one late credit can also be a billing error, and the two ways then end differently.
- **Detail in:** `statement/text/FOR-INSPECTOR.md` "Call 3, B2" and "For the joins of 11 and 22" 2
- **For a specialist:** yes
- **Note:** Case: the bank holds up 10.00 of a payment, 25.00 were asked, the cardholder pays 15.00 after the due day: under disputes the fee goes, here it holds.

#### D-872
- **Decision:** Four questions for the joining of the statement text with disputes.
- **Chosen:** Left open; what stands in the statement text today: a moved payment is taken out of one cycle and added to another; a cycle charged from its first day that now is not takes the sum collected day by day; a later payment's money goes to the lowest place.
- **Rejected:** One cycle for a moved payment (then 500.00 comes out as minus 500.00 in one example); the sum worked out as if every payment had come on the due day, by which the cardholder gains a little.
- **Rests on:** the inspector compared both texts by reading; nothing was run with both.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** the disputes rule needs a sixth value and a new clause (`DISP-145` cannot carry the correction as worded).
- **Detail in:** `statement/text/FOR-INSPECTOR.md` "For the joins of 11 and 22"; `statement/text-inspect/INSPECT.md` "Second look" 2; `vfinal/FOR-FIX-ROUNDS.md` (15:39)
- **For a specialist:** no

#### D-873
- **Decision:** How far the exact correction is exact.
- **Chosen:** A correction gives back exactly what the mistake caused while no balance was below 0 on a day; otherwise the cardholder owes less, never more, up to a ceiling on the interest given back per statement place.
- **Rejected:** A wider byte or another slot, so that no ceiling is needed.
- **Rests on:** all 64 bytes of the place are used; measured on the models.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `statement/text/FOR-INSPECTOR.md` "Fix round" call 2 and "After the second look"; `statement/text-inspect/INSPECT.md` "Second look" 1
- **For a specialist:** no
- **Note:** In 249 accounts that were in credit on some day 205 end equal and 44 owe less, at most 602.84; the author's own runs reach 1,821.89. The ceiling (4,294,967,295 cents per place) is reached only by a payment entered five years late at 100 per cent a year.

#### D-874
- **Decision:** Old requirement lines of the world, engine and proof parts that list versions without 22.
- **Chosen:** Not reworded; one sentence at the head of each file says that they hold with 22.
- **Rejected:** Reword the 21 lines.
- **Rests on:** fewer changed built lines.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `statement/text/FOR-INSPECTOR.md` "Version 22"
- **For a specialist:** no
- **Note:** Engineering. The joining step has to read the lists.

#### D-875
- **Decision:** The statement text is final and may be built from.
- **Chosen:** MERGE on the second look; three sentences to correct when convenient and five points for the join with disputes.
- **Rejected:** Another round.
- **Rests on:** the inspector's model: all 78 examples from the text, one difference, a wrong word.
- **Departs from the source?** not stated in the page
- **Who decided:** inspector's call, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `statement/text-inspect/INSPECT.md` "Second look"; `statement/text/FOR-INSPECTOR.md` "After the second look"
- **For a specialist:** no

### Fourth issue: chargebacks (version 23)

#### D-876
- **Decision:** A claim that was withdrawn, also one credited in part, and whether it bars another claim on the same purchase.
- **Chosen:** It bars nothing, and nothing is set aside for it once it has ended; the part credit stays with the cardholder and comes off what the next claim can be for.
- **Rejected:** A withdrawn claim bars a further one.
- **Rests on:** working reading of the fix round; three models agree on 60 random streams.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** one rule; the joined disputes text has to treat a claim withdrawn with a credit the same way (`CHARGEBACK-129`), else one example reads 390,000 for 715,000 cent-days.
- **Detail in:** `chargebacks/text/FOR-INSPECTOR.md` "Fix round" 2 and 6; `chargebacks/text-inspect/INSPECT.md` "2. C2"
- **For a specialist:** yes

#### D-877
- **Decision:** Interest and an earlier late fee on a purchase whose claim was denied or withdrawn and that the merchant's side nevertheless paid back.
- **Chosen:** They stay with the purchase.
- **Rejected:** Return them with the purchase (a second decision, to be asked apart).
- **Rests on:** no rule asks for their return, and the desk has no message to return them until the statement text is under this one.
- **Departs from the source?** no, by both pages: no rule asks for it.
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `chargebacks/text/FOR-INSPECTOR.md` "Fix round" N3 and forks 4, 5; `chargebacks/text-inspect/INSPECT.md` "The forks" 2, 4, 5
- **For a specialist:** yes
- **Note:** The design states one case, 13,207 against 0 (cents). This stands with D-760 and D-761 (interest and an earlier late fee on a contested purchase stay): the author keeps both; the inspector finds them hard to defend to a customer whose purchase nobody stands behind; a specialist should be asked. Also: the issuer bears a lost chargeback (D-759), where an issuer that credits provisionally would, within its time limit, charge the cardholder again, and the specialist should say which is meant to be shown.

#### D-878
- **Decision:** Old requirement lines that version 23 makes untrue.
- **Chosen:** Seventeen lines now end at version 22, each with a form for 23; among them built ones (`LIFE-008`, `SETTLE-049`, `PROOF-186`).
- **Rejected:** The five the inspector found alone.
- **Rests on:** a script that holds 91 old lines to the model's tables, and reading.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `chargebacks/text/FOR-INSPECTOR.md` "Fix round" 1; `chargebacks/text-inspect/INSPECT.md` "1. C1"
- **For a specialist:** no
- **Note:** Engineering. A rules change under built lines, to be carried at the merge.

#### D-879
- **Decision:** Whether the text of chargebacks may be built from.
- **Chosen:** First do not merge (five old lines; a withdrawn claim after a part credit); after the fix round, fit to join but not a base for code before it is joined with a disputes text that has passed; five points held for one author round after the disputes fourth look.
- **Rejected:** Build from it now.
- **Rests on:** the inspector's model: 61 examples, 2,589 values; the disputes text has since passed and the last chargebacks round has started.
- **Departs from the source?** not stated in the page
- **Who decided:** inspector's call, not yet seen by Julian
- **Cost to reverse:** among the five: reword one line so that two texts agree (else 1,170,000 cent-days for 990,000), add an example with two claims, extend one invariant.
- **Detail in:** `chargebacks/text-inspect/INSPECT.md` "What the join must settle"; `vfinal/FOR-FIX-ROUNDS.md` (17:14)
- **For a specialist:** no
- **Note:** 28 of the 29 wrong programs that passed every invariant are caught now; "an open chargeback bars a claim" is caught by examples only and would cost a cardholder 60,000 cents and a late fee.
- **Overtaken by D-892** (only as to the five held points: they are done, and the text passed a third look)

### Fifth issue: charges that no hold covers, and the credit balance text's last round

#### D-880
- **Decision:** Which area closes the hole of charges that are posted in full without a hold that covers them (after the hold has ended, after the merchant reversed it, above the approval or with no approval), and when it is designed.
- **Chosen:** Chargebacks owns it, as an addition after the last join; no rule is written now, and nothing is designed until the owner has seen it.
- **Rejected:** A rule inside the credit-balance text (the chargebacks design says it is for those rules to prevent it); writing an issuer's chargeback right now.
- **Rests on:** The source for that right is the chargeback guide, which is not public; the hole is older than both texts (versions 4 and 7 have it without any payout). The credit-balance inspector confirmed the hole on the final text.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** nothing yet; a later addition under its own rules version or join.
- **Detail in:** `credit-balance/text/FOR-INSPECTOR.md` "Fix round" part 5; `credit-balance/text-inspect/INSPECT.md` 10.7; `vfinal/CALLS-IN-MESSAGES.md` call 38
- **For a specialist:** yes
- **Note:** Figures of the pages: on a limit of 1,000.00, with 50,000.00 paid in and paid out again, the charge leaves 50,000.00 owed; in the honest case (a stay of 1,500.00 paid in advance and charged on the fifteenth day) 1,500.00 are in hand and 1,525.00 owed; over a year on one account 2,296,000.00 when holds run out and up to 52,224,000.00 when a merchant reverses each hold.

#### D-881
- **Decision:** Whether the text of version 14 (paying out a credit balance, taking a refund back) may be built from.
- **Chosen:** MERGE on the second look: both blocking points are closed (older lines bounded, the yearly figure corrected) and no rule, older example or model changed.
- **Rejected:** Holding it for the hole above, or for the two small points left (a missing colon in `PAYOUT-116`, one price in a note taken from an old seed).
- **Rests on:** The inspector's model equals the author's on 200 new streams with no difference; all 126 added or reworded lines read whole.
- **Departs from the source?** not stated in the page
- **Who decided:** inspector's call, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `credit-balance/text-inspect/INSPECT.md` section 10; `credit-balance/text/FOR-INSPECTOR.md` "Fix round"
- **For a specialist:** no
- **Note:** The fix round also found five lines that gave a field with the wrong width or byte (an oracle written from them would have been wrong); the first inspection had missed them. The fork on a take-back after a payout keeps its reading (refused after any payout, D-831); the inspector still leans to refusing only where the account would end over its limit.

#### D-882
- **Decision:** What a payout or a take-back adds to the most that one account can come to owe in a year.
- **Chosen:** State the bound as the number of approvals times limit and credit together: with 1,024 approvals and 50,000.00 paid in, 52,224,000.00 with a payout against 52,174,000.00 without, of which 50,000.00 are cash in hand.
- **Rejected:** The earlier sentence that a payout adds nothing.
- **Rests on:** Worked by hand by the author and the inspector (example CB70) and played on both models. Figures that do not use a merchant's reversals (2,296,000.00 when holds run out) do not grow.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** one sentence in the design.
- **Detail in:** `credit-balance/text/FOR-INSPECTOR.md` "Fix round" part 2; `credit-balance/text-inspect/INSPECT.md` 10.3
- **For a specialist:** no

#### D-883
- **Decision:** How the set of test streams for version 14 reaches its floor (the least number of times each case must occur).
- **Chosen:** The set `credits` uses seed 2, where the rarest case occurs 6 times.
- **Rejected:** Seeds 1, 3 and 17, where it occurs 2, 1 and 2 times with the same rates.
- **Rests on:** The inspector counted it: the seed carries the floor and the rates do not.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** count again and perhaps choose another seed whenever the generator changes.
- **Detail in:** `credit-balance/text-inspect/INSPECT.md` 10.6; `vfinal/FOR-FIX-ROUNDS.md` "Credit balance (14) is final"
- **For a specialist:** no
- **Note:** Engineering.

### Fifth issue: a payout after a cut of the limit (account changes)

#### D-884
- **Decision:** What a payout of a credit balance keeps back after the issuer has cut the credit limit (version 14 joined with version 24).
- **Chosen:** Only holds approved before the cut count beside the new limit; the change stores the number of the account's next request (two bytes, 60 and 61 of the change slot) so that the step knows which holds those are.
- **Rejected:** "Pay as today" (the old rule, which was the working reading for eleven minutes); nothing while the account is over its new limit; only what leaves the account at or under the limit.
- **Rests on:** The author and the second inspector both put this reading first. "Refuse while over the limit" does not close the smallest case, because the account is then exactly at its limit. Version 14 alone pays nothing either where this rule pays nothing.
- **Departs from the source?** in part: where open purchases are larger than the limit a payout asked for in writing is held back, against the words of 12 CFR 1026.11(a)(2); the choice is version 14's own (D-832).
- **Who decided:** coordinator's working reading, not yet seen by Julian
- **Cost to reverse:** the rule, its lines and two bytes of the change slot, before that slot is coded.
- **Detail in:** `account-changes/text/FOR-INSPECTOR.md` "Fork" and "Second round"; `account-changes/text-inspect/INSPECT.md` "Third look"; `vfinal/ALLOCATION.md` "CHANGE 60..62"; `vfinal/CALLS-IN-MESSAGES.md` calls 34 and 35
- **For a specialist:** yes, a page asks for one
- **Note:** Price: a cut does not stop a payout that the old limit covered (after a cut to 0, 1,000.00 are paid and later owed, case L22), and in case L24 nothing is paid of a credit of 500.00 that the earlier formula paid. The third look adds one more: a wrong raise that stood for one hour frees the credit while the hold lives (500.00 paid, 600.00 then owed on a limit of 100.00). Whether an open hold may delay a refund at all is a question for a specialist; if it may not, every reading falls.

#### D-885
- **Decision:** How two or more cuts of the limit are judged together.
- **Chosen:** One payout limit: the least of the greatest limit the account has had and, for each change, the greatest limit since it plus what is still held from before it.
- **Rejected:** Each cut by itself (the reading as first taken): the second cut then keeps back money that was free before it.
- **Rests on:** Found by working example L27 by hand (500.00 could be paid before the second cut, 400.00 by the cut-by-cut reading after it); the inspector agrees that the wider rule is right and saw no change lower a payout in 1,174 changes met with a credit.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** one line and its examples.
- **Detail in:** `account-changes/text/FOR-INSPECTOR.md` "Second round"; `account-changes/text-inspect/INSPECT.md` "Third look" 2
- **For a specialist:** no
- **Note:** So the rule can pay more than the old one: in 1,000 generated streams 21 requests are paid 1,418.61 less and 30 are paid 3,187.06 more.

#### D-886
- **Decision:** A later request that extends an approval (version 13) adds to the hold of the first request, so after a cut the added amount counts as held from before.
- **Chosen:** Accept it for now and state it with its figures; decide it where version 13 and version 24 are joined.
- **Rejected:** Treating the extension as new (no field says how much of a hold is newer once it has joined, and two bytes cannot repair it).
- **Rests on:** Worked by hand in the design; the inspector agrees that the change's own bytes cannot repair it. The error is at most what was held at the cut.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** a field on the approval, which has no free bytes, or a form of the extension rule.
- **Detail in:** `account-changes/text/FOR-INSPECTOR.md` "Second round", "What nobody had seen" 2; `account-changes/text-inspect/INSPECT.md` "Third look" 2
- **For a specialist:** yes
- **Note:** In the worked case 1,000.00 are paid where 500.00 would be right, and 800.00 are owed on a limit of 100.00 where 300.00 would be.

#### D-887
- **Decision:** Whether the text of version 24 (changes to limits during the year) may be built from.
- **Chosen:** First do not merge (three points of one or two lines; no rule and no stated value wrong); MERGE on the second look and again on the third, with the payout rule above. Code starts from the joined line, not from this branch alone.
- **Rejected:** Building from the branch alone, which lacks `LIFE-117` (the start of the hold period).
- **Rests on:** The inspector's model equals all examples, vectors and both of the author's models.
- **Departs from the source?** not stated in the page
- **Who decided:** inspector's call, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `account-changes/text-inspect/INSPECT.md`; `vfinal/FOR-FIX-ROUNDS.md` "Account changes (24) is final"
- **For a specialist:** no
- **Note:** Left for the join step: two swapped words in `CHANGE-070` that no check notices (they turn the rule round in the line, not in an example).

#### D-888
- **Decision:** Smaller choices of the account-changes fix round.
- **Chosen:** Drop the part of `PROOF-1384` that a random stream would meet in 0.7% of runs (example R9 holds the case); do not add an invariant for the amount held at a cut; split eight lines that held more than one behaviour.
- **Rejected:** Keeping the part; adding the invariant (it sees the two wrong programs in only 4 and 3 of 69 streams, where the comparison with the oracle sees both).
- **Rests on:** Measured by the author; the inspector accepts.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** one invariant, if wanted later.
- **Detail in:** `account-changes/text/FOR-INSPECTOR.md` "Fix round"
- **For a specialist:** no
- **Note:** Engineering.

### Fifth issue: payments and chargebacks: the last rounds

#### D-889
- **Decision:** Whether the text of version 15 (payments completed) may be built from.
- **Chosen:** Merge after one line is corrected: `PAY-178` was false as worded; the inspector's sentence was taken over without another look.
- **Rejected:** Holding it for a further look.
- **Rests on:** Both older lines of the first verdict are bounded rightly and no rule or figure changed; the corrected line was tried as a predicate on both models' tables and names no right table.
- **Departs from the source?** not stated in the page
- **Who decided:** inspector's call, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `payments/text-inspect/INSPECT.md` "Second look"; `payments/text/FOR-INSPECTOR.md` "Leftovers"
- **For a specialist:** no
- **Note:** 254 new lines of this text have had no reading by themselves; the author asks that each line of an invariant get a check in its own words before the checker is built.

#### D-890
- **Decision:** What the payments text says the issuer can lose to a payment that comes back.
- **Chosen:** The bound of one credit limit holds only for a payment that comes back in time; the design now says what is given up beyond it.
- **Rejected:** The plain sentence "at most one credit limit".
- **Rests on:** The inspector's case, run on both models: on that day the account can spend 999,999.99; the loss is the same as the report had.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** one sentence.
- **Detail in:** `payments/text/FOR-INSPECTOR.md` "Fix round" part 5 (finding 3)
- **For a specialist:** no

#### D-891
- **Decision:** Older lines and two proposed checks of the payments fix round.
- **Chosen:** Bound three further older lines that the inspection had not found (215 in all); judge the mark of an added interest step by step; add no invariant for held money.
- **Rejected:** The mark judged from one table, which would name a right table; the held-money invariant, which cannot see open holds of the crediting step.
- **Rests on:** A script over 205 built lines (no unbounded line broken) and the author's reading of 1,868 lines.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `payments/text/FOR-INSPECTOR.md` "Fix round" parts 1 and 5
- **For a specialist:** no
- **Note:** Engineering. Four questions for the join were written out (a corrected payment that comes back, a history too short for a moved payment, a fee after a dispute and a return, a returned payment on two balances); the first two wait for version 22, the other two are the entries on steps 15 and 16.

#### D-892
- **Decision:** Whether the text of chargebacks (version 23) may be built from.
- **Chosen:** Fit to join on the third look; nothing new blocks; one small choice and one checker line go to the join.
- **Rejected:** A further author round.
- **Rests on:** The inspector's model with no difference on 62 examples and 200 new streams; the author's two models equal on all 67.
- **Departs from the source?** not stated in the page
- **Who decided:** inspector's call, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `chargebacks/text-inspect/INSPECT.md` "Third look"; `vfinal/FOR-FIX-ROUNDS.md` "Chargebacks (23) is final"
- **For a specialist:** no

#### D-893
- **Decision:** What counts for the days before its end when a claim under chargeback is withdrawn with a credit (`CHARGEBACK-129`), and where the day of that verdict is kept.
- **Chosen:** The claim stays set aside up to its verdict's day, and `credited_on` holds that day (a version 23 form of `DISP-066` and `DISP-130`).
- **Rejected:** Nothing set aside after the withdrawal (1,170,000 cent-days for 990,000); a new two-byte field in dispute bytes 36 to 39 (now given to the cap of D-897); the last day of the step, which makes the result depend on missing time signals (895,000 for 920,000).
- **Rests on:** By hand by author and inspector; model A over the final disputes layout gives all stated values. The inspector supports the stored day.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** one form of two disputes lines.
- **Detail in:** `chargebacks/text/FOR-INSPECTOR.md` "Last round" 1; `chargebacks/text-inspect/INSPECT.md` "Third look" 1; `vfinal/ALLOCATION.md` "DISPUTE 36..40"
- **For a specialist:** no
- **Note:** Trap named for the join: the disputes model already writes the verdict's day for every withdrawal, against `DISP-066` as written, so a model would take the choice silently.

#### D-894
- **Decision:** What guards the chargeback lines that no check reads.
- **Chosen:** State it: 109 of 219 lines are read by no script, and two wrong programs (an answer at the end of the range taken; what a claim made after the due day took not added again) pass every invariant, so examples RB47 and RB65 must not be dropped and an example beats a line where they disagree.
- **Rejected:** A claim that the checks cover the lines.
- **Rests on:** The inspector planted five wrong values in unread lines: four were noticed by nothing.
- **Departs from the source?** not stated in the page
- **Who decided:** inspector's call, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `chargebacks/text-inspect/INSPECT.md` "Third look" 2 and 3
- **For a specialist:** no
- **Note:** Engineering.

#### D-895
- **Decision:** How the false alarm of the disputes checker is repaired (a claim refused before its account was opened or its part posted was reported on a right table).
- **Chosen:** Judge it from the input records: at the time signal that refused the claim, the account was open or the part there exactly when an accepted record that does so stands before it. Repaired on the joined line, not on the disputes branch.
- **Rejected:** An exception read from the table of the earlier barrier, which lets a wrongly refused claim pass when the account was opened in between.
- **Rests on:** Found by the chargebacks author, confirmed by its inspector and run again by the joining agent (examples E95 to E97). The disputes text had had four inspections.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** one line, one checker function.
- **Detail in:** `vfinal/join/steps/11.md` "Repaired on the line"; `chargebacks/text/NEED-OF-DISPUTES.md`
- **For a specialist:** no
- **Note:** Engineering. The chargeback text's own check keeps the exception, since it is given two tables and no input records.

### Fifth issue: joining disputes and kinds of authorization (versions 11 and 13)

#### D-896
- **Decision:** A purchase cleared in parts, with a refund and a dispute: a part posted in a later billing cycle had raised the figure that earlier days leave out of interest.
- **Chosen:** Correct `DISP-163`: such a part comes off first. A correction, not a choice between readings.
- **Rejected:** The line as first joined (62.00 of interest given back where 56.00 is right, or a false report of the checker).
- **Rests on:** The fresh reader's case by hand and on the model.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** one clause.
- **Detail in:** `vfinal/join/steps/11-13-READER.md` finding 1; `vfinal/join/steps/11-13-FIXES.md` point 1; `vfinal/CALLS-IN-MESSAGES.md` call 39
- **For a specialist:** no
- **Note:** What stays: a part posted later within the same cycle still counts for that cycle's earlier days, in the cardholder's favour; the design names it.

#### D-897
- **Decision:** What a dispute's verdict can still credit when a refund of the same purchase came first and another part of the purchase is posted afterwards.
- **Chosen:** The credit is capped at what the dispute could still credit when the refund was credited; the cap is kept in dispute bytes 36 to 39.
- **Rejected:** The lines as first joined, under which the day of the verdict against the later part decides: in the worked case the credit is 0 before that part and 1,000.00 after it (balance 1,500.00 or 500.00), so the cardholder gets the refund and the credit; or leaving it and naming the effect.
- **Rests on:** The fresh reader's hand cases on the model; a refund names a purchase and not a part, so no source decides.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** four bytes of the dispute slot, five lines and the later take-back rule.
- **Detail in:** `vfinal/join/steps/11-13-READER.md` finding 2; `vfinal/join/steps/11-13-FIXES.md` points 2 and "What the cap needed"; `vfinal/ALLOCATION.md` "DISPUTE 36..40"; `vfinal/CALLS-IN-MESSAGES.md` call 39
- **For a specialist:** yes
- **Note:** The cap needed more than ruled: a line for what is set aside after the refund (`DISP-168`, see D-898) and the same count for a second claim. One effect stays, named in the design: with 600.00 and 400.00 in two disputes a refund of 300.00 lowers neither, and after a later part of 300.00 or more they credit 600.00 and 400.00 instead of 600.00 and 100.00, in the cardholder's favour.

#### D-898
- **Decision:** How much stays set aside from interest on a day between two refunds of a purchase in dispute.
- **Chosen:** Correct `DISP-168`: the cap counts for a day only the refunds that had come off by that day.
- **Rejected:** The joining agent's wording, which used the total of both refunds for the days between them.
- **Rests on:** The second fresh reader's case: 12.00 of interest too much, against the cardholder, and both models gave the same wrong value.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 1 January, not seen by Julian
- **Cost to reverse:** one line and one example.
- **Detail in:** `vfinal/join/steps/14-15-READER.md` finding 1; `vfinal/CALLS-IN-MESSAGES.md` call 40
- **For a specialist:** no
- **Note:** Ruled; no page read shows it written on the line yet.
- **Overtaken by D-970** (only as to its note: the ruling is now written on the line)

#### D-899
- **Decision:** Which money of a purchase on two statements a refund takes first when the older part is in dispute.
- **Chosen:** The undisputed money first, older before newer (`DISP-165`).
- **Rejected:** The older money first as in every other case: 30 of the worked case (100 earlier, 50 now, a refund of 120) then keep bearing interest although the balance no longer has them.
- **Rests on:** The first joining's reading was against the cardholder; the reader's leaning was taken.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** one line.
- **Detail in:** `vfinal/join/steps/11.md` question 5; `vfinal/join/steps/11-13-FIXES.md` point 3; `vfinal/CALLS-IN-MESSAGES.md` call 39
- **For a specialist:** no

#### D-900
- **Decision:** Five readings of the joined disputes lines that were kept as first written.
- **Chosen:** Keep: a purchase in parts over three cycles is not exact and its checks are left out; in one step the refund comes before the verdict; after a refund of disputed money the minimum stays 150.00; a late fee stays when the refund comes after the due test; a day closed late is dated by the last day of the step.
- **Rejected:** A stored figure per dispute for exact values; verdict first; a minimum of 50.00, which would change the refund rule for every refund; the fee given back.
- **Rests on:** The reader's prices: 40.40 to the issuer in the three-cycle case; the cardholder keeps a fee that an earlier refund would have spared; the other two move no money.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** each one line; the first needs a stored figure.
- **Detail in:** `vfinal/join/steps/11-13-FIXES.md` "Kept as joined"; `vfinal/CALLS-IN-MESSAGES.md` call 39
- **For a specialist:** yes
- **Note:** 40.40 and the case of a fee were worked; on the three-cycle accounts the kept-book invariants are off.

#### D-901
- **Decision:** What joins refunds (version 9) and disputes (version 11), which the disputes text had only as examples.
- **Chosen:** The joining agent wrote the lines `DISP-155` to `-168`: a refund takes back what refunds and dispute credits together are above the purchase, and the settlement step does so by itself, without an order from the issuer (house rule HR-D15).
- **Rejected:** The issuer orders the taking back.
- **Rests on:** The surplus rule (D-815) and the refunds text's due-day rules.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** the lines and the refund's `debit` field from version 11 on.
- **Detail in:** `vfinal/join/steps/11.md` "What the fresh reader should look at first"; `vfinal/join/steps/11-13-READER.md` findings 6 and "What the joining agent wrote itself"
- **For a specialist:** no
- **Note:** Both models of these lines were written by the same agent: a guard against slips, not against a misreading.

#### D-902
- **Decision:** Whether a late answer from the card issuer may name the amount 0 (an extending request that asks for no money).
- **Chosen:** Yes, from version 17 on (`LIFE-218`); and from version 13 the network's report of such a request is accepted (`LIFE-217`).
- **Rejected:** A dead letter (a rejected record), which leaves the extension pending for good and can end the data generator with an error.
- **Rests on:** The text's own design says the network reports such a request; no line let the report or the late answer in.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** two lines and one exception.
- **Detail in:** `vfinal/join/steps/13.md` question 1; `vfinal/join/steps/11-13-FIXES.md` point 4; `vfinal/CALLS-IN-MESSAGES.md` call 39
- **For a specialist:** no
- **Note:** On an account over its limit the late 0 is a late no and changes nothing.

#### D-903
- **Decision:** What the comparison at the end of a block of stand-in reads when an approval has been joined to one outside the block.
- **Chosen:** Ruled: compare the recorded amounts of the block's approvals. It could not be carried out, no free place for the amount being found, so the line stands and four ways are written out with their prices.
- **Rejected:** Keeping the amount on the approval slot (4 bytes for each approval, none free); keeping the moved sum on the account (not free either); comparing only the number of approvals where the block has an extending request (a wrong amount is then not seen); leaving it.
- **Rests on:** The reader played it: every extension for more than 0 that joins outside its block adds one false break on a right table.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** free bytes that do not exist today, or one narrower rule.
- **Detail in:** `vfinal/join/steps/11-13-FIXES.md` point 5; the approval-kinds design, section 17, question 6; `vfinal/CALLS-IN-MESSAGES.md` call 39
- **For a specialist:** yes
- **Note:** Until then the count of breaks is no sign of a lost report where requests are extended.

#### D-904
- **Decision:** Whether the proof value of a request (the value that shows the card's key) covers the two marks that say what kind of request it is.
- **Chosen:** From version 13 on it covers `kind` and `first` where one of them is not 0.
- **Rejected:** Version 10's fields only: a final request changed into an estimate on the way still counts as proven.
- **Rests on:** Cheap before anything is built; no stored test vector changed after all, because none holds both a mark and a proof value.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** new vectors at version 13 and above if changed once built.
- **Detail in:** `vfinal/join/steps/13.md` question 6; `vfinal/join/steps/11-13-FIXES.md` point 6; `vfinal/CALLS-IN-MESSAGES.md` call 39
- **For a specialist:** yes

#### D-905
- **Decision:** Four smaller readings of extending requests.
- **Chosen:** A virtual card with less than nothing left is approved for an extension of 0; a single-use card is not extended; an extension for 0 costs a point of the daily tries; two checks on request counts hold in one direction only.
- **Rejected:** Refusing the extension of 0; extending a single-use card; no point for an amount of 0; a tighter bound, which needs a count of its own.
- **Rests on:** `LIFE-154`'s reason for the credit line holds for the card too; a number that works twice is not single-use; the count is about unproven tries, not money.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** one line each.
- **Detail in:** `vfinal/join/steps/11-13-FIXES.md` point 7 and "Kept as joined"; `vfinal/CALLS-IN-MESSAGES.md` call 39
- **For a specialist:** yes
- **Note:** Price of the second: a stay booked with a single-use number cannot be renewed.

#### D-906
- **Decision:** A stay cleared under two numbers, refunded under the first and disputed under the second.
- **Chosen:** Keep the rules and correct the sentence that such an approval cannot be disputed; the case is named in the approval-kinds design.
- **Rejected:** Leaving the step page's sentence, which said a joined approval has no posting.
- **Rests on:** The source has every clearing carry the first number, and the generator does so.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** a rule that meets refunds and disputes by purchase and not by number.
- **Detail in:** `vfinal/join/steps/11-13-READER.md` finding 5; `vfinal/join/steps/11-13-FIXES.md` point 8
- **For a specialist:** no
- **Note:** In the case 350.00 are given back for a purchase of 250.00.

### Fifth issue: the joined models

#### D-907
- **Decision:** What the second part of the joined model lands, and what it leaves thin.
- **Chosen:** Both joined models take versions 11 and 13, a page of examples where versions meet is read by the suite's reader, the stream set `standin-parts` is in, and the five stale vector files are made again; the thin spots are written as an open point in the proof design.
- **Rejected:** Waiting until generated worlds cover the later versions together.
- **Rests on:** Both models give every value of the examples of every version they hold.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `vfinal/join/steps/MODEL-LANDED.md`; `vfinal/join/model-task/PART-2.md`
- **For a specialist:** no
- **Note:** Thin: no generated world has versions 10 to 21 beside silent issuers, parts and refunds; few streams charge interest where another version's rule acts; one agent finished both models; no Rust program has made the set or run the new examples. Follows D-785.

#### D-908
- **Decision:** Which version each later version stands on once joined, and where line numbers of the code branches go.
- **Chosen:** 14 stands on 13, 15 on 14, 16 on 15 and 17 on 16; proof line numbers 676 to 699 are set aside for lines added on built branches.
- **Rejected:** The bases the texts were written on (14 on version 9, 16 on version 8, 17 on version 12).
- **Rests on:** The join order; a search found no use of the block on the joined line.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** the version table and every list of versions.
- **Detail in:** `vfinal/join/steps/14.md`; `vfinal/join/steps/16.md`; `vfinal/join/ID-PLAN.md`
- **For a specialist:** no
- **Note:** Engineering.

### Fifth issue: joining versions 14 and 15, and the rulings on what the fresh reader found

#### D-909
- **Decision:** A dispute is decided, or a claim judged, while the purchase stands refunded, and the merchant then takes the refund back.
- **Chosen:** The dispute's credit is judged again by what the take-back puts on, also in part.
- **Rejected:** As first joined (a cardholder who won a claim of 600.00 owes 600.00, with a minimum and a late fee on it and no second claim possible); refusing the take-back.
- **Rests on:** The reader played it; leaning taken.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 1 January, not seen by Julian
- **Cost to reverse:** one rule of the take-back and its examples.
- **Detail in:** `vfinal/join/steps/14.md` question 3; `vfinal/join/steps/14-15-READER.md` question 14-3 and finding 7; `vfinal/CALLS-IN-MESSAGES.md` call 40
- **For a specialist:** yes
- **Note:** Ruled; no page read shows it written on the line yet. The partial form was 300.00 of a claim of 600.00.
- **Overtaken by D-970** (only as to its note: the ruling is now written on the line)

#### D-910
- **Decision:** What interest a disputed account has borne when a payment then comes back.
- **Chosen:** The same as the account without that payment.
- **Rejected:** What HISTORY kept as written at the cut, which leaves the disputed money bearing interest (696,000 cent-days where 52,000 are right in the worked case; at 24% a year 4.57 against 0.34).
- **Rests on:** A returned payment counts as never made, and disputed money bears no interest while the dispute is open.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 1 January, not seen by Julian
- **Cost to reverse:** claims and verdicts must move what the history of days keeps as missing.
- **Detail in:** `vfinal/join/steps/15.md` question 2; `vfinal/join/steps/14-15-READER.md` question 15-2; `vfinal/CALLS-IN-MESSAGES.md` call 40
- **For a specialist:** yes
- **Note:** Ruled; no page read shows it written on the line yet.
- **Overtaken by D-941 and D-970** (only in that the ruling is now written on the line, with one kind of case excepted)

#### D-911
- **Decision:** A late fee went back with a dispute, and then the payment behind the due test comes back.
- **Chosen:** The fee is charged as for the same account without the payment (20.00 in the worked case), as an exception to one fee a cycle; a second dispute may not give back more than was charged.
- **Rejected:** No fee, because the minimum is already recorded as missed (0).
- **Rests on:** The disputes design wants the account worked out anew, and without the payment both joined models charge it.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 1 January, not seen by Julian
- **Cost to reverse:** an exception to one fee a cycle; a line and an example against giving back 45.00 of a fee of 25.00.
- **Detail in:** `vfinal/join/steps/15.md` question 1; `vfinal/join/steps/14-15-READER.md` question 15-1; `vfinal/CALLS-IN-MESSAGES.md` call 40
- **For a specialist:** yes
- **Note:** Ruled; no page read shows it written on the line yet.
- **Overtaken by D-970** (only as to its note: the ruling is now written on the line)

#### D-912
- **Decision:** What the checker and the joined models do for a disputed account with a returned payment.
- **Chosen:** With the two rulings above the skipping line `PAY-193` goes and the invariants are judged again; if both cannot be written so that they hold on every stream of 200, the line stays, the generator keeps returns away from accounts with a claim and the case is reported.
- **Rejected:** Leaving the models to stop on such accounts, which a build cannot do.
- **Rests on:** The reader: "disputed" meant any account with any claim for good, and a default run could meet it, against a sentence of the proof design.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 1 January, not seen by Julian
- **Cost to reverse:** one line and a world line.
- **Detail in:** `vfinal/join/steps/14-15-READER.md` finding 4; `vfinal/CALLS-IN-MESSAGES.md` call 40
- **For a specialist:** no
- **Overtaken by D-941** (only as to the line kept as a fallback: it is removed and the case excepted)

#### D-913
- **Decision:** How much a take-back lowers what a dispute has counted as refunded, when another part was posted between two refunds.
- **Chosen:** The refund's record keeps by how much it raised that figure (four of the free bytes 32 to 47 of the refund slot), and a take-back lowers it by that.
- **Rejected:** Lowering it by the refund's amount, not below 0: in the reader's case the cardholder gets 600.00 too much; the step page had said no byte was free.
- **Rests on:** Played by the reader; the credit-balance design leaves those bytes free.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 1 January, not seen by Julian
- **Cost to reverse:** four bytes, cheap before version 14 is built.
- **Detail in:** `vfinal/join/steps/14.md` question 6; `vfinal/join/steps/14-15-READER.md` finding 6; `vfinal/CALLS-IN-MESSAGES.md` call 40
- **For a specialist:** no
- **Note:** The joining agent is to say which four bytes after checking the layout.
- **Overtaken by D-939** (only as to what is stored and how it is counted: ruled, not carried out)

#### D-914
- **Decision:** Whether a payout keeps back what the network may have approved for a late issuer that no report has told the issuer yet.
- **Chosen:** Yes, from version 17 on: the sum of the open block of stand-in counts in the room.
- **Rejected:** Keeping nothing back until the report comes: on a limit of 100.00 with a credit of 300.00 and an approval of 200.00 by the network, 200.00 are then owed instead of 100.00.
- **Rests on:** The block's sum is a field the account already has.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 1 January, not seen by Julian
- **Cost to reverse:** one term in the room of a payout.
- **Detail in:** `vfinal/join/steps/14.md` question 7; `vfinal/join/steps/14-15-READER.md` question 14-7; `vfinal/CALLS-IN-MESSAGES.md` call 40
- **For a specialist:** yes
- **Note:** Ruled; no page read shows it written on the line yet.
- **Overtaken by D-970** (only as to its note: the ruling is now written on the line)

#### D-915
- **Decision:** Four further open points of version 14.
- **Chosen:** Keep: on a day with both, disputes are judged before a payout; a refund and its take-back in one window are accepted; take-backs are judged before claims. Charges that no hold covers wait for chargebacks.
- **Rejected:** The payout first (30,000 of the worked case then stay until the next request); refusing by the records' days, which no slot holds; claims first, which refuses the claim and leaves the purchase owed without a dispute.
- **Rests on:** Nobody loses by the first two orders; the third avoids the harm of D-909.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 1 January, not seen by Julian
- **Cost to reverse:** one line each.
- **Detail in:** `vfinal/join/steps/14.md` questions 1, 2, 4 and 5; `vfinal/join/steps/14-15-READER.md` "The open questions"; `vfinal/CALLS-IN-MESSAGES.md` call 40
- **For a specialist:** no
- **Note:** Beside the take-back case: where a refund and its take-back fall in one window the minimum counts as met although nothing was paid (the reader's hand case).

#### D-916
- **Decision:** Three places where version 14's lines had not been carried to version 15.
- **Chosen:** Correct them: the checks of held-back payouts and of aged payouts count held payment money; for a refund withdrawn before the due day the take-back line decides, not the dispute line.
- **Rejected:** The lines as joined, which would report a right payout as wrong, and give two answers for one refund (26.40 of interest by the literal reading in the reader's case).
- **Rests on:** Read and played by the reader. Corrections, not choices.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 1 January, not seen by Julian
- **Cost to reverse:** three lines.
- **Detail in:** `vfinal/join/steps/14-15-READER.md` findings 2, 3 and 5; `vfinal/CALLS-IN-MESSAGES.md` call 40
- **For a specialist:** no
- **Note:** Engineering.

#### D-917
- **Decision:** How take-backs and payouts sit beside interest, disputes and estimates at the joining of version 14.
- **Chosen:** A day on which a refund stood is not charged; a cycle's interest comes out of a credit balance before the sixth statement is counted; a dispute's credit that makes a credit balance is paid out like any other; a refund after that payout takes nothing off and makes no debt; an open claim keeps nothing back; an estimate's hold counts in the room for its thirty days.
- **Rejected:** Charging the days a refund stood; keeping the disputed amount back during a claim; counting an estimate for seven days (500.00 could go out where 100.00 can, and the clearing would leave 1,400.00 owed on a limit of 1,000.00).
- **Rests on:** The joining agent's lines `PAYOUT-135` to `-141`, which neither text had, and examples CD1 to CD8.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** seven lines.
- **Detail in:** `vfinal/join/steps/14.md` "Settled as the brief asked" and "Payouts and versions 8 to 13, 17, 20 and 21"
- **For a specialist:** no
- **Note:** Both joined models are the joining agent's own and share its reading.

#### D-918
- **Decision:** How payments that are held or come back sit beside payouts, take-backs and refunds at the joining of version 15.
- **Chosen:** Held payment money is taken off what a payout can pay, whole and not only above one limit; a take-back beside held money is refused; returns are made before refunds in a step.
- **Rejected:** Paying a credit that contains money which can still return (999,999.99 paid on a limit of 500.00: 500.00 go out and are owed if the payment returns, not the whole).
- **Rests on:** The payments design, section 9, and the order of version 14's step.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** one line and the step's order.
- **Detail in:** `vfinal/join/steps/15.md` "Settled as the brief asked"
- **For a specialist:** no
- **Note:** A refund after the due day does not lower the fee a return brings (25.00); a refund before it does (10.00). The join found two faults in joined model A by longer seeded runs; the lines were right.

#### D-919
- **Decision:** Which invariants the joined models judge for versions 14 and 15.
- **Chosen:** The step pages say it: not VI5 and not VC6, and the two dispute invariants on model A's own book.
- **Rejected:** Letting the pages suggest that all are judged.
- **Rests on:** The reader found that a fault in that book would stay silent.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 1 January, not seen by Julian
- **Cost to reverse:** add the two to the joined judge.
- **Detail in:** `vfinal/join/steps/14-15-READER.md` finding 9; `vfinal/CALLS-IN-MESSAGES.md` call 40
- **For a specialist:** no
- **Note:** Engineering.
- **Overtaken by D-971**

### Fifth issue: joining version 16 (second rate)

#### D-920
- **Decision:** Where refunds and take-backs go on an account with two balances (a standard one and an offer's).
- **Chosen:** A refund belongs to the balance of its purchase, and to the standard balance if it names none or the purchase is not posted; a take-back undoes it in the same cycle and is a new debit of that balance later.
- **Rejected:** One balance for all refunds.
- **Rests on:** New lines `OFFER-122` to `-133` written at the join; the rate text had no refunds. Both joined models agree; seven of ten planted misreadings are caught.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** twelve lines.
- **Detail in:** `vfinal/join/steps/16.md` "Settled as the brief asked" and "Examples of the joined version"
- **For a specialist:** no
- **Note:** Three sentences (the minimum kept as printed after a refund, the order in which a new part comes off, a refund naming an unposted purchase of the offer) are noticed by nothing and rest on the joining agent's reading alone. Nothing of version 16 is built; no fresh reader's page on this step was there when this issue was made.

#### D-921
- **Decision:** A payment that comes back, or a dispute, on an account with a running offer.
- **Chosen:** No line yet: the checker names such an account as skipped, both joined models stop, and the generator gives an account with an offer no dispute and no return.
- **Rejected:** Writing a rule now; the joining agent recommends one piece of work of its own, with a second figure for each day of history and two fields in the payment slot.
- **Rests on:** The principle is decided in the texts (a returned payment has completed no offer; a dispute is given back at the rate it was charged) but the stored history has one balance and one rate.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** new stored fields (12 bytes of the payment slot are free).
- **Detail in:** `vfinal/join/steps/16.md` "What the texts do not decide" 1 and 2
- **For a specialist:** yes
- **Overtaken by D-947** (only as to the twelve payment bytes counted on for it: they are taken)

#### D-922
- **Decision:** Whether interest already saved up on a deferred offer is charged on goods that went back.
- **Chosen:** As the joined line has it, it stays: 59.57 are charged on 600.00 of goods refunded in full after 151 days with one cent of another purchase left on the last day.
- **Rejected:** Giving it back (0), to which the rate text had leaned.
- **Rests on:** The refunds rules give back no interest (`REFUND-092`).
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** one line.
- **Detail in:** `vfinal/join/steps/16.md` question 3
- **For a specialist:** yes
- **Note:** Open since the second-rate draft (D-655, D-851).

#### D-923
- **Decision:** Three smaller points of an offer that the texts do not decide.
- **Chosen:** As joined: an estimate's least amount is read from the approval's field when something is first posted (so a clearing after an expired estimate is standard); a surplus taken back goes to the standard balance; what a refund is above its purchase stays on the purchase's balance.
- **Rejected:** The other balance in each case.
- **Rests on:** No slot says where a surplus went.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** one line each; the second needs a stored figure.
- **Detail in:** `vfinal/join/steps/16.md` questions 4 to 6
- **For a specialist:** no

### Fifth issue: version 4's code

#### D-924
- **Decision:** Whether version 4's comparison lane goes into the version branch.
- **Chosen:** MERGE at `a58113c7` and fast-forwarded: no break, no line to reopen.
- **Rejected:** Holding it for the seven findings that do not block (among them: the expected values were written by a script from the examples page, which the author's page did not say).
- **Rests on:** The inspector's own extraction of the page found no difference in 1,199 values; a fault in one program never turned the other's check red.
- **Departs from the source?** not stated in the page
- **Who decided:** inspector's call, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v4/L4b/INSPECT.md`; `v4/L4b/FOR-INSPECTOR.md` "Merged"
- **For a specialist:** no
- **Note:** Engineering. No fault planted in a program turned four of the examples red; step 2 showed that each has a fault of one program that no other worked example names.

#### D-925
- **Decision:** Which name a refused run gives when both the hold period and the run's tag are 0.
- **Chosen:** Either is accepted: the proof lines no longer promise one order, and both orders are written down.
- **Rejected:** Changing the oracle or the pipeline to one order.
- **Rests on:** The rules design says such a run is refused and gives no order of names.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v4/L4b/FOR-INSPECTOR.md` "The item on HOLD_DAYS and RUN_TAG both 0"
- **For a specialist:** no
- **Note:** Engineering.

#### D-926
- **Decision:** Whether version 4's second proof step goes into the version branch with three commits of tests that were green from the start and one test that cannot exist yet.
- **Chosen:** MERGE at `8c05b6cb`: green-at-once tests do not block where the commit says so and planted faults turn them red; the whole-output test at an unfollowed version waits until version 5 is read.
- **Rejected:** Treating green-at-once tests as blocking; faking the missing output.
- **Rests on:** All 41 of the inspector's planted faults turned red; the manifest reader refuses version 5 before the checker is asked.
- **Departs from the source?** not stated in the page
- **Who decided:** inspector's call, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v4/step2/INSPECT.md`; `v4/step2/FOR-INSPECTOR.md`
- **For a specialist:** no
- **Note:** Engineering. "Only this example sees the fault" is true among the 33 worked examples and not in the whole suite, except for one of the four.

#### D-927
- **Decision:** What version 4's attack lane adds and leaves out.
- **Chosen:** 24 planted faults of the mutant list are all caught by the named case; no line is written for a flush of standard error that no test could tell apart; one optional case is not added; the floors of the kill suite are set at half of what is evaluated.
- **Rejected:** A line for the flush; the optional case.
- **Rests on:** The run of the official mutant runner at the head; one fault is seen only by a run that is stopped and resumed, which the named case has.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v4/step3/FOR-INSPECTOR.md`
- **For a specialist:** no
- **Note:** Engineering. Not inspected when this issue was made.
- **Overtaken by D-954** (only as to the flush item, which is struck, and its not being inspected)

### Fifth issue: version 5's code

#### D-928
- **Decision:** How double line numbers and break numbers between the code branches and the joined line are avoided.
- **Chosen:** Proof numbers 676 to 699 are kept for lines added on built branches and shared out by branch (678 to 683 version 4, 684 to 689 and 690 to 695 the two version 5 lanes); break numbers are not shared out and are taken in merge order.
- **Rejected:** "The next free number of the file" for each branch, which had given two numbers twice.
- **Rests on:** The planner found the two doubles, which the version control does not report.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** renumbering at a merge.
- **Detail in:** `vfinal/CALLS-IN-MESSAGES.md` call 36; `vfinal/ALLOCATION.md` "The block PROOF-676 to -699"
- **For a specialist:** no
- **Note:** Engineering.
- **Overtaken by D-967** (only as to who holds which numbers)

#### D-929
- **Decision:** When version 4 is merged into version 5.
- **Chosen:** After the inspection of version 4's comparison lane, and a second time after its attack lane; the double numbers are renumbered first.
- **Rejected:** Merging the checker lane's head at once (three legs of tests and a second reading); waiting until all of version 4 is done (version 5 stands still).
- **Rests on:** The same 13 files conflict either way.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** one more merge.
- **Detail in:** `v5/P5.md` section 2 and decisions 1 and 2; `vfinal/CALLS-IN-MESSAGES.md` call 37
- **For a specialist:** no
- **Note:** Engineering.

#### D-930
- **Decision:** Whether the heavier load that version 5 adds to the quickest test tier stays there.
- **Chosen:** Build as the lines are written, time the suites, and decide on the numbers; if they add more than two minutes, move parts to the slower tier.
- **Rejected:** Moving them beforehand.
- **Rests on:** The design asks for 5 minutes and the leg takes 16 to 22 already; the budget itself is one of Julian's open forks.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** two lines of text.
- **Detail in:** `v5/P5.md` decision 3; `vfinal/CALLS-IN-MESSAGES.md` call 37
- **For a specialist:** no
- **Note:** Engineering.
- **Overtaken by D-963** (only in that it is timed and stays)

#### D-931
- **Decision:** The other recommendations of the version 5 proof plan (twelve decisions in all).
- **Chosen:** Lanes carry on with the plan's recommendations: reopen 16 checker lines at the merge, run the two proof lanes side by side with a joining step, one arm for each version in the stream writer, pin the digests of the new streams, run the whole mutant list once at the close, start the changed-year attack first if version 4 is late.
- **Rejected:** The plan's other option in each.
- **Rests on:** Lock time: about 475 minutes in all, of which 195 for the closing.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v5/P5.md` section 7; `vfinal/CALLS-IN-MESSAGES.md` call 37
- **For a specialist:** no
- **Note:** Engineering.

#### D-932
- **Decision:** Proof questions of version 5 that its text leaves open.
- **Chosen:** The plan's recommendations: plan a kill before the call that makes the changed image valid; a kill that does not land counts as failed; refuse the unchecked-change flag in a kill run; judge a pair of images across the change by the later one's version.
- **Rejected:** Accepting either survivor (needs another line); counting the run as incomplete; passing the flag on; skipping the check at that barrier.
- **Rests on:** The first two are named in the coordinator's call; the others stand as "lanes carry on with the recommendation unless told otherwise".
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** one line each.
- **Detail in:** `v5/P5.md` "Proof questions that the text leaves open"; `vfinal/CALLS-IN-MESSAGES.md` call 37
- **For a specialist:** no
- **Note:** Engineering. The joining step had already built the third the other way (the flag is accepted and not passed on, D-933); no page read settles which holds.

#### D-933
- **Decision:** Whether version 5's joining step (the change of rules version in a running year) goes into the version branch.
- **Chosen:** MERGE at `cad10849`; a follow-up for an untested line and two untested stops was then taken on the coordinator's reading of the difference, without a second inspection.
- **Rejected:** Holding the follow-up for a fresh inspector (the next inspection of version 5 takes it in).
- **Rests on:** All five worlds equal the oracle at every barrier, killed and resumed across the change included.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 31 December, not seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v5/join/INSPECT.md`; `v5/join/FOR-INSPECTOR.md` "Merged" and "The follow-up is merged"
- **For a specialist:** no
- **Note:** Engineering. The author's own choices there: a first part writes an applied line; a whole run with the unchecked flag prints the manifest's version; a partition of four over an unknown version exits 65; the kill schedule was done in this step. The author's departure: the engine part of the code was written minutes before its tests, and the only red run was a build failure.

#### D-934
- **Decision:** Whether the merge of version 4 into version 5 goes into the version branch.
- **Chosen:** MERGE at `262e81e3`: nothing lost or doubled; six findings that do not block go to the two proof lanes.
- **Rejected:** Holding it for the three lines that were closed against the merger's own rule (reopened in the checker lane) or the wrong reason printed on a first part (recorded as break B-110).
- **Rests on:** The inspector accounted for every test name and ran versions 1 to 4; nothing was seen running version 5 as version 4.
- **Departs from the source?** not stated in the page
- **Who decided:** inspector's call, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v5/merge4/INSPECT.md`; `v5/merge4/FOR-INSPECTOR.md` "Merged"
- **For a specialist:** no
- **Note:** Engineering.

#### D-935
- **Decision:** What the checker of version 5 does at the edges the text left to the author, and whether the lane goes in.
- **Chosen:** MERGE at `a7dafdbc`. The record of lives is read for the version only where the manifest says 5; where it cannot be read the manifest's version is used and printed; a restored image is judged by the version that committed it; a first part already at its barrier exits 0; each new invariant reports at most one field per account.
- **Rejected:** Reading the record always (it broke three older lines); refusing when it cannot be read.
- **Rests on:** Every run 0 violations with the stated digest; 88 of the inspector's 108 planted faults red, 20 green in places no test covers.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v5/P5a/FOR-INSPECTOR.md` "What I decided" and "Where a test of mine was wrong"; `v5/P5a/INSPECT.md`
- **For a specialist:** no
- **Note:** Engineering. Departure: three tests were corrected after the author had seen the program's answer (the inspector finds the first expectations wrong by the design). Break B-110 is fixed here. An absent record of lives takes the manifest's version without printing it; the joining of the lanes entered that as B-111 and fixed it.

#### D-936
- **Decision:** Whether the comparison lane of version 5 goes in although its code was written before its failing tests.
- **Chosen:** MERGE at `ca8662e7`: the author said so, and the inspector finds the evidence stands, because the stated values come from the page alone and every one of the 26 lines has a planted fault that turns its test red.
- **Rejected:** Sending it back to be done in the order of the workflow.
- **Rests on:** No fault planted in one program turned the other's check red; a changed page is noticed.
- **Departs from the source?** from the project's own workflow (failing tests first), said by the author
- **Who decided:** inspector's call, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v5/P5b/INSPECT.md` "The order of work"; `v5/P5b/FOR-INSPECTOR.md`
- **For a specialist:** no
- **Note:** Engineering. Two report sums are still held only where one part of them is 0.

#### D-937
- **Decision:** Choices made when the two version 5 proof lanes were joined.
- **Chosen:** The floors of five version 4 invariants are added before the merge with version 4, taken word for word from its branch; the reader of violations now knows the new invariants of version 5; only limit cases name which program missed the stated values.
- **Rejected:** Leaving the floors to the merge, which the suite could not pass; naming the side in every case.
- **Rests on:** The suite fails on any check without a floor, and the limit streams evaluate those five.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v5/J5/FOR-INSPECTOR.md` "Where I left the brief"
- **For a specialist:** no
- **Note:** Engineering. The reader of violations still does not know the older invariant ids of the form INV-029: such a case fails as "ended wrong" and not as a finding. Not inspected when this issue was made.
- **Overtaken by D-958** (only as to its not being inspected: it is, with MERGE)

### Sixth issue: money rulings of calls 41 and 42

#### D-938
- **Decision:** What is done with the fresh reading of join steps 16 and 18 and of the corrections to versions 11, 14 and 15.
- **Chosen:** Its verdicts are taken as given: steps 16 and 18 and the corrections hold with corrections, the part on a payment that comes back to a disputed account is not ready to build, and the exception of call 41 does not hold as worded. The rulings of call 42 are to be carried out before step 19, and none of them has been.
- **Rejected:** Building from the corrections as committed, or going on to step 19 first.
- **Rests on:** The reader's hand cases and drawn runs: 8 of 3,000 new runs broke the rule that a returned payment leaves no trace, which the author's 200 streams had passed.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 1 January, not seen by Julian
- **Cost to reverse:** one commit on the joined line with both models, then a fresh reader.
- **Detail in:** `vfinal/join/steps/16-18-READER.md`; `handoff/AT-THE-CUT.md` section 3; `vfinal/CALLS-IN-MESSAGES.md` call 42
- **For a specialist:** yes
- **Note:** All checks ended without fault and the lines were still wrong: both models shared one misreading, and runs with another late fee are judged by nobody.

#### D-939
- **Decision:** What happens when two refunds only together return what was disputed and one of them is taken back.
- **Chosen:** The refund's record keeps what had been posted to the purchase when the refund was credited (bytes 32 to 35, in the place of the figure of D-913), and what counts as refunded is worked out again from the refunds that stand.
- **Rejected:** Leaving it (500.00 credited as nothing, 1,000.00 owed where 500.00 would be right, against the cardholder); working it out again only for purchases posted in one part, which keeps two rules side by side and leaves the other case wrong.
- **Rests on:** The reader's cure tried on one model: no wrong balance left with one claim on a purchase, where 33 of 527 and 51 of 688 drawn runs were wrong. It costs no new byte and is cheap before version 14 is built.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 1 January, not seen by Julian
- **Cost to reverse:** dear once version 14 is built.
- **Detail in:** `vfinal/join/steps/16-18-READER.md` finding 5 and question 2; `vfinal/CALLS-IN-MESSAGES.md` call 42
- **For a specialist:** yes
- **Note:** Ruled, not carried out. With two claims on one purchase 7 of 438 runs stay wrong, the cause not looked for; no line about two claims is to be marked held before that.

#### D-940
- **Decision:** A claim won before two refunds came leaves a debit on the later one, which stays when the earlier is taken back.
- **Chosen:** Form the debits of the standing refunds again at a take-back, and try this first; if it leaves wrong runs or needs state that is not there, it becomes a named limit at the top of the owner's list.
- **Rejected:** Naming the limit at once: 500.00 against the cardholder, or 1,000.00 against the issuer, in the built cases.
- **Rests on:** The reader's built cases; 53 of 230 drawn runs with a debit differ. The reader had not tried the cure.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 1 January, not seen by Julian
- **Cost to reverse:** a take-back then changes other refunds' records and posts a second amount.
- **Detail in:** `vfinal/join/steps/16-18-READER.md` finding 6 and question 3; `vfinal/CALLS-IN-MESSAGES.md` call 42
- **For a specialist:** yes
- **Note:** Ruled, not tried.

#### D-941
- **Decision:** Whether one drawn case in which the ruling on returned payments does not hold brings back the fallback that call 40 named.
- **Chosen:** No: the checker's skipping line stays removed, and the case is written as a stated exception with a value (the sum formed from the days, each day stopping at nothing), which the joined check judges and counts.
- **Rejected:** The fallback (skip the checks and keep returns away from accounts with a claim), which gives up both rulings everywhere for one case in 200; letting version 11's line read the days from version 15 on, which makes the rule even and changes version 11 against the cardholder.
- **Rests on:** One of 200 streams (0.92); in the smallest case 3.29 more than without the payment. The account pays no more than a sum formed from the days.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 1 January, not seen by Julian
- **Cost to reverse:** one line of version 11 if the other way is taken.
- **Detail in:** `vfinal/join/steps/14-15-FIXES.md` item 1; `payments-design.md` section 19, item 5 on the joined line; `vfinal/CALLS-IN-MESSAGES.md` call 41
- **For a specialist:** yes
- **Note:** For the owner: 4 of 104 drawn endings change under the other way, by up to 117,110 cent-days. The reader has since found the exception too narrow and too wide (D-942).

#### D-942
- **Decision:** A second kind of case in which a return loses the account more than its sum: a credit of a dispute that drops the whole cycle's sum while a purchase is still free of interest.
- **Chosen:** State it as a value too, in one wording for both kinds: the compared account has the sum formed from the closed days of that cycle wherever version 11 gave another figure.
- **Rejected:** Letting version 11's line keep the days of free purchases, which changes that version against the cardholder for everybody by the same cents.
- **Rests on:** The reader's smallest case by hand and on both models; with this wording and three corrections all eight wrong runs come right, on one model only.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 1 January, not seen by Julian
- **Cost to reverse:** one line.
- **Detail in:** `vfinal/join/steps/16-18-READER.md` finding 4 and question 1; `vfinal/CALLS-IN-MESSAGES.md` call 42
- **For a specialist:** yes
- **Note:** Price: an account loses at a return what version 11 had given it, 0.60 in the smallest case and 1.40 in the worst drawn run. Ruled, not carried out.

#### D-943
- **Decision:** A refund beside a running offer, taken back a day later, gives back too little.
- **Chosen:** Name it as a limit and do not cure it; for the owner.
- **Rejected:** Curing it, which divides a payment again for every day the refund stood.
- **Rests on:** The reader's built case: 4.00 against the cardholder, with a refund as large as the offer.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 1 January, not seen by Julian
- **Cost to reverse:** the division of payments.
- **Detail in:** `vfinal/join/steps/16-18-READER.md` finding 7 and question 4; `vfinal/CALLS-IN-MESSAGES.md` call 42
- **For a specialist:** yes

#### D-944
- **Decision:** Five errors the reader found that need no choice.
- **Chosen:** Correct them all: a late fee charged again at a return counts once and from that day; a statement cut late does not charge the next cycle for a test never made; both models compare whether a test failed before and after; the sentences on free bytes are made true; an opening in the year starts the count of a claim's days.
- **Rejected:** Not named: the coordinator took all five as corrections.
- **Rests on:** Worked by hand and played. In the smallest cases 0.52 and 20.21 against the cardholder and 1.72 against the issuer.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 1 January, not seen by Julian
- **Cost to reverse:** one commit with both models.
- **Detail in:** `vfinal/join/steps/16-18-READER.md` findings 1, 2, 3, 8 and 9; `vfinal/CALLS-IN-MESSAGES.md` call 42
- **For a specialist:** no
- **Note:** Ruled, not carried out. The second case: 10.00 returned from a balance of about 1,064.00 charged 20.21 of interest that was not owed.

#### D-945
- **Decision:** How the drawn check of returned payments is run and what it leaves out.
- **Chosen:** It runs on new seeds from now on; runs with another late fee, and the runs where a take-back or a claim has another answer without the payment, are named as not judged until a check exists.
- **Rejected:** Reusing the author's 200 streams.
- **Rests on:** Those streams passed while 8 of 3,000 new ones were wrong.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 1 January, not seen by Julian
- **Cost to reverse:** two checks to be written.
- **Detail in:** `vfinal/join/steps/16-18-READER.md`; `vfinal/join/STATE.md` section 8; `vfinal/CALLS-IN-MESSAGES.md` call 42
- **For a specialist:** no
- **Note:** Engineering.

### Sixth issue: the join's own choices since the fifth issue

#### D-946
- **Decision:** What the joining agent's corrections of versions 14 and 15 chose beyond the rulings.
- **Chosen:** A claim keeps what it found when a payment comes back, unless the return changes whether the cycle began charged or how its test ended; a stored sum stops at its largest value; a fee charged at a return bears interest from that day.
- **Rejected:** Judging every claim of the cycle again (55 cents too much in a drawn run, 0.80 in the smallest case).
- **Rests on:** Found by running 1,000 streams where 200 had passed (example PB14).
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** lines of version 15.
- **Detail in:** `vfinal/join/steps/14-15-FIXES.md` "Since then" and "Smaller limits"
- **For a specialist:** no
- **Note:** Where a late step both took a claim and closed the due day, the claim is still taken to have found interest running; no slot says in which step a claim came, and no case is known.

#### D-947
- **Decision:** Where the fields that the corrections need are stored.
- **Chosen:** Four bytes more of the refund record and twelve of the payment record, with one new mark; a returned payment beside an offer, which step 16 had counted on those twelve, has no place yet.
- **Rejected:** Not named.
- **Rests on:** A search of the joined line and the texts still to be joined found nobody else naming the bytes.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** new bytes for the offer case: one byte of the payment record is left.
- **Detail in:** `vfinal/ALLOCATION.md` "REFUND 32..40 and PAYMENT"; `vfinal/join/steps/16.md` question 1
- **For a specialist:** yes

#### D-948
- **Decision:** Three readings of accounts opened during the year once joined with the later versions (step 18).
- **Chosen:** As the lines read literally: an offer on an account that opens on its own cycle day counts from that day; the last day of a dispute there is counted by date (60 days, not 90); the generator moves a draw from before the opening to the opening.
- **Rejected:** The first cycle after a close for the offer; the ninetieth day for the dispute; leaving such a draw out.
- **Rests on:** The texts do not decide them; both joined models play the literal reading. The dispute reading is never later than the regulation allows.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** one line each.
- **Detail in:** `vfinal/join/steps/18.md` "What the texts do not decide"
- **For a specialist:** no
- **Note:** Left for the last join.

#### D-949
- **Decision:** Two checks of the documents that had not been run at steps 15, 16 and 18 failed on the joined line.
- **Chosen:** Repair the line: the exception for a purchase of an offer stood on a proof line that had ended, so the checker would have reported a right table; two tables named lines that no longer hold.
- **Rejected:** Not named.
- **Rests on:** The two document checks; no model evaluates those lines beside offers.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** nothing more.
- **Detail in:** `vfinal/join/steps/18.md` "Found after the step"
- **For a specialist:** no
- **Note:** Engineering. That commit (`6a00c67e`) has no reader and no Rust document run.

#### D-950
- **Decision:** How many test processes an agent may run at once, when the joining agent had started one check twice by mistake.
- **Chosen:** Three instead of two, once, until the two copies ended.
- **Rejected:** Stopping the surplus copy: the agent's attempt was denied by the permission check, and nobody stopped it.
- **Rests on:** The machine rules allow two.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 1 January, not seen by Julian
- **Cost to reverse:** none; it has passed.
- **Detail in:** `vfinal/CALLS-IN-MESSAGES.md` call 41
- **For a specialist:** no
- **Note:** Engineering.

### Sixth issue: the owner's words this morning

#### D-951
- **Decision:** What the last hours on the laptop were spent on.
- **Chosen:** Preparing the handover: "spend the next 3 hours preparing for hand off".
- **Rejected:** Not named.
- **Rests on:** Said by Julian as the work was about to leave the laptop.
- **Departs from the source?** no source is involved
- **Who decided:** Julian, in his own words (about 06:45 on 1 January)
- **Cost to reverse:** none; it has been spent.
- **Detail in:** `handoff/AT-THE-CUT.md` section 6
- **For a specialist:** no

#### D-952
- **Decision:** How hard to work while wrapping up.
- **Chosen:** "Go ahead and double the number of agents / task slots while we get this buttoned up and ready to be ported over. Be sure you're aggressive on pushing and merging."
- **Rejected:** The pace in force until then (about six agents, a merge only after its inspection).
- **Rests on:** Julian's words; the coordinator acted on them as recorded in the entries on merging below.
- **Departs from the source?** no source is involved
- **Who decided:** Julian, in his own words (about 07:15 on 1 January)
- **Cost to reverse:** none.
- **Detail in:** `handoff/AT-THE-CUT.md` section 6; `v5/m2/FOR-INSPECTOR.md` "Merged"
- **For a specialist:** no

#### D-953
- **Decision:** Whether `main` is fast-forwarded to `cc/card-year` once version 4 is on it.
- **Chosen:** "Yup always keep main up to date".
- **Rejected:** Leaving `main` and `cc/card-year` unmoved until he is asked again, as the handover first had it.
- **Rests on:** His answer to exactly that question.
- **Departs from the source?** no source is involved
- **Who decided:** Julian, in his own words (about 07:50 on 1 January)
- **Cost to reverse:** a branch already pushed is not taken back.
- **Detail in:** `../HANDOVER.md` section 3; `handoff/AT-THE-CUT.md` section 1
- **For a specialist:** no
- **Note:** Read from the remote at 08:41 on 1 January: `main` at `743265c3`, `cc/card-year` at `84593f62`, `cc/v4` at `0aee7e50`, `cc/v5` at `0076ca87`. Neither `main` nor `cc/card-year` had moved yet, so what he asked for was still to be done; the page written at the cut means to have done it.

### Sixth issue: version 4: its last step and the whole of it

#### D-954
- **Decision:** Whether version 4's attack lane goes in, and what its inspection changes.
- **Chosen:** MERGE and `cc/v4` fast-forwarded to `21c5b716`. The item about a flush of standard error is struck: a line forbids it and a test does see it. The floors of the kill suite, which do not notice a missing stream, go to the hardening work.
- **Rejected:** Changing the floors now, which is a design change.
- **Rests on:** The inspector's own runs and defects; no line reopened.
- **Departs from the source?** not stated in the page
- **Who decided:** inspector's call, not yet seen by Julian
- **Cost to reverse:** a floor on the number of cases per stream.
- **Detail in:** `v4/step3/INSPECT.md`; `v4/step3/FOR-INSPECTOR.md` "Merged"; `vfinal/OWNERS.md` "Added to HARDEN"
- **For a specialist:** no
- **Note:** Engineering.

#### D-955
- **Decision:** What version 4's closing step decided for itself.
- **Chosen:** Two older lines ask for more than before and no new line is added; the timing test is kept in the repository and judges no speed; the read-me's section on version 4 takes over one long item of what was not attacked.
- **Rejected:** New requirement lines.
- **Rests on:** The numbers of the results page need a command that reproduces them.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v4/step4/FOR-INSPECTOR.md` "Decided by the author"
- **For a specialist:** no
- **Note:** Measured, not decided: at version 4 settlement looks at every approval at each step that closes a day, about 28 ms a day against 0.4 ms, about 10 s over the year, on a loaded laptop (ruling L6 had accepted no timer structure).

#### D-956
- **Decision:** What happens to the project's own design pages that version 4 made stale.
- **Chosen:** Nothing is applied: proposed text for two rows and one read-me sentence waits for Julian, and one more sentence of the runtime design that is no longer quite true is put on his list.
- **Rejected:** Editing his pages.
- **Rests on:** The whole-version inspection found the third place (`docs/intent/core/runtime/runtime-design.md` on `cc/v4`, the sentence that settlement's work follows a window's records and not the table).
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 1 January, not seen by Julian
- **Cost to reverse:** three or four sentences.
- **Detail in:** `v4/step4/PROPOSED-PROJECT-PAGES.md`; `v4/whole/INSPECT.md` finding 3
- **For a specialist:** no

#### D-957
- **Decision:** Whether the whole of rules version 4 may be merged.
- **Chosen:** MERGE after two corrections to text (the read-me said 71 days for 70; a third model in the repository was named by no document), both made by the coordinator itself in `791b015f`, which names the model in the design and keeps it.
- **Rejected:** Leaving the third model out of the merge; having an author agent make the corrections and a second inspection read them.
- **Rests on:** Five hand cases matched pipeline and oracle at 158 savepoints; no fault in rule, programs, checker or world. Legs 1 to 6 of the gate stand from the commit before; legs 7 to 9 were started again on the corrected commit at 08:37, with no result when this was written (`v4/whole/gate-791b015f/summary.txt`).
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 1 January, not seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v4/whole/INSPECT.md` and "After the inspection"
- **For a specialist:** no
- **Note:** 27 of the inspector's 28 planted defects never ran, so how well the tests catch defects rests here on the per-area inspections. They are listed as work owed.

### Sixth issue: version 5: joining, the later merges and two unfinished lanes

#### D-958
- **Decision:** Whether the joining of version 5's checker and comparison goes in.
- **Chosen:** MERGE and `cc/v5` fast-forwarded to `2ea50b25`; four small findings go to the author as the first commits of the next merge.
- **Rejected:** Holding it for the two lines that have a part no test holds.
- **Rests on:** The inspector ran the whole leg itself: 3,631 passed, none failed.
- **Departs from the source?** not stated in the page
- **Who decided:** inspector's call, not yet seen by Julian
- **Cost to reverse:** not stated in the page
- **Detail in:** `v5/J5/INSPECT.md` and "Merged"
- **For a specialist:** no
- **Note:** Engineering.

#### D-959
- **Decision:** Whether a run that restores an epoch without a record of who committed it says which rules version it judged by.
- **Chosen:** Yes: a new line (`PROOF-687`) asks `run --check-invariants` to print the line `version` too.
- **Rejected:** Only saying so in the design, the inspector's other way.
- **Rests on:** The inspector of the join found that the run did in silence what the check no longer did.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 1 January, not seen by Julian
- **Cost to reverse:** one line and its test.
- **Detail in:** `v5/J5/INSPECT.md` finding 3; `v5/m2/INSPECT.md` findings 1 to 3
- **For a specialist:** no
- **Note:** Engineering. Its test covers only an absent record file.

#### D-960
- **Decision:** Whether version branches are moved before their inspections have ended.
- **Chosen:** Yes this morning: `cc/v4` and `cc/v5` were fast-forwarded on the gate or the author's leg; both inspections then said MERGE.
- **Rejected:** Waiting for the verdict, the practice until then.
- **Rests on:** The work was leaving the laptop, and Julian had said to be aggressive on pushing and merging (D-952).
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 1 January, not seen by Julian
- **Cost to reverse:** a fix on top if a later finding needs it.
- **Detail in:** `v5/m2/FOR-INSPECTOR.md` "Merged"; `handoff/AT-THE-CUT.md` section 6
- **For a specialist:** no
- **Note:** The second merge of version 4 into version 5: four findings of its inspection are not done and are listed for version 5's closing.

#### D-961
- **Decision:** Whether the two last lanes of version 5 start from a merge that is still under inspection.
- **Chosen:** Yes, both.
- **Rejected:** Waiting for the verdict.
- **Rests on:** To save time before the move; the coordinator records it among its own faults.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 1 January, not seen by Julian
- **Cost to reverse:** rework in both lanes if the merge had failed; it passed.
- **Detail in:** `../HANDOVER.md` section 9; `handoff/AT-THE-CUT.md` section 6
- **For a specialist:** no
- **Note:** Engineering.

#### D-962
- **Decision:** The third merge of version 4 into version 5.
- **Chosen:** Not inspected and not moved into `cc/v5`; left on its own branch for the successor.
- **Rejected:** Fast-forwarding it too.
- **Rests on:** Its author's leg passed (3,651, none failed) at the commit before the last; the last adds two text files and one test program that reads them was not run.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 1 January, not seen by Julian
- **Cost to reverse:** one inspection.
- **Detail in:** `v5/m3/FOR-INSPECTOR.md`; `handoff/AT-THE-CUT.md` section 2
- **For a specialist:** no
- **Note:** Engineering. The merge also widened lines and the read-me to speak of version 5, which git had merged without a conflict and wrongly.

#### D-963
- **Decision:** Where the new load of version 5's suites stands, now that it has been timed.
- **Chosen:** It stays in the quickest tier at every scale and no text changes: it adds a few seconds.
- **Rejected:** Moving it to the slower tier.
- **Rests on:** Measured by the suites lane, far below the two minutes the plan set.
- **Departs from the source?** not stated in the page
- **Who decided:** recommended by the author, taken by the coordinator, not yet seen by Julian
- **Cost to reverse:** two lines of text.
- **Detail in:** `v5/P5c/STATE.md` "Not begun" 2
- **For a specialist:** no
- **Note:** Engineering.

#### D-964
- **Decision:** What the unfinished suites lane of version 5 chose.
- **Chosen:** The last entry of the mutant list names an existing test of the chain until the test the design gives it, which belongs to the other lane, is there; the other choices (which stream a case runs, how mutants keep their own memory) are written down for the successor.
- **Rejected:** Waiting for the other lane's test before naming one.
- **Rests on:** The test that the design names was not there.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** one entry of the mutant list.
- **Detail in:** `v5/P5c/STATE.md` "What the code does not say by itself"
- **For a specialist:** no
- **Note:** Engineering. Not finished and not inspected: 14 of its 16 lines are closed and the 39 mutants were built and never run.

#### D-965
- **Decision:** How the unfinished changed-year attack departs from its lines and from the order of the workflow.
- **Chosen:** Two departures, stated: the wrong run N3 keeps the run tag where `SWITCH-032` says a table of zero bytes, because the program refuses a tag of 0; and the code was drafted before its tests were seen red. Three lines are new (`PROOF-692` to `-694`), and the kill in the commit of the change is planned at the third call.
- **Rejected:** Not named in the page for the tag; writing strictly tests first.
- **Rests on:** The design says how N3 is made; the commits are in the workflow's order although the writing was not.
- **Departs from the source?** from the project's own requirement line and workflow, said by the author
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** the line's wording, or the program's refusal of tag 0.
- **Detail in:** `v5/P5d/STATE.md`
- **For a specialist:** no
- **Note:** 27 lines closed with a planted defect seen red, 30 open; not inspected. The branch has been pushed.

### Sixth issue: pushing, and the move off the laptop

#### D-966
- **Decision:** What happens to branches that existed only on the laptop.
- **Chosen:** Every lane branch is pushed under its own name (30 branches, by the coordinator's account).
- **Rejected:** Relying on their commits being on the remote through the branches that took them, with a table of names and heads to bring them back.
- **Rests on:** A branch name that stays on the laptop is lost with it.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 1 January, not seen by Julian
- **Cost to reverse:** deleting branches.
- **Detail in:** `handoff/BRANCHES.md`
- **For a specialist:** no
- **Note:** Engineering.

#### D-967
- **Decision:** Which numbers each remaining version 5 lane takes for new proof lines.
- **Chosen:** 688 to 691 the suites lane, 692 to 695 the changed-year lane, 696 to 699 the closing; 680 to 684 stay free.
- **Rejected:** The next free number of the file for each.
- **Rests on:** The block set aside earlier; version 4 closed and gave back four.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 1 January, not seen by Julian
- **Cost to reverse:** renumbering at a merge.
- **Detail in:** `vfinal/ALLOCATION.md` "PROOF-676..699, state on 1 January"
- **For a specialist:** no
- **Note:** Engineering.

#### D-968
- **Decision:** Whether the next session may push on the strength of what Julian said here.
- **Chosen:** No: it does not push until he has told it so himself; until then the repository's own rule stands.
- **Rejected:** Carrying this session's go-ahead over.
- **Rests on:** His words of 28 December were said to this session; a page is not his word.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 1 January, not seen by Julian
- **Cost to reverse:** one answer from him.
- **Detail in:** `../HANDOVER.md` section 2
- **For a specialist:** no

#### D-969
- **Decision:** What travels to the second machine and what comes first there.
- **Chosen:** Notes, branches and handover pages travel; the licensed rule documents go by Julian's hand, outside the repository; the machine rules are rewritten and the first hour's checks and the gate run before any new work.
- **Rejected:** Copying the documents into a repository; starting on new work at once.
- **Rests on:** The notes branch is public; versions 3, 4 and 5 have never run off the laptop.
- **Departs from the source?** not stated in the page
- **Who decided:** coordinator, 1 January, not seen by Julian
- **Cost to reverse:** not applicable.
- **Detail in:** `../HANDOVER.md` sections 1, 7 and 8; `handoff/RETEST.md`
- **For a specialist:** no
- **Note:** Engineering.

### Sixth issue: where earlier entries stand now

#### D-970
- **Decision:** Where the rulings of call 40, and the capped credit of call 39, stand as text.
- **Chosen:** They are written on the joined line (`19f04640`): returned payments on a disputed account, the late fee, the removed skipping line, the refund record's new figure, the open block of stand-in in a payout's room, a dispute decided while refunded, and the cap by day. A reader has since judged them: they hold with corrections, and the returned payment on a disputed account is not ready to build (D-938).
- **Rejected:** Not a choice; recorded so that no earlier entry reads as still unwritten.
- **Rests on:** The joining agent's page and its runs; then the reader's.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** see call 42.
- **Detail in:** `vfinal/join/steps/14-15-FIXES.md`; `vfinal/join/steps/16-18-READER.md`; `vfinal/CALLS-IN-MESSAGES.md` call 40
- **For a specialist:** yes

#### D-971
- **Decision:** Which invariants the joined models judge for versions 14 and 15, after the corrections.
- **Chosen:** A wider list is judged at every TICK, both held-money lines among them; for a disputed account with a returned payment ten are left out and the run is compared with the same account without the payment instead. One about statements of held money (VI5) is judged by no joined run.
- **Rejected:** Not named.
- **Rests on:** One table no longer holds what the ten compare. The kept book behind two of the judged ones is model A's, and both models are one author's.
- **Departs from the source?** not stated in the page
- **Who decided:** author's fork, not yet seen by Julian
- **Cost to reverse:** checks to be written.
- **Detail in:** `vfinal/join/steps/14-15-FIXES.md` "Which invariants are judged beside the joined models"
- **For a specialist:** no
- **Note:** Engineering.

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

20. **Version 7 text:** not to be merged until the lost rule on when a hold period starts is restored. It is to be added on its own branch; outcome pending (D-529).
21. **Versions 6 and 7 together:** ruled for a part or a reversal that overtakes a stand-in advice (D-525); the joined text is not yet written.
22. **Version 6 and version 8 texts:** both checked since, both may be merged, version 8 on condition that version 7 is repaired (D-527, D-530).
23. **Payments completed:** answered. The second revision makes the interest after a returned payment exact (D-630).
24. **Payments completed and account changes:** answered. Both now have rulings pages, and their questions are taken as recommended except where those pages say otherwise (D-627, D-773).
25. **Texts still moving:** pages written after 19:45 on 30 December are not entered.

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
39. **Credit balance:** an account can end over its limit after a payout by more ways than first named: every charge posted without a hold that covers it (D-330, D-614).
40. **Second rate:** a dispute opened after a payment of the same cycle was placed is left to the disputes area.
41. **Account changes:** "three missing numbers" and "eight places" for limit changes are guesses without a source (D-420, D-418).
42. **Changing version in a running year:** mostly answered. 1 to 2, 2 to 3 and 3 to 4 are judged, and only 4 to 5 and 5 to 6 are offered (D-681, D-682).

### Added by the third issue

43. **Refunds beside disputes.** As the two texts stand, one purchase can be paid back twice, and the two pages disagree on what a refund of another part does to an open dispute. A ruling is needed (D-579, D-580).
44. **How much of its own credit the issuer takes back after a later refund:** the disputes inspection and the chargebacks text give different answers (D-751, D-764).
45. **Forged requests.** The fix is written and not inspected (D-549). The order of the decline tests ruled in `fop/RULINGS-FOP.md` no longer matches it, and no page read says the ruling is changed.
46. **Statement calls sent and not yet written:** the exact correction rule, the disputes rule for judging later fees, and the purchase's own date on the page (D-739, D-740, D-741).
47. **Inspections that say "do not merge" with no outcome recorded:** versions 7, 9, 11, 12, 16, 17, 18, 21 and 22. The year change passed its second look. Version 10 passed, then had a fix round that no one has inspected.
48. **No inspection report yet:** kinds of authorization, credit balance, payments completed, acquirers, entry limits, chargebacks, account changes.
49. **The joined line.** No program has run the joined rules, and the whole join does not fit the sprint (D-519, D-520).
50. **Pages with unfilled placeholders**, so that some run results or lists cannot be read: the author's pages of account changes, chargebacks and credit balance, and the inspection pages of card numbers, openings, stand-in completed, tokens and disputes.
51. **Asked by the version 6 author for Julian:** whether stand-in without a real race serves his aim, whether the forks hide a decision of his, and whether each option on the decision page deserved its place (`v6/text/FOR-INSPECTOR.md` "Not verified").
52. **Merchant refunds, two silences:** whether a payment can be returned after a refund, and that a fee or interest given back by the issuer is no refund (`v9/text-inspect/INSPECT.md` finding 10).

### Added by the fourth issue

53. **Items 43 to 48 above have moved.** 43 and 44 are answered by the surplus rule (D-815). 45: the fix round of version 10 has passed its second look. 46: all three are now written and inspected. 47 and 48: by 31 December, 17:21, the texts of versions 7, 9 to 13, 16 to 22 and the year change have a passing verdict, some on condition of a join; chargebacks is fit to join with one round left; credit balance and payments are at "do not merge" with fix rounds sent; account changes is under inspection with no report.
54. **Charges after their hold has ended** belong to nobody: credit balance leaves them to chargebacks and chargebacks to credit balance (D-838).
55. **A corrected payment that comes back**, and a correction of money that is in dispute, are in neither text. Four further questions wait for the joining of the statement text with disputes.
56. **The joined line** holds versions 6 to 10, 12, 17, 20 and 21. Still open: the second part of the joined model, the streams of W01 to W11, `WORLD-1805`, and five vector files to be made again. Versions 11, 13 to 16, 18, 19 and 22 to 24 are not joined.
57. **Interest accrued on goods that are returned** is not decided in the second-rate text, because no refund exists under it.
58. **Code lanes:** version 4's comparison lane is not finished or inspected; version 5's join has a green gate and awaits its inspection.
59. **The two project-level design pages** are to be brought up to date when version 4 closes, and shown to Julian then (D-807).

### Added by the fifth issue

60. **Items 53 to 58 above have moved.** Every rules text is final. The joined line holds versions 6 to 17, 20 and 21; versions 18, 19, 22, 23 and 24 are still to be joined, then the last join settles the questions between texts. The second part of the joined model is in, with W01 to W11 as examples and the five vector files made again. Version 5's join has passed its inspection.
61. **The rulings of call 40** (on versions 14 and 15, and one line of the disputes join) are not yet written into the joined rules.
62. **Charges that no hold covers** now have an owner, chargebacks, and no rule (D-880).
63. **The count at the end of a block of stand-in** waits for a choice among four ways (D-903).
64. **Accounts with a running offer** have no rule for a returned payment or a dispute (D-921), and interest on returned goods is charged by the line as it stands (D-922).
65. **For the joining of version 22:** a corrected payment that comes back, a history too short for a moved payment, and four points where disputes meets the statement text (a moved payment, a late payment on a corrected statement, two rules for one sum, and the order beside other corrections).
66. **Code:** version 4's attack lane awaits its inspection, then the closing; version 5's joining of checker and comparison awaits its inspection, then the second merge of version 4, the matrix and kill lanes, the changed-year attack and the closing. The two project-level design pages are due when version 4 closes (D-807).

### Added by the sixth issue

67. **Call 42 is not carried out.** Until it is, with both models, and read by a fresh reader together with `6a00c67e`, nothing of versions 14 or 15 should be built and step 19 should not start (D-938).
68. **The joined line** lacks versions 19, 22, 23 and 24, then the last join. The questions each step meets are gathered in `vfinal/join/STATE.md` section 7.
69. **For the last join:** a returned payment and a dispute beside an offer; interest on goods that went back; which amount of an estimate meets the least amount; where a surplus goes when a refund is taken back; a refund above its purchase; deferred interest on a late purchase; three questions of openings; a claim of a late step where a return changes the due test; the count of a block whose extension joins outside it; faults in version 7's proof counts; the two project-level pages; one reading of version 21's numbered legs; streams for the eleven worked cases of the second joined part.
70. **Items 60, 61 and 66 above have moved:** version 18 is on the line; the rulings of call 40 are written; version 4 is closed and version 5's joining of checker and comparison has passed.
71. **Version 4, work owed:** 27 planted defects never run; no suite at the scale `long`; the whole mutant list not run on the final code (`handoff/RETEST.md` section 3).
72. **Version 5, work owed:** an inspection of the third merge; the suites lane and the changed-year attack to finish and inspect; their join; the closing; four small findings of the second merge's inspection.
73. **Two documents wait to be fetched by hand** before the code of versions that rest on them (`../HANDOVER.md` section 7).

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

---

## Longer lists, by kind

The specialist table includes the new texts. The three lists below it were made at the second issue and were not renewed. Some entries in them have since been overtaken; each such entry says so.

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
| Accounts opened during the year, text | fork 1 | D-688 |
| Merchant refunds, text | fork 3 | D-553 |
| Credit balance, text | fork 1 | D-621 |
| Acquirers, text | fork 3 and the one after it | D-701, D-702 |
| Tokens, text | fork 10 (author and inspector); the inspector also expects fork 2 | D-600, D-592 |
| Kinds of authorization, text | forks 1 to 4 | D-603 to D-606 |
| Entry limits, text | first in its page | D-707 |
| Card numbers, text | fork 4 | D-725 |
| Second rate, text | fork 1 (the inspector) | D-644 |

No "specialist first" list: disputes, account changes, the year change. Chargebacks has none either, nor do the drafts of entry limits and acquirers; their reports point at D-492, D-496 and D-506 (chargebacks: what issuers do in practice) and at D-436 to D-438, D-441, D-442 and D-446 (acquirers and entry limits). For account changes the reviewer would look first at D-425 and D-431.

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

### From the fourth issue

- **For a specialist:** D-789, D-790, D-791, D-792, D-812, D-813, D-815, D-819, D-821, D-825, D-827, D-828, D-831, D-832, D-834, D-835, D-837, D-838, D-840, D-841, D-842, D-845, D-846, D-848, D-849, D-850, D-857, D-860, D-862, D-863, D-866, D-868, D-871, D-876, D-877.
- **Departs from a published source, wholly or in part:** D-797, D-832, D-834, D-835, D-842, D-843, D-852, D-857.
- **Moves money or marks an account past due:** D-787, D-792, D-811, D-812, D-813, D-815, D-816, D-817, D-818, D-819, D-821, D-825, D-827, D-828, D-831, D-832, D-833, D-834, D-835, D-837, D-838, D-840, D-841, D-842, D-843, D-845, D-846, D-848, D-849, D-850, D-857, D-860, D-862, D-863, D-864, D-868, D-871, D-872, D-873, D-876, D-877.
- **Not finished when this issue was made:** D-787, D-788, D-791, D-794, D-802, D-807, D-811, D-813, D-819, D-831, D-837, D-838, D-839, D-845, D-846, D-847, D-851, D-861, D-863, D-868, D-871, D-872, D-877, D-879.

### From the fifth issue

- **For a specialist:** D-880, D-884, D-886, D-897, D-900, D-903, D-904, D-905, D-909, D-910, D-911, D-914, D-921, D-922.
- **Departs from a published source, wholly or in part:** D-884.
- **Moves money or marks an account past due:** D-880, D-882, D-884, D-885, D-886, D-890, D-893, D-896, D-897, D-898, D-899, D-900, D-901, D-906, D-909, D-910, D-911, D-913, D-914, D-917, D-918, D-920, D-921, D-922, D-923.
- **Not finished when this issue was made:** D-880, D-886, D-898, D-903, D-909, D-910, D-911, D-912, D-914, D-921, D-922, D-923, D-927, D-930, D-932, D-937.

### From the sixth issue

- **For a specialist:** D-938, D-939, D-940, D-941, D-942, D-943, D-947, D-970.
- **Moves money or marks an account past due:** D-938, D-939, D-940, D-941, D-942, D-943, D-944, D-946, D-947, D-948, D-970.
- **Not finished when this issue was made:** D-938, D-939, D-940, D-942, D-943, D-944, D-945, D-947, D-948, D-949, D-956, D-957, D-960, D-962, D-964, D-965, D-969, D-970.
