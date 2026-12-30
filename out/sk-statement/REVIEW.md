# Review of the decision draft "A Complete Statement, and Giving Back a Late Fee"

Draft: `docs/intent/gym/card-year/decisions/statement-completeness.md`, branch `cc/sk-statement` at `4b8c8551`. Reviewed 30 December 2026. Documents and hand checks only; no Rust was run.

## Verdict: ACCEPT-WITH-CHANGES

A rules text may be written from this draft once the nine findings of section 1 are closed. The structure is sound: a page made from the table, one issuer record, one slot per missed statement, stream position left alone. The arithmetic shown is right almost everywhere.

The money rules around a **correction** are not finished. A correction is the case where the issuer was at fault. As written, a cardholder can still be left with a second late fee, a raised repeat fee or interest that was never owed, and the issuer can be made to give back the same interest twice. The payments part (choice C) now belongs to another area.

## 1. Must be closed before a text is written

### 1. A correction that comes after the next due day leaves a second fee that rests on the wrong one (choices I, J; question 14)

*Case, at a rate of 0.* Statement 1 is cut on 2 February: balance 400,000, minimum 4,000, due 24 February. The issuer receives 4,000 on the 23rd; it enters the stream on the 26th.

| Step | Figures |
|---|---|
| End of 24 February | the test fails, fee 3,000 |
| Statement 2, closed 1 March | 400,000 + 3,000 − 4,000 = 399,000; minimum 3,990 + 3,000 = **6,990**, due 24 March |
| 20 March | the cardholder pays 3,990, the minimum less the wrong fee |
| a. Correction on 10 March | required 396,000 / 100 = 3,960; 3,990 is enough; no mark, no fee. The draft works |
| b. Correction on 26 March | the test of 24 March saw 3,990 < 6,990: **past due, and a second fee of 4,100** (a repeat). The correction returns 3,000. The 4,100 and the mark stay |

- In (b) the cardholder never paid late and never paid less than was rightly due, and is out 4,100.
- The correction is on time under 1026.10(c): "during the next billing cycle". The draft's own generator sends corrections "in the billing cycle after the next cut", so about a quarter of the days of that cycle lie behind the due day.
- The draft mentions only the raised repeat amount ("the difference of 1,100 stays with the cardholder"). It does not mention the second fee.
- **What the sources say.** The draft says "nothing read here speaks to it". That is too strong. Comment 52(b)(2)(ii)-1.i.A lets an issuer charge a new late fee when a minimum that *includes the earlier late fee* is not met, so a second fee on a **rightly charged** first one is allowed, and "one fee for one event" does not forbid it. Comment 1.i.B is the case where the next minimum leaves the earlier fee out. Both assume a valid first fee. For a wrong one, 1026.10(c) orders "the charges imposed" by the failure to credit in time to be credited back. The second fee and the raised amount are such charges on any plain reading.
- The raised repeat amount is also more than a kindness forgone. (b)(1)(ii)(B) needs an earlier *violation of the same type that occurred*. In R2 none occurred, so 4,100 is above the amount of the text the draft follows.
- The disputes text already does the opposite: "A fee that falls away takes with it what it caused on every later statement" (`disputes-design.md` §6 on `origin/claude/sk-disputes`). The two areas would treat the same wrong differently.

*Smallest change.* Widen the definition of a correction: a fee that should not have been charged because a payment was credited late, **or because an earlier corrected fee stood in the minimum or made this one a repeat**. The issuer sends one for each such fee, and the generator must send it. Because the raised amount is only a part of a fee, H1's sentence "a correction is always whole, because it was wrong as a whole" is false here: allow a correction to give back the part above the first amount, or state this as a departure from 1026.10(c) and make it a question. The better but larger change is to use the disputes area's judgement of later fees for corrections too.

### 2. The next late fee has two possible caps (choice I)

After a fee is given back, less is required than the statement prints. The draft does not say which of the two caps the next fee. Case W1: printed 4,000, required 2,500, fee waived, nothing paid. The repeat fee is 4,100, capped at **4,000 or 2,500**. Comment 52(b)(2)(i)-1 caps it at "the required minimum periodic payment due", and refunds and disputes both cap at the reduced amount.

*Smallest change.* One sentence: the fee is at most the amount choice I requires.

### 3. Interest without a fee has two answers (choices E, G, K)

- Row M4 of choice K treats "only interest corrected, the minimum was met" as an ordinary case.
- Choice G says that where no fee ever comes, the record "waits to the end of the run". The invariants repeat it.

*Case.* Balance 100,000 at 24%. The cardholder pays 2,500 on the due day or before, so the minimum is met. The other 97,500 reach the issuer on 23 February and enter the stream on the 26th. Grace is lost: 97,500 × 23 days + 97,500 for the 25th = 2,340,000 cent-days = **1,538**. No fee was charged, so the correction waits for ever and 1,538 is never returned. 1026.10(c) says "finance **or** other charges".

The same rule fails at the year's end. A correction with interest waits for "the next statement". For a fee charged after the account's last close there is none, so even the fee is not returned.

*Smallest change.* Once the due test of the named statement is past, a correction no longer waits for a fee. The fee, if any, is credited when the record can be applied. Only the interest waits for a cut, and at the end of the range the unreturned interest is stated.

### 4. The bound on returned interest can be used twice (choice E, invariants)

The bound is "the interest on the statements after the missed one". It is judged for each place alone, and the ranges overlap.

*Case.* Interest billed on statements 2, 3 and 4 is 2,442, 794 and 500. A correction for statement 1 may take 3,736. A correction for statement 2 may take 794 + 500 = 1,294. Together **5,030 is returned of 3,736 charged**, and every invariant in the draft holds. Interest given back by a dispute is not taken off either.

The bound is also loose. One correction for January, sent in December, can return the whole year's interest of an account, rightly charged or not.

*Smallest change.* The bound is the interest on those statements **less all interest already given back** by other places and by disputes, taken in ascending order of places. Add the account-wide invariant. Say plainly that inside the bound the amount is the issuer's word and nothing checks it.

### 5. Returned interest stays in the minimum, and the formula for I3 gives two answers (choice I)

- The draft says "Interest given back lowers what is left, and not the minimum", without a reason. But a statement's minimum contains its interest in full. In L6, corrected on 5 March: balance 54,942, fee 2,500, interest 2,442, minimum 5,491. I3 leaves **2,966**. Without fee and interest it is **2,500**. Someone who pays 2,500 is past due and charged a fee over 466 cents of interest that had already been returned. That is the mistake of W1 again.
- The closed formula "is exact without knowing the interest". It is not exact when the balance itself capped the minimum. Balance 5,950, fee 3,000, interest 2,950: the formula gives **2,920**; the draft's own words ("the formula with the fee and its 1% taken out, and no more than is left") give **2,950**. This happens whenever someone pays the whole old balance late and buys nothing. Two programs written from this text would differ.

*Smallest change.* Drop the closed formula. Apply the ordinary minimum formula to the balance, fee and interest less what was given back of each. The interest is known: it follows from the sum on STATEMENT `56..64` and the account's rate.

### 6. A waiver blocks a later correction (choice G)

"Its place already has a record: no effect, whatever it says; the first stands." If the issuer waives the fee on 27 February and finds on 5 March that it had been slow, the correction does nothing. The cardholder loses the interest (2,442 in L6) and the waived fee still makes the next one a repeat. The draft lists "first a waiver and the second a correction" as an attack but nowhere as something given up.

*Smallest change.* A correction replaces a waiver in the same place: no second fee credit, the interest is added, the reason becomes "correction". A second record of the same reason still has no effect.

### 7. The repayment estimate does not use the account's own minimum formula, and a tie is not defined (choice D)

- **The formula.** The account's minimum takes 1% of the statement's *new balance, with the interest in it* (interest text §6.5, rule D2). The draft's month takes 1% of the balance *without* that month's interest. Appendix M1(b)(1) says issuers "must use the minimum payment formula(s) that apply". Followed the way the account bills:

  | Balance, rate | Draft | As the account bills |
  |---|---|---|
  | $5,000.00, 24% | 234 months, "20 years", $13,888.81 | **231 months, "19 years", $13,724.88** |
  | $10,000.00, 24% | 303 months, $28,889.43 | 298 months, $28,529.51 |
  | $1,000.00, 24% | 74 months, $1,887.15 | 74 months, $1,880.28 |

  M1's tolerance is 2 months, or the same printed year. The draft's headline example is outside both. Over 2,400 balances up to $20,000 at six rates, the printed time differed in 779 and the largest difference was 11 months. The sample program in M2 does take its percentage before interest, but its formula is a plain percentage without interest in it.
- **The tie.** "Rounded to the nearest cent" does not say what happens at exactly half a cent. At 24% every balance that ends in 25 or 75 cents gives one: 1,975 × 2% = 39.5. The table uses 40, so half up. With half to even, 810 of 983 balances tried print another total cost: $5,000.00 costs $13,888.77 and not $13,888.81. This is the one place where two correct-looking programs will differ.

*Smallest change.* State the month as the account bills it, state "half a cent up", and rework the table. Say also that nothing is estimated for a balance of 0 or less.

### 8. The past-due mark does have an effect (choice K; question 17)

- "No decision, no rate and no report to anyone hangs on it" does not hold against the chargebacks draft (`cc/sk-chargebacks`). There an account is in good standing when it "is not past due", and this decides whether a late clearing can be charged back.
- **The comment, in its words** (5(b)(2)(ii)-2): "Treating a payment as late for any purpose includes increasing the annual percentage rate as a penalty, reporting the consumer as delinquent to a credit reporting agency, assessing a late fee or any other fee, initiating collection activities, or terminating benefits". A silent mark is not on that list. A decision taken from it may be.
- **Its reach is narrower than the draft says.** The comment applies "only during the 21-day … period" after delivery. Every due day of the card year is 22 to 25 days after the cut. A payment received on the due day itself is in time by the account's terms and by 1026.10(a), but not under this clause.
- **What lifting costs.** Rewriting a cut statement (K3) breaks V18, V20 and V24. That is not needed.

*Smallest change.* Keep K1 as storage, and add a rule: **a statement whose place holds a correction counts as met for every rule that asks**, now and later. It costs no byte and changes no cut statement. What remains is a word on a page that was delivered before the correction. Chargebacks must read this rule. Put to the specialist, before the rules text is final, as a stated departure.

### 9. The draft describes a card year that earlier areas will have changed (§2, §3, choice C)

*Payments.* "Payments completed" lands first and owns the payment slots. So these leave the draft: C2, question 3, the parameter `P`, the PAYMENT slot, its invariants and attacks, and **the claim that LEDGER `32..40` falls free**. That claim is not this area's to make. This area then needs one slot kind, one record kind and no run parameter. Two conflicts to settle there: a payment beyond the last place is a dead letter here but refused at the start in the triage; and the fallback "the page can show payments as one sum" ends.

*Returned payments* also break an assumption of choice G: "A statement has at most one due test, so at most one late fee … charged in the cycle after it". A payment returned later repeats the test, and the fee may stand on a later statement. The lookups of I3, of the bound and of the next minimum all use "the next statement". The page also has to list the return as a debit (comment 8(b)-1.iv, "returned checks"). And the draft must say what holds when a payment is corrected as late-credited and *then* returned.

*The second rate* lands first too, and its draft brings deferred-interest offers. So §3 is wrong in saying "(14) never due: there is none", "(4) one rate" and "(6)(ii) there is one type". (14) then asks for the offer's last day on the front of a page. *Account changes*, if kept, make (7) due.

*Smallest change.* Redo the table of §3 against the landing order, with one row for each condition, and name the payments area as the owner of the list's source.

## 2. Other findings

10. **The sample page is not a page of version 8.** It leaves out what other rules already require of this very statement: the line that payment by the due day does not avoid interest ((b)(8); interest text §7), the past-due mark, and the statement that the estimates rest on the balance shown ((b)(12)(i)(D)). It writes "Balance subject to interest" and "Interest on purchases" where (b)(5) and (b)(6)(ii) prescribe *Balance Subject to Interest Rate* and *Interest Charge*. The heading of (b)(12) must be bold, which plain text cannot do: name it.
11. **The fee is dated on the due day.** The page prints `2028-02-24 late fee`. The rules place it on the day after (§6.6), interest runs from the 25th, and the regulation's examples date it so. Printed as the 24th, it looks like a fee charged on a day when payment was still in time. State the fee's day as the due day plus one.
12. **One missing telephone number is avoidable.** (b)(5) asks for an *explanation* of how the balance was determined; the name with a toll-free number is the alternative. Print two sentences of explanation and the number is not owed. Three facts would then have to be invented, not four.
13. **Requirement lines that must be bounded.** `PROOF-010` (one line for each cut statement), `579`, `580`, `1052`, `1053`, `1170`, `1196`, `1242` and version 7's `1324` say "or higher" without an upper version. Under A2 they contradict the page.
14. **Choice L rests its date on a comment that the vacated rule added.** Comment 52(b)(1)(ii)-2.i.J ("through May 13, 2024") is not in the issue of 2024-05-01. `rules-design.md` §13 already says so and is more careful than the draft. The draft also never says that these are safe harbours and that (b)(1)(i) allows a cost-based fee. Refer to §13 and do not restate it.
15. **The generator cannot reach choice I.** Cardholders pay what the statement prints (`world-design.md` §4.6), so nobody pays the reduced minimum, and the floor "a due test on which I3 differs from I2" cannot be met. A payer that knows of the credit is needed.
16. **Interest on a waived fee** stays charged (59 cents on 3,000 in 30 days). It goes against the cardholder and stands in one sentence of §5. It needs a question.
17. **Trust.** "The word of the party that loses by it" is right for an honest stream. Records carry a checksum and no signature, so a hostile stream can waive every fee in advance. The loss is bounded by the fees, and after finding 4 by the interest. Say so.
18. **A page printed from a later image.** The draft names one exception, purchases in parts. If account changes land, the rate is another.
19. **Earlier text that falls.** The draft does not name what it replaces: `rules-design.md` §6.5 ("No payment that is credited is therefore credited late"), §6.6 ("There is no waiver and no reversal"), HR-34, and items 5 and 7 of `regulation-z-gaps.md`.
20. **Choice M is dearer than its worth.** Page text derives from a table that is already compared byte for byte. A second renderer checks renderers. Have the oracle give the *figures* (items, totals, estimates), compare those, and hold the wording to worked examples.

## 3. D-006 and D-017: is the reason answered?

The recorded reason against a reversal had two parts.

| Reason | Answered? |
|---|---|
| It needs the due day on the account record | **Yes.** The correction names the statement, which holds its due day |
| Money would depend on a time stamp nothing can check | **Yes for the stamp**, which still moves nothing; L2 to L5 show it. **Only moved for the rest:** money now depends on an issuer's record that nothing can check either. For the fee this is acceptable: the amount is fixed by the table, given once, and lost by whoever sends it. For the interest the amount itself is somebody's word, and today's bound does not hold it (finding 4) |

D-017 (never waived) had no source and no stated reason; overturning it is free. D-020, a coordinator's reading (the fee stands when an overtaken payment arrives late), is touched as well and is not named. The register should record that D-006 was Julian's own acceptance and is being reversed.

## 4. Cases worked by hand

Rate 24% where interest is named; `cent-days × 2,400 / 3,650,000`, truncated.

| # | Case | Result under the draft | Right? |
|---|---|---|---|
| 1 | Finding 1a, corrected before the due day | no mark, no second fee | yes |
| 2 | Finding 1b, corrected two days after it | mark, 4,100 kept | **no: cardholder loses 4,100** |
| 3 | R2 with the correction in April | March's fee stays 4,100 | **no: 1,100 too much** |
| 4 | W1, then nothing is paid | cap 4,000 or 2,500 | **no answer** |
| 5 | Finding 3, minimum met, the rest late | waits for ever, or is credited | **two answers; 1,538** |
| 6 | Finding 4, two corrections | 5,030 returned of 3,736 | **no: issuer loses 1,294** |
| 7 | L6 corrected on 5 March, 2,500 paid | 2,500 < 2,966: past due | **no** |
| 8 | Waiver, then correction | the second is ignored | **no: 2,442** |
| 9 | Fee for the last tested statement of the year, correction with interest | waits; the fee is not returned | **no** |
| 10 | The same without interest | credited, on no statement of the run | yes; say it |
| 11 | Waiver before its fee, kill between | waits in the table; the due test finds it by the statement's place, with no memory needed | yes |
| 12 | Waiver of a fee never charged | waits, no money | yes |
| 13 | Waiver after the fee was paid, nothing owed | balance −2,500; the credit-balance area pays it out | yes |
| 14 | Fee partly returned by a dispute, then waived | only the rest | yes |
| 15 | Record for statement `C`, or another account | dead letter | yes |
| 16 | L6 corrected on 5 March, 50,000 paid by 24 March | nothing left of the statement, grace kept | yes |

**The draft's own cases.** Redone and right: L6 (2,300,000 + 1,000,000 + 152,500 + 262,500 = 3,715,000; 2,442; the 794; 3,205, 763 and 733), W1 to W5, V1 to V5, R1 to R4, Q1 to Q4, the four orders of choice G, the amounts of choice L, and the page's sum of 549.42.

**Two estimates by the draft's method.** $200.00: nine rows, 22,015, as printed. $5,000.00: months 1 and 2 leave 495,000 and 490,050, month 180 starts at 82,772, month 234 pays 2,013; total 1,388,881. All five table rows and the page's 30 months and $730.96 come out with half a cent rounded up. The method is what finding 7 objects to.

**Can pipeline and oracle differ?** Yes, in three places: the tie, whether 1% is taken before or after the interest, and whether the first payment is the printed minimum (with the fee in it) or the formula (on the page: 28 months against 30). With these three stated it is exact integer arithmetic, and any search for the 36-month payment finds the same cent.

## 5. The mark, the page and the code

- **What prints today.** `report_cmd.rs` prints one line for each cut statement from the image and the manifest. Payments and minimum are printed only when the version is exactly 2. In this worktree and on `cc/v5`, versions 3 to 5 therefore print the short line of version 1; their longer line is still an open requirement.
- **Golden texts are safe.** Committed `statements.txt` files exist for `golden` (version 1) and `payments` (version 2) only, and A2 branches on the version. "What later versions print must not move" rests on requirement lines, not on recorded texts.
- **No engine change.** Checked in the code: the engine accepts up to 2^32 slots and reads no meaning into `category_code` or slot kinds. The new slots are written at intake in bytes `0..32`, inside the issuer's mask, and settlement may write any slot. The claim holds.
- **No change into it in mid-year.** Right: a slot kind changes `slot_count`.

## 6. The late-fee amounts

**Read as text in the eCFR issue of 2026-12-22:** a late fee may be up to $8; $32, and $43 for a repeat, hold for other violations and for late fees of smaller issuers. The section's history note ends at 89 FR 19202, 15 March 2024. The eCFR's version list shows no change to 1026.52 after 14 May 2024 and flags no pending one. Supplement I does carry a pending amendment at 91 FR 80840, inside the third notice.

**What can be claimed.**
- $30 and $41 are what the section printed until 13 May 2024.
- The section has not been amended since, so what it prints is still the text of the rule that was vacated.
- None of the three yearly notices has changed the printed amounts of 1026.52.

**What cannot:** that $30 and $41 are in force today, or that the notices are silent on it. Their text may still say something. The draft's claim ("the amounts of the last text that was in force without dispute") is fair. Question 19 can go ahead; only a sentence about today's amounts waits on 89 FR 95080, 90 FR 57890 and 91 FR 80837, which have to be fetched by hand. I did not try them.

**The ceiling asked for by the triage** is missing from the draft. As a "legal ceiling" it is not sound: (b)(1)(ii) is a safe harbour, (b)(1)(i) allows more on a cost study, the amount in force is not established, and whoever sets the fee also sets the ceiling. As a guard it is harmless and cheap. It then needs **two** settings, first and repeat, by default 3,000 and 4,100, called "the safe harbour this run assumes". I would leave it out with a stated omission, because it tests nothing new.

## 7. What stays out for good

| Item | Required on the statement? | Honest as "never"? |
|---|---|---|
| Sellers' names and places | Yes: (b)(2), 1026.8(a)(1)(ii). 1026.8(c)(1) does not help, since nobody here can obtain them | Yes for generated streams. **Stated departure.** Choice B4 keeps a way open, so write "in generated streams" |
| Address for billing errors | Yes: (b)(9), here or on a billing-rights statement; a mailing address (comment 7(b)(9)-2) | Yes. **Departure** |
| Telephone number for billing errors | No, optional (same comment) | Take it off the list |
| Statement of billing rights | Not a statement content; required by 1026.9(a) each year or with each statement | Yes, as a separate **departure** from 1026.9(a) |
| Counselling number and organizations | Yes: (b)(12)(i)(E), (iv) | Yes. **Departure** |
| Number behind the balance method | Only if the method is named and not explained | Not needed (finding 12) |
| Front page, type, likeness to the samples | Yes: (b)(13), and "substantially similar" in (b)(6) and (12)(iii) | Yes, but it is a **departure**, not a detail. Order and closeness can be met |
| Change in terms, penalty rate, deferred interest | Only when they exist | **No.** Deferred interest is planned in the second rate, and account changes may bring the first |
| A cardholder who asks for a waiver; its ground | No | Yes |
| Late crediting the issuer does not admit | 1026.10(c) binds the issuer either way | Yes. **Departure**, already said |

## 8. Sources

| Claim of the draft | Grade |
|---|---|
| 1026.7(b), as a list of contents | says it. Neither shown nor named: the wording of (12)(i)(D), the prescribed terms (finding 10), the bold heading. Otherwise complete for versions up to 12 |
| 1026.7(b)(3): the date only if delay costs something | says it |
| 1026.8(a), (c) | says it. Silent in the draft: (c)(2), a number that also stands on the receipt; it replaces a "brief identification", not a seller's name |
| 1026.10(c), "during the next billing cycle", "finance or other charges" | says it |
| Comment 10(a)-2.iv | says it |
| 1026.5(b)(2)(ii)(A)(2) and comment -2 | says it, for 21 days only (finding 8) |
| Comment 52(b)(1)(ii)-1.i, a waived fee counts as imposed | says it |
| "Nothing read here speaks to" question 14 | **otherwise**: comment 52(b)(2)(ii)-1.i speaks to it in part |
| Comment 52(b)(1)(ii)-2.i.J | says it, but the vacated rule added it |
| Comment 7(b)(6)-5, total of the year | says it |
| M1: equal months, no purchases, no grace | says it. "M1 leaves enough freedom" is **not** true of the minimum formula |
| M1(b)(2), a rate for each part | says it |
| Comment 7(b)(12)(i)(F)-1, 2 years 6 months to 3 years | says it |
| Samples G-18(A) to (D) | pictures; not read by me either |
| Mastercard rule 3.13.1 | says it |
| Issuers waive fees; how often | no source; honestly said |

Not mentioned and worth a line: 1026.5(e), under which a disclosure that a later event makes inaccurate is no violation. It bears on question 17, but whether the finding of an old mistake is such an event is for the specialist.

## 9. The questions

All are yes or no. Question 3 bundles two (a place for each payment; none credited beyond the last).

| # | My view | A specialist would most likely say |
|---|---|---|
| 1 | agree; reversing is cheap, with finding 13 | — |
| 2 | agree, as a departure | a statement without a seller's name is useless to a cardholder |
| 3 | moves to the payments area | an issuer has no last place |
| 4 | agree after finding 7 | use the account's own formula |
| 5, 6 | agree, as departures | — |
| 7 | agree for the figures, not the wording | — |
| 8, 9 | agree | a real issuer keeps the date of receipt and finds late crediting itself |
| 10 | agree after findings 3 to 5 | recompute, do not state an amount |
| 11 | agree | — |
| 12 | agree for waivers; not for corrections (finding 1) | issuers do return parts |
| 13 | agree | a waiver before its fee does not happen; it is a test of order |
| 14 | agree, and add interest and the cap | systems often leave the printed minimum; ask |
| 15 | agree, allowed by the comment | many issuers would not count it |
| 16 | agree, but as an obligation and not as kindness | — |
| 17 | agree only with the rule of finding 8. **To the specialist first** | no trace of lateness should remain |
| 18 | agree | — |
| 19 | agree | they will know today's amounts |

"Cheap in bytes" for 14 to 16 is true. "Expensive" for 17 is true for lifting the mark and not for finding 8's rule, which is cheap.

**Missing questions:** does a correction reach the later fees that the wrong one caused; is the next fee capped by the reduced minimum; does returned interest leave the minimum; may a correction return interest where no fee was charged; does a correction replace a waiver; does interest on a waived fee stay; is there a ceiling on the fee amounts.

## 10. Worth and form

- **New for the proof:** a credit that waits across a restart and a due day, and one that changes what an earlier statement requires and whether a later fee is a repeat. Repeats, order and per-record slots are already shown by reversal, refunds and disputes.
- **Not new:** the page and the estimates. No kill, restart or hostile stream can expose anything in them, because they are a function of a finished table. They stand because the regulation asks for them and the owner wants completeness. If time is short they go last, as the draft says.
- **Form.** Reads cold, claims no number or byte apart from finding 9, and says what it leaves out, except findings 1, 3 and 6.

## 11. Not verified

- The three Federal Register notices were not opened, nor the court orders about the 2024 rule.
- Samples G-18(A) to (D) are pictures and were not read.
- No source was sought for how issuers treat the printed minimum after a fee is returned.
- The drafts for payments completed and for account changes had nothing committed. What I say of them comes from the triage and from the task.
- Interest, disputes, chargebacks and the second rate were read in the passages that meet this area, not in full. Interest is still being written.
- My figures "as the account bills" come from one short script of mine and three rows by hand. Nobody has checked them.
- The engine claim was checked by reading the limits and record checks, not by building anything.
