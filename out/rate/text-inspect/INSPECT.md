# Inspection of the text of a second interest rate with payment allocation (planned as rules version 16)

Branch `cc/rate-text`, commits `0b46ff5a..57f830b2`, read on 30 December 2026 by an inspector who had not seen the work before. "Page" means the author's `FOR-INSPECTOR.md`, "design" means `rules/second-rate-design.md`, "RV" the number of this version.

## Verdict: DO NOT MERGE

Three places in the requirement lines ask for things that cannot both hold, or for a test that cannot fail. Each is closed by a few words or one row. The rules of the money are sound: two models by the author and one of mine, written from the text before I opened theirs, gave the same tables, egress and dead letters on 1,160 random streams, on the 60 vectors and on the 34 examples. After the three changes no second inspection of the rules is needed. A look at the changed lines and a run of `lines_check.py` will do.

## Blocking

**1. A mutant that the text says is caught is not caught.**

- Place: `proof/proof-design.md` §19.7, row "The offer's grace is kept beside the table", caught by "`T17-aimed` of the suite `kills`"; with it `PROOF-1474`, which makes that case the test expected to fail.
- What is wrong: T17 is a deferred-interest offer. Such an offer has no mark of grace, so a program that loses the mark at a restart loses nothing there. `attack mutants` would report a survivor.
- How known: I ran the author's own planted misreading ("beside the table", grace) over T17, stopped after epochs 51, 100 and 214 as `T17-aimed` stops it, and again stopped at every barrier. The result is the right one each time. The other mutant of the pair, the accrued sum, is caught by `T17-aimed`, as the text says. The stop that `PROOF-1463` makes (the first epoch with an offer balance) does not catch the grace mutant either, on T27 or on T8: at that epoch no mark is set yet. T27 or T8 stopped at every barrier shows it. The author's `rate_prose.py` does not notice, because it passes over rows that name `T17-aimed`.
- Smallest change: a second aimed run, or one more stop in `PROOF-1463`, over T27 at a barrier in a charged cycle, and that case in the row. Design §10 already names T27, stopped, and is right.

**2. `PROOF-1477` selects nothing.**

- Place: `proof/proof-specs.md` `PROOF-1477`, the sentence for it in proof design §19.4, and the table of design §10.
- What is wrong: the line asks for tests over "each wrong program of the table in `second-rate-design.md` §10 whose finder is a statement as text". That table has two rows, the accrued sum and the grace beside the table, and both are found by a restart. No row has a statement as its finder. The three that the line means (the whole statement named as the interest-free amount, a warning on the last statement alone, a year's total without the offer) stand in proof §19.7 only.
- How known: read; the page's own run says that 5 of 56 misreadings pass every invariant, two of them beside the table and three in a text.
- Smallest change: add the three rows, with T33 as finder, to the table of design §10. Then the design names all five.

**3. Five old lines without an upper bound contradict the new bit `IN_OFFER`.**

- Place: `RULES-SETTLE-042` and `-044` (both `[x]`: the step sets `APPROVAL.flags` to 1, "`NO_APPROVAL` alone"), `RULES-SETTLE-039` (`[x]`: to 2, "`OVER_CLEARED` alone"), `RULES-LIFE-079` (`R` 7 or higher: the post rule leaves `flags` unchanged when the approval is `OPEN`), `ENGINE-TICK-039` (`R` 7 or higher: every APPROVAL slot is what the five rules of version 7 give).
- What is wrong: `RULES-OFFER-040` and `-041` have the same step set bit 4. In T15, approval 8 has no confirmed approval and ends with `flags` 17. `SETTLE-042` demands 1. An offer purchase that posts normally ends with 16, where `LIFE-079` demands no change.
- How known: read, and the values of T15, which all three models give. The page's list of lines bounded by "`OFFERS` is not 1" does not have them. `OFFER-098` shows the wanted form: it restates three invariants with bit 4 taken as 0.
- Smallest change: add "bit 4 aside where `OFFERS` is 1" to the five lines, or bound them and add one line that restates them.

## Not blocking

**4. A credit that meets new debits of both balances has no example, and in the last two cycles no stream has it either.** `OFFER-051` orders it: outside the last two cycles the standard debit first, inside them the offer's first. The second half is the author's own departure from the draft and the third fork of the page. I planted both errors, one in each half, in model A. All 34 examples passed both times. I then counted the case, with a credit too small for both debits: outside the last two cycles it occurs twice in the author's 125 streams with offers (seeds 300 to 389) and once in 500 of mine; inside them it occurs in none. So a wrong order there is seen by nothing that anybody has run. T10 has a credit and an offer purchase, but no standard one beside it. The world leaf has no floor for it. The case decides money, here at 36.50%: 30,000 deferred bought on 10 January, 36,000 paid on 20 February, then a standard purchase of 5,000 and an offer part of 12,000 posted on 14 July, 6,000 paid on 29 July. By the text the offer ends with nothing left and no accrued interest. With the other order 1,415 of accrued interest are charged. Change: two examples; `model/credit2.py` has both as streams, and the three models agree on them.

**5. Design §10 leaves out two kinds of wrong allocation that no saved table shows.**

- The case of finding 4, a credit between new debits of both balances. The section names a surplus only.
- One cent that is on the wrong balance only while the step adds the day's balances and is back before the barrier. Every balance is right at every barrier and one sum in cent-days is wrong. I tried it on 33 streams; it changed 14, and no table alone showed it in any. The ingress showed it in all 14 (VA5). The decision page's sentence "one table shows it at the next barrier" is true of balances and not of this.

**6. `WORLD-304` against `WORLD-562`: the base's fault, now also against this text.** `WORLD-304` (`[x]`) says that `Rules::of` gives `Unknown` for "any number above 7". `WORLD-562` gives `V8` for 8 and the new `WORLD-655` gives `Offers` for RV. The two later lines are right about what is to be built. `WORLD-304` describes today's code, and its test asks 258, 259, 260 and the highest number. It should say "for every number that no rules version has". This belongs to the fix round of version 8, which has it on its list.

**7. Smaller matters.**

- `PROOF-1447` speaks of one OFFER slot with "another `offer_balance`", while §19.2 says "one cent moved between two balances". These are the same image only if the standard balance is thought of as the difference. Say so once.
- `ENGINE-TICK-047` (base) leaves out of the day's addition "the amount that this step added to `posted`, and only that amount". With an offer the amount belongs to one of two sums, and what one balance lacks is set against the other (T25). The line needs "at `OFFERS` not 1".
- `INTEREST-063` gives the form of shown amounts and dates for the lines of version 8 only. No line gives it for `OFFER-084` to `-091`. Proof §19.1 shows it by example.
- The note at the head of `engine-specs.md` says that `REVERSAL` is the kind with code 8 "in a run with `R` 7". It is so at 8 and RV as well. The base's fault.
- Two sentences of the paragraph on commands in the proof design ("only version 8 those of §18.1", "which it knows for version 7 only") are untrue at RV.
- Comment 7(b)-1.ii wants the balance on which interest is computed to include the deferred balance in the cycle in which its interest is charged. The statement of the end shows an offer balance of 0 and the accrued interest charged (T33, S7 of T17). Design §8 cites the comment and should say that this figure is not shown.

## The hard places

**1. The thin coverage.** 420 of my streams aim at the last day of a deferred offer. In 319 something was left and accrued interest was charged: 73 times exactly one cent, 105 times the whole with nothing ever paid, 141 times another amount. In 101 nothing was left, in 80 of them because of a payment in the last cycle. In 307 the accrued interest decided the next minimum. 460 more streams aim at payments; the table under "What I ran" counts them. No fault in any.

**2. The correction of `OFFER-103`.** It is right. `NO_APPROVAL` is set exactly when the first posting found no confirmed approval, and that is the case in which the clearing decides (`OFFER-041`). 1026.53 does not speak of it; it orders payments among balances and says nothing about how a purchase gets its rate. I looked for the same mistake in the lines that ask something of a purchase in the offer (`OFFER-098`, `-104`, `-105`) and found none. My judge asks the same condition, and 217 purchases without an approval were in an offer in the streams of point 1 alone.

**3. The two departures.** Both need a missing TICK. A well-formed stream has one at every midnight, so none reaches them. My account: 50,000 deferred bought on 10 January, 20,000 standard on 5 April, 24.00%, payments planned so that the offer is paid off in July.

| Departure | With the text | With every TICK, or as the comment has it | What the cardholder loses |
|---|---|---|---|
| 22,500 paid on 2 June, the first day of the last two cycles, no TICK between the cut and the payment | 20,000 of it go to the standard part. 20,000 of the offer are left on 1 August: 5,704 accrued interest, 7,387 interest by 1 October | all 22,500 go to the offer; nothing accrued is charged; 2,033 | 5,354 of interest, and late fees that follow (10,700 against 2,500) |
| The statement of 1 July is cut on 4 July and due on 24 August, after the end on 1 August; 22,500 were paid on 20 May | the turn began on 2 June: 5,735 accrued interest, 6,768 in all | the turn begins on 2 May: 2,002 | 4,766 of interest, and late fees (6,756 against 2,500) |

In the first row part of the late fees is not the offer's doing: the payment counts in the older cycle, so the next minimum is missed, as in every version. No cheap rule avoids the departure. `payments_window` keeps a sum and no dates, so the step cannot know on which side of the cut a payment lies. Turning the whole window when the step ends in the last two cycles would send payments of the cycle before to the offer, against 53(a). The second cannot be known when the turn begins. The text says both.

**4. The two forks that decide money.** Below, under "The forks".

**5. Money on the wrong balance.** I wrote 16 wrong programs that keep every total right and move a cent or a whole amount between the balances. I judged each at every barrier with my judge and the author's, over T1 to T29, four long streams and, for two that these never reach, aimed ones.

| Wrong program | Streams in which it changed the table | Found by a table alone | Found with the ingress |
|---|---|---|---|
| One cent too much to the standard part | 24 | 24 | 24 |
| One cent too much to the offer part | 15 | 15 | 15 |
| One cent wrong, put back by the next step | 15 | 15 | 15 |
| One cent wrong, put back in the step that cuts the statement | 15 | 15 | 15 |
| One cent wrong only inside a step, while the day is added | 14 | **0** | 14 |
| The statement wrong, the running balance right | 32 | 32 | 32 |
| The running balance wrong, the statement right | 32 | 32 | 32 |
| Both wrong from the cut on | 32 | 31 | 32 |
| A cent of a surplus on the wrong new debit | 3 | 1 | 3 |
| A credit used by the wrong new debit | 1 (my own account) | **0** | 1 |
| One cent of an offer purchase kept as standard | 32 | 32 | 32 |
| A late fee on the offer balance | 2 | 2 | 2 |
| The offer's interest on the standard balance | 11 | 11 | 11 |
| The last cent of a deferred offer moved away before the end | 2 | 2 | 2 |
| One cent changes sides in a cycle without a payment | 30 | 30 | 30 |
| One cent of the excess turned a cycle too early | 1 | 1 | 1 |

The two judges agree in every row. What no check on a saved table can see: where a surplus went among new debits; where a credit went among new debits; a cent that is wrong only inside a step; whether a purchase without an approval belongs to the offer; and the texts. Design §10 has the first, the fourth and the fifth.

**6. Exactness.** My judge adds both sums again from the ingress in whole cent-days and divides with exact fractions: 14,333,661 values on the random streams, no difference and no tolerance. The runs with a restart at every barrier (280 streams) and at six random barriers (880 streams) end in the same bytes.

**7. Without an offer.** 200 streams of version 8's kind, 101 of them with damaged records, 43,397 records and 19,614 barriers. The table, egress and dead letters at 8 and at RV with `OFFERS = 0` are the same bytes in all 200. With `OFFERS = 1` they are the same up to the last APPROVAL slot, with zeros behind it.

**8. `WORLD-304` against `WORLD-562`.** `WORLD-562` is right (finding 6).

**9. The two Rust tests.** See "The tree".

**10. The five misreadings that pass every invariant.** They are the right five of the author's 56. The design names two in its table and speaks of the other three in one sentence (finding 2). T27 and T28 catch the first two when stopped and T33 catches the other three. The proof leaf names a wrong catcher for one (finding 1). My own programs add the two of finding 5.

## What I ran, with my numbers

**My own model** (`model/`, written from the design, the examples and the lines before I opened the page or any Python of the author):

| Run | Result |
|---|---|
| The 34 examples, once as they are and once with a restart at every barrier | 2,709 stated values, 0 differences; my judge finds no violation in T1 to T29 |
| The author's 60 vectors | 22,506 records, 0 differences in slots, egress, dead letters and the three hashes |
| 1,160 random streams of my own generators against both of the author's models | 467,301 records, 221,996 barriers, 0 differences, 0 violations |
| 114 more streams, my model and judge alone | 0 faults |

The 1,160 streams are 420 that aim at the end of a deferred offer, 460 that aim at payments, 40 mixed, 40 mixed with TICKs that are missing or not at midnight, and 200 without an offer. 128 of them have damaged records.

How often each hard event occurred in the 960 streams with offers, read from the tables and the accepted records, and not from what the generator meant:

| Event | Times |
|---|---|
| Deferred offers that ended | 556 |
| with exactly one cent left | 88 |
| with the whole left, nothing ever paid | 109 |
| with another amount left | 144 |
| with nothing left | 215, of which 108 by a payment in the last cycle |
| Accrued interest charged | 339 |
| Accrued interest that decides the next minimum | 323 |
| A new debit of the offer in its last cycle | 10 |
| Cycles with two payments or more | 1,361 |
| Windows with two payments or more | 544 |
| Payments on a closing day, before the statement | 828 |
| Payments while a balance stands that no statement has | 1,529 |
| Cycles whose payments exceed the statement | 713 |
| with new debits of both balances | 171 |
| Streams that hold all four hard kinds of payment | 324 |
| Payments above the minimum with both parts above 0 | 341, of which 157 in the last two cycles |
| Only the standard part lost its grace, only the offer's | 36, 315 |
| Statements cut late | 161 |
| A credit too small for new debits of both balances, counted in 500 of the streams | 1, and **0** in the last two cycles (finding 4) |

**The author's commands**, run again in a copy: `examples` 34 of 34 on both models with 2,416 values each; `raised` 2,377, 0 not noticed; `split` 5,910; `planted` 22 of 22 as wanted; `vectors` 60, 0 differences; `rate_world.py` 14,122 records, 24 offers, all 14 floors, with `w24` and `attacks` as on the page; `rate_prose.py` 115 equations and the other counts, 0 wrong, 419 raised and noticed; `interest_prose.py` 0 wrong. The numbers are the page's. `compare 20 300` gave 0 differences over 30 streams (17,447 records); I did not run the page's 45. `misreadings 10` instead of the page's 40: all 56 break an example, as the page says. On so few streams 53 show, against 56 on the page, and nine pass every invariant: the page's five, three that no stream of the ten reached (one cent forgiven, interest on what is left, what the step of the end posted), and a deferred offer that names a rate, which showed on one stream only, with the invariants silent there; I did not look into that one.

**The requirement lines**, by a script of my own: 2,970 lines before, 3,223 now. 253 are new, all `[ ]`, with one "shall" each. No id occurs twice, none was lost, no marker changed. 168 old lines have other words, and they are the 168 that the page lists. Every id that a new line cites exists. No specs file names a card network. 67 of the changed lines are `[x]`; what they gain is RV in a list of versions or a bound, which is the custom since version 5.

## Whether two models are two

Yes, for what this version adds. A keeps two balances and works out the division by a formula, closing one day at a time. B lays the cents of a statement in a row, places payments along it, and adds days in blocks. B takes one thing from A, the number of the version. They do not share the mistake that finding 4 describes; they agree there because the author read the line once. Below the new part each stands on a pair of its own (interest, parts, life), so nothing crosses there either. The judge has a third form, a list of debits. All four programs and the examples have one author, so a misreading of the text would be in all of them. My model is the check on that, and it found none.

## Places where the text was silent or double

I have noted no place in the rules of the money where I had to guess, and my model gave the stated values of all 34 examples. The places that can be read twice are findings 1 to 3, 5 and the list under 7.

## Outside sources

Read as text at the eCFR, issue of 22 December 2026: 1026.53 and .54 with all comments, 1026.55(b)(1) and (b)(3) with comments 55(b)-1 to -5 and 55(b)(1)-1 to -4, 1026.7(b) with comment 7(b)-1, 1026.16(h) with its comments, 1026.52(b)(2) with comment 52(b)(2)(i)-1, 1026.9(c)(2)(v)(B).

| Statement of the text | Source |
|---|---|
| What exceeds the minimum goes to the highest rate first; in the last two cycles to the deferred balance | confirmed, 53(a), (b)(1)(i) |
| The minimum and how it is applied are the issuer's | confirmed, comment 53-1, "consistent with applicable law and regulatory guidance". The text leaves out those words in the design and has them in `rules-design.md` |
| The balances of the last statement may be used; what exceeds them goes to the new purchase | confirmed, comments 53-2 and 53-2.ii |
| A deferred balance has rate 0 for the order | confirmed, comment 53-4; comment 53-5.v has the same order |
| A cycle whose payment is due after the period does not count as one of the two | confirmed, comment 53(b)-2 |
| Grace may be limited by type of transaction; the order is kept also where it costs the grace | confirmed, comments 54(a)(1)-1 and -3 |
| A temporary rate lasts at least six months | confirmed, 55(b)(1) and comment 55(b)(1)-2 |
| A purchase with an estimated hold is dated by the day the amount arrives | confirmed, comment 55(b)-4; the text says where it departs |
| The fee is capped by the minimum that was missed | confirmed, 52(b)(2)(i)(A), comment 52(b)(2)(i)-1 |
| Nothing limits what a minimum contains, accrued interest included | the regulation is silent. I found no sentence for it and none against it |
| Interest accrued on returned goods | silent |

Not opened by me: CFPB Bulletin 2014-02 and the report of 2017. The author did not open the five cardholder agreements, and neither did I. These sentences rest on them: the last row of the table in design §14; house rule HR-A6; in the decision page the paragraph "Practice is thinner evidence" and the first two rows of question 5.

## The forks

Accounts of my own at 24.00%, late fees 3,000 and 4,100, statements on the 1st, due on the 24th.

**1. Accrued interest in the next minimum in full.** A sofa for 45,000 on deferred interest, 3,000 paid every month, nothing else bought. On 1 August 27,000 are left and 5,014 have accrued.

| | Next minimum | The usual 3,000 | By 1 October |
|---|---|---|---|
| In full (the text) | 5,334 | short by 2,334: past due, a late fee of 3,000, then one of 3,933 | 34,191 owed |
| Left out | 2,500 | in time | 27,165 owed |

Nothing in 1026.52, .53, .54 or .55 forbids the first. Comment 53-1 leaves the minimum to the issuer, and the cap of the fee only follows the minimum. A specialist will object that a customer who never missed a payment is made delinquent by the formula. The text answers with a warning on the two statements before. I would keep the fork as it is, because one formula is easier to check, and put it first on the list for the specialist: he may prefer the interest of the month alone in the minimum. It is one term to reverse. A builder gets it wrong by leaving the accrued interest out of the minimum; T20 catches that.

**2. Grace for each balance by itself.** 100,000 promotional at 0%, 9,999 of new purchases a month, 12,499 paid. By the text the purchases cost nothing until the offer ends, and the total by October is 3,627. If the whole statement has to be paid, they cost interest from April on, 5,266 in all. Comment 54(a)(1)-1 allows either. I agree with the text; it is also the reading in which a wrong division shows in the interest.

**The minimum to the lower rate first.** The same account pays only its purchases, 9,999. By the text the first 2,500 go to the offer, the purchases lose their grace, and the interest is 6,544; with the dearer balance first it is 4,255. It is lawful (53-1), it costs this cardholder 2,289 more, and it surprises, since the cardholder has paid "all purchases". The interest-free amount on the statement is what protects him. The evidence for it as practice is agreements of 2016 to 2019 that nobody has opened for this text. Ask the specialist for a present agreement.

**3. A credit in the last two cycles goes to the offer first.** Follows the spirit of 53(b)(1), although a credit is no payment. Kinder in my account (0 against 1,415). It needs an example (finding 4).

**4. What is left takes the grace of the standard balance.** Kinder, no rule against it. Agreed.

**5. A refused offer is refused for good.** Agreed; the other reading depends on when an offer is judged.

**6. No offer at an account rate of 0.** Agreed; there would be nothing to defer.

**7. The generator's settings** are invented and marked so. Two floors of `offers` rest on one case each (one cent left; accrued interest that decides a minimum); I saw the same counts.

**8. Accrued interest on returned goods** is rightly left to refunds.

**A purchase of the offer that posts in the last two cycles** (case 3 of the page) deserves more weight than its place there. 60,000 deferred, 15,000 more that post on 14 July, 50,000 paid on 20 July. By the last statement 15,000 of the offer stay unpaid, and accrued interest of 6,266 is charged. Divided by the balances of the day of crediting, it is 0. Comment 53-2 allows both. No missing TICK is needed.

## What will collide at merges

**Ids.** Of the 253 new ids, 120 are `RULES-OFFER` and collide with nothing. Of the other 133, 132 are already taken by at least one branch of versions 6 and 9 to 14 or by the statement text. All of them have to move; do not try to keep some.

| Branch and head | Ids of this text that it has too |
|---|---|
| `cc/v6-text` `0228d4dd` | `ENGINE-OPS` 097-099 |
| `cc/v9-text` `c9e66137` | `ENGINE-RUN` 240-243, `ENGINE-SETTLE` 098-100, `PROOF` 1427-1429, `WORLD` 604-623 |
| `cc/fop-text` `8834ce61` | `ENGINE-OPS` 097-102, `PROOF` 1427-1433 |
| `cc/v11-text` `78a76198` | `ENGINE-OPS` 097-102, `ENGINE-RUN` 240-246, `ENGINE-SETTLE` 098-099, `ENGINE-TICK` 053-058, `PROOF` 1427-1460, `WORLD` 604-628 |
| `cc/v12-text` `ace46660` | `ENGINE-OPS` 097-102, `ENGINE-RUN` 240-244, `PROOF` 1427-1477, `WORLD` 604-644 |
| `cc/v13-text` `c73777bb` | `ENGINE-RUN` 240-242, `ENGINE-SETTLE` 098-100, `WORLD` 604 |
| `cc/v14-text` `b065b5b5` | `ENGINE-OPS` 097-099, `ENGINE-RUN` 240-246, `ENGINE-SETTLE` 098-100, `PROOF` 1427-1477, `WORLD` 604-662 |
| `cc/statement-text` `5d0c1a30` | `ENGINE-OPS` 097-102, `ENGINE-RUN` 240-245, `ENGINE-SETTLE` 098-100, `ENGINE-TICK` 053-056, `PROOF` 1427-1467, `WORLD` 604-640 |

`ENGINE-TICK-059` is the one that is free today. Branches still move, so count again at the merge.

**Other names.** World property W24 (also 9, 11, 13, 14), draw concerns 19 and 20 (also 11), mutation kinds 73 to 77 and `MUTATION_KINDS: [&str; 77]` (also 9, 11, 14), proof §19, world §17 and engine §13 as section numbers.

**Sentences and lines that become untrue when versions 6 and 9 to 15 are under this text.**

- The kinds of record: `OFFER-020`, the list in `rules-design.md`, `ENGINE-RUN-243`, `WORLD-638` ("kinds 1 to 72, then 73 to 77"), `WORLD-645` ("W2 to W24"), `WORLD-653` ("none of 1 to 6, 8 and 16").
- Bits and reserved bytes: `OFFER-031` (bits 3 and 5 to 7 of `flags` are zero), `OFFER-032` (bits of `legs`), `OFFER-096` with `INTEREST-068`, `OFFER-083`, `OFFER-098`.
- Where the new slots begin: "after the last APPROVAL slot" and the formula `1 + A × (2 + C + N)` in `OFFER-008` to `-011`, `ENGINE-RUN-241` and `-242`, `WORLD-634`, design §4.2, `PROOF-1468`. Any version that adds slots of its own moves them.
- Comparison with the version below: `OFFER-001`, `-003`, `-004`, `ENGINE-TICK-054` and `-055`, `PROOF-1468` and design §1 say "version 8". It will be the version directly under this one.
- `OFFER-021` and `OFFER-026`, which name what a leg or an approval may be.
- Every list "1, 2, 3, 4, 5, 7, 8 or `RV`", `RULES_VERSIONS: [u32; 8]`, "Eight rules versions", "holds for all eight", "No rules have the number 6".
- `S`, `O`, VA1 and the division, once refunds and disputes lower a balance outside of payments; and VA5 once a payment can come back. Design §12 says the first two.
- Design §12, which speaks of the other areas as not there.

## Author's evidence: my planted errors

I planted 39 errors of my own, one at a time, in a copy: 19 in model A, 8 in model B, 5 in the examples, 6 in the prose of the design, 1 in the decision page. After each I ran `rate_check.py examples`. When a program passed that, I ran `compare` on 6 streams (3 for the first two). For a document I ran `rate_prose.py`. Five of the plants turned out to change nothing that the rules can show (four programs that are equivalent, and one payment moved by a day before its due day); 34 count.

| Where | Planted | Noticed by an example | Only by the comparison of streams | By nothing |
|---|---|---|---|---|
| Model A | 18 | 14 | 2 | 2 |
| Model B | 5 | 2 | 1 | 2 |
| Examples | 4 | 2 | – | 2 |
| Prose | 7 | 1 | – | 6 |

What nothing noticed:

- the two orders of a credit among new debits (finding 4; for these two I ran 3 streams, and the author's full `compare` has two cases of the ordinary order);
- the year's total of interest that starts anew by the day of the cut and not by the closing day. It differs only where a TICK is missing over New Year. No example shows a year's total across New Year at all;
- a product that overflows 63 bits in the accrued interest. Python cannot show it; `ENGINE-TICK-057` is the line for it;
- a sentence turned into its opposite, and a number of three digits in a sentence (T3, "would give 406"): the script reads numbers of four digits or more;
- six of the seven errors in prose: the figures of design §7 (22,500 and 600) and §14.1 (T23, and the first departure), the order of the minimum turned round in §6.3, and "twice that and more" in the decision page. The script reads equations, names of examples and tables, and no other sentence of the design. Change: let it look up the figures of §7 and §14.1 in T21 and T23;

Three errors were noticed only because the models disagreed on a random stream, so an example is missing: a cleared purchase whose request was declined, judged by its request as if it were approved, and one judged by the requested amount (`OFFER-041`; T15 has no declined request), and the last notice shown although nothing of the offer is left (`OFFER-091`; T33 has no such row).

I read the figures of the prose against the tables myself and they are right.

## The tree

Two Rust tests read a file of `docs/intent/gym/card-year/`, and I found no other: `tests/proof-core/versions.rs:606` (`world/world-specs.md`) and `tests/proof-errors.rs:164` (`proof/proof-design.md`). By reading, neither is touched: no line with "scale `release`" was added or changed, and the table after "The suite must be able to fail." is as it was.

`cargo test -p nc-gym-card --lib --test proof-core --test proof-errors` ran under the machine lock on 30 December from 21:00 to 21:06, with the documents of the new head `5b8305a6` in place (no Rust file differs between the two heads): 1,134 passed, 0 failed, 4 ignored. No suspend fell into the run.

Places in Rust that the version will touch, beside the author's list:

- `src/wire/consts.rs:6`: `RULES_VERSIONS` is a range, `1..=4`, and has to become a list; `src/run/inputs.rs:49-72` prints its first and last number and `src/wire/plan.rs:245` judges by it.
- `src/world/params.rs:302` and `tests/world-params/pay.rs:167-177`: the test of `WORLD-304`. `src/world/mutate/tests/payments.rs:201` has the same list of unknown versions.
- `tests/world-check.rs:216, 575, 1075, 1114` and `src/proof/probe/toy.rs:77, 128`: 9 as a kind of record that does not exist. I found no test that uses 16 as one.
- `oracle/src/settle/tests.rs:1705`: the list of bytes that settlement leaves alone in a slot.
- `tests/wire.rs:1786`: the bits of `APPROVAL.flags`.

## Not verified

- The five cardholder agreements, CFPB Bulletin 2014-02 and the report of 2017. Reading them would confirm or refute the rows named under "Outside sources".
- That only five misreadings pass every invariant on the author's 40 streams. I ran 10 (above). Running `misreadings 40` once would confirm it.
- What `offers` costs in time, the floor of `hostile-offers`, and the command line: nothing exists to run.
- Whether each mutant of proof §19.7 can be made in one place in Rust.
- The unchanged prose of the engine, world and proof designs: I searched it for sentences that this version makes untrue and read the new sections in full, not every old paragraph.
- Whether later heads of the other branches take `ENGINE-TICK-059` or more: the list is of the heads named.

## Second look

At `5b8305a6`, two commits after `57f830b2`, read on 30 December 2026. The number of the version is now 16 everywhere. Every number below is from my own run unless it says otherwise.

### Verdict: MERGE

The three blocking findings are closed. No rule of the money changed. What is left below blocks nothing. The most useful of it is one sentence for the decision page (point 5).

### 1. The marks of grace beside the table: closed

I ran the planted misreading over T27 with the two stops of its line "Run" (epochs 20 and 57). It is seen. Stopped once, it is seen at each of the epochs 56 to 62 and at no other. Without a stop T27 passes, as `PROOF-1479` wants. The first epoch with an offer balance (`PROOF-1463`) still does not show it, so `PROOF-1478` is needed. The lost accrued sum is seen over T28 with its own stops, and over T28 at each single stop from 11 to 33. The author's ranges for T2 (56 to 62) and T8 (56 to 93) are right.

`rate_prose.py` passes over no row any more:

- I played the misreading of each of the 66 rows of proof §19.7 and the 7 of design §10 over all 38 examples. Every example that a row names finds its misreading.
- I then gave each row a finder that does not find it, and no finder at all. The script objected each time.
- I raised each of the 462 numbers of three digits or more in the sentences of the examples that have a stream, one at a time. All 462 were noticed.

It still looks at these places less closely, and no error stands in them that I know of:

- the sentences of T30, T31, T32 and T34;
- a sentence of the design that names no example itself, although its neighbour does. The paragraph on the next minimum of 5,015 is one;
- numbers below 100;
- a number that happens to equal another one in the example that the sentence names.

### 2. `PROOF-1477`: closed

Design §10 has five rows whose finder is a statement as text, each with T33. The line now selects these five and not the two that a restart finds. Each of the five misreadings breaks T33 and no other example. T33 has the two rows that the new misreadings need, S6 of T36 and S3 of T37.

### 3. Old lines against `IN_OFFER`: closed

The five lines and the five siblings are right as they now read, and `TICK-060`, `TICK-061` and `PROOF-1480` say what the bounded lines no longer say. I searched all specs files again for whole values of `APPROVAL.flags`, "unchanged", one posted amount, one full-balance test and the last name of the line `flags`, and I read the lines "8 or higher" that do not mention `OFFERS`. No contradiction is left. `SETTLE-040`, which leaves `flags` "at 0", ends at version 6. `INTEREST-045` to `-047` and `-054` speak of "the interest of the cycle", which `OFFER-071` defines for an offer.

### 4. A credit between new debits of both balances: closed, with one remark on the floor

- My model gives every value of T35 and T36.
- I planted both of my earlier errors again in model A. "Offer first" in an ordinary cycle breaks T35 alone (4,000 left on the offer, not 9,000). "Standard first" in the last two cycles breaks T36 alone (5,000 left on 29 July, not 0).
- The count of 84 streams is right by my model: 43 in an ordinary cycle, 41 in the last two.

**The floor `WORLD-663` rests on one case, and that case is in an ordinary cycle:** account 21, a promotional offer, a credit of 12,402 against 2,491 standard and 11,652 of the offer. With the ordinary order wrong, 251 of the 306 tables of the set `offers` differ. With the order of the last two cycles wrong, **none** does. One case is enough for what a floor does. The set is fixed by its seed, so the case cannot vanish without the test failing. It is not enough as cover for the second order, and that is the order that decides 1,415 of accrued interest. T36 covers it, in `attack oracle` at every scale. So nothing has to change before the merge. The world design should say that the floor stands for the ordinary order only, or get a second floor for the last two cycles.

### 5. For the specialist: an offer purchase that posts in the last two cycles

**Rebuilt.** Rate 24.00%, a TICK at every midnight. 60,000 deferred bought on 10 January; 15,000 more bought on 20 January and cleared on 14 July; 20,000 standard on 5 June. 5,000 a month are paid from February to June, and 50,000 on 20 July. The offer ends on 1 August.

| Balances used | Where the 50,000 go | Left of the offer | Accrued interest charged |
|---|---|---|---|
| Of the last statement (the text) | 35,000 to the offer, 15,000 to the standard part | 15,000 | **6,266** |
| Of the day of crediting | 35,000 and 15,000, all to the offer | 0 | **0** |

By the text the payments of that cycle reach the 15,000 only after the whole statement of 55,000 is paid. The cardholder needs 70,000, and 50,000 by the other method.

**What the regulation says** (eCFR, text of 22 December 2026):

- 1026.53(b)(1)(i): "during the two billing cycles immediately preceding expiration of the specified period, the excess amount must be allocated first to the balance subject to the deferred interest or similar program and any remaining portion allocated to any other balances consistent with paragraph (a) of this section".
- Comment 53-2: "Section 1026.53 permits a card issuer to allocate an amount paid by the consumer in excess of the required minimum periodic payment based on the annual percentage rates and balances on the day the preceding billing cycle ends, on the day the payment is credited to the account, or on any day in between those two dates." The day "generally must be consistent from billing cycle to billing cycle". In its example ii an issuer that uses the last day of the prior cycle pays both old balances in full and only then "allocate[s] the remaining $50 to the $100 purchase made on April 5". That is the rule of the text.
- Comment 53(b)-2 speaks of which cycles count: a cycle does not "if the expiration date for the program precedes the payment due date in that billing cycle". Here the offer ends after the due date, so the last two cycles are the right two.
- 1026.16(h)(2): deferred interest is what a consumer is not obligated to pay "if those balances or transactions are paid in full by a specified date". It says nothing about the order of payments.
- 1026.55: comment 55(b)(1)-3 applies the ban on increases to "the imposition of accrued interest upon the expiration of a deferred interest or similar promotional program" and lets it through "provided that the specified period is six months or longer" and was disclosed before. It says nothing about the order either.
- 1026.7(b)(14) wants "the date by which that outstanding balance must be paid in full" on each statement. It does not ask for a warning that a later purchase adds to the balance.

So the text's method is among those that comment 53-2 permits. No comment that I found treats a deferred purchase that posts inside the last two cycles. Whether 53-2 is meant to reach that case is the question for the specialist.

**Is it stated where the person who decides reads it? No.** Design §14.1 has the row: "It can cost the accrued interest", at the cardholder's expense, "within the regulation". It gives no amount. The decision page, element 4, weighs the same choice and says of the day of crediting only that it is "often better for the cardholder". It does not say that the chosen method can cost the interest of the whole time in an ordinary stream. Change: one sentence there, for example "With deferred interest it can cost the accrued interest: a purchase of the offer that posts in the last two cycles is reached only after the whole statement (6,266 against 0 in one account)." This does not block, because the choice itself is lawful and one method for all cycles is what 53-2 asks for.

### 6. The number of the version

No `RV` is left in any document. In the Python it is the name of a constant with the value 16. The title, the engine's constant and the lists of versions agree. I found no wrong neighbour in a requirement line. Two sentences of the world design still speak as if no version with the interest settings followed 8, and the lines that they cite are right:

- §16.3: "`to_bytes` writes them at version 8 alone". `WORLD-589` says 8 or 16.
- §16.1: "Version 8 parameters have these three settings ..., and no other parameters have one". `WORLD-558` allows 8 and 16.

A builder who follows the requirement lines gets it right.

### 7. My model at the new head

| Run | Result |
|---|---|
| The 38 examples, as they are and with a restart at every barrier | 3,105 stated values, 0 differences (I count dates and status too; the author counts 2,744) |
| The author's 66 vectors | 25,036 records, 0 differences |
| 200 new random streams against both of the author's models, each also restarted at six barriers | 87,544 records, 41,746 barriers, 2,664,456 values recounted with exact fractions, 0 differences, 0 violations |
| 60 streams of the author's new family `credit` (seeds 0 to 59) against both models, with my judge | 0 differences, 0 violations |
| The set `offers` | 22,744 records; my table equals model A's after each of the 306 TICKs. The sha256 and the 15 floors are the author's |
| `rate_prose.py`, `lines_check.py`, and my own script on the lines | The author's numbers: 3,230 lines, 260 new and all `[ ]`, 179 reworded and all listed, no id lost or doubled, no marker changed |

**Rust.** No Rust file differs between the two heads, and the two passages that tests read are the same bytes. The run had its turn at the new head: 1,134 passed, 0 failed, 4 ignored (see "The tree").

### Not verified in this look

- `misreadings 40`, `raised`, `split`, `planted`, `compare` and the family `late` at the new head: I did not run these commands of the author again.
- The merge collisions of the first look: the new ids (`OFFER-121`, `TICK-060`, `TICK-061`, `WORLD-663`, `PROOF-1478` to `-1480`) were not compared with the present heads of the other branches.
