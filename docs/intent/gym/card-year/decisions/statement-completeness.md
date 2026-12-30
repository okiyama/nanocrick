---
node: card-year
---

# Decision: A Complete Statement, and Giving Back a Late Fee

**Status: draft for decision. Nothing described here is built, and no option is chosen until Julian chooses it.**

## 1. Context

A periodic statement is the one paper a cardholder gets. Regulation Z lists what stands on it. The card year's statement carries a part of that list and names what it leaves out (`../rules/rules-design.md` §6.4, `regulation-z-gaps.md`).

A second gap concerns money. A late fee, once charged, stays: "There is no waiver and no reversal" (`../rules/rules-design.md` §6.6). An issuer in practice gives one back on request, and 12 CFR 1026.10(c) obliges it to when its own slowness in crediting a payment caused the fee.

The two belong together because a fee that is given back is a credit, and a statement has to show each credit with its amount and its day.

This area comes late in the landing order. Interest, refunds, disputes, a place for each payment with returned payments (`payments.md`), a second interest rate and accounts that change are taken as landed. What it needs from each stands in §5.

Words are used as the leaves define them: *leg*, *intake*, *window*, *settlement step*, *approval*, *due test* and *current cycle* in `../rules/rules-design.md` §1.1, *barrier* in its §7. A *slot* is a 64-byte place in the table. These are added:

| Word | Meaning |
|---|---|
| Page | The text of one statement, of many lines, as this draft proposes it. The *line* is the one-line text that exists (`../proof/proof-design.md` §2) |
| Missed statement | The statement whose minimum payment was not met. A late fee is named by the statement it was missed for |
| Waiver | The issuer gives back a fee that it was entitled to charge |
| Correction | The issuer says that a statement's payment was in time after all: it was credited late, or its return was the bank's mistake. It gives back what that cost |
| Required amount | What a statement still asks for at its due test. The printed minimum, less what choice I takes off |
| Kept fee | What is left of a late fee when it is judged again without a wrong one before it (choice G) |

**What published text says**

| Source | State | What it settles |
|---|---|---|
| 12 CFR 1026.7(b)(1) to (14), and its comments | opened and read | The list of contents. §3 goes through it |
| 12 CFR 1026.8(a), (c); comments 8(a)-1 to -8, 8(b)-1.iv | opened and read | A purchase is identified by amount, date, the seller's name, and the city and state or country; the place may be left out for internet, mail and telephone orders. An issuer that lacks some of this is in order only if it keeps procedures to obtain it |
| 12 CFR 1026.10(a) to (d), (f); comments 10(a)-1, -2 | opened and read | A payment is credited as of the day it reaches the creditor. If late crediting caused a finance or other charge, the issuer adjusts the account so that "the charges imposed" are credited "during the next billing cycle" (10(c)) |
| 12 CFR 1026.5(b)(2)(ii)(A)(2) with comment -2; 1026.5(e) | opened and read | A minimum payment received within 21 days of the statement is not treated as late for any purpose. A disclosure that a later event makes inaccurate is no violation |
| 12 CFR 1026.52(b) with comments, issues of 2026-12-22 and 2024-05-01 | opened and read | Amounts of a late fee, one fee for one event, the fee's cap. Quoted where used |
| Comment 7(b)(6)-5 | opened and read | When a fee of an earlier period is given back, the year-to-date total may be lowered and need not be |
| 12 CFR 1026, appendices M1 and M2 | opened and read | How to estimate the time and cost of repayment |
| 12 CFR 1026, appendix G, samples G-18(A) to (D) | **not read.** They are pictures in the electronic text | How a statement can look. Nothing here claims to follow them |
| 89 FR 95080, 90 FR 57890, 91 FR 80837: the yearly adjustment of Regulation Z amounts for 2025, 2026 and 2027 | opened; the parts on credit cards read, the rest searched | The one credit card amount they treat is the threshold for disclosing a minimum interest charge. None contains the word "penalty" or names 1026.52 |
| Transaction Processing Rules (Mastercard), 9 June 2026: rule 3.13.1 and the places that name data element 43 | read in part, in their own text | The clearing message and the receipt carry the merchant's name and place |

The regulation's text is the eCFR issue of 2026-12-22 (`../card-year-design.md` §8). How often issuers waive a fee, or on what grounds, was not searched for. Every rate of that kind below is the card year's own.

## 2. Criteria

In the project's order; the first two are gates.

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier rules versions keep every byte and every text.** The recorded texts of versions 1 and 2 (`gym/card-year/fixtures/golden/statements.txt`, `fixtures/payments/statements.txt`) do not move, nor what later versions print.
- **K1, no money disappears.** Each fee credit, whatever is wrong with it, has one stated outcome.
- **K2, one wrong breeds no second.** An account that is put right ends where it would have been without the mistake, or the difference is stated.
- **K3, money rests on nothing that cannot be checked.** Where it rests on someone's word, the record says whose, and §5 lists it.
- **K4, no invented fact.** A line that a reader could take for evidence must follow from the stream.
- **K5, an attack that can fail lands with it.**
- **K6, room.** State is bounded, a record reaches one slot, and an operator writes only bytes it owns.

**Room.** No byte of STATEMENT is free once interest has landed, and only the bits 3 to 7 of its `flags`. This area needs none of them, and none on WORLD, AUTH, LEDGER or APPROVAL. It needs one record kind (22), one slot kind and two run settings (choice L). It needs no response code.

## 3. What the Regulation Asks For, Line by Line

*Before this area* is what the versions ahead of it show, by their texts and drafts. *What it needs* is **text** (the facts are in the table), a **computation**, or a **fact** the synthetic world does not have.

| 1026.7(b) | Asks for | Before this area | Here | What it needs |
|---|---|---|---|---|
| (1) | Previous balance, a credit balance shown as one | yes, a credit as a negative number | the word "credit" | text |
| (2), 1026.8 | Each purchase: amount, date | only their sum and number | the list | text: both stand in the approval |
| | the seller's name; city and state | — | **never**: number and category instead | **fact** |
| (3) | Each credit: amount and date | refunds and dispute credits, each from its slot. Payments: from the payments area | all of them, and what this area gives back, so that the figures add up | text |
| | a payment that came back (a debit, comment 8(b)-1.iv) | from the payments area | a line with its day; the payment stays listed too | text |
| (4) | Each rate as *Annual Percentage Rate*, with its balance | the standard rate; an offer's rate while the offer applies | the same, on the page | — |
| (5) | *Balance Subject to Interest Rate*, and how it was determined | the sum of daily balances for each rate | an explanation of two sentences. With it no telephone number is owed; that is the alternative | text |
| (6)(i) | Charges grouped, near the transactions | on one line | grouped | text |
| (6)(ii) | *Interest Charge* by type under the heading *Interest Charged*; *Total Interest* of the period and the year | the totals | headings and one line for each balance | text |
| (6)(iii) | *Fees*, each one, with the totals of period and year | the totals | the heading, each fee with its day | text |
| (7) | Summary of a change in terms, **if** a notice goes with the statement | no change in the plans needs one: no rate rises, and a lower credit limit or another cycle day asks for no notice here | the same. It falls due with the first change that needs a notice | — |
| (8) | Date by which to pay to avoid interest | yes, or the sentence that there is none | the same | — |
| (9) | Address for notices of billing errors, here or on a billing rights statement | — | **never** | **fact** |
| (10) | Closing date, new balance | yes | the same | — |
| (11)(i) | Due date; the greatest late fee; a penalty rate | yes; there is no penalty rate | the same | — |
| (12)(i)(A) to (D), (F) | Warning, time and cost at the minimum payment, its assumptions; payment, cost and saving at 36 months | — | choice C | **computation** |
| (12)(i)(E), (iv) | A toll-free number for at least three approved credit counselling organizations | — | **never** | **fact** |
| (12)(ii) | Another warning when the minimum never pays the balance off | cannot arise: the minimum contains the interest and 1%, up to the greatest amount of a record | the same | — |
| (13) | Due date on the front of the first page; late fee and rates close to it; new balance, minimum and the warning close together | not claimed | the order of lines. "Front" and type **never** | text |
| (14) | **If** there is deferred interest: the last day to pay it off, on the front of a page | the second rate brings the case and the facts | in the first block of the page | text |

So completeness needs no byte. Three facts would have to be invented: names and places, an address, and the counselling number.

**What the card year's statement will never show**, each a stated departure:

| Paragraph | Left out | In its place |
|---|---|---|
| (b)(2) with 1026.8(a)(1)(ii) | sellers' names and places, in generated streams | merchant number and category |
| (b)(9) | the address for billing errors | nothing; a notice arrives as a record |
| (b)(12)(i)(E), (iv) | the counselling number and the service behind it | a line that it is missing |
| (b)(12)(i)(A) | the bold heading of the warning | the same words in plain text |
| (b)(6), (12)(iii), (13) | likeness to the samples, front page, type | only order and closeness of lines |
| 1026.9(a), not a content of the statement | the statement of billing rights, yearly or with each statement | nothing |

## 4. The Choices

The choices have letters. The numbered questions of §7 are for Julian and the specialist. Amounts are cents unless a dollar sign stands before them. The first late fee is 3,000 and a repeat 4,100.

### Choice A. Where does the fuller text go?

**A1. A longer line.** **A2. A page:** at this rules version and later ones `report statements` prints a page for each statement; at earlier versions it prints the line. **A3. A switch** that prints pages for a stream of any version.

| | A1 | A2 | A3 |
|---|---|---|---|
| Recorded texts | stay | stay | stay, but each version now has two texts |
| A list of purchases, the grouping of (6) and (13) | no: a line cannot hold them | yes | yes, with gaps at early versions |
| Costs | small | a renderer | a renderer that must be right for every version |

**Recommended: A2.** A stream prints what its version defines. No slot, digest or egress byte depends on the page; it is a function of an exported table and the manifest. The requirement lines that give every version "or higher" one line for each statement have to end at the version before this one: `NC-GYM-CARD-PROOF-010`, `579`, `580`, `1052`, `1053`, `1170`, `1196`, `1242`, and the one that reversal and parts add.

The page of an account that paid 100,000 two days after the due day (case L6 of choice D):

```
STATEMENT OF ACCOUNT 17, CYCLE 2, 2028-02-02 TO 2028-03-01
Payment due date                2028-03-24
Late fee                        up to $41.00 if the minimum is not received by then
Annual Percentage Rate          24.00%
New balance                     $549.42
Minimum payment due             $54.91
Minimum Payment Warning: If you make only the minimum payment each period, you will
pay more in interest and it will take you longer to pay off your balance.
  Paying only the minimum: about 3 years, $730.96 in total.
  This rests on the new balance above, and on only minimum payments being made and
  nothing being added to the balance.
Paying the new balance by the due date does not avoid interest on it: interest is
charged for each day of the next cycle at whose end it is unpaid.
The minimum payment due 2028-02-24 was not received by that day.

Previous balance                $1,000.00
PURCHASES
  2028-02-04  merchant 417  category 5411                      $500.00
PAYMENTS AND CREDITS
  2028-02-26  payment 1                                      -$1,000.00
FEES
  2028-02-25  late fee                                          $25.00
  Fees for this period          $25.00
INTEREST CHARGED
  Interest Charge on purchases  $24.42
  Total Interest for this period $24.42
2028 TO DATE   Fees $25.00   Total Interest $24.42
Balance Subject to Interest Rate  $37,150.00, the sum of the daily balances
  Each day's balance is what was owed at its end. The part of the previous balance
  that was paid by the due date is left out.
LEFT OFF THIS STATEMENT: sellers' names and places, an address for billing errors,
a telephone number for credit counselling
```

The lines add up: 1,000.00 + 500.00 − 1,000.00 + 25.00 + 24.42 = 549.42. The wording of the warning and the terms in capitals and initial capitals are prescribed; the rest is a proposal. **A late fee is dated the day after the due day.** On the due day itself payment was still in time, the rules owe the fee from the next day, and the regulation's examples date it so.

**Which image makes a page.** Everything a page lists can be found again in any later image, with one exception. A purchase cleared in parts on both sides of a cut keeps its total and what its latest cycle posted, so an older page cannot list its earlier part. The page then prints `parts of purchases completed later`, with the difference between the statement's `purchases` and the items listed. An image committed directly behind the cut has no such line.

### Choice B. What stands in place of a seller's name?

**B1. The merchant's number and category**, and the sentence that this world has no names. **B2. A name made from the number** by a fixed rule. **B3. A directory** beside the stream, with invented names and places. **B4. The name in the clearing record**, as the network's message carries it, kept in the side store for long values.

| | B1 | B2 | B3 | B4 |
|---|---|---|---|---|
| Costs | text | a rule | a file, a manifest line, a check | room in a record and an operator that takes tickets; the largest |
| What it tells that the number does not | — | nothing | nothing | the true name, for converted streams only |
| K4 | keeps | breaks: looks like a fact | breaks | keeps |

Under B2 and B3 the paragraph would look met and would not be. 1026.8(c)(1) helps only an issuer that can obtain the name.

**Recommended: B1, for good in generated streams.** B4 is the right form if real clearing messages are ever converted.

### Choice C. The warning and the estimates

**C1. Leave them out,** stated. **C2. The warning only.** **C3. Warning and estimates,** computed when the page is written and stored nowhere.

C2 is worth little: the clause is about the numbers. **Recommended: C3.** Appendix M1 requires some things and permits others. The rest is ours:

| Part of the method | Whose |
|---|---|
| The account's own formula for the minimum payment | required, M1(b)(1) |
| The account's own rates, each for its part of the balance | required, M1(b)(2) |
| It begins with the new balance of the statement | required, M1(b)(3) |
| Only minimum payments; no purchase, fee or refund; the rate stays; no grace period; not past due | permitted, M1(b)(4)(i) to (iv), (x) |
| The last payment pays everything, with that month's interest | permitted, (v) |
| Equal months, a twelfth of a year each; payment on the last day | permitted, (vii), (viii) |
| Every month's interest rounded to the cent | permitted, (xi) |
| **Exactly half a cent is rounded up** | **house rule** |
| **The 1% is taken from the balance with the month's interest in it, and truncated**, as a statement does it | the account's formula; that it is applied at the end of the first month too, and the printed minimum is not used, is a **house rule** |
| Exactly half a year is rounded up | comment 7(b)(12)(i)(F)-1: 2 years 6 months is 3 years |
| Amounts to the cent | an option of the clause |

The printed minimum is not used because it can hold a late fee and the interest of a longer past, which the assumptions leave out. For an ordinary statement that moves the result by one month at most in the 12,000 pairs of balance and rate tried; M1 tolerates two. On the page above, whose minimum holds a fee, it gives 30 months and not 28.

**One month, exactly.** `i = (2 × S × rate + 120,000) / 240,000`, truncated, for a balance `S` and a rate in hundredths of a percent. `B = S + i`. The payment is the lesser of `B` and the greater of 2,500 and `B / 100 + i`, truncated. What is left is the next `S`. The months are counted until it is 0.

**The 36-month payment** is the smallest number of cents that brings the balance to 0 within 36 such months. Its cost is 36 times that; the saving is the difference of the two costs. The part is left out when the first estimate, as printed, is 3 years or less, or when the payment would be below the minimum due. Nothing at all is estimated when the balance is 0 or less, or when the minimum pays the whole balance. The exemption after two cycles paid in full is an option and is not used.

**By hand, $200.00 at 24%.** Interest is 2% a month, and 1% with the interest stays below 2,500, so every payment but the last is 2,500:

| Month | Balance | Interest | With interest | Payment | Left |
|---|---|---|---|---|---|
| 1 | 20,000 | 400 | 20,400 | 2,500 | 17,900 |
| 2 | 17,900 | 358 | 18,258 | 2,500 | 15,758 |
| 3 | 15,758 | 315 | 16,073 | 2,500 | 13,573 |
| 4 | 13,573 | 271 | 13,844 | 2,500 | 11,344 |
| 5 | 11,344 | 227 | 11,571 | 2,500 | 9,071 |
| 6 | 9,071 | 181 | 9,252 | 2,500 | 6,752 |
| 7 | 6,752 | 135 | 6,887 | 2,500 | 4,387 |
| 8 | 4,387 | 88 | 4,475 | 2,500 | 1,975 |
| 9 | 1,975 | 40 | 2,015 | 2,015 | 0 |

The page says 9 months and $220.15. Month 9 is a tie: 1,975 × 2% is 39.5, and half to even would also give 40; at a balance of 25 cents, 0.5 gives 1 under this rule and 0 under that one.

**By hand, $5,000.00 at 24%.**

| Month | Balance | Interest | With interest | 1% and interest | Payment | Left |
|---|---|---|---|---|---|---|
| 1 | 500,000 | 10,000 | 510,000 | 15,100 | 15,100 | 494,900 |
| 2 | 494,900 | 9,898 | 504,798 | 14,945 | 14,945 | 489,853 |
| … | | | | | | |
| 177 | 82,324 | 1,646 | 83,970 | 2,485 | **2,500** | 81,470 |
| … | | | | | | |
| 230 | 3,106 | 62 | 3,168 | 93 | 2,500 | 668 |
| 231 | 668 | 13 | 681 | 19 | 681 | 0 |

The balance falls by about 1% a month until month 177, when 2,500 becomes the greater. 231 months are 19.25 years, printed as **19 years**, and $13,724.88. The 36-month payment is $196.17, its cost $7,062.12, the saving $6,662.76. If the 1% were taken before the interest is added, it would be 234 months, 20 years and $13,888.81: three months off, outside M1's tolerance, and another printed year.

| Balance | Rate | Months | Printed | Cost | 36-month payment | Its lines |
|---|---|---|---|---|---|---|
| $200.00 | 24% | 9 | 9 months | $220.15 | $7.85 | not printed |
| $650.00 | 24% | 38 | 3 years | $926.65 | $25.51 | not printed |
| $1,000.00 | 24% | 74 | 6 years | $1,880.28 | $39.24 | saving $467.64 |
| $1,000.00 | 12% | 52 | 4 years | $1,283.49 | $33.22 | saving $87.57 |
| $5,000.00 | 24% | 231 | 19 years | $13,724.88 | $196.17 | saving $6,662.76 |
| $10,000.00 | 24% | 298 | 25 years | $28,529.51 | $392.33 | saving $14,405.63 |

The rows between those shown, and this table, come from a short script.

**With an offer at a second rate** the month has two balances, each with its own rounded interest, and one minimum on their sum. The payment goes to the lower rate first (M1(b)(4)(ix)), which is also where the card year sends a minimum. A promotional rate ends after the cycles it has left, and the standard rate follows. For deferred interest M1(b)(2) wants two attempts: at a rate of 0; and if that does not pay the offer off by its last day, the whole estimate at the rate at which its interest accrues. Two such estimates have to be worked by hand once the second rate is accepted.

### Choice D. When late crediting caused a charge

A payment's place in the stream is its moment of receipt (`../rules/rules-design.md` §6.5), so the rules never credit a payment late, and 1026.10(c) has nothing to act on. What remains is what a stream cannot know: the payment reached the issuer in time, lay in a mail room or a file, and entered the stream after the due day.

**D1. Position decides and a fee stands,** as today. **D2. The payment's own stamp decides.** **D3. The issuer says so:** position decides, and when the issuer finds that it was slow, it sends a correction that names the statement.

The account owes 100,000 on a statement cut on 2 February, due 24 February, minimum 2,500, so a fee is 2,500.

| Case | D1 | D2 | D3 |
|---|---|---|---|
| L1. 2,500 received and in the stream on 24 February | no fee | no fee | no fee |
| L2. Received on the 23rd, in the stream on the 25th, stamped the 23rd | **2,500 stands** | no fee | given back by the correction |
| L3. Received on the 25th; the sender stamps the 23rd | fee | **no fee, wrongly** | fee |
| L4. In the stream on the 24th; a fast clock stamps the 26th | no fee | **a fee, wrongly** | no fee |
| L5. Received on the 23rd, in the stream on the 25th and stamped so | fee | fee, wrongly | given back by the correction |

D2 lets anyone who can write a payment move money by writing a date. **Recommended: D3, and position stays the moment of receipt.** The issuer loses by its own word, and says so in a record of its own.

**The interest.** 1026.10(c) says "finance or other charges", and the fee is often the smaller part.

*L6.* The same account pays its whole 100,000 and bought for 50,000 on 4 February, posted on the 5th, at 24%. Received by the 24th, the payment leaves no fee and no interest. In the stream on the 26th it costs:

| Part | Cent-days |
|---|---|
| the unpaid 100,000 for 2 to 24 February, 23 days | 2,300,000 |
| the purchase for 5 to 24 February, 20 days | 1,000,000 |
| 25 February: 100,000 + 50,000 + the fee of 2,500 | 152,500 |
| 26 February to 1 March: 52,500 on 5 days | 262,500 |
| Sum | 3,715,000 |

Interest is 3,715,000 × 2,400 / 3,650,000 = 2,442. With the fee, two days cost 4,942, and the next cycle is charged from its first day as well.

*L8, no fee at all.* Of 100,000 the cardholder pays 2,500 in time, so the minimum is met. The other 97,500 reach the issuer on the 23rd and enter the stream on the 26th. Grace is lost: 97,500 × 23 days and 97,500 for the 25th are 2,340,000 cent-days, 1,538 cents. A correction must be able to give back interest where there was no fee.

**So a correction may name an amount of interest.** The rules do not work it out: that would mean replaying cycles with a payment moved. They bound it.

- *Where it stands.* In the correction's own place, that of the statement `j` it names, with a day and a cycle of its own. The page of that cycle lists it.
- *When.* At the first step at which the due test of `j` is past and statement `j + 1` is cut. It never waits for a fee.
- *How much.* The amount asked for, but never so much that the corrections would give back interest that was not charged. **For every statement `k`, all the interest given back by the places of `k` and later statements is at most the interest billed on the statements after `k`.** What the bound cuts off is not credited, and the place is marked `CAPPED`.

Interest billed on statements 2, 3 and 4: 2,442, 794 and 500, together 3,736.

| Corrections, in the order they come | Bound taken for each place alone | Own range less all that was given back | This bound |
|---|---|---|---|
| B1. For statement 1: 3,736. For 2: 1,294 | **5,030 of 3,736 charged** | 3,736 and 0 | 3,736 and 0 |
| B2. For 1: 2,442. For 2: 1,294 | 2,442 and 1,294 | 2,442 and **0, wrongly** | 2,442 and 1,294 |
| B3. For 2: 1,294. For 1: 3,736 | 5,030 | 1,294 and 2,442 | 1,294 and 2,442 |
| B4. For 3: 600 | 500 | 500 | 500 |

B2 is why the simple subtraction does not do: the 2,442 were billed before statement 3 and take nothing from what the second correction may return. Interest that a dispute gave back enters the same sums, at the statement before the first one that billed it.

What a correction leaves behind in L6, for a cardholder who pays what is left on 24 March:

| | Fee only, sent on 5 March | Fee and stated interest, 5 March | The same, 5 April |
|---|---|---|---|
| Given back | 2,500 | 4,942 | 4,942, and the 794 of the April statement |
| Left with the cardholder | 3,205 | 733, for the running cycle | 0 |
| In time for 1026.10(c) | the fee | what was billed | late |

**Recommended: with the interest.** That no single record is both in time and complete is stated. Giving back the grace period itself would do it, but a sum of daily balances cannot be taken apart again.

### Choice E. Is there a waiver at all?

**E1. None.** Nobody in this world asks for one. **E2. A rule:** the first late fee in twelve cycles goes back by itself. **E3. A record from the issuer.**

| Case, a fee of 2,500 for each missed payment | E1 | E2 | E3 |
|---|---|---|---|
| V1. One missed payment in a year | pays 2,500 | pays 0 | 0 if the issuer waives, else 2,500 |
| V2. Six missed in a row | 15,000 | 12,500 | what the issuer decides |
| V3. Waived after the fee was paid, nothing else owed | — | cannot happen | 2,500 in credit |
| V4. The waiver is sent twice | — | — | one credit |
| V5. A second fee eleven cycles after the first | 5,000 | 2,500 | what the issuer decides |

E2 is a product feature that nothing read here asks for. E1 is honest and would leave a common event of a card account out. E3 costs almost nothing beside choice D: the same record with another reason.

**Recommended: E3.** The generator decides which fees are waived. No cardholder asks, and no ground is given.

### Choice F. Where does a fee credit live, and what if it does not fit?

**One late fee for each missed statement.** Comment 52(b)(2)(ii)-1 reads the rule as barring "more than one fee … based on a single event or transaction". A payment that comes back can repeat the test of a statement: in the comment's example vii a payment for February is returned in March, one fee is allowed then, and none beside it. So a statement can be tested more than once and still brings at most one fee, whichever test charged it. By `payments.md` a cycle brings at most one fee too: of two missed minimums in one cycle the second is recorded and costs nothing. A fee can thus stand on the statement after the next one, and a missed statement can have none. The missed statement still names the fee. Its day and its cycle are read from where that area keeps them, the PAYMENT slot of the return, and are not assumed.

| | F1. A bit of STATEMENT `flags` | F2. Bytes on LEDGER | F3. A slot for each statement |
|---|---|---|---|
| Costs | one of five bits | the last eight free bytes | a slot kind of `C` places, no parameter |
| Day of the credit | nowhere | the last one only | in the slot |
| Written at intake | no: a cut statement does not change | one at a time | yes |

1026.7(b)(3) asks for the day. **Recommended: F3.** Place `j` of an account holds what was given back for its statement `j`, `C` being the statements per account.

| Case | Outcome |
|---|---|
| It comes before the due test of its statement, or in the window that ends the due day | it waits, and is applied directly after that test |
| The test is past and there was no fee | a waiver goes on waiting, because a returned payment can still bring the fee; if none comes it waits to the end of the run, and no money hangs on it. **A correction does not wait:** it gives back its interest, if it asks for any, and the statement counts as met |
| A second record with the same reason | no effect |
| **A correction after a waiver** | **taken.** The fee has gone back already; the correction gives back what followed from it (choice G) and its interest. The statement counts as corrected from then on |
| A waiver after a correction, or both in one window | the correction goes first. Nothing is left, so the waiver is marked and gives nothing |
| Nothing is left to give back | taken, and marked `NOTHING_LEFT` |
| A dispute has given back part of the fee | only the rest is credited |
| The fee was charged after the account's last cut of the run | credited, on no statement of the run. Interest that waits for a cut that never comes is not given back; the place shows it |
| Its statement's number is `C` or more, or it names another account | dead letter |
| The fee has been paid | credited; the balance may fall below 0. Paying that out belongs to the area for credit balances |

*Waiting.* A fee of 2,500 and its waiver, the waiver one window before the test, in its window, one window after, one cycle after: 0 each time. If an early record were refused: 2,500, 2,500, 0, 0.

*Correction after waiver.* In L6 the fee is waived on 27 February and the correction comes on 5 March.

| | The second record is ignored | It is taken |
|---|---|---|
| The fee of 2,500 | back | back, once |
| Interest of 2,442 | **stays** | back |
| A fee missed in May | 4,100, a repeat | 3,000 |
| The account in the eyes of later rules | missed | met |

### Choice G. What does a correction undo?

A wrong fee does not stay alone. It stands in the next balance, raises the next minimum, and turns the next fee into a repeat. 1026.10(c) wants "the charges imposed" by the late crediting back, not only the first.

**G1. The named fee only.** **G2. The issuer sends a correction for each fee.** **G3. The later fees are judged again.**

**G3 in full.** When a correction is applied, the account's tested statements are gone through in ascending order.

1. A corrected statement counts as met. Its kept fee is 0.
2. For each later statement its *required amount* is formed again by choice I, without what is wrong in earlier fees and without the interest that corrections gave back.
3. If the payments that counted at its test reach that amount, it counts as met and its kept fee is 0.
4. If not, its kept fee is the one the rules would have charged with that required amount: 3,000, or 4,100 if a kept fee stands on one of the six statements that the rules look at, and no more than the required amount. It is never more than was charged, and a missed statement that brought no fee gets none. A correction never charges.
5. The correction credits all fees charged less all kept fees, less what has been given back before.

It is the judgement that disputes make for an item found wrong: "A fee that falls away takes with it what it caused on every later statement". The two areas use one judgement, not two.

**Worked, at a rate of 0.** Statement 1 is cut on 2 February: 400,000, minimum 4,000, due 24 February. The issuer receives 4,000 on the 23rd, and it enters the stream on the 26th. The test fails: fee 3,000. Statement 2, closed 1 March: 400,000 + 3,000 − 4,000 = 399,000, minimum 3,990 + 3,000 = 6,990, due 24 March. Statement 3 closes on 1 April and is due on the 24th.

| Case | Paid by 24 March | Test of statement 2 | Statement 3: balance, minimum | Paid by 24 April; test of statement 3 | Correction: required then, kept fees, given back | Next statement |
|---|---|---|---|---|---|---|
| **N1.** Correction on 10 March | 3,990 | asks 3,960: met, no fee | 392,010, 3,920 | — | 3,000 | — |
| **N2.** On 26 March | 3,990 | asks 6,990: missed, fee 4,100 | 392,010, 3,920 | — | 2 required 3,960, met. Kept 0. **7,100** | — |
| **N3.** On 26 March | 3,959 | missed, 4,100 | 395,041, 6,950 | — | 2 required 3,960, missed by one cent. Kept 3,000, a first fee. **4,100** | — |
| **N4.** On 26 March | 0 | missed, 4,100 | 399,000, 6,990 | — | as N3: kept 3,000. **4,100** | — |
| **N5.** On 26 April | 3,990 | missed, 4,100 | 399,110, 8,091 | 3,920; missed, 4,100 | 2 required 3,960, 3 required 3,920: both met. Kept 0. **11,200** | 388,090, 3,880 |
| **N6.** On 26 April | 3,990 | missed, 4,100 | 399,110, 8,091 | 0; missed, 4,100 | 2 met; 3 missed 3,920, kept 3,000. **8,200** | 395,010, 6,950 |

In each case the account ends where it would have been had the 4,000 been credited in time. For N2: 400,000 − 4,000 − 3,990 = 392,010. N1 and N2 end alike, so the day of the correction does not decide. The same comparison was made by script for 200,000 random accounts at a rate of 0, with one or two late payments and two to nine cycles, and found no difference.

| What the cardholder is out | G1 | G2 | G3 |
|---|---|---|---|
| N2 | 4,100 | 0, if a second record comes | 0 |
| N3, N4 | 1,100: a first fee charged as a repeat | 1,100, or the whole fee goes back, 3,000 too much | 0 |
| N5 | 8,200 | 0, if three records come | 0 |

**With interest (L7).** L6 again; the cardholder pays 2,500 on 20 March. Statement 2 is 54,942 with a minimum of 5,491, so the test fails: a repeat fee of 4,100. On 26 March the correction comes with 2,442 of interest. Without fee and interest statement 2 is 50,000 and requires 2,500: met. Given back are 2,500 + 4,100 + 2,442 = 9,042, and 47,500 remain, which is 50,000 − 2,500. What stays is interest of the running cycle: 1,078 is charged on 1 April, where 968 would have been right.

**A waiver undoes nothing but its fee.** The fee was right, so a minimum that contained it was right, and comment 52(b)(2)(ii)-1.i.A allows a new fee when a minimum with an earlier fee in it is missed. In N2 with a waiver in place of the correction, 3,000 go back and the 4,100 stay: 396,110 on statement 3.

**A payment that comes back after its correction.** The correction said that the payment was in time. If it is returned later, the statement is not tested again and stays met, just as it does when the return comes first and the correction after it. The issuer gives up at most one fee. The alternative, a new test, would let the order of the two decide:

| Payment for statement 1, minimum 4,000 | Stays met | Tested again |
|---|---|---|
| Fee, correction, return | 0 | 3,000 |
| Fee, return, correction | 0 | 0 |
| Return, fee by the remade test, correction (the bank's mistake) | 0 | 0 |
| Fee, waiver, return | 0: a waived fee is the one fee of that statement | 0 |

**Recommended: G3.** It costs no further record and no byte.

### Choice H. Is a waiver always the whole fee?

| Case | H1. The whole | H2. An amount, at most the fee |
|---|---|---|
| Q1. Fee 2,500, waived | 2,500 | 2,500 if the record says so |
| Q2. A repeat fee of 4,100 is to become a first fee | impossible: 4,100 or nothing | 1,100 |
| Q3. A record for 5,000 on a fee of 3,000 | cannot be written | 3,000, and a mark |
| Q4. Two records of 1,500 for one fee of 3,000 | the first gives 3,000 | the second is a repeat: 1,500 |

**Recommended: H1.** It removes a class of misfits, and Q2 is what it gives up. It speaks of waivers only. What a correction gives back follows from choice G and can be part of a fee.

### Choice I. What does a statement still require after something was given back?

A fee credit is no payment. It lowers the balance and raises the open-to-buy. But a statement's minimum contains its fee and its interest in full: the greater of 2,500 and `balance / 100 + fee + interest`, and never more than the balance.

**I1. As printed.** **I2. As printed, but no more than is left of the statement.** **I3. The ordinary formula, applied to balance, fee and interest less what was given back of each.**

I3 needs no other formula and has no second wording. With `b`, `f` and `i` the statement's new balance, late fee and interest, and `b'`, `f'`, `i'` the same less what was given back:

- `f'` is the fee less what was given back of it;
- `i'` is the interest less the part of a correction's interest that falls on this statement. A correction for `j` fills the interest of statement `j + 1` first, then that of `j + 2`, and so on; `i'` is never below 0;
- `b'` is the balance less everything given back since the cut of what stands in it: fees charged before the cut, and interest;
- required is 0 when `b' <= 0`, and else the lesser of `b'` and the greater of 2,500 and `b' / 100 + f' + i'`.

Refunds and disputes take their part off in the same place: one required amount for a statement, not three.

*A fee of 3,000 goes back, no interest:*

| Case | Balance | Printed minimum | I1 | I2 | I3 |
|---|---|---|---|---|---|
| W1. An ordinary statement | 100,000 | 4,000 | 4,000 | 4,000 | 2,500 |
| W2. Only the fee was owed | 3,000 | 3,000 | **3,000, on an account that owes nothing** | 0 | 0 |
| W3. A large balance | 400,000 | 7,000 | 7,000 | 7,000 | 3,970 |
| W4. A small balance | 6,000 | 3,060 | 3,060 | 3,000 | 2,500 |
| W5. The fee stands on an earlier statement | 100,000 | 2,500 | 2,500 | 2,500 | 2,500 |

*Interest goes back too. Should it leave the minimum?*

| Case | Printed | Interest stays in | Interest leaves |
|---|---|---|---|
| X1. L6: balance 54,942, fee 2,500, interest 2,442, all back | 5,491 | **2,942**: who pays 2,500 is past due over interest that is already back | 2,500 |
| X2. Balance 400,000, fee 3,000, interest 7,000, all back | 14,000 | 10,900 | 3,900 |
| X3. The same, half the interest back | 14,000 | 10,935 | 7,435 |
| X4. Balance 5,950, fee 3,000, interest 2,950; the fee back | 5,950 | 2,950 | 2,950: no interest came back |

**Recommended: I3, with the interest.** The same reduced balance is what has to be paid to keep the grace period.

**The cap of the next fee is the required amount,** once, and not the printed minimum. Comment 52(b)(2)(i)-1 caps a fee at "the required minimum periodic payment due immediately prior to assessment of the late payment fee". A repeat fee, if nothing at all is paid:

| Case | Capped by the printed minimum | By the required amount |
|---|---|---|
| W1 | 4,000 | 2,500 |
| W2 | 3,000 | no test fails |
| W3 | 4,100 | 3,970 |
| W4 | 3,060 | 2,500 |

At the next close the formula takes the fees charged in the cycle less what was given back *of those*. The 3,000 of N2 lower the balance of statement 3, not its fee term.

**Nothing tells the cardholder before the next page** that less is required. Whoever pays the printed amount loses nothing.

### Choice J. Does a fee that was given back make the next one a repeat?

Comment 52(b)(1)(ii)-1.i counts a fee as imposed "even if the card issuer waives or rebates all or part of the fee". The higher amount needs an earlier *violation* of the same type.

**J1. Both kinds count. J2. Neither. J3. A waived fee counts and a corrected one does not.** Every minimum here is above 4,100.

| Case | J1 | J2 | J3 |
|---|---|---|---|
| R1. January's fee waived, March's payment missed | 4,100 | 3,000 | 4,100 |
| R2. January's corrected, March's missed; also when the correction comes in April | 4,100, resting on a payment that was in time | 3,000 | 3,000 |
| R3. January's waived, September's missed: eight cycles later | 3,000 | 3,000 | 3,000 |
| R4. January's waived and February's charged, March's missed | 4,100 | 4,100 | 4,100 |

**Recommended: J3.** For a waiver it is a permission that is used against the cardholder. For a correction it is an obligation and no kindness: no violation occurred.

### Choice K. The mark for a missed payment, interest on a waived fee, and the total of the year

**The mark.** `PAST_DUE` on a statement says that the test of the one before it failed.

**K1. It stays on the cut statement, and nothing else changes. K2. It stays there, and a corrected statement counts as met for every rule that asks. K3. The correction clears it.**

| Case | K1 | K2 | K3 |
|---|---|---|---|
| M1. Waived | missed | missed | missed |
| M2. Corrected before the next cut | mark set; counts as missed | mark set; counts as met | no mark |
| M3. Corrected after the next cut | the same | the same | **a cut statement changes** |
| M4. N2: statement 2 met once it is judged again | missed | met | two statements change |
| M5. After M3 a purchase is claimed after its approval's term, with no room left | the claim is contested, for a miss that never was | not contested on this ground | as K2 |

K3 breaks the invariant that a cut statement never changes, and those that tie the mark and the fee to the test as it was made. K1 lets a wrong mark decide something: chargebacks reads it as an account not "in good standing".

**Recommended: K2.** *Counts as missed* is a function of the table: a statement was tested, is not corrected, and its payments did not reach the required amount when judged again as in choice G. It is asked of the test and not of the fee, because with fee amounts of 0 a miss costs nothing.

| Reader of the mark, on the tree or in a draft | What it reads from now on |
|---|---|
| The repeat amount (`../rules/rules-design.md` §6.6) | kept fees (choice J) |
| V20, V24, V25; VI3 of interest; the checks of mark and fee in `payments.md` | the mark, the mark for a minimum found missed by a return, and the fee, all as the test left them; they judge the test, not its justice |
| The judgement of disputes | the same judgement as choice G |
| Chargebacks: a late claim is honoured if the account did not miss its last tested minimum | *counts as missed*, in place of the mark |
| The page | the mark as printed at the cut. The page that shows a correction says that the payment was in time |
| Interest, the second rate, refunds, credit balances, account changes, the front of the path, tokens, entry limits | none reads it |

**A stated departure.** Comment 5(b)(2)(ii)-2 lists what treating a payment as late includes: a penalty rate, a report to a credit bureau, any fee, collection, the loss of benefits. Under K2 none of these follows from a corrected miss. What stays is a word on a statement that was delivered before the correction, and in the table. The clause speaks of the 21 days after delivery, and the card year's due days lie up to four days beyond them, so it does not reach every case; the departure is stated for all. 1026.5(e) excuses a disclosure that a later event makes inaccurate. Whether finding an old mistake is such an event is for the specialist.

**Interest on a waived fee.** The fee was owed until its waiver and bore interest where the cycle was charged.

| Fee and time at 24% | Interest that stays |
|---|---|
| 3,000 for 30 days | 59 |
| 4,100 for 30 days | 80 |
| 3,000 in a cycle free of interest | 0 |
| 3,000 waived on the day it is charged | 0 |

**Recommended: it stays,** as interest on a refunded purchase does. Against the cardholder, and small. After a correction it can be part of the stated amount.

**The year.** The total of the year keeps a fee that was given back, and the credit stands among the credits. A fee of 2,500 in February and its waiver in March: February's page shows 2,500 for period and year, March's 0 and 2,500, with a credit of 2,500. Comment 7(b)(6)-5 allows this and the opposite. **Recommended: keep it,** as disputes does.

### Choice L. The amounts of the late fee

**The defaults** are 3,000 and 4,100. `../rules/rules-design.md` §13 says what is established of the amounts printed in 1026.52(b)(1)(ii) and what is not. Two things can be added. The yearly notices for 2025, 2026 and 2027 do not mention penalty fees, although (b)(1)(ii)(D) says that those amounts are adjusted each year. And all these amounts are safe harbours: (b)(1)(i) allows an issuer a fee based on its costs.

| Late payment over a minimum of | 3,000 and 4,100 | 3,200 and 4,300, today's print for small issuers |
|---|---|---|
| 5,000 | 3,000, repeat 4,100 | 3,200, repeat 4,300 |
| 4,200 | 3,000, repeat 4,100 | 3,200, repeat 4,200 |
| 3,100 | 3,000, repeat 3,100 | 3,100, repeat 3,100 |
| 2,500 | 2,500 | 2,500 |

**Recommended: they stay,** as defaults of the card year and not as today's limits. The notices do not change that: they neither confirm nor replace $30 and $41.

**A ceiling.** Two run settings, one for the first fee and one for a repeat, by default 3,000 and 4,100. A start whose fee amounts are above them is refused before anything is written.

| Fee amounts | Ceilings | Start |
|---|---|---|
| 3,000 and 4,100 | default | runs |
| 3,001 and 4,100 | default | refused |
| 0 and 0 | default | runs |
| 3,200 and 4,300 | 3,200 and 4,300 | runs |

It is a **house ceiling and not a legal one**: whoever sets the fee can set the ceiling, and it guards against a slip only. **Recommended: yes.** It is cheap, and it tests nothing new.

### Choice M. Who checks the page?

**M1. Worked examples only. M2. The oracle writes whole pages too. M3. The oracle gives the figures,** and the wording is held to worked examples.

A page is made from a table that is already compared byte for byte. What can still be wrong is what the renderer works out: the lists, the totals of the year, the estimates. M2 also makes two authors agree on spaces.

**Recommended: M3.** For each statement both programs write one plain list: each item with its day and amount, the totals, months, costs and the 36-month payment. The two lists are compared at the end of a run and at every barrier the run already compares.

## 5. Recommended First Slice

One rules version: A2, B1, C3, D3 with bounded interest, E3, F3, G3, H1, I3, J3, K2, L, M3.

**It claims** record kind 22, one slot kind, and two run settings for the ceiling. No response code, no flag bit, no byte of an existing slot kind.

**No change to the engine and no new operator.** `card.edge` checks the address, `card.issuer` writes the new slot inside bytes `0..32` that it owns, and settlement's list of addressed slots has to hold the new kind.

**No change into it during a run.** A slot kind changes `slot_count`.

**It can be split.** The fee credits and the page do not need each other. The fee credits come first: they can break something, while a page is a function of a finished table.

**Record.** `FEE_CREDIT`, sent by the issuer, addressed to place `j` of the account. The payload has the `account_slot`, the reason (1 waiver, 2 correction) and an interest amount, `0 ..= MAX_AMOUNT`, which must be 0 for a waiver. An unknown reason, or interest on a waiver, is a dead letter.

**Slot.** At intake: received, one bit for each reason, and the interest asked for (4 bytes). By settlement, 24 bytes: a state and marks; the fee waived (2) with day and cycle; the fees given back by the correction (4) with day and cycle; the interest given back (4) with day and cycle. The three can fall on three days, and each is a line of its own on a page. Offsets are for the design text.

**Settlement.** For each account: approvals, payments and their returns, refunds, disputes, then the places that can be applied, in ascending order, corrections before waivers. The closed days follow, each with its due tests and its close. A record that waited for a test or a fee is applied directly after it, and one that waited for a cut as the first event of the new cycle. Open-to-buy comes last. The day of a credit is the day its window ends or, for one that waited, the day of what it waited for.

**Interest.** A credit lowers the balance from its day on. In a cycle free of interest it changes no sum.

**Generator.** Draws under concern numbers of their own, so that no purchase moves. Of 1,000 late fees 200 are waived, 3 to 25 days after the charge. Of 1,000 payments that would have been in time, 10 are held up and stand in the stream 1 to 3 days after the due day. Each is followed by a correction: six in ten in the next billing cycle and before its due day, three in ten in it and after its due day, one in ten a cycle later. The interest is what was billed until then. All these numbers are the card year's own.

- **A payer who knows of the credit is needed.** Cardholders otherwise pay what the page prints, and then no test ever meets the required amount of choice I. One in two accounts with a fee credit pays the required amount, one in ten one cent less.
- A record that would fall after the end of the range is not written and is counted in the manifest.

**Invariants that change or are added**

- The balance of an account, of each statement and of the current cycle also subtracts the fee credits of that time, fees and interest.
- *One judgement.* At a clean barrier the fees given back, by places and by disputes, are the fees charged less the kept fees, with a waived fee kept at 0 here. Kept fees come from the table alone, by choice G.
- For every statement `k`, the interest given back by places `k` and later is at most the interest billed after `k`.
- Of each place: no more interest than was asked for; `CAPPED` exactly when it is less; nothing credited without a record.
- A correction waits only for a test that has not been made, and its interest for a cut that has not been made. A waiver waits only while its statement has brought no fee.
- Every late fee is, when charged, at most the required amount of its statement; and there is at most one for each missed statement and one for each cycle.
- A cut statement does not change.

**What no check can see**

- *That a payment was credited late.* A stamp in the payment could not be checked, so none is asked for and none moves money. The correction puts another word in its place: the issuer's. Nothing in the stream confirms it. For the fees the harm is small, because the table fixes the amounts and they go back once.
- *That the stated interest is right.* Inside the bound the amount is the issuer's unchecked word. A correction can return less than was wrong, or all interest since, rightly charged or not.
- *Late crediting that the issuer does not admit.* 1026.10(c) binds it all the same.
- *Who wrote the record.* Records carry a checksum and no signature. A forged stream can waive every fee, and return all interest after a statement. The loss is bounded by what was charged.

**What is given up**

- The contents listed in §3 as never shown.
- After a correction, the interest of the running cycle (L6, L7).
- Waivers in part, waivers of interest alone, and taking a waiver back.
- A new test for a payment that was corrected and then returned.
- Word to the cardholder, before the next page, that less is required.

**Which sentences fall.** `../rules/rules-design.md` §6.5, "No payment that is credited is therefore credited late", gets the exception of a correction; §6.6, "There is no waiver and no reversal", and house rule HR-34 end at the version before; §6.4's list of what is left out becomes that of §3; gaps 5 and 7 of `regulation-z-gaps.md` are closed or restated. A payment taken out of turn keeps its fee, as there: only a correction gives it back.

### What the neighbours need

- **From payments (`payments.md`), which lands before this area:** each payment with the day of its credit, and a return with its day, as two items on the page: the credit, and a line `Returned payment` with the day of the credit it takes back. For choice G, which payments counted at a statement's test, also behind missing TICKs, and which fee a return charged. The PAYMENT slot of that draft holds all of this. One need is not in it: **a corrected statement is not tested again.** In the other direction, that draft leaves a return that was the bank's mistake to a correction; the definition above covers it.
- **From disputes:** one judgement of later fees for both areas. A dispute gives back what is left, and says for its interest which statement first billed it.
- **From refunds:** the reduced balance `b'` is one figure. Old parts of refunds come off in it, and the bound at 0 is applied once, at the end.
- **From the second rate:** the interest of a statement is the sum of its two balances. The page prints what `second-rate.md` lists: for each balance its rate, sum of daily balances, interest and its year; the amount and date that keep purchases free of interest. For deferred interest it prints the last day to pay it off, in the first block and on every statement of the offer ((b)(14)), and the balance and its accrued interest under names of their own, apart from interest charged. The estimate needs the cycles an offer has left. When late crediting carried a payment over an offer's last day, the accrued interest is billed on a statement like other interest, so a correction can give it back within the same bound. A corrected late fee stands in the standard balance; interest given back is taken from the standard balance first.
- **From account changes:** a moved due day is simply printed. A change that needs a notice would make (b)(7) due; none is planned.
- **From credit balances:** a fee credit after payment is one more way into credit. Nothing else.
- **From chargebacks:** it reads *counts as missed* and not the mark.

## 6. The Attack That Lands with It

| Edge | Cases |
|---|---|
| Restart | killed with a record waiting for its test, and with interest waiting for its cut; between the first wrong fee and the correction that must find the second |
| Repeat | the same reason in the same window, a later one, a later cycle; waiver then correction, correction then waiver, both in one window |
| Order | a correction on each side of the next due day and of the one after; the end of the account must be the same |
| Amount | paid one cent below the required amount, equal to it, one above; a repeat that becomes a first fee; a fee cut to its cap; fee amounts of 0 |
| Interest | without a fee; one cent above the bound; two corrections with overlapping ranges in both orders; before the next cut |
| Neighbours | a fee given back in part by a dispute and then corrected; a payment corrected and then returned, and the other way round; a payment returned and its fee waived; a return's fee corrected, with a second minimum missed in the same cycle; a late claim on a corrected account |
| Places | statement `C − 1` and `C`, for the last account of the table too; a fee after the last cut |
| Pages | a balance of 0, a credit balance, a purchase in parts across a cut, 29 and 30 months, a tie of half a cent, a 36-month payment one cent below the minimum and equal to it, a statement with an offer |

It brings a failure that nothing before it has outside disputes: one record that changes the outcome of tests made cycles ago, through a chain that a restart can cut in the middle.

**How it could pass while the feature is wrong**

1. **No image holds a waiting record.** *Prevention:* waivers and corrections before their test, a kill aimed between, and a floor for compared barriers with one waiting.
2. **The second fee never arises.** If corrections come before the due day, or balances are small, G1 and G3 agree. *Prevention:* floors for a correction that lowers a later fee to 0, for one that turns a repeat into a first fee, and for one across two due tests.
3. **The required amount is never met exactly.** *Prevention:* the payer who knows, and floors for a test on which I3 differs from I2 and for a fee capped by the required amount.
4. **Both programs share a reading.** *Prevention:* the tables of choices C, D, G and I, worked before either program exists.

Planted defects to be caught: a fee credit added to the payments; a correction that returns the named fee only; a later fee judged with the printed minimum; a repeat that stays one after its cause is gone; the interest bound taken for each place alone; a waiting record applied at each step; a correction refused because the place holds a waiver; the 1% taken before the interest in an estimate.

## 7. Questions for Julian and the Specialist

Each can be answered yes or no. *Reversing* means after the version has landed; a change of results needs a new rules version in every case.

| # | Question | Recommended | Rests on | Reversing costs |
|---|---|---|---|---|
| 1 | Does the full statement become a page of its own, printed from this version on (A)? | Yes | recorded texts never move | cheap: text only |
| 2 | Do sellers appear by number, without name and place, for good in generated streams (B)? | Yes, a departure from (b)(2) | no invented fact | cheap for an invented name; expensive for one carried in the clearing |
| 3 | Does the page carry the warning and the estimates, by the account's own formula and with half a cent rounded up (C)? | Yes | 1026.7(b)(12), appendix M1; the tie is a house rule | cheap: text only |
| 4 | Is the address for billing errors left out for good? | Yes, a departure from (b)(9) | there is no mail and no office | cheap |
| 5 | Is the counselling number left out for good? | Yes, a departure from (b)(12)(i)(E), (iv) | it needs real, approved organizations | cheap |
| 6 | Does the second program check the page's figures and not its wording (M)? | Yes | the project's way of proof | cheap |
| 7 | Does a payment's place in the stream stay its moment of receipt, whatever its stamp says (D)? | Yes | comment 10(a)-2, with arrival taken as receipt: house rule | expensive: every fee and all interest |
| 8 | **Do the rules "no waiver" and "no reversal" fall, for a record that the issuer sends (D, E)?** For and against below | Yes | 1026.10(c) for the reversal; practice, without a source, for the waiver | moderate: one record |
| 9 | Does a correction also undo the later fees that the wrong one caused (G)? | Yes | "the charges imposed", 1026.10(c); cases N1 to N6 | cheap in bytes, changes fees |
| 10 | May a correction give back interest, in an amount the issuer states and the rules only bound (D)? | Yes | 1026.10(c), "finance or other charges"; the bound is a house rule | moderate |
| 11 | Also where no late fee was charged (D, L8)? | Yes | the same words | cheap |
| 12 | Is a correction taken after the same fee was waived (F)? | Yes | without it a kindness costs the cardholder 2,442 in L6 | cheap |
| 13 | Is a waiver always the whole fee (H)? | Yes | house rule | moderate: an amount in the record |
| 14 | Does a record that comes before the due test wait for it (F)? | Yes | order must not decide | moderate |
| 15 | Does a fee given back leave the minimum of the statement that billed it (I)? | Yes | no source read says so; W1 and W2. Comment 52(b)(2)(ii)-1.i.A allows a minimum with a *rightly* charged earlier fee | cheap in bytes, changes fees |
| 16 | Does interest given back leave it too (I)? | Yes | X1 | cheap in bytes, changes fees |
| 17 | Is the next late fee capped by the required amount and not by the printed minimum (I)? | Yes | comment 52(b)(2)(i)-1, read for a reduced minimum | cheap in bytes, changes fees |
| 18 | Does a waived fee still make the next one a repeat (J)? | Yes, against the cardholder | comment 52(b)(1)(ii)-1.i allows it | cheap in bytes, changes fees |
| 19 | Does a corrected fee not count toward a repeat (J)? | Yes, it does not count | no violation occurred | cheap in bytes, changes fees |
| 20 | Does the mark stay on a cut statement, while a corrected statement counts as met for every rule (K)? | Yes, a departure from comment 5(b)(2)(ii)-2 as far as the word stays | a cut statement never changes | the mark: expensive. The rule: cheap |
| 21 | Does interest on a waived fee stay charged (K)? | Yes, against the cardholder | house rule, as for refunds | moderate |
| 22 | Does the year's total of fees keep a fee that was given back (K)? | Yes | comment 7(b)(6)-5 allows either | cheap: text only |
| 23 | Does a corrected statement stay met when its payment later comes back (G)? | Yes, for the cardholder | house rule; one fee for one event | cheap |
| 24 | Do the default fees stay $30 and $41, not claimed as today's limits (L)? | Yes | the text before the vacated rule; the notices for 2025 to 2027 say nothing of these amounts | cheap: two parameters |
| 25 | Is a start refused when its fee amounts are above a house ceiling (L)? | Yes | house rule, no legal limit | cheap |

**Question 8, for and against.** The rules say today that a late fee is never waived and never reversed.

*For.* The reversal was refused because money would rest on a time stamp that nothing can check, and because the due day would be needed on the account's record. Both are answered: a stamp still moves nothing, and the correction names the statement, which holds its due day. 1026.10(c) orders the credit. The refusal of a waiver had no source; it was simply not modelled.

*Against.* The unchecked word has moved and has not gone. It is now the issuer's, for whether there was a mistake and, inside a bound, for the amount of interest. The final proof can show that such a record is applied exactly once and to the cent, never that it was deserved. A yes to the fees alone, with a no to question 10, keeps every amount fixed by the table, and leaves 2,442 of 4,942 with the cardholder in L6.

**For the specialist first:** 20, because it is a departure that touches how lateness is recorded; 15 to 17, because no source read settles them outright and they decide fees; then 10. For 8, what share of late fees an issuer gives back, and whether it does so in part, would replace two invented numbers.

**Not established.** Which penalty-fee amounts apply since the vacatur. How the samples G-18(A) to (D) look.
