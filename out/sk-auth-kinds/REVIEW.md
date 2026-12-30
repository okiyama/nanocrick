# Review of the decision draft "kinds of authorization"

Draft: `docs/intent/gym/card-year/decisions/authorization-kinds.md`, branch `cc/sk-auth-kinds`, `18b6780a`. Read cold first, then the author's report, then the sources and the neighbouring texts. Amounts are cents, times UTC. The year of all examples is 2028.

## Verdict: ACCEPT-WITH-CHANGES

The core stands: a mark on the request, two terms, version 4's start of term, an extension that joins the first approval, and no change to the engine. The author's worked figures are right. Five findings must be closed before a rules text is written. The first is the serious one: a merchant that does exactly what the manual says can leave the cardholder with **28,000 cents less than nothing** to spend for a month, and the draft calls that merchant harmless.

## Findings that must be closed first

### 1. After an ended estimate, the hold for the new request survives the claim (choice D, cases E3 and E10, question 8)

**What is wrong.** Rule 2.9 asks a merchant whose estimate has ended to send the *full* amount. The same rule says that the identifiers of the first authorization "must also be included in the Transaction clearing record". The draft says so itself in §1 and under E8. But in E10 it assumes that the claim comes under the *new* request's number, and concludes that such a merchant "does no harm". If the claim carries the first number, as the draft says it has to, the result under D1 is:

| Step | Posted | Held | Free, limit 50,000 |
|---|---|---|---|
| Estimate of 30,000 ends | 0 | 0 | 50,000 |
| 2 Feb: extending request for the full 40,000, first approval ended, stands by itself | 0 | 40,000 | 10,000 |
| 3 Feb: claim of 38,000 on the **first** number, posted late and over | 38,000 | 40,000 | **−28,000** |
| 4 Mar 00:00: the second hold ends | 38,000 | 0 | 12,000 |

From 3 February to 4 March every purchase is declined, even one of 1 cent. The draft describes this damage only as the price of a merchant's mistake, and only for 10,000 (E3).

**A rule is broken, and the draft does not say so.** Rule 2.9, item 3: once the issuer has matched all authorizations to the claim it "must release any hold" for the original and any additional authorization above the claimed amount. Choice C mentions the matching and leaves out the duty to release. Question 8 rests on 2.8 alone.

**It also happens without any mistake by the merchant.** If the `AUTH_RECORD` leg of the first approval arrives one window after an extension by 10,000, the extension finds nothing and stands by itself. The claim of 38,000 on the first number then leaves 10,000 held for the rest of 30 days: 2,000 free instead of 12,000. An extension answered by stand-in and advised after the first term has ended gives the same.

**Smallest change.** Correct E10, work the case above, cite item 3 of 2.9 in choice D and question 8, and add an option that releases the second hold. One that needs no new byte: at a step that closes a day, an open request that stands by itself ends when the approval it names has the same merchant, has taken a final part, and has a `settled_s` not lower than the request's own. In my model this gives 12,000 free at the next midnight in E3, in the case above and in the late-leg case. E5 (extension *after* the final part) and E10 claimed under its own number stay as the draft has them. It is one possible shape, not a finished rule. If no such rule is wanted, the departure from 2.9 has to be stated in question 8 with the figure −28,000.

### 2. The four bytes for `added_amount` are wanted by three areas, and the draft misses an option that needs none (§4, "What it needs")

The draft calls APPROVAL `36..40` "the last free bytes that no area holds". The draft on entry limits and acquirers wants `36..38`, and the one on chargebacks wants all of `36..40` for `late_not_honoured`. Only one can have them.

The option not considered: **the join raises `request_amount` of the first approval.** Settlement may write any byte of any slot; operator masks do not bind it (`engine-design.md` §4.3, and `on_tick` receives the whole table). A repeated `AUTH_RECORD` leg writes nothing once bit 0 is set. The comparison behind `recon_breaks` reads only the requests of the window that is closing, and it runs before any join. "What the approval stands at", V8, V11 and VP2 to VP6 then keep their formulas. The price: the original amount is no longer in the slot. It is the raised amount less the amounts of the `SERVED` requests that name the approval, and checking it needs the ingress, as VP8 already does.

**Smallest change.** Put this beside `added_amount` as an option with its price, and recommend one in view of the collision. I would take the raised `request_amount`.

### 3. The announced refund does not fit where the draft puts it, and I advise leaving it out (choice I, questions 14 to 18)

- **Room.** The draft wants REFUND `20..28`, `60..64`, a bit of `legs` and three states. The draft on credit balances wants bit 1 of `legs`, byte 1, `20..28`, byte 51, `60..64` and state 2. After that area, `card.issuer` has only `2..4` and `28..32` left at intake: enough for the announced amount, not for amount and time.
- **A lost refund.** An announcement uses one of the account's `F` refund places. By the refunds draft, a refund whose number is beyond the last place is dead-lettered and **not credited**. Announcements that never clear therefore eat places that real money needs. The draft does not mention it, and its generator note counts extensions but not announcements.
- **Worth.** The announcement moves no money, gives no answer and is read by no rule. Its one planted defect, credit given too early, exists only because the feature does. An end by lapse of time is already shown by expiry.
- **Conformance.** It meets the smaller half of the manual. Rules 2.2 and 2.13.2 require the issuer to support and *respond to* the request. I2 gives only the display of a pending refund.

**Recommendation.** Leave it out as a stated omission. `refunds.md` states the departure already, and an unannounced refund is credited in full either way. Because the owner's plan names refund authorization for this version, this is his choice and should stand as one question: "Is the announcement of a refund left out, since no money and no answer depends on it?" If he wants it, it belongs in a separate version with the answer (I3), or at least with bytes that are free and with places counted for announcements.

### 4. Reusing `mcc` breaks a planned reader (§4, "On an extending request's own slot")

On the tree nothing reads `APPROVAL.mcc`: `card.issuer` and the oracle write it, settlement never reads it. But the draft on statement completeness prints each purchase as "merchant 417 category 5411" from the table. A purchase can be posted on an extending request's slot: in E8, in E10, and whenever a request that stands by itself is claimed. The page would then print the number of the first approval as a category, such as "category 3".

**Smallest change.** Name this need under "What the neighbours need": the page must look at the "extending" bit and take the category from the first approval, or print none. Bound the lines that prescribe the byte (AUTH-034, WIRE-106). The reuse itself is acceptable.

### 5. A hold can be renewed for ever, and the draft presents this as cheap to change (choice C, question 6)

One extension by 0 every 30 days keeps 30,000 held for the whole year. In my model 12 extensions leave 20,000 free on 31 December, with the approval still open. The merchant needs no claim, no credit check stops it (choice E-b), and the cardholder has nothing to dispute, because nothing was posted. An account has a request limit only where one was set.

*What the manual says stops it:* no number of extensions. The checks are duties of the merchant's side: consent of the cardholder to an estimated amount before the request (3.3.1), a reversal within 24 hours of a cancellation or of finalizing for less (2.11.1), and submission within three business days of the transaction date, which for lodging is the check-out (3.15, Appendix C). Otherwise the issuer can decline, and no rule read obliges it to approve.

*"A count can be taken from the table"* is true only at settlement, after the merchant has been told "approved". At intake the account's slot shows no approval. A cap would therefore take an answer back, against the draft's own K1.

**Smallest change.** Say in question 6 what the cardholder loses, correct the cost to "moderate", and add the option of a longest total life of a hold, judged at settlement: a join does not move the end beyond so many days from the first confirmation. That needs a place for the first confirmation, or `request_s` as an approximation. I would still accept "no cap" if it is stated this way.

## Other findings

6. **Question 3 says something false.** "The hold lasts longer than the manual allows only when the message itself was delayed." Its own case S5 shows a missing step doing the same, and S4 a late advice. The specialist reads §6 alone, so the sentence has to be right there.
7. **Better support for "day zero" was missed.** The draft offers only a United States debit example. Rule 2.13 says of refund corrections that the settlement date "is counted as day zero", for all card types. It is still not the sentence for approvals, but it is closer.
8. **The time zone is not mentioned.** The card year counts UTC days. The manual does not say in the rules read whose calendar the approval date follows. See the day count below.
9. **"At the latest" is missing.** Rule 2.8 has the issuer release the hold after the period "at the latest". A shorter hold is therefore no breach, a longer one is. This is what makes the two directions unequal.
10. **Whose fault the marks are.** An extension approved in time whose leg or advice comes after the first term leaves the claim marked `AFTER_END`, though the manual counts from the latest approval and calls it in time. The draft shows the lost hold for stand-in only. The chargebacks draft would treat such a claim as contestable. State it for both cases, and as a need of that area.
11. **R6 understates what the cardholder loses.** Beside the fee of 2,500 the account gets a past-due mark, and with interest it loses its grace period on 60,000. Question 17 should say so. It should also cite 12 CFR 1026.12(e)(1): the merchant has seven business days to send the credit, so the slow merchant of R6 may be within the law.
12. **Outcomes not given.** (a) An extension that would take the total above `MAX_AMOUNT`: the join does not happen, and choice D does not list the case. (b) A claim that names an extending request before that request's record arrives: the slot becomes `CLEARED`, the confirm rule never runs, and an approved extension silently does nothing. (c) A reversal of the whole raised total that overtakes the extension: the first approval ends, the 10,000 then stands by itself for 30 days (40,000 free instead of 50,000). (d) VP2 allows no flag on a `REVERSED` approval with nothing posted, but an `UNMATCHED` one can be reversed.
13. **Invariant list.** V30 is given a new form, but V18 (transitions) is not listed, and `PENDING` to `SERVED` and `OPEN` to `SERVED` are not settled.
14. **How an extension is presented.** Rule 2.9, table 4, requires the entry mode "credential on file" or an e-commerce entry. The front of the path has six modes and dead-letters 0. The draft should say that an extending request carries "card on file"; it then passes as "claimed" and needs no exception. It also counts against the ceilings and the count of the entry-limits draft, so an extension could be declined there.
15. **The zero-amount request has a published neighbour.** Rule 2.2 describes the account status inquiry, a request for 0 that must be approved when the account is open. It is not a preauthorization, but it is the nearest text for question 7, which the draft calls "no source".
16. **The year is never stated.** E3, E4 and S6 are right only in a leap year (E4 ends on 2 March because February 2028 has 29 days). Say 2028.
17. **Form.** "A model of a few lines, which is not part of the repository, gave the same figures" is a note about the work and belongs in the report. Otherwise the draft reads cold and claims nothing as taken.

## The hard places

### Day count

A step confirms; the hold ends at the first day-closing step at least the term later. Computed for a request at 00:00:01, 09:30 and 23:59:59 on 1 January; the three give the same result:

| Case | Term 7 ends | Term 30 ends |
|---|---|---|
| Confirmed in time, also by the step at 2 Jan 00:00 | 9 Jan 00:00 | 1 Feb 00:00 |
| Record leg one day late | 10 Jan 00:00 | 2 Feb 00:00 |
| No step between 1 Jan 00:00 and 2 Jan 01:00 | 10 Jan 00:00 | 2 Feb 00:00 |
| Manual, approval day as day zero | end of 8 Jan | end of 31 Jan |

**The draft's claim is right.** A request at exactly 00:00:00 stands behind that midnight's TICK in a well-formed stream, so it is no exception.

- **Earlier than the manual:** never for a request that is confirmed in time, counted in UTC days. It happens in two ways. An extension approved in time whose record or advice misses the end: approved 31 January 23:30, leg at 1 February 00:10, and the hold is gone 30 days early. And by time zone: a request at 17:00 UTC on 1 January ends at 9 January 00:00 UTC, six hours before 8 January ends in St. Louis, if that calendar counts.
- **Later than the manual:** by a day or more for each late leg, late advice or missing step around midnight. By time zone: a request at 01:00 UTC on 2 January, still 1 January in the United States, is held 18 hours longer.
- **Which is worse.** Too long is worse by the rule and for the cardholder: 2.8 sets a latest release, and the credit cannot be used. Too short breaks no rule. The issuer carries the risk that the freed credit is spent before a claim it must still accept, and the merchant gets a wrong late mark. Neither justifies moving version 4.

### The extension

| Case | Outcome under the draft | Judgement |
|---|---|---|
| Repeated leg | No effect | right |
| Before its first approval, same window | Joined, because all confirms come first | right |
| Before its first approval, a window earlier | Stands by itself | finding 1 |
| After the term | Stands by itself; for 0 nothing is held although "approved" was answered | finding 1; say the zero case in question 8 |
| After a final part | Stands by itself | agreed |
| After a reversal to zero | Same window: 10,000 held on the first. A window later: 10,000 held on its own | same credit; a claim gets different marks |
| Declined for credit | First term runs on | agreed; supported by the debit text only, as the draft says |
| Stand-in, advised late | Finding 10 | |
| Request limit used up | Refused; the hold ends with its first term | agreed, L4 decides |
| 32 parts | One budget for the whole extended purchase; all counts and sums keep their bounds | right, worth a sentence |
| Request numbers | Each extension uses one of at most 2,047, 1,024 in the set `year` | right; the generator counts them |
| Held for ever | Finding 5 | |

### "Confirm all before posting any"

**It changes nothing built, and it asks nothing of version 7's text.** Versions 4 to 7 describe the rules approval by approval (`approval-life-design.md` §5, LIFE-009). The code of version 5 confirms and posts each approval in turn and looks for expiries in a second pass (`settle_approvals`, then `end_holds`). Without a join no rule for one approval reads another, so the order cannot be seen. I ran 20,000 random streams with parts, reversals, late legs and missing steps under both orders in a Python model: no difference in open-to-buy, balance, holds, count of purchases, states or flags.

The order therefore belongs to this version's own text alone, with LIFE-009 and version 7's order line bounded to the versions before. The draft should move the sentence out of "What the neighbours need". In the card year's own code three things stop being true from this version on: the comment that the order of approvals does not matter; SETTLE-070, which says exactly which approvals a step visits; and the claim that only a leg makes an approval change. All of this lies in `gym/card-year/`.

### The manual's conflict on refunds

- Rule 2.13.1: dual-message refunds "must be online authorized" when the merchant is in the United States, effective 1 October 2025.
- Rule 3.3.1: online authorization for all transactions, except a closed list. Its refund entries are airlines, passenger railways, aggregated transit and named commercial cards.
- Table in 3.14.1: the refund of a chip purchase "may be completed without" online authorization; the same for a dual-message magnetic-stripe purchase. It has no row for card-not-present purchases, and for single-message ones it requires authorization.

The conflict is real for card-present purchases and does not exist for the others. My reading, which no sentence confirms: the dated rule and the closed list hold, and the table is older. The draft reports the conflict fairly but could say that two places stand against one.

*At a due day* (statement 60,000, minimum 2,500, due 24 January): cleared on 24 January, no fee; cleared on 26 January, fee min(3,000, 2,500) = 2,500, the mark and the lost grace; never cleared, the same with 60,000 owed. R5 to R8 are right. Not counting the promise is the right choice if the item is built at all.

### Room

| Place | Wanted here | Also wanted by |
|---|---|---|
| APPROVAL `legs` bits 6 and 7 | both | nobody found; stand-in completed notes them as wanted here |
| APPROVAL `36..40` | all four | entry limits `36..38`; chargebacks `36..40` |
| APPROVAL `2..4` on extending requests | the number | the statement page reads it |
| APPROVAL state 6, `flags` bit 3 | both | chargebacks plans around them |
| REFUND `20..28`, `60..64`, `legs`, states | all | credit balance: the same bytes, bit 1, state 2 |
| Payload `33..64` | three bytes | tokens hold the range and use `32` |
| Record kind | one, for the refund only | tokens, credit balance and others count from 12 or 13 |

This agrees with `INVENTORY.md` (snapshot of 13:15), which also notes that `legs` then has no free bit left, that entry limits want two more payload bytes in the same range, and that `src/proof/digest.rs` lists the states and flags it knows and has to be extended. **No engine change is needed:** the handler receives the whole table, `card.issuer` owns `0..32`, the engine does not check the amount of a data record, and `card.edge` can compute both request numbers from the record. Choice K is sound: up to the first marked record the two versions give the same table.

## Cases worked, beside those above

| # | Case (first request 30,000 on 1 Jan 09:30, limit 50,000) | Result | Right? |
|---|---|---|---|
| 1 | +10,000 on 20 Jan, 38,000 claimed on the first | 38,000 owed, 12,000 free, no mark | yes |
| 2 | Full 40,000 after the end, claimed on the first number | −28,000 free until 4 Mar | **no**, finding 1 |
| 3 | First record a window late, +10,000, 38,000 claimed | 2,000 free until 1 Feb | **no**, finding 1 |
| 4 | A *final* request "extended" by 10,000, 40,000 claimed on the first | 0 free, 10,000 held to the end of its own 30 days | the same defect |
| 5 | The same with an estimate and another merchant number | 0 free, 10,000 held | the same defect; it matters for question 10 |
| 6 | An extension that names a finished extension | stands by itself, 5,000 stays held after a claim of 45,000 | the same defect; the manual names the original, so it is a merchant's mistake |
| 7 | +25,000 declined, 55,000 claimed anyway | −5,000 free, `OVER_CLEARED` | yes |
| 8 | Extension at 1 Feb 00:30, with the step of 00:00 missing | joined; ends 3 Mar | yes, and stated in general terms |
| 9 | Extension by 0 every 30 days | held all year | finding 5 |
| 10 | Reversal of 40,000 overtakes +10,000 | 40,000 free, not 50,000, until 20 Feb | finding 12c |
| 11 | Claim on the extension's number before its record | first not raised; ends 1 Feb | finding 12b |
| 12 | Z3 | declined: 75,000 owed; approved: 55,000 | the draft is right |

**The draft's own cases.** S1 to S6, E1 to E10, Z1 to Z4, L1 to L4, M1 to M5 and R1 to R8 are arithmetically right. E10 is right only under the claim number it assumes. All nine rows of the version 7 table match my model and the examples of `cc/v7-text`; eleven of the 47 examples contain an expiry, as stated.

## Sources

| Statement in the draft | Source | Grade |
|---|---|---|
| Marks advised for estimate and final | 2.5.1, 2.7 | says it |
| 30, 7 and 5 calendar days; amount then counts as zero | 2.8 | says it; "at the latest" left out |
| Extension by 0 or more; full amount after the end | 2.9 | says it; **the duty to release on the claim (item 3) left out** |
| Counted from the latest approval; late claims accepted | 3.15.1 | says it |
| No greatest number of extensions | 2.5 to 2.13.2 | silent, as stated |
| Final amount equal to the authorized amount | 2.7 | says it |
| Claims of hotels, cruise lines, car hire not above the authorized amount | 3.3.1 | says it. Left out: the issuer must not hold more than authorized, which speaks for C4 |
| Tips up to 30% in the United States | 3.3.1, United States | says it. Left out: above 30% an incremental request is required, an ordinary use of extension; and the issuer may hold up to the tolerance |
| Undefined authorizations ended | 2.6 | says it |
| Declined extension, day-zero example | 2.9, additional United States rules | says it, for one kind of debit, as stated |
| Refund: final, five days, approve when open, no decline for funds, pending display, no early release | 2.8, 2.13.1, 2.13.2 | says it. Left out: 2.2 requires the issuer to support the request |
| Conflict on refund authorization | 2.13.1, 3.3.1, 3.14.1 | fair |
| Partial approval required for debit and prepaid | 2.12 | says it; no United States addition changes it |
| Fuel: up to 175 on a request of 1 dollar | 4.10.1 | says it, "advised". Left out: the advice with the final amount within 60 minutes |
| Hotel and fuel examples | comments 55(b)(3)-4.iii, 56(b)(2)-1.ii | say it |
| Credit within 3 business days | 12 CFR 1026.12(e)(2) | says it; (e)(1) left out |

The grades are honest. No value rests on a source that does not carry it, except the reasoning of question 8, which stops before item 3 of 2.9.

## The questions

Twenty-three is too many. **Eight are real choices:** 1, 4, 6, 7, 8, 10, 11 and the refund (14).

| # | View |
|---|---|
| 1 | Agree. A specialist will ask who checks the mark: a shop that marks everything as an estimate gains 23 days. That is in "given up" and should be in the question |
| 2 | Follows from 1 and from keeping earlier results. Fold into 1 |
| 3 | Agree. The start of term is ruled already; what is open is day zero and whose calendar. Reword (finding 6) |
| 4 | Agree |
| 5 | Follows from 4: 2.9 and 3.15.1 decide it |
| 6 | Real; reword (finding 5). Cost "cheap" is not true |
| 7 | Agree. Likely objection: many issuers would decline an account over its limit. Name 2.2 as the nearest text |
| 8 | Agree that the request is kept; **not** that its hold outlives the claim (finding 1) |
| 9 | Follows from 2.9. Fold into 4 |
| 10 | Agree with a check. Likely objection: number changes within a hotel group. Case 5 shows the cost of a false mismatch |
| 11 | Agree; L4 decides |
| 12 | Follows from stand-in, which knows no kinds. State it |
| 13 | Follows from the rule that a claim is never lost. State it |
| 14 | Real; I advise the opposite (finding 3) |
| 15 to 17 | Exist only if 14 is yes |
| 18 | Settled in the refunds area. Drop |
| 19 to 22 | One question: "Are these four things left out: partial approvals, the tip allowance, the fuel hold, the offline kind?" |
| 23 | Follows from earlier practice. State it |

**Missing questions**

1. When the claim comes under the first number, is the hold of a request that stands by itself released? (finding 1; recommend yes)
2. Is there a longest total life of a hold, however often it is extended? (finding 5; recommend none, stated)
3. Is it acceptable that a merchant is told "approved" for an extension by 0 that then extends nothing? (recommend yes: the issuer cannot know at that moment)
4. May a single-use virtual card be extended? The draft leaves it to the tokens area. As both stand, a hotel stay on such a card cannot be extended, and nobody is asked.

## Worth

The extension earns its place. One approval changed because of another, and a term that can be renewed, are failures no earlier version has, and a restart can expose both weeks later. The section on how the tests could pass while the feature is wrong is good, and its four floors should go into the text as they are. The two terms alone bring little to the proof, but the manual asks for them and the extension needs them. The refund announcement brings nothing new (finding 3).

## Not verified

- No Rust was built or run. Statements about code rest on reading `settlement.rs`, `issuer.rs`, the `TickHandler` trait and searches of `crates/*/src` and `gym/card-year`.
- My model and the author's are both small Python models of the same text; they do not cover stand-in, tokens, interest or refunds. Those cases were worked by hand. An advice after the end was modelled as a record leg that comes late.
- The release rule in finding 1 was tried on five cases only.
- Whose calendar the manual's approval date follows, and how issuers really treat an extension by 0 or an unmatched one. The Chargeback Guide was not opened.
- The neighbours are drafts in motion. Three of them (second rate, statement, completed stand-in) were not committed when I looked at them, and I read only the parts on room and on this area.
- The manual was read in the rules cited, with the United States sections of chapters 2 and 3, not as a whole.
