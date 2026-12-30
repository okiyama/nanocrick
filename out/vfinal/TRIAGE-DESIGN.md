# Triage of the design backlog

30 December 2026. One placement for each of the 373 items under "NOT IN THE PLAN" in `BACKLOG-DESIGN.md`. The item numbers are those of that file.

**What this rests on.** The backlog, the plan, the never list, the rulings, the design pages, and the decision drafts for versions 13, 14, 15, 16, 17 and 19 as they stood today. The draft for version 18 was not there yet. Sections of Regulation Z (12 CFR 1026) and of the Mastercard Transaction Processing Rules (edition of 9 June 2026) were read as text, except 1026.5 and 1026.7, which are cited as the project's pages cite them. Nothing was built or run. Claims taken from reports and drafts were not checked again. "No engine change found" means that I found none on paper. The author of the version must confirm it.

**Words.** *Settlement step*: the regular moment at which the books are brought up to date. *Slot*: one 64-byte place in the saved table. *Oracle*: the second program, written apart, whose results are compared byte for byte. *Checker*: the program that tests a saved table by itself. *Stand-in*: the network answers because the card issuer does not.

## 1. Counts

| Placement | Items | Split |
|---|---|---|
| A planned version | 39 | V9 2, V10 1, V11 10, V12 1, V13 3, V15 1, V16 9, V17 6, V18 3, V19 3 |
| A new version | 12 | NEW-PAYMENTS 5, NEW-ACCOUNT 7 |
| PROOF | 77 | V3 12, V4 7, V5 4, V6 3, V7 2, V8 2, V9 2, V10 2, V11 3, HARDEN 40 |
| FIX | 17 | documents 3, HARDEN 14 |
| STATE | 151 | stays, and the final documents say so |
| NEVER | 23 | nine plain lines |
| ENGINE | 18 | for the owner |
| MACHINE | 10 | another or larger machine |
| DUP | 26 | same as another item or a plan line |
| **Total** | **373** | |

### Four things to settle before the numbers are fixed

1. **Acquirers (the merchants' banks) have two homes.** `PLAN.md` puts them in version 10. The later ruling on the front of the path and the draft for version 17 put them in 17. I follow the later ruling. The plan line should be corrected.
2. **"A slot per card number" (plan line 17, item 230) needs an engine change.** The drafts for versions 12 and 17 both say so. The engine finds the slot before any rule runs. I recommend staying with two tokens and one virtual card, and putting item 230 on the engine list.
3. **Three drafts want the same free bytes.** Bytes `36..40` of the approval slot are asked for by version 13 (kinds of authorization), by version 17 (bytes `36..38`, the acquirer) and by version 19 (four bytes for late amounts). They cannot all have them. The map must decide.
4. **Two drafts split themselves.** Version 16 proposes to land the change of rules in mid-year first, and the completed stand-in second. Version 17 proposes banks first and card controls second. I agree with both. With the two new versions below, the last version is then no longer number 19.

## 2. The specialist should see these first

Under the rules as built or as drafted today, these can cost a cardholder money, or a late fee, or a wrong past-due mark. The worst come first.

| Item | What happens to the cardholder | Placement |
|---|---|---|
| 31 | A payment more than five numbers behind the newest one is lost. It is not credited and not reported. A late fee can follow. 1026.10(a) asks for credit as of the day of receipt | NEW-PAYMENTS |
| 29 | A returned payment is not defined. So nothing says whether a late fee, a past-due mark or lost grace is right after one | NEW-PAYMENTS |
| 14 | Interest is not adjusted after a returned payment or a dispute | NEW-PAYMENTS, and item 168 for disputes |
| 168 | Interest on an amount found wrong is not given back with the credit. 1026.13(e)(1) asks for it | V11 |
| 167 | Holding back a disputed amount must not cost the interest-free period of everything else (comment 13(d)(1)-3) | V11 |
| 169 | After a denied claim, the time to pay without interest is not given again (comment 13(g)(2)-1) | V11 |
| 170 | A payment may go to the disputed amount before the undisputed one (comment 53-3, as the draft cites it) | V11 |
| 171 | The day of a dispute credit is not stored, so the interest to give back cannot be worked out | V11 |
| 165 | A second, different error on the same purchase cannot be claimed. 1026.13(h) bars only the same error | V11 |
| 161 | "My payment or refund was not credited" cannot be claimed, although 1026.13(a)(4) names it | V11 |
| 184 | A ninth claim is lost | V11, refused at the start |
| 80 | The day and the statement of each part of a purchase are not kept, so the 60 days for a claim can run from the wrong statement | V11 |
| 56 | A refund beyond the last place is never credited | V9, refused at the start |
| 68, 73 | A claim above the approval, or after its final part, is charged in full and only marked | V19 |
| 67 | A claim after the hold has ended is charged, even over the credit limit. Rule 3.15.1 expects it | V19 |
| 69 | A claim from another merchant than the approved one is charged and not marked | V17 |
| 119 | A purchase whose answer never reached the shop keeps its hold on the card | V16 |
| 232 | Spending room on a virtual card is not given back after a reversal or an expiry. A purchase is refused, no money is lost | V17 |
| 98, 115 | A purchase can be refused for a reason of storage or of message order. No money is lost | STATE |
| 34, 35, 36 | Nothing holds the late fee to the legal ceiling, and the ceiling in force is not established | V18 |
| 37, 38 | The minimum payment is the project's own formula. The fee cannot exceed the missed minimum | STATE |
| 39 | A payment counts for the day only until the end of the day in world time (UTC) | STATE |
| 33 | There are no days of courtesy and no State law | NEVER |
| 16 | New purchases bear interest in a cycle that lost grace, also after the old balance is paid | STATE, permitted by a comment to 1026.54 |
| 52 | A late fee and interest charged before a refund arrives stay charged | STATE |
| 12 | No rate can change, so the protection of the old balance is not shown | NEW-ACCOUNT |
| 186 | A verdict in time counts as too late when settlement steps are missing. The rule favours the cardholder | STATE |
| 164 | Reports of a late account to credit bureaus do not exist | STATE |

**Invented, and in the cardholder's favour.** 15 and 443 (how a refund counts for the minimum and for grace), 50 (a refund that does not fit is credited at once), 51 (a refund without a purchase can stand in for the month's minimum), 166 (no liability for unauthorized use). The specialist should say whether they are plausible.

**Two planned items belong beside these**, though they are not among the 373: 32 (version 18) and 181 (version 11).

## 3. The new versions

Two, not five.

### NEW-PAYMENTS: every payment kept, and payments that come back

**Covers** 14, 29, 31, 41, 42.

**What it is.** Each payment gets a slot of its own, as refunds and disputes do. One new record says that a payment was returned. The return raises the balance again, repeats the test of the due day, may cost one late fee (comment 52(b)(2)(ii)-1 allows one, and not two for one event) and can cost grace. A stream that needs more payments than there are places is refused at the start.

**What it brings the proof.** Money that is undone after a cycle has closed, and after a restart. I found no other case in the plan where a later record turns an on-time payment into a missed one. It also removes the one place where money vanishes without a trace. The checker can then add up the payments, which today only the oracle can.

**Cost, roughly.** 32 places are 2 KB per account, or 2 MB for each 1,000 accounts. One record kind. About one or two returned payments in every 100.

**Order.** After 14 and before 15. A payout followed by a returned payment is a good attack on 14. Version 15 then divides payments that can come back. Version 18 can list each payment with its date.

**If dropped.** The lost payment of item 31 and its late fee stay, and must be stated as a known fault. Items 14, 29, 41 and 42 become limits. Version 18 cannot list payments.

No engine change found.

### NEW-ACCOUNT: an account that changes during the year

**Covers** 12, 96, 99, 103, 203, 231, 256.

**What it is.** One record kind and about eight numbered change slots per account. They are applied in the order of their numbers at settlement. A change can be: the credit limit, the cycle day, the interest rate for new purchases, the request limit (raised, lowered or removed), and a token or virtual card suspended or resumed. Accounts can also open during the year, and the opening day is stored.

**A trap to settle.** 1026.55(b)(3)(iii) forbids a raise in the first year after an account is opened. So a raise needs an account that opened at least a year earlier, and therefore the stored opening day. A raise also needs a notice, and may not touch purchases made before it or within 14 days after it.

**What it brings the proof.** The order of changes across kills and repeats. A credit limit that falls below the balance. A due day that moves. An old balance that keeps its old rate.

**Cost, roughly.** 512 bytes per account, or half a megabyte for each 1,000 accounts. A few records per account.

**Order.** After 16, because it needs the second balance of 15.

**If dropped.** All seven items become limits: "an account keeps its terms for the whole run". No money is lost by that. If time runs short, this is the one to drop.

No engine change found.

### Considered and not proposed

- **Answers on the wire** (89, 90). An output today is the input record unchanged. It cannot say "declined" or carry another amount. It needs the engine.
- **Settlement positions as a version** (243, 244). The draft for version 17 already has them.

## 4. Addenda for the planned versions

Written to be handed to each author as "also settle these".

**Version 8, interest.** No rules. The proof lane takes 23 and 24, the documents lane 448.

**Version 9, merchant refunds**
- 15: say in both tests of the due day, the minimum and the full balance, whether a refund counts.
- 56: refuse at the start a stream with more refunds than places, so that none stays uncredited in silence.

**Version 10, front of the path**
- 121: the check of the keyed chip value applies in stand-in too (rule 2.2.2). Say that printed card codes stay out.

**Version 11, disputes**
- 80: a dispute names the posting it contests, and the 60 days run from the first statement that shows that part.
- 161: add kind 4, a payment or refund not credited. State kinds 2, 5, 6 and 7 as not modelled.
- 163: a cardholder can withdraw a claim (comment 13(b)-1). One more verdict value.
- 165: a different error, or another part, of the same purchase can be claimed.
- 167: withholding the disputed amount does not cost grace on the rest.
- 168: the credit brings back the interest on the amount.
- 169: after a denial, the account gets its time to pay without interest again, if it had grace when it complained.
- 170: a payment goes to undisputed amounts first.
- 171: store the day of the credit. Items 168 and 169 need it.
- 184: refuse at the start a stream with more claims than places.

**Version 12, tokens and virtual cards**
- 229: check a keyed value for the token as version 10 does for the chip.

**Version 13, kinds of authorization**
- 62: generate claims above and below the approved amount.
- 88: the terms of 30 and 7 days take the place of the one house term, with the manual as their source.
- 445: say plainly that a refund is accepted with or without its authorization, because the manual contradicts itself.

**Version 14, credit balance payout.** None.

**Version 15, second interest rate**
- 11: the promotional rate is the second rate. Penalty rates are named as left out. The draft already does both.

**Version 16, stand-in completed.** The draft leaves out 116, 117, 119, 129 and 130. I recommend taking them in.
- 112: the late yes is kept by the new answer record. State that a late no leaves no trace.
- 116: mark at the close of the day an approval whose report never came.
- 117: compare the amount in the network's report with the amount of the request.
- 119: a shop that gets no answer in time sends a reversal (rule 2.11.4). Version 7 has the message.
- 126: limits that run over several days store their day, so a missing midnight step gives nobody a second day's limits.
- 129: at the close of the day, compare the network's own count and sum with the reports received, and count a break.
- 130: stand-in approvals enter that count of breaks.
- 136: a change from version 5 to 6 works with request limits already set.
- 142: the successor manifest gives each part of the year its own run tag. Say that this closes the case of a version 5 table handed to version 4.

**Version 17, limits by entry method and acquirers**
- 69: a claim from the wrong acquirer is refused. Mark one whose merchant is not the approved one.
- 221: the stricter limits for swiped and typed cards are the answer to a false "swiped".
- 232: give back what a virtual card had approved after a reversal, an expiry or a smaller claim.
- 234: one bit on the approval says that the virtual card was used.
- 243: positions per bank, with a sum of zero and a net for each day.
- 244: one slot for each bank, not one for the run.

**Version 18, statement completeness**
- 34: hold the late fee amounts to a ceiling given as a run setting. A start above it is refused.
- 35: open the official text on the amounts in force, and set the ceiling from it.
- 185: show dispute credits, so that the figures of a statement add up (1026.7(b)(3)).

**Version 19, chargebacks**
- 67: a late claim is a ground for a chargeback, with the draft's exception for an account that could honour it.
- 68: so is an amount above the approval, or a claim without one, with the draft's exceptions.
- 73: so is a part that arrives after the final part. The draft does not name this case.

## 5. Proposed additions to the never list

1. **The talk between card and terminal**: authentication messages, offline approval, PIN and signature, magnetic stripe data (214, 215, 216, 217, 220).
2. **Real cryptography**: real keys, real chip values, authentication codes on messages (218, 219, 225).
3. **Fraud detection**: scores, blocks on ranges of cards, other stand-in providers, spotting a stolen card that is genuine (122, 123, 222).
4. **Rights that need a place, a distance or a talk with the merchant**: 1026.12(c) (162).
5. **State law and days of courtesy** (33).
6. **Time zones and leap seconds** (254).
7. **Money between banks beyond the positions**: interchange, real transfers, surcharges, cash back, and currency differences in refunds (54, 247, 248).
8. **Other charges and gifts**: a minimum interest charge, rewards, goodwill credits (13, 55).
9. **Real data and conformance**: real or foreign messages, certification, conformance to a message standard (263, 264, 271, 447).

## 6. Lists by kind of work

### 6.1 ENGINE: 18 items for the owner

None is allowed on a card-year branch.

| Group | Items | What it would give |
|---|---|---|
| Records written by the engine's operators | 89, 90, 275 | An answer that can say "declined", a repeat of the first answer, letters and notices |
| A second record or a mapping | 227, 276 | True token exchange. Item 230, a slot per card number, belongs here too |
| Reasons of the application | 277 | A rejected record that says why in the application's words |
| Cost of saving | 278 | Only changed pages are written |
| Guards at the start | 279, 280, 281, 282, 284, 286 | A saved table tied to its input, a lock, no unchecked records, clear refusals |
| Output on disk | 283, 290, 310 | Output files that survive a power cut and have a digest |
| Soundness | 293, 300 | No undefined behaviour from safe code, an error in place of a crash |

**First among them:** 293 and 290, because they bear on what the proof claims. Then 284. Proposals exist on branches that are not merged: `m-prop-restore` (284), `m-prop-sinks` (290), `m-prop-tickdirty` (278, tests only) and `m-prop-sound-table` (293, a draft).

### 6.2 MACHINE: 10 items

- Longer: 349 many seeds, 390 and 391 the largest kill runs, 405 and 406 the recorded long runs, repeated on the final revision.
- Larger: 352 growth to the limits, 362 the full year in every layout, 424 speed, three runs or more.
- Other hardware: 379 real power cuts, 403 another processor, file system and memory allocator.

### 6.3 FIX, by lane

- **Documents lane (3):** 438 correct the grade of the manual, which has since been read as text. 442 record the hash and edition of each source. 448 add the two missing sections of Regulation Z to the registry, with version 8.
- **HARDEN (14):** 297, 299, 307, 308, 319, 340, 404, 411, 412, 413, 429, 430, 431, 450. They are placed in the work packages below.

### 6.4 PROOF, by lane

- **Version 3 (12):** 323, 324, 325 and 327 open requirement lines to close or explain. 326, 328 and 410 are done on the branch `cc/v3-attacks` by its own records, and only need the merge. 355 due day and close on one day. 356 one step that closes two cycles. 360 the year's fee total. 367 a richer late fee stream. 400 the kill suites over version 3.
- **Version 4 (7):** 83 recount of purchases. 87 cost of the daily look. 341 the eight wrong programs. 358 a closing step away from midnight. 359 many holds ending at once. 401 the kill suites over version 4. 420 memory allocation.
- **Version 5 (4):** 148 more change points. 150 the named wrong programs. 156 the changed year in other layouts. 421 cost of the limit step.
- **Version 6 (3):** 128 delay. 131 saves inside a day. 132 who should have answered.
- **Version 7 (2):** 82 wrong programs for reversal and parts. 84 repeats that differ.
- **Version 8 (2):** 23 and 24, the recount of interest always runs, and a wrong sum is planted.
- **Version 9 (2):** 58 the split of a refund. 59 refunds that do not fit.
- **Version 10 (2):** 238 damaged input. 239 cost of the keyed values.
- **Version 11 (3):** 188 deadlines worked by hand. 189 a deadline on 29 February 2028. 190 the order of credit and due test.
- **HARDEN (40):** in the work packages below.

### 6.5 HARDEN: the package after the last version

Seven work packages, each of a size one agent can do.

| Package | Proof items | Repairs | Contents |
|---|---|---|---|
| A. Checker | 335, 336, 338, 342, 343, 344, 433 | 340 | New checks on the table. One test that drives every operator against every kind of slot. No check may be skipped in silence. |
| B. Second program and reference outputs | 348, 361, 363, 364, 365, 366 | none | Statement text and table hash from the oracle too, and committed reference outputs for the final version. |
| C. Inputs | 350, 351, 353, 354, 373, 374 | 307, 319 | A seeded fuzzer, other years, amounts near the limits, more mutations. |
| D. Storage faults | 381, 382, 383, 386, 387, 388 | none | Errors on real files, two faults in one run, faults during recovery. |
| E. Kills and processes | 392, 394, 395, 397, 398, 399 | 297, 299, 308, 412 | Every suite over the final version. Killed parents, damaged run directories, three processes at once. |
| F. The suites themselves | 408, 409, 417, 418 | 404, 411, 413, 429, 430, 431 | Suites that report instead of crashing, clean up, and keep their evidence. |
| G. Speed and memory | 259, 266, 376, 419, 422 | 450 | The final version measured, also on a skewed stream, with date and versions printed. |

A and B come first, because the others lean on them. Item 348 waits for version 18. Items 365, 366, 398 and 399 wait for the last version.

## 7. Full table

V8 to V19 are the planned versions. PROOF-V3 is the proof lane of version 3, and so on. FIX-DOC is the documents lane.

| Item | Placement | Reason |
|---|---|---|
| 11 | V15 | a promotional rate that ends is the natural source of the second rate; penalty rates stay out and version 15 says so |
| 12 | NEW-ACCOUNT | 1026.55 keeps the old rate for what is already owed; needs version 15's second balance, and is not allowed in an account's first year |
| 13 | NEVER | a charge of its own, like every fee beyond the late fee |
| 14 | NEW-PAYMENTS | 1026.54(b)(2) speaks of a returned payment, which this version brings; the dispute half is item 168 |
| 15 | V9 | decides grace and past due; the refunds draft answers it, the text must carry it into both due day tests |
| 16 | STATE | permitted: the issuer in comment 54(a)(1)-2 does the same; sparing it needs a second sum per account |
| 19 | DUP | same as item 433, one test of who writes which bytes |
| 20 | DUP | same as item 202 |
| 21 | STATE | true of any real first statement too; test streams run two cycles or more |
| 22 | STATE | cycle days end at 28; the regulation's example is worked with shifted dates |
| 23 | PROOF-V8 | the version 8 suites must hand the checker both inputs and fail when the check is skipped |
| 24 | PROOF-V8 | plant a wrong sum above zero and require the recount to report it |
| 25 | STATE | days after the last statement are judged by the oracle at every save point |
| 26 | DUP | same as item 342, checks skipped for want of an earlier table |
| 27 | DUP | same as item 348, statement text by the second program |
| 29 | NEW-PAYMENTS | decides a late fee, a past-due mark and grace; nothing defines it today |
| 31 | NEW-PAYMENTS | the cardholder's money is lost and a late fee follows; 1026.10(a) and (c) ask otherwise |
| 33 | NEVER | no federal text grants courtesy days; State law stays out |
| 34 | V18 | 1026.52(b)(1) is a published ceiling on money; one check at start, no bytes |
| 35 | V18 | the draft for version 18 has been given the question of the amounts in force; the official text must be opened |
| 36 | DUP | same as item 35 |
| 37 | STATE | the fee is capped by the missed minimum in any case, as 1026.52(b)(2)(i) asks |
| 38 | STATE | no rule read fixes a formula; it is the issuer's contract term |
| 39 | STATE | 1026.10(b)(2)(ii) allows a cut-off from 5 p.m. at the place the issuer names; ruled |
| 40 | STATE | an issuer's own policy; no rule asks for it and no failure depends on it |
| 41 | NEW-PAYMENTS | only matters once a payment can come back; say there that room already spent stays spent |
| 42 | NEW-PAYMENTS | a fixed number of payment places replaces the ceiling; a stream that needs more is refused at start |
| 43 | STATE | far above any lawful fee; a larger setting is refused |
| 44 | STATE | arises only when settlement steps are missing, and favours the cardholder |
| 49 | STATE | the duty is the merchant's (1026.12(e)(1)) and no message says when the goods went back |
| 50 | STATE | ruled: credited and marked; a review needs a person |
| 51 | STATE | ruled in the cardholder's favour; no source found either way |
| 52 | STATE | no rule read asks for them back; version 18's fee reversal could carry it if the specialist says so |
| 53 | STATE | no rule read asks for such a notice; the next statement shows the credit |
| 54 | NEVER | goes with surcharge and foreign currency |
| 55 | NEVER | rewards and goodwill; waived late fees are version 18's own line |
| 56 | V9 | 1026.12(e)(2) asks for the credit; refuse at start a stream that needs more places than the run has |
| 57 | STATE | no run is longer than about a year |
| 58 | PROOF-V9 | plant wrong splits and add a recount of the split from the postings |
| 59 | PROOF-V9 | generate refunds that exceed or misfit, and mutations of them |
| 62 | V13 | with estimate and final apart, a claim for another amount is ordinary traffic and must be generated |
| 65 | STATE | with a step at every midnight the hold ends when the network rule says; only a missing step delays it |
| 66 | STATE | differs from the manual only for a request confirmed late; the version 13 draft recommends keeping it |
| 67 | V19 | the cardholder is charged, as rule 3.15.1 expects; the draft contests it only when the account could not honour it |
| 68 | V19 | the cardholder is charged above the approval; the draft lets up to 30% pass as a tip and contests the rest |
| 69 | V17 | once acquirers exist, mark a clearing whose merchant is not the approved one; the statement must name one of them |
| 70 | STATE | the merchant's duty; the hold just lasts to its end |
| 71 | STATE | follows from the length of a settlement step, a setting |
| 72 | STATE | nobody can force a merchant; the hold ends at its term |
| 73 | V19 | the claim is posted, never lost; the issuer's remedy is a chargeback |
| 74 | STATE | ruled: a repeated or reordered reversal then does no harm; the converter can compute the other form |
| 75 | STATE | the design settles in steps; the step length is a setting |
| 76 | STATE | the decision was already made; refusing the hold would break a given approval |
| 77 | STATE | ruled; a storage bound, enough for the generated world |
| 78 | STATE | no endless run is planned; reopens only if the engine can write records (item 275) |
| 79 | STATE | ruled; a storage bound |
| 80 | V11 | a dispute must name the posting, and 60 days run from the first statement that shows that part |
| 81 | STATE | no rule reads it |
| 82 | PROOF-V7 | keep each named wrong program as a planted defect that the oracle must catch, and add the checks that can see one |
| 83 | PROOF-V4 | recount the purchases of a cycle from the approvals |
| 84 | PROOF-V7 | with the stream at hand, name every repeat that differs; the drop itself is ruled |
| 85 | STATE | the stream shows it, the table cannot |
| 86 | STATE | cannot be observed: a lost message and an unsent one leave the same table |
| 87 | PROOF-V4 | measure the daily look at every approval on the full year |
| 88 | V13 | two terms of 30 and 7 days with the manual as source replace the one house term |
| 89 | ENGINE | an output is the input record unchanged; a decline cannot say so |
| 90 | ENGINE | a second copy could not say what the first answer was |
| 91 | STATE | the dead letter file is the only answer a rejected record gets |
| 92 | STATE | rule 2.12 asks it of debit and prepaid cards only |
| 93 | STATE | could be worked out from the approval's number; shows nothing new |
| 94 | STATE | needs an answer to a decline first (item 89) |
| 95 | STATE | the sender must name the place in the table; the engine finds it before any rule runs |
| 96 | NEW-ACCOUNT | a limit cut below the balance and a moved cycle day change money, due days and deadlines |
| 97 | STATE | an issuer's credit policy is its own; no source can exist |
| 98 | STATE | ruled storage bound; the request is declined, no money moves |
| 99 | NEW-ACCOUNT | an ordered change record gives raising, lowering and removing at once |
| 100 | STATE | ruled; affects refusals only |
| 101 | STATE | ruled; affects refusals only |
| 102 | STATE | a house rule made to attack a change in mid-year |
| 103 | NEW-ACCOUNT | settle with the notices for the other changes of an account |
| 104 | STATE | no rule read asks a statement to show it |
| 105 | STATE | a run setting; the generator refuses one that is too small |
| 106 | STATE | costs memory only; a directory would be a larger change than it saves |
| 107 | STATE | far above any amount in the world |
| 112 | V16 | the draft's late answer record carries the late yes; the late no is stated as leaving no trace |
| 113 | STATE | a decline leaves nothing to settle; no text asks for the report |
| 114 | STATE | only four free codes are left; the stream tells the causes apart |
| 115 | STATE | ruled; refuses a purchase, moves no money |
| 116 | V16 | mark it at day close with item 129, so that it is not silent for a year |
| 117 | V16 | same comparison as item 129 |
| 118 | STATE | the manual prints category limits for debit only |
| 119 | V16 | rule 2.11.4 has a terminal without an answer send a reversal; version 7 has the message, the draft leaves it out |
| 120 | STATE | one outcome, so three causes would only be labels |
| 121 | V10 | rule 2.2.2 asks for the checks in stand-in; version 10 has the keyed value, the rest stays out |
| 122 | NEVER | fraud detection |
| 123 | NEVER | blocks on card ranges and other providers |
| 124 | DUP | same as plan line 10: its first slice already refuses under stand-in what the first step refused |
| 125 | STATE | ruled; the oracle and the stream show it |
| 126 | V16 | limits that run over several days must store the day, which ends this case too |
| 127 | STATE | a run is a function of a finished file, so the winner would only be the order of two records; the version 16 draft leaves it out |
| 128 | PROOF-V6 | measure it with that version |
| 129 | V16 | at day close compare the network's own count and sum with the advices received, and count a break |
| 130 | V16 | same comparison as item 129 |
| 131 | PROOF-V6 | streams with save points inside a day, and kills on them |
| 132 | PROOF-V6 | with the stream at hand, check who should have answered |
| 134 | STATE | one more change (5 to 6) is planned; others show nothing new about the engine |
| 135 | STATE | going back is outside the rules; item 142 makes it visible |
| 136 | V16 | a change from 5 to 6 has to work with request limits already set |
| 137 | STATE | needs a conversion of saved tables, which would be proved apart from the engine's claim |
| 139 | DUP | same as item 137 |
| 140 | STATE | a fact of the layout, for the coordinator's map of bytes |
| 141 | DUP | same as item 313 |
| 142 | V16 | the successor manifest gives each part of the year its own run tag, which settles it; the text must say so |
| 143 | STATE | ruled; refuses too much, never too little |
| 144 | DUP | same as item 142 |
| 145 | STATE | forgery is not defended against |
| 146 | STATE | cannot be observed in principle |
| 147 | DUP | same as item 136 |
| 148 | PROOF-V5 | more change points at the longest scale |
| 149 | DUP | same as plan line 16: the change from 5 to 6 is the second instance |
| 150 | PROOF-V5 | plant the named wrong programs; recount requests from the stream |
| 151 | DUP | same as item 142 |
| 152 | DUP | same as item 342 |
| 153 | STATE | the hand-written stream has the cases, which is enough |
| 154 | STATE | the oracle and the worked examples judge rightness |
| 155 | STATE | too long for the fast tests; the release scale shows it |
| 156 | PROOF-V5 | run the changed year in other layouts and under the storage suites |
| 161 | V11 | add kind 4, a payment or credit not credited; kinds 2, 5, 6 and 7 need seller names, wrong arithmetic, documents or mail and are stated |
| 162 | NEVER | needs distance, addresses and a settlement attempt with the merchant |
| 163 | V11 | comment 13(b)-1 allows it; one more verdict value, no new storage |
| 164 | STATE | bears on credit reports only, and nothing here reports |
| 165 | V11 | 1026.13(h) bars only the same error again; refusing another one costs the cardholder a right |
| 166 | STATE | favours the cardholder and is allowed by comment 12(b)(2)-1 |
| 167 | V11 | comment 13(d)(1)-3; else withholding costs interest on everything else |
| 168 | V11 | 1026.13(e)(1) asks for the interest back with the credit |
| 169 | V11 | comment 13(g)(2)-1 asks for the time to pay |
| 170 | V11 | comment 53-3 as the draft cites it; decides which debt a payment lowers |
| 171 | V11 | items 168 and 169 cannot be computed without the day |
| 183 | DUP | same as item 275 |
| 184 | V11 | a ninth claim is lost; refuse at start a stream that needs more places |
| 185 | V18 | 1026.7(b)(3) asks for each credit; show them so the statement adds up |
| 186 | STATE | only when settlement steps are missing, and favours the cardholder |
| 187 | STATE | no letter exists; the step that opens a dispute acknowledges it |
| 188 | PROOF-V11 | deadlines worked by hand from the regulation's words by someone who has seen neither program |
| 189 | PROOF-V11 | a stream with a deadline on 29 February 2028 |
| 190 | PROOF-V11 | a worked case for each order with two different fee amounts |
| 191 | DUP | same as item 348, statement text by the second program |
| 201 | STATE | comment on 1026.5 asks for 21 days from sending; mail needs a post office |
| 202 | STATE | a run ends somewhere; the oracle still compares the open cycle |
| 203 | NEW-ACCOUNT | matters once accounts open during the year; store the opening day |
| 214 | NEVER | card and terminal dialogue |
| 215 | NEVER | needs a person at a screen |
| 216 | NEVER | offline approval needs real chip keys |
| 217 | NEVER | needs a person at a terminal |
| 218 | NEVER | real keys |
| 219 | NEVER | real chip cryptography |
| 220 | NEVER | stripe data |
| 221 | V17 | its limits by entry method are the answer to a chip card claimed as swiped |
| 222 | NEVER | fraud detection |
| 225 | NEVER | needs keys for two parties |
| 227 | ENGINE | needs a stage that maps a number to an account before the table is read |
| 228 | DUP | same as item 227 |
| 229 | V12 | version 10 lands first and its keyed value can cover a token |
| 231 | NEW-ACCOUNT | needs changes in a fixed order, which its change records give |
| 232 | V17 | the draft for version 17 already takes it with one bit |
| 234 | V17 | one bit says the virtual card was used; the stream says which token |
| 235 | STATE | only when a settlement step is missing |
| 236 | STATE | refused with a message; no run is that large |
| 237 | STATE | the stream tells the two apart |
| 238 | PROOF-V10 | state and test what holds on damaged input as well |
| 239 | PROOF-V10 | measure two keyed values per request |
| 240 | STATE | a clearing names its approval; a card number on it would decide nothing |
| 241 | DUP | same as item 433 |
| 243 | V17 | the draft for version 17 already keeps a position per bank; add a daily total from the acquirer |
| 244 | V17 | answered there: one record for each bank, not one for the run |
| 245 | STATE | no real network can be modelled from public text |
| 246 | DUP | same as plan lines 12 and 17: merchant-bound numbers and acquirers use the merchant |
| 247 | NEVER | interchange and money moving between banks |
| 248 | NEVER | surcharge and cash back |
| 254 | NEVER | time zones |
| 255 | STATE | a month-end rule adds dates, not failures; issuers may choose days 1 to 28 |
| 256 | NEW-ACCOUNT | the rules already allow it; generator and statements must follow |
| 258 | STATE | realism that no check depends on |
| 259 | PROOF-HARDEN | a steeply skewed set for the speed measurements |
| 260 | STATE | the seven habits are all present across accounts |
| 261 | STATE | the stream is finished before the run, so nobody can react to it |
| 262 | STATE | affects realism; the rules are judged on any stream |
| 263 | NEVER | real data |
| 264 | NEVER | certification |
| 265 | DUP | same as never list, "a live listener" |
| 266 | PROOF-HARDEN | measure time and memory of generating the full year |
| 271 | NEVER | other people's messages |
| 272 | STATE | the message formats cannot say it; the house records can |
| 273 | STATE | ruled: a companion file |
| 274 | STATE | a converted file is converted whole |
| 275 | ENGINE | records written by an operator or a settlement step |
| 276 | ENGINE | tracked access to a second record from an operator |
| 277 | ENGINE | an application's own reason on a rejected record |
| 278 | ENGINE | write only the pages a settlement step changed |
| 279 | ENGINE | tie a saved table to its input file |
| 280 | ENGINE | a lock on the saved table |
| 281 | ENGINE | an option to refuse records without a checksum |
| 282 | ENGINE | a bound on, or a report of, a jump in the save number |
| 283 | ENGINE | a digest of the committed output files |
| 284 | ENGINE | refuse a saved table numbered zero |
| 285 | DUP | same as item 279 and its neighbours 280 to 286, seen together |
| 286 | ENGINE | tell "nothing saved yet" from "saved tables missing" |
| 287 | STATE | somebody deletes files; the run then recomputes the right result |
| 288 | STATE | refused safely; no well formed stream saves before its first step |
| 289 | STATE | the evidence is gone; the next run recomputes it |
| 290 | ENGINE | sync the directory of an output file before counting its records |
| 291 | STATE | accepted rest of an engine decision already taken on `main` (B-072) |
| 292 | STATE | the restart refuses and a fresh start recovers (B-095) |
| 293 | ENGINE | safe Rust must not reach undefined behaviour (B-088) |
| 294 | STATE | a run cannot guard files another program may change |
| 295 | STATE | as item 294 |
| 296 | STATE | as item 294 |
| 297 | FIX-HARDEN | refuse a named pipe in the four commands, as `run` does (B-103) |
| 298 | STATE | the search goes by path text; mounts can always defeat it (B-076) |
| 299 | FIX-HARDEN | remove leftovers of a killed export on a fresh start |
| 300 | ENGINE | return an error when a thread cannot be started (B-081); memory running out later stays a limit |
| 301 | STATE | the system ends the process like any other kill; the next run resumes |
| 302 | STATE | needs unsafe code the package forbids (B-080) |
| 303 | STATE | the definition of a save; a rerun writes the same answer |
| 304 | STATE | fails with a clear error at the first save; nothing is lost |
| 305 | STATE | forgery is not defended against |
| 306 | STATE | forgery is not defended against |
| 307 | FIX-HARDEN | refuse a line break in a label |
| 308 | FIX-HARDEN | sync the parent directory after creating a run directory |
| 309 | STATE | belongs with real power loss, item 379 |
| 310 | ENGINE | report a failed background flush |
| 311 | STATE | ruled: place in the stream decides the day, because no stamp can be checked |
| 312 | DUP | same as item 281 |
| 313 | STATE | no input can produce such a table |
| 314 | STATE | only the first step may be called with unchecked input |
| 315 | STATE | only a change from outside the pipeline causes it; debug builds check |
| 316 | DUP | same as item 294 |
| 317 | STATE | decided: `card-year run` always gives the counts (B-021) |
| 318 | STATE | decided: needs a forged file hash as well (B-037) |
| 319 | FIX-HARDEN | name the right settings (B-019) |
| 320 | STATE | disk space, stated in the README |
| 321 | STATE | comfort only; a killed generation starts again and is right |
| 322 | STATE | ruled for the counts; the table and reports hold the facts |
| 323 | PROOF-V3 | find the missing test or mark the line done |
| 324 | PROOF-V3 | find the missing test or mark the line done |
| 325 | PROOF-V3 | mark each line or name its gap; one is already done on the version 3 attack branch |
| 326 | PROOF-V3 | already marked done on the version 3 attack branch; merge it |
| 327 | PROOF-V3 | compare the required entries with the break register and mark it |
| 328 | PROOF-V3 | already marked done on the version 3 attack branch; merge it |
| 329 | STATE | judging a reason needs the whole decision; that is the oracle's work |
| 330 | STATE | the table does not hold it; the oracle sees it |
| 331 | STATE | a consistent pair of errors needs a second computation, the oracle |
| 332 | STATE | with unsettled records the sums are not yet meant to agree |
| 333 | STATE | needs the stream; the oracle sees it |
| 334 | STATE | a sum by definition; the oracle compares each approval |
| 335 | PROOF-HARDEN | recompute the due day and cut day from the closing day |
| 336 | PROOF-HARDEN | recount purchases; bound approvals by the limit where the stream is at hand |
| 337 | STATE | copied fields; the oracle compares them all |
| 338 | PROOF-HARDEN | a list of allowed codes and bits per version, checked on every record |
| 339 | STATE | on damaged input the oracle judges the marks |
| 340 | FIX-HARDEN | refuse a settled table without a run tag |
| 341 | PROOF-V4 | turn the eight wrong programs into planted defects and state which only the oracle sees |
| 342 | PROOF-HARDEN | suites hand the checker everything, and a skipped check fails the case |
| 343 | PROOF-HARDEN | check the full year at every save point, at the longest scale |
| 344 | PROOF-HARDEN | every suite prints what it skipped, also for a single case |
| 345 | STATE | independence is a matter of reading; a reviewer reads both |
| 346 | STATE | `compare` judges the files |
| 347 | STATE | cannot be observed by any program; the specialist's review is the answer |
| 348 | PROOF-HARDEN | the second program also writes the statement text, once version 18 has fixed it |
| 349 | MACHINE | a sweep over many seeds |
| 350 | PROOF-HARDEN | a seeded fuzzer over record bytes, judged by the oracle |
| 351 | PROOF-HARDEN | short streams in other years and one longer than twelve months |
| 352 | MACHINE | growth until memory or time runs out |
| 353 | PROOF-HARDEN | start from a table near the limits, in the pipeline and the oracle |
| 354 | PROOF-HARDEN | reorder unrelated accounts, scale all amounts, compare |
| 355 | PROOF-V3 | a worked stream with due day and cycle close on one day |
| 356 | PROOF-V3 | stated values for one step that closes two cycles with payments arriving |
| 357 | STATE | the damaged and hand-written streams have them by design |
| 358 | PROOF-V4 | a stream whose day-closing step stands away from midnight |
| 359 | PROOF-V4 | more holds ending in one step than any fixed memory would hold |
| 360 | PROOF-V3 | compare the printed year total with the oracle in every fee case |
| 361 | PROOF-HARDEN | a small stream with a save point after every step |
| 362 | MACHINE | the full year in every layout |
| 363 | PROOF-HARDEN | compare the files of a real full-year run at every save point |
| 364 | PROOF-HARDEN | the second program computes the hash of a saved table itself |
| 365 | PROOF-HARDEN | committed reference outputs for the final version |
| 366 | PROOF-HARDEN | pin the command texts of the final version |
| 367 | PROOF-V3 | add overpayment, credit decline and burst accounts to the late fee set |
| 368 | STATE | the small sets are compared at every save point instead |
| 369 | STATE | would need a third model of the rules |
| 370 | STATE | the oracle and the run's own counts see the consequence |
| 371 | STATE | such values leave no trace in the stream; the file's hash guards them |
| 372 | STATE | the result is another valid stream, on which both programs must agree |
| 373 | PROOF-HARDEN | run the stream checker on every generated set |
| 374 | PROOF-HARDEN | add the missing mutations, for all versions at once |
| 375 | STATE | only the comparison is promised for them |
| 376 | PROOF-HARDEN | measured with item 266 |
| 377 | STATE | `card-year run` always checks; a caller of the library is on its own |
| 378 | STATE | by the format, the checksum of a dead letter is not recomputed |
| 379 | MACHINE | real power cuts, or a virtual disk that records writes; needs administrator rights |
| 380 | DUP | same as item 379 |
| 381 | PROOF-HARDEN | errors on real files, also at start, on the log, images and export |
| 382 | PROOF-HARDEN | two errors in one run, and one during recovery |
| 383 | PROOF-HARDEN | two power cuts, the second during recovery |
| 384 | STATE | the storage error suite has the case |
| 385 | STATE | the model has a test of its own |
| 386 | PROOF-HARDEN | require that records were held back |
| 387 | PROOF-HARDEN | a flip that only the top hash can find |
| 388 | PROOF-HARDEN | judge the calls made after a failed one |
| 389 | DUP | same as item 278, which would bring its own attack |
| 390 | MACHINE | the exhaustive kills at the longest scale |
| 391 | MACHINE | measure whether they fit |
| 392 | PROOF-HARDEN | exhaustive kills in a second and third layout |
| 393 | STATE | their moment depends on the machine; the seeded kills can be replayed |
| 394 | PROOF-HARDEN | kill the parent and repeat the command |
| 395 | PROOF-HARDEN | a suite over damaged run directories |
| 396 | STATE | needs file systems the project does not claim |
| 397 | PROOF-HARDEN | three processes, and two with different streams |
| 398 | PROOF-HARDEN | every storage and kill suite over the final version, which holds all fields |
| 399 | PROOF-HARDEN | floors of kills per class for the final version; aim one inside a save that holds a payment |
| 400 | PROOF-V3 | kill suites and the merge gate now; storage suites at the final version (item 398) |
| 401 | PROOF-V4 | as item 400 |
| 402 | STATE | there is one design, one pipeline |
| 403 | MACHINE | another processor, file system and allocator |
| 404 | FIX-HARDEN | `attack all` names what it leaves out, or runs it |
| 405 | MACHINE | long runs on the main computer |
| 406 | MACHINE | repeat the recorded runs on the final revision |
| 408 | PROOF-HARDEN | a planted defect for each of the two kinds |
| 409 | PROOF-HARDEN | a test for each of the four guards |
| 410 | PROOF-V3 | fixed on the version 3 attack branch (B-101); merge it |
| 411 | FIX-HARDEN | a crash becomes a failed case with a report (B-061) |
| 412 | FIX-HARDEN | check the prediction at the rename (B-033) |
| 413 | FIX-HARDEN | do not fail when the machine is slow (B-090) |
| 414 | STATE | the test that counts allocations covers it (B-018) |
| 415 | STATE | a fault of the test machine's clock (B-017, B-062) |
| 416 | STATE | not reproduced; the register keeps them |
| 417 | PROOF-HARDEN | read the layout from the run itself |
| 418 | PROOF-HARDEN | judge the preparing run |
| 419 | PROOF-HARDEN | resumed runs, other layouts and the missing branches, at the final version |
| 420 | PROOF-V4 | streams of versions 3 and 4 in the allocation test |
| 421 | PROOF-V5 | measure the step with and without limits |
| 422 | PROOF-HARDEN | measure the final version, also on the skewed set |
| 423 | STATE | there is no live listener, so nobody waits |
| 424 | MACHINE | three runs or more of the final revision |
| 425 | STATE | the final figures come from a machine without a host system |
| 426 | STATE | budgets, as the page says |
| 427 | STATE | decided; the run prints that the test was unavailable |
| 428 | STATE | a person sees it; no result is wrong |
| 429 | FIX-HARDEN | clean up after a killed run |
| 430 | FIX-HARDEN | read the time limit before writing (B-100) |
| 431 | FIX-HARDEN | keep the older evidence; sync the directory of the results file |
| 432 | DUP | same as plan line 16, the successor manifest |
| 433 | PROOF-HARDEN | one test drives every operator over every kind of record and allows only the listed bytes; matters more once version 12 widens them |
| 434 | STATE | the oracle and the checker judge both |
| 435 | STATE | a cost, not a result |
| 436 | STATE | the network's timer and limits are not in its public manual |
| 437 | STATE | to fetch by hand if ever; no value rests on them |
| 438 | FIX-DOC | the manual has since been read as text; correct the grades on every page |
| 439 | STATE | to be fetched by hand; falls due with the converter |
| 440 | STATE | to be fetched by hand; no value rests on them |
| 441 | STATE | house rules, named so |
| 442 | FIX-DOC | record the hash and edition of each source that was read as text |
| 443 | STATE | no source found but one issuer group's help pages |
| 444 | STATE | a setting of the generator |
| 445 | V13 | the draft accepts a refund with or without a request, so neither reading is built in |
| 446 | STATE | for the specialist to check with the converter |
| 447 | NEVER | conformance to a message standard |
| 448 | FIX-DOC | add the two sections with the version 8 text |
| 449 | DUP | same as item 438 |
| 450 | FIX-HARDEN | print date, generator version and build overrides; recognise the host |
| 451 | STATE | history; later entries have commands of their own |
| 452 | STATE | two independent programs agree, which is stronger than hand work here |
| 453 | STATE | ruled: each rule finds its own work |
