---
node: card-year
---

# Decision: A Complete Statement, and Giving Back a Late Fee

**Status: draft for decision. Nothing described here is built, and no option is chosen until Julian chooses it.**

## 1. Context

A periodic statement is the one paper a cardholder gets. Regulation Z lists what stands on it. The card year's statement carries a part of that list, and names what it leaves out (`../rules/rules-design.md` §6.4, `regulation-z-gaps.md`): who sold each purchase, each single payment with its day, an address for complaints, and the warning about paying only the minimum.

A second gap concerns money. A late fee, once charged, stays (`../rules/rules-design.md` §6.6). An issuer in practice gives one back on request, and 12 CFR 1026.10(c) obliges it to when its own slowness in crediting a payment caused the fee.

The two belong together because a fee that is given back is a credit, and a statement has to show each credit with its amount and its day.

Words are used as the leaves define them: *leg*, *intake*, *window*, *settlement step*, *approval*, *due test* and *current cycle* in `../rules/rules-design.md` §1.1, *barrier* in its §7. A *slot* is a 64-byte place in the table. These are added:

| Word | Meaning |
|---|---|
| Page | The full text of one statement, of many lines, as this draft proposes it. The *line* is the one-line text that exists (`../proof/proof-design.md` §2) |
| Missed statement | The statement whose minimum payment was not met. Its late fee is charged in the cycle after it and stands on the *next* statement |
| Waiver | The issuer gives back a fee that it was entitled to charge |
| Correction | The issuer gives back a fee, and perhaps interest, that it should not have charged, because it credited a payment late |
| Fee credit | Either of the two |
| Left of a statement | Its new balance less what has been given back of it since it was cut, at least 0 |

**What published text says**

| Source | State | What it settles |
|---|---|---|
| 12 CFR 1026.7(b)(1) to (14), and its comments | opened and read | The list of contents. §3 goes through it paragraph by paragraph |
| 12 CFR 1026.8(a), (c); comments 8(a)-1 to -8 | opened and read | A purchase is identified by amount, date, the seller's name, and the city and state or country. The place may be left out for internet, mail and telephone orders. An issuer that lacks some of this does not violate the section if it keeps procedures to obtain it and treats a question about it as a billing-error notice |
| 12 CFR 1026.10(a) to (d), (f); comments 10(a)-1, -2, 10(f)-3 | opened and read | A payment is credited as of the date of receipt, which is when it reaches the creditor. For a payment authorized on the creditor's website that is the day the cardholder authorizes it (comment 10(a)-2.iv). If late crediting caused a finance or other charge, the charge is credited "during the next billing cycle" (10(c)) |
| 12 CFR 1026.5(b)(2)(ii)(A)(2) and comment -2 | opened and read | A minimum payment received within 21 days of the statement is not treated as late for any purpose |
| 12 CFR 1026.52(b) with comments, the issue of 2026-12-22 and that of 2024-05-01 | opened and read | The amounts of a late fee (choice L). A fee counts as imposed "even if the card issuer waives or rebates all or part of the fee" (comment 52(b)(1)(ii)-1.i) |
| Comment 7(b)(6)-5 | opened and read | When a fee of an earlier period is waived or reversed, the issuer may lower the year-to-date total and need not. The total of the current period must not change |
| 12 CFR 1026, appendices M1 and M2 | opened and read | How to estimate the time and cost of repayment |
| 12 CFR 1026, appendix G, samples G-18(A) to (D) | **not read.** The samples are pictures in the electronic text | How a statement can look. Nothing here claims to follow them |
| Transaction Processing Rules (Mastercard), 9 June 2026: rule 3.13.1 and the places that name data element 43 | read in part, in their own text | A receipt carries the merchant's trading name, city, state and country, as the clearing message carries them |
| Federal Register notices 89 FR 95080, 90 FR 57890 and 91 FR 80837, the yearly adjustment of Regulation Z amounts | **not opened.** Only titles, dates and abstracts were seen | They may say which penalty-fee amounts apply since 2025 (choice L) |

The regulation's text is the eCFR issue of 2026-12-22 (`../card-year-design.md` §8). **None of these says how often issuers waive a fee, or on what grounds, and no other source was searched for it.** Every rate of that kind below is the card year's own.

## 2. Criteria

In the project's order; the first two are gates.

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier rules versions keep every byte and every text.** The recorded texts of versions 1 and 2 (`gym/card-year/fixtures/golden/statements.txt`, `fixtures/payments/statements.txt`) must not move, nor what later versions print.
- **K1, no money disappears.** Each fee credit, whatever is wrong with it, has one stated outcome.
- **K2, money rests on nothing that cannot be checked.** Where it rests on someone's word, the record says whose.
- **K3, an attack that can fail lands with it.**
- **K4, no invented fact.** A line that a reader could take for evidence must follow from the stream.
- **K5, state bounded by the run parameters.**
- **K6, room.** A record reaches one slot, and an operator writes only bytes it owns.

| | Unused at rules version 5 | Expected unused once versions 6 to 12 have landed | Needed here |
|---|---|---|---|
| Record kinds | 7 and up | 12 or 13 and up: advice, reversal, two for disputes, one for refunds, at least one for tokens. The versions planned after 12 want some too | **one** |
| Response codes | 6 to 14 | 11 to 14 | none |
| STATEMENT bytes | `56..64` | **none**: interest takes the last eight | none |
| STATEMENT `flags` | bits 1 to 7 | bits 3 to 7: interest has 1, disputes 2 | none |
| LEDGER bytes | `28..32`, `40..48`, `57`, `60..64` | `28..32`, `60..64` | none; `32..40` fall free (choice C) |
| APPROVAL, AUTH | see `../rules/rules-design.md` §12 | — | none |
| Slot kinds | — | approvals, refunds, disputes and tokens have their own | **two** |
| Run parameters | — | — | **one** |

The middle column is read from drafts and plans, not from built versions.

## 3. What the Regulation Asks For, Line by Line

*Today* is rules version 5. *On the way* is what the planned versions 6 to 12 add. The last column says what a missing item needs: **text** (the facts are in the table), a **computation**, **state** (the table has to keep more), or a **fact** the synthetic world does not have.

| 1026.7(b) | Asks for | Today | On the way | Still missing | Needs |
|---|---|---|---|---|---|
| (1) | Previous balance; a credit balance shown as one | yes, a credit as a negative number | — | the word "credit" | text |
| (2), with 1026.8 | Each purchase: amount, date | only their sum and number | — | the list. Amount and time stand in the approval | text |
| | the seller's name; city and state | the merchant's number, in the approval | — | name and place | **fact** |
| (3) | Each credit: amount and date | payments as one sum | refunds (9) and dispute credits (11), each from a slot of its own | each payment with its day | **state** |
| (4) | Annual rate, and the balances it applies to | no interest | interest (8) shows it | — | — |
| (5) | Balance subject to interest | no interest | the sum of daily balances (8) | an explanation of the method. Its name suffices with a toll-free number behind it | the explanation: text. The number: **fact** |
| (6)(i) | Charges grouped together, near the transactions | everything on one line | the same | the grouping | text |
| (6)(ii) | Interest of the period and of the year, by type of transaction | no interest | both (8); there is one type | — | — |
| (6)(iii) | Fees of the period, each one, and of the year | yes, from version 3 | — | the heading | text |
| (7) | Summary of a change in terms | never due: no term of an account changes | the same | — | — |
| (8) | Date by which to pay to avoid interest | no interest | yes (8) | — | — |
| (9) | Address for notices of billing errors, here or on a statement of billing rights | no | disputes (11) take notices as records | the address | **fact** |
| (10) | Closing date, new balance | yes | — | — | — |
| (11)(i) | Due date, the same day each month; amount of the late fee; any penalty rate | yes; the greatest fee; there is no penalty rate | — | — | — |
| (12)(i) | Warning; time and cost at the minimum payment; payment, cost and saving at 36 months | no | — | all of it | text and a **computation** |
| (12)(ii) | Another warning when the minimum never pays the balance off | no | cannot arise: the minimum contains the interest and 1% (8), up to the greatest amount of a record | — | — |
| (12)(i)(E), (iv) | A toll-free number through which at least three approved counselling organizations can be learned | no | — | the number and the service behind it | **fact** |
| (13) | Due date on the front of the first page, late fee and rate close to it; new balance, minimum and the warning close together | not claimed | — | the order of lines. "Front page" has no meaning for a text | text |
| (14) | Deferred interest | never due: there is none | — | — | — |

**So completeness needs no byte of STATEMENT.** One item needs state (the payments), one a computation, six only text, and four facts that would have to be invented: names and places, the address, the number behind (5) and the number behind (12).

## 4. The Choices

The choices have letters. The numbered questions of §7 are for Julian and the specialist. Amounts are cents unless a dollar sign stands before them.

### Choice A. Where does the fuller text go?

**A1. Longer line.** The statement's line goes on with more items.
**A2. A page.** At this rules version `report statements` prints a page per statement. At earlier versions it prints the line, as today.
**A3. A switch.** `--page` prints pages for a stream of any version.

| | A1 | A2 | A3 |
|---|---|---|---|
| Recorded texts of versions 1 to 5 | stay, as only this version's line grows | stay | stay, but each version now has two texts |
| A list of purchases | no: a line cannot hold one | yes | yes |
| Grouping of (6) and (13) | no | yes | yes, with gaps at early versions |
| Costs | small | a renderer | a renderer that must be right for every version |

**Recommended: A2.** It follows the rule that a stream prints what its version defines. No slot, no digest and no egress byte depends on the page; it is a function of an exported table and the manifest.

The page, for an account whose payment of $1,000.00 arrived two days late (case L6 of choice E):

```
STATEMENT OF ACCOUNT 17, CYCLE 2, 2028-02-02 TO 2028-03-01
Payment due date                2028-03-24
Late fee                        up to $41.00 if the minimum is not received by then
Annual percentage rate          24.00%
New balance                     $549.42
Minimum payment due             $54.91
Minimum Payment Warning: If you make only the minimum payment each period, you will
pay more in interest and it will take you longer to pay off your balance.
  Paying only the minimum, with no more charges: about 3 years, $730.96 in total
Previous balance                $1,000.00
PURCHASES
  2028-02-04  merchant 417  category 5411                      $500.00
PAYMENTS AND CREDITS
  2028-02-26  payment 1                                      -$1,000.00
FEES
  2028-02-24  late fee                                          $25.00
  Total fees for this period    $25.00
INTEREST CHARGED
  Interest on purchases         $24.42
  Total interest this period    $24.42
2028 to date: fees $25.00, interest $24.42
Balance subject to interest     $37,150.00, the sum of the daily balances
  Average daily balance (including new purchases)
LEFT OFF: sellers' names and places, an address for billing errors, a telephone number
```

The lines add up: 1,000.00 + 500.00 − 1,000.00 + 25.00 + 24.42 = 549.42. The wording of the warning is prescribed; the rest is a proposal for the design text.

**Which image makes a page.** Everything a page lists can be found again in any later image, with one exception. A purchase cleared in parts on both sides of a cut keeps its total and what its latest cycle posted, so an older page cannot list its earlier part. The page then prints a line `parts of purchases completed later`, with the difference between the statement's `purchases` and the items listed. An image committed directly behind the cut has no such line. The sums always close, and the page says what it does not know.

### Choice B. What stands in place of a seller's name?

**B1. The merchant's number and category**, and the sentence that this world has no names.
**B2. A name made from the number** by a fixed rule, such as "Seller 417, Town 9".
**B3. A directory of merchants** beside the stream, with invented names and places, its hash in the manifest.
**B4. The name in the clearing record**, as the network's message carries it, with the text kept in the side store for long values.

| | B1 | B2 | B3 | B4 |
|---|---|---|---|---|
| Costs | text | a rule | a file, a manifest line, a check | room in a record and an operator that takes tickets; the largest |
| What it tells that the number does not | — | nothing | nothing: the generator invents both | nothing for generated streams; the true name for converted ones |
| What a test can attack | a wrong number on a line | the same | a missing or exchanged directory | a lost name |
| K4 | keeps | breaks: it looks like a fact | breaks | keeps, once a real source feeds it |

Under B2 and B3 the paragraph would look met and would not be. 1026.8(c)(1) forgives an issuer without the name only if it can obtain it, and nobody here can.

**Recommended: B1, and left out for good.** B4 is the right form if real clearing messages are ever converted into a stream.

### Choice C. Each payment with its day

The day is not optional. It may be left off only when a delay in crediting costs nothing (1026.7(b)(3)), and from version 3 on it can cost a fee, from version 8 on interest.

**C1. Keep the sum,** and state the gap.
**C2. A slot of its own for each payment.** `P` places per account. The record keeps its kind and its number, and is addressed to its place instead of the LEDGER slot.
**C3. Read them from the stream.** The report reads `ingress.bin` beside the table and works out which payments counted, and when.

| | C1 | C2 | C3 |
|---|---|---|---|
| Costs | none | a slot kind and the parameter `P`; the address of a payment changes at this version; the table of a year grows by under 2% | the report repeats the rules of intake |
| The statement follows from the books alone | yes | yes | no |
| Payments out of turn | at most five behind are still credited; one further behind is lost | **any order is credited** | as C1 |
| Freed | — | LEDGER `32..40`, at this version and later | — |
| What it lets a test attack | — | a payment lost, doubled, or dated wrongly, each seen by itself | the report against the table |

The rules refused a slot kind for payments, because it stores every payment and enlarges every table (`../rules/rules-design.md`, decisions, "Address of a payment"). That was right while no text needed the single payment. Refunds and disputes have since taken the same way.

`P = 2 × C + 8` by default, with `C` the statements per account. The generator makes at most two payments for each statement, so no generated stream needs more than `2 × C`; the eight are for edited ones. The set `year` has 12 statements per account and so 32 places, beside 2,048 approvals.

Where the outcomes differ, for payments of 10,000 numbered in the order the cardholder made them:

| Case | C1 | C2 |
|---|---|---|
| P1. All arrive in turn | credited | credited |
| P2. Number 4 arrives after number 7 | credited | credited |
| P3. Number 4 arrives after number 10 | **lost: 10,000 never credited**, and a fee if it was the minimum | credited on the day it arrives |
| P4. Number 4 arrives twice, with another amount the second time | the first counts | the first counts |
| P5. Number 32, with 32 places (0 to 31) | credited | **dead letter, not credited** |

P5 is the price: the record stands in the dead letters, and a real issuer has no such limit.

**Recommended: C2.** It gives the statement its list and removes the one case in which an accepted payment disappears.

### Choice D. The warning and the estimates

**D1. Leave them out,** stated.
**D2. The warning sentence only.**
**D3. Warning and estimates,** computed when the page is written and stored nowhere.

D2 is worth little: the clause is about the numbers. D3 needs only the new balance, the rate and the formula of the minimum payment. It is integer arithmetic, and appendix M1 leaves enough freedom to state it exactly:

- Months are equal, a twelfth of a year. Interest of a month is `balance × rate / 120,000`, rounded to the nearest cent, with the rate in hundredths of a percent.
- The payment at the end of a month is the greater of 2,500 and 1% of the balance (truncated) plus that month's interest. When that covers the balance with its interest, exactly this is paid and the count ends.
- No purchase, no fee, no grace period, every payment on time. M1 permits each of these assumptions.
- Below 24 months the time is given in months, else in whole years, half a year rounded up (comment 7(b)(12)(i)(F)-1 turns 2 years 6 months into 3 years).
- The payment for 36 months is the smallest number of cents that pays the balance off in 36 such months. Its cost is 36 times that, and the saving is the difference of the two costs.
- The 36-month part is left out when the first estimate, as rounded, is 3 years or less, or when that payment would be below the minimum due. All of it is left out when the minimum pays the whole balance. The exemption after two cycles paid in full is an option for the issuer and is not used.

**Worked by hand, a balance of $200.00 at 24%.** Interest is 2% a month. 1% of the balance and the interest stay under 2,500, so every payment is 2,500 but the last:

| Month | Balance | Interest | Payment | Left |
|---|---|---|---|---|
| 1 | 20,000 | 400 | 2,500 | 17,900 |
| 2 | 17,900 | 358 | 2,500 | 15,758 |
| 3 | 15,758 | 315 | 2,500 | 13,573 |
| 4 | 13,573 | 271 | 2,500 | 11,344 |
| 5 | 11,344 | 227 | 2,500 | 9,071 |
| 6 | 9,071 | 181 | 2,500 | 6,752 |
| 7 | 6,752 | 135 | 2,500 | 4,387 |
| 8 | 4,387 | 88 | 2,500 | 1,975 |
| 9 | 1,975 | 40 | 2,015 | 0 |

The page says 9 months and $220.15, and nothing about 36 months.

**A balance of $5,000.00 at 24%.** The first month's interest is 10,000 and 1% is 5,000, so 15,000 is paid and 495,000 is left; the second payment is 14,850, and 490,050 is left. Each payment takes off its month's interest and 1%, so the balance falls by 1% a month and no faster. That ends when 3% of the balance is less than 2,500, in month 180 at 82,772. From then on 2,500 is paid, and month 234 pays the last 2,013. That is 19.5 years, printed as 20 years, and $13,888.81 in total. For 36 months the payment is $196.17, the cost 36 × 196.17 = $7,062.12, the saving $6,826.69. The first two months, the 180th and the last were followed by hand; the whole run was made with a short script. The closed formula of appendix M2 gives a payment of $196.16, one cent less and far inside the tolerance of 10%.

| Balance | Rate | Months | Printed | Cost | 36-month payment | Printed? |
|---|---|---|---|---|---|---|
| $200.00 | 24% | 9 | 9 months | $220.15 | $7.85 | no |
| $650.00 | 24% | 38 | 3 years | $926.65 | $25.51 | no: 3 years or less |
| $1,000.00 | 24% | 74 | 6 years | $1,887.15 | $39.24 | yes, saving $474.51 |
| $1,000.00 | 12% | 52 | 4 years | $1,283.49 | $33.22 | yes, saving $87.57 |
| $5,000.00 | 24% | 234 | 20 years | $13,888.81 | $196.17 | yes, saving $6,826.69 |

**Recommended: D3.** With a second interest rate the estimate must use each rate for its part of the balance (M1(b)(2)); that extension belongs to the version that brings the rate.

### Choice E. When late crediting caused a charge

A payment's place in the stream is its moment of receipt (`../rules/rules-design.md` §6.5). Taken at its word, no credited payment is ever credited late, and 1026.10(c) has nothing to act on. What remains is what a stream cannot know: the payment reached the issuer in time, lay in a mail room or in a file, and entered the stream after the due day.

**E1. Position decides and a fee stands,** as today.
**E2. The payment's own stamp decides.** A payment that says it was received by the due day counts for it, and a fee already charged goes back.
**E3. The issuer says so.** Position decides. When the issuer finds that it was slow, it sends a *correction* that names the missed statement, and the fee goes back.

The account owes 100,000 on a statement cut on 2 February, due 24 February, minimum 2,500, so a fee is 2,500.

| Case | E1 | E2 | E3 |
|---|---|---|---|
| L1. 2,500 received and in the stream on 24 February | no fee | no fee | no fee |
| L2. Received on the 23rd, in the stream on the 25th, stamped the 23rd | **fee 2,500 stands** | no fee | fee, given back when the correction comes |
| L3. Received on the 25th; the sender stamps the 23rd | fee | **no fee, wrongly** | fee |
| L4. Received and in the stream on the 24th; the clock is fast and it is stamped the 26th | no fee | **a fee, wrongly** | no fee |
| L5. Received on the 23rd, in the stream on the 25th; the sender stamps the 25th, the day it was handed on | fee | fee, wrongly | fee, given back when the correction comes |

E2 lets anyone who can write a payment move money by writing a date, and nothing in the stream can contradict it (K2). It also fails honest cardholders whose payment is stamped by the wrong clock. E3 rests on someone's word too, but on the word of the party that loses by it, in a record that says it is a correction. It also is what 1026.10(c) describes: the issuer adjusts the account in the next billing cycle.

**Recommended: E3, and position stays the moment of receipt.** The rules cannot notice a correction that the issuer never sends. That stays stated.

**Interest.** 1026.10(c) says "finance or other charges". The fee is often the smaller part.

*L6.* The same account pays its whole 100,000 and bought for 50,000 on 4 February, posted on the 5th. The rate is 24%. Received by the 24th, the payment leaves no fee and no interest. In the stream on the 26th it costs:

| Part | Cent-days |
|---|---|
| the unpaid 100,000 for 2 to 24 February, 23 days | 2,300,000 |
| the purchase for 5 to 24 February, 20 days | 1,000,000 |
| 25 February: 100,000 + 50,000 + the fee of 2,500 | 152,500 |
| 26 February to 1 March: 52,500 on 5 days | 262,500 |
| Sum | 3,715,000 |

Interest is 3,715,000 × 2,400 / 3,650,000 = 2,442. With the fee, two days of delay cost 4,942. The next cycle is charged from its first day as well: 794 more if the new balance of 54,942 is paid on 24 March.

A correction can therefore carry an **amount of interest** that the issuer has worked out. The rules do not recompute it, because that would mean replaying two cycles with a payment moved. They bound it: at most the interest on the account's statements after the missed one, up to the last one cut. What the bound cuts off is not credited, and the slot is marked.

| Case L6 | Fee only, sent on 5 March | Fee and stated interest, sent on 5 March | The same, sent on 5 April |
|---|---|---|---|
| Fee given back | 2,500 | 2,500 | 2,500 |
| Interest given back | 0 | 2,442 | 2,442, and the 794 of the April statement |
| Left with the cardholder, who pays what is left on 24 March | 3,205: 2,442, and 763 for the running cycle | 733, for the running cycle | 0 |
| In time for 1026.10(c) | the fee | what was billed | late |

**Recommended: with the interest.** That no single record is both in time and complete is stated. One could make it so by giving back the grace period itself, but its sum of daily balances cannot be taken apart again.

### Choice F. Is there a waiver at all?

**F1. None,** stated for good: nobody in this world asks for one.
**F2. A rule.** The first late fee in twelve cycles goes back by itself.
**F3. A record from the issuer,** as a limit or a refund is a record from someone the card year does not model.

A fee of 2,500 for each missed payment:

| Case | F1 | F2 | F3 |
|---|---|---|---|
| V1. One missed payment in a year | pays 2,500 | pays 0 | 0 if the issuer waives, else 2,500 |
| V2. Six missed in a row | 15,000 | 12,500 | what the issuer decides |
| V3. Waived after the fee was paid; nothing else owed | — | cannot happen: it goes back at once | the account is 2,500 in credit |
| V4. The waiver is sent twice | — | — | one credit |
| V5. A second fee eleven cycles after the first | 5,000 | 2,500 | what the issuer decides |

F2 needs no record, but it is a product feature that nothing read here asks for. It is close to a first fee of 0 and would test hardly more than the charge itself. F1 is honest and would leave a common event of a card account out of a final version. F3 costs almost nothing beside choice E: a waiver is the same record with another reason. It attacks something new: money given back for a reason the rules cannot judge, exactly once, whenever it comes.

**Recommended: F3.** The generator decides which fees are waived. No cardholder asks, no reason is given, and the page says `late fee waived`.

### Choice G. Where does a fee credit live?

A statement has at most one due test, so at most one late fee. The missed statement therefore names the fee.

| | G1. A bit of STATEMENT `flags` | G2. Bytes on LEDGER | G3. A slot for each statement |
|---|---|---|---|
| Costs | one of five bits | the last eight bytes | a slot kind of `C` places, no parameter |
| Day of the credit | nowhere | the last one only | in the slot |
| A record can write it at intake | no: no operator owns those bytes, and a cut statement does not change | one at a time | yes |
| Recognises a repeat | yes | only the last | yes |

1026.7(b)(3) asks for the day. **Recommended: G3.** Place `j` of an account holds what was given back for its missed statement `j`.

**What if it does not fit?**

| Case | Outcome |
|---|---|
| Its place already has a record | no effect, whatever it says; the first stands |
| It comes before the fee, or in the window in which the fee is charged | **it waits**, and is credited when the fee is charged |
| No fee ever comes | it waits to the end of the run and shows as waiting |
| It asks for interest and the next statement is not cut yet | it waits for that cut, so that the bound of choice E has something to count |
| A dispute has already given back part of the fee | only the rest is credited, which can be 0 |
| Its statement's number is `C` or more, or it names another account | dead letter |
| The account has paid the fee | credited; the balance may fall below 0. Paying it out belongs to the version for credit balances |

The alternative for the second row is to refuse a record that comes too early. A fee of 2,500 and its waiver would then give 0 or 2,500, depending on which of them the stream holds first, and the one place for that fee would be used up. Over four orders, waiver one window before the fee, in the same window, one window after, and one cycle after, waiting gives 0 each time. Refusing gives 2,500, 2,500, 0, 0.

### Choice H. Is the credit always the whole fee?

| Case | H1. Always the whole | H2. An amount, at most the fee |
|---|---|---|
| Q1. Fee 2,500, waived | 2,500 | 2,500 if the record says so |
| Q2. A repeat fee of 4,100 is to become a first fee of 3,000 | impossible: 4,100 or nothing | 1,100 |
| Q3. A record for 5,000 on a fee of 3,000 | cannot be written | 3,000, and a mark |
| Q4. Two records of 1,500 for one fee of 3,000 | the first gives 3,000 | the second is a repeat: 1,500 |

**Recommended: H1.** It removes a class of misfits. Q2 is what it gives up. A correction of a fee is always whole, because it was wrong as a whole.

### Choice I. What does a fee credit do to the payment that is due?

A fee credit is no payment. It lowers the balance and raises the open-to-buy. But the fee was part of the statement's minimum (`balance / 100 + fee + interest`, at least 2,500). When it goes back before that statement's due day, does the cardholder still have to pay the minimum printed?

**I1. As printed.** **I2. As printed, but no more than is left of the statement.** **I3. The minimum without the fee:** the formula with the fee and its 1% taken out, and no more than is left.

| Case, fee 3,000 | Balance | Printed minimum | I1 | I2 | I3 |
|---|---|---|---|---|---|
| W1. An ordinary statement | 100,000 | 4,000 | 4,000 | 4,000 | 2,500 |
| W2. Only the fee was owed | 3,000 | 3,000 | **3,000, on an account that owes nothing** | 0 | 0 |
| W3. A large balance | 400,000 | 7,000 | 7,000 | 7,000 | 3,970 |
| W4. A small balance | 6,000 | 3,060 | 3,060 | 3,000 | 2,500 |
| W5. The fee stands on an earlier statement | 100,000 | 2,500 | 2,500 | 2,500 | 2,500 |

Whoever pays 2,500 in W1 is charged a new late fee under I1 and I2, for not paying a fee that was given back. Under I1, W2 charges a fee to an account that owes nothing.

I3 is exact without knowing the interest. With `b` the new balance, `f` the credited fee and `m` the printed minimum, it is the lesser of `b − f` and the greater of 2,500 and `m − f − b/100 + (b − f)/100`, both divisions truncated. If the fee stood on an earlier statement than the last, only the bound `b − f` applies. A minimum that was cut off at the greatest amount of a record is left out of this: such a balance is tens of millions of dollars.

**Recommended: I3.** The same amount less counts for the grace period: a statement is paid in full when what is left of it is paid. Interest given back lowers what is left, and not the minimum.

### Choice J. Does a fee that was given back make the next one a repeat?

A first late fee costs 3,000 and one within the next six cycles 4,100. Comment 52(b)(1)(ii)-1.i lets an issuer count a waived fee; it does not oblige it.

**J1. Both kinds count. J2. Neither counts. J3. A waived fee counts and a corrected one does not.** Every minimum here is above 4,100.

| Case | J1 | J2 | J3 |
|---|---|---|---|
| R1. January's fee waived, March's payment missed | 4,100 | 3,000 | 4,100 |
| R2. January's fee corrected, March's missed | 4,100, resting on a payment that was in time | 3,000 | 3,000 |
| R3. January's waived, September's missed: eight cycles later | 3,000 | 3,000 | 3,000 |
| R4. January's waived and February's charged, March's missed | 4,100 | 4,100 | 4,100 |

**Recommended: J3.** The waived payment was missed; the corrected one was not. Disputes draft the same for a fee credited with a disputed item: it was wrong, and it does not count.

A credit can come after the next fee was charged. That fee keeps its amount, because the rules of its day were followed. In R2, with the correction in April, March's fee stays 4,100, and the difference of 1,100 stays with the cardholder. That is stated.

### Choice K. The mark for a missed payment, and the total of the year

**The mark.** `PAST_DUE` says that the credits up to the due day did not reach the minimum.

| Case | K1. The mark stays | K2. A correction lifts it while its statement is not cut | K3. A correction always lifts it |
|---|---|---|---|
| M1. Waived | past due | past due | past due |
| M2. Corrected before the next cut | past due, with the correction beside it | not past due | not past due |
| M3. Corrected after the next cut | past due, the correction on a later page | past due | not past due: **a cut statement changes** |
| M4. Only interest corrected, the minimum was met | not past due | not past due | not past due |

K3 breaks the invariant that a cut statement never changes. K2 makes the mark depend on whether the issuer noticed before or after a cut, and breaks the rule that ties the fee on a statement to its mark. The mark has no further effect: no decision, no rate and no report to anyone hangs on it. But comment 5(b)(2)(ii)-2 says that a payment in time is not to be treated as late for any purpose, and K1 leaves a word on the books that is wrong.

**Recommended: K1.** The page prints `the payment was received in time; fee corrected` on the statement that shows the credit. If a later version lets anything depend on the mark, it has to read the place of choice G as well.

**The year.** The total of the year keeps a fee that was given back, and the credit stands in the list of credits. Comment 7(b)(6)-5 allows this and the opposite. A fee of 2,500 in February and its waiver in March: February's page shows 2,500 for the period and the year, March's 0 and 2,500, with a credit of 2,500. **Recommended: keep it,** as disputes draft it.

### Choice L. Which amounts does the late fee have by default?

The defaults are 3,000 and 4,100. What the texts say:

| Text | Late fee | What can be claimed |
|---|---|---|
| 1026.52(b)(1)(ii), issue of 2024-05-01 | $30, and $41 for a repeat | In force until 13 May 2024, by comment 52(b)(1)(ii)-2.i.J |
| The same, issue of 2026-12-22 | $8; $32 and $43 for smaller issuers | Printed today. It comes from the rule of 2024, which was stayed before it took effect and vacated on 15 April 2025 |
| Notices of December 2024, 2025 and 2026 | not read | Perhaps the amounts in force since then |

**L1.** Keep 3,000 and 4,100. **L2.** Take 3,200 and 4,300 from today's print. **L3.** Take what the notices say, once someone has opened them.

A late payment over a minimum of 5,000, first and repeat: L1 3,000 and 4,100; L2 3,200 and 4,300. Over a minimum of 3,100: L1 3,000 and 3,100; L2 3,100 and 3,100. Over a minimum of 2,500 all four are 2,500, because a fee is at most the minimum it was missed for. Over the smallest usual minimum the choice changes nothing. The $8 of today's print is not offered: it stands only on the vacated rule.

**Recommended: L1.** Both numbers are parameters, and a run can take others. The claim is: *the amounts of the last text that was in force without dispute; which apply today is not established here.* Not claimed: that $30 and $41 are today's limits, or that $8 is.

### Choice M. Who checks the page?

Today a page would be in no digest and compared with nothing. A wrong estimate or a payment missing from the list would pass every attack.

**M1. Worked examples only. M2. The oracle writes the pages too,** from its own table and the rules' text alone, and the comparison covers both texts byte for byte.

M2 costs a second renderer, by another author. It is the only option under which the computed parts of this version, the list, the totals of the year and the estimates, can fail an attack. The page's wording then has to be fixed to the byte in the rules, as the line's is today.

**Recommended: M2,** at the end of a run and at every barrier the run already compares.

## 5. Recommended First Slice

One rules version: A2, B1, C2, D3, E3 with interest, F3, G3, H1, I3, J3, K1, L1, M2.

**It claims** one record kind, the next free one when it lands; two slot kinds; one run parameter. It claims no response code, no flag bit, no byte of WORLD, AUTH, APPROVAL, LEDGER or STATEMENT. It gives back LEDGER `32..40`.

**No change to the engine and no new operator.** At intake `card.issuer` writes the new slots, inside bytes `0..32` that it owns. `card.network` no longer takes payments at this version. `card.edge` checks the new addresses. Settlement's list of addressed slots has to hold both kinds.

**No change into it during a run.** Two slot kinds change `slot_count`, and payments change their address. A run follows this version from its first record.

**It can be split.** The page (A, B, D, M) needs nothing of the rest and could be shown with payments as one sum. The payment slots (C) and the fee credits (E to K) are independent of each other. If time is short, the order of worth is fee credits, payments, page.

**Records**

- `FEE_CREDIT`, new. Addressed to place `j` of the account. The payload has the `account_slot`, the reason (1 waiver, 2 correction) and an interest amount, `0 ..= MAX_AMOUNT`, which must be 0 for a waiver. Only the issuer sends it. An unknown reason, or interest on a waiver, is a dead letter.
- `PAYMENT` keeps its kind, payload and amount. Its address is place `payment_number` of the account.

**Slots.** The offsets are a proposal for the design text.

| Off | PAYMENT slot | FEE_CREDIT slot |
|---|---|---|
| 0 | `legs`: bit 0, received | the same |
| 1 | — | `reason` |
| 4 | `amount` | `interest_asked` |
| 48 | `state`: 1 credited | `state`: 1 waiting, 2 credited |
| 49 | — | `marks`: `CAPPED`, the interest was cut to the bound; `AFTER_TEST`, the last statement had been tested before |
| 50 | `credited_cycle` | `credited_cycle` |
| 52 | `credited_day` | `credited_day` |
| 54 | — | `fee_credited`, two bytes |
| 56 | — | `interest_credited`, four bytes |

**Settlement.** For each account: approvals, payments in ascending number, refunds, then the fee credits that can be credited. The closed days follow, each with its due tests and its close. A due test that charges a fee looks at the place of the statement it tested and credits a waiting record at once, unless that asks for interest. A close credits a record that waited for it as the first event of the new cycle. Open-to-buy comes last. The day of a credit is the day its window ends or, for one that waited, the day of what it waited for.

**The next minimum.** At a close, `f` in the formula is the fee of the cycle less what was given back of it in the same cycle. `late_fee` on the statement keeps the fee as charged, and the credit stands among the credits.

**Interest.** A credit lowers the balance from its day on. In a cycle free of interest it changes no sum. Interest already charged on a waived fee stays: a fee of 3,000 costs 59 in 30 days at 24%.

**Generator.** Its draws have concern numbers of their own, so that no purchase moves. Of 1,000 late fees 200 are waived, 3 to 25 days after the charge. Of 1,000 payments that would have been in time, 10 are held up and stand in the stream 1 to 3 days after the due day. Each of these is followed by a correction in the billing cycle after the next cut, with the interest billed until then. All these numbers are the card year's own. A record that would fall after the end of the range is not written and is counted in the manifest.

**Invariants that change or are added**

- The balance of an account, of each statement and of the current cycle also subtracts the fee credits of that time, fee and interest.
- `cycle_payments`, and `payments` of each statement, equal the sum of the payment slots with that `credited_cycle`.
- A payment slot is credited exactly when it was received, at a clean barrier.
- `fee_credited` is the fee of the missed statement less what disputes gave back of it before; so never more than the fee. It is not 0 only if there was a fee.
- `interest_credited` is at most `interest_asked` and at most the interest on the statements after the missed one, up to `credited_cycle − 1`.
- A record waits only if there is no fee for its statement, or if it asks for interest and the next statement is not cut.
- The late fee and the mark are judged against the minimum of choice I, with the credits that do not carry `AFTER_TEST`. The repeat amount is judged over the fees without a correction credited before the charge.
- A cut statement does not change.

**What is given up**

- Sellers' names and places, an address for billing errors, a number for credit counselling and for questions about the method, any claim about paper, type size or front pages: for good.
- A payment beyond an account's last place is not credited.
- A late credit that the issuer does not admit stays unrepaired, and the rules cannot see it.
- The interest of the running cycle after a correction (L6), and a repeat amount that rested on a fee corrected later (J).
- Waivers in part, waivers of interest alone, and a taking back of a waiver.
- The mark for a missed payment stays after a correction.
- No one asks for a waiver, and no ground is recorded.

### What the neighbours need

- **From interest:** the greatest amount a correction can give back is read from the statements, `interest_sum × rate`. The test for a balance paid in full uses what is left of the statement.
- **From refunds:** one rule for what is left. Old parts of refunds and fee credits both come off, in any order, and the bound at 0 is applied once, at the end.
- **From disputes:** whichever comes second gives back only what is left of the fee. A fee that a dispute judges again is the fee less a waiver, so that the two never add up to more than was charged. The page prints a dispute's lines and its text about the amount in dispute beside the minimum.
- **From credit balances:** a waiver after payment is one more way into credit. A payout reads balances and needs nothing from here.
- **From a second rate:** a line for each rate, and the estimate over two parts.
- **From the message converter:** nothing now. If it ever feeds a stream, choice B4 is the place for the name it reads.

## 6. The Attack That Lands with It

| Edge | Cases |
|---|---|
| Restart | killed with a payment received and not credited; with a fee credit waiting, before and after the due day that ends the wait; the same record again after the restart |
| Repeat | a fee credit in the same window, a later one, a later cycle; the first a waiver and the second a correction; a payment again with another amount |
| Order | the waiver before the fee, in its window, after it, after the next cut; payment number 0 after number 12 |
| Cycle | a credit in the last window before a cut and the first after; a correction with interest before the next cut, which must wait |
| Due day | the credit in the last window that counts for the due test and the first that does not; paid one cent below the minimum without the fee, equal to it, one above |
| Amount | interest equal to what was billed, one cent more; a fee cut to its minimum; a fee of 0 by parameter |
| Meeting a dispute | a fee given back in part by a dispute and then waived; waived and then disputed |
| Places | the last payment place and the one behind it, for the last account of the table too; statement `C − 1` and `C` |
| Pages | a balance of 0, a credit balance, a purchase in parts across a cut, 30 months and 29 months of repayment, 36-month payment one cent below the minimum and equal to it |

**How it could pass while the feature is wrong**

1. **No image holds a waiting record.** A program that forgets it at a restart survives every kill. *Prevention:* streams with waivers before their fee, a kill aimed between, and a floor for compared barriers with a waiting record.
2. **The choices never matter.** If minimums sit at 2,500, choices I and J give the same fees under every option. *Prevention:* floors that require a due test on which I3 differs from I2, and a fee on which J3 differs from J1 and from J2. The set must have limits and balances above $1,000 and fees below the minimum.
3. **Both renderers make one mistake.** They follow one text. *Prevention:* the tables of choices D and E are examples with values worked before either exists.

Planted defects to be caught: a fee credit added to the payments; a waiting record credited at each step; a correction that counts toward the repeat amount; the minimum lowered by the fee and not held at 2,500; the interest bound taken over all statements instead of those after the missed one; a payment listed on the page of the cycle in which it was sent instead of credited; an estimate rounded down at 30 months.

## 7. Questions for Julian and the Specialist

Each can be answered yes or no. *Reversing* means after the version has landed; a change of results needs a new rules version in every case.

| # | Question | Recommended | Rests on | Reversing costs |
|---|---|---|---|---|
| 1 | Does the full statement become a page of its own, printed only from this version on (A)? | Yes | the rule that recorded texts never move | cheap: text only |
| 2 | Do sellers appear by number, without name and place, for good (B)? | Yes, a departure from 1026.8(a)(1)(ii) | house rule: no invented fact | cheap for an invented name; expensive for one carried in the clearing |
| 3 | Does each payment get a numbered place of its own, and is one beyond the last not credited (C)? | Yes | 1026.7(b)(3) for the day; the places are a house rule | expensive: a slot kind and the address of a record |
| 4 | Does the page carry the warning and the repayment estimates, computed as in choice D? | Yes | 1026.7(b)(12), appendices M1 and M2 | cheap: text only |
| 5 | Is the address for billing errors left out for good? | Yes, a departure from (b)(9) | there is no mail and no office | cheap |
| 6 | Is the counselling telephone number left out for good? | Yes, a departure from (b)(12)(i)(E) and (iv) | it needs real, approved organizations | cheap |
| 7 | Does a second program by another author write the pages, to compare them (M)? | Yes | the project's way of proof | cheap to drop; the pages are then unproved |
| 8 | Does a payment's place in the stream stay its moment of receipt, whatever its stamp says (E)? | Yes | comment 10(a)-2, with arrival taken as receipt: house rule | expensive: every fee and all interest |
| 9 | Is a fee caused by late crediting given back only when the issuer sends a correction (E)? | Yes | 1026.10(c), which puts the duty on the issuer | moderate: one record's rule |
| 10 | May a correction give back interest too, in an amount the issuer states and the rules only bound (E)? | Yes | 1026.10(c), "finance or other charges"; the bound is a house rule | moderate |
| 11 | Can the issuer waive a late fee it was entitled to (F)? | Yes | practice, without a source | cheap: one reason less |
| 12 | Is a fee always given back as a whole (H)? | Yes | house rule | moderate: an amount in the record |
| 13 | Does a fee credit that comes before its fee wait for it (G)? | Yes | house rule: order must not decide | moderate |
| 14 | Does the fee also leave the minimum payment of the statement that billed it (I)? | Yes | nothing read here speaks to it; the cases W1 and W2 | cheap in bytes, changes fees |
| 15 | Does a **waived** fee still make the next one a repeat (J)? | Yes, against the cardholder | comment 52(b)(1)(ii)-1.i allows it | cheap in bytes, changes fees |
| 16 | Does a **corrected** fee not count toward a repeat (J)? | Yes, it does not count | the payment was in time; less than the comment allows | cheap in bytes, changes fees |
| 17 | Does the mark for a missed payment stay after a correction (K)? | Yes, against the cardholder and against the wording of comment 5(b)(2)(ii)-2 | a cut statement never changes | expensive |
| 18 | Does the fee total of the year keep a fee that was given back (K)? | Yes | comment 7(b)(6)-5 allows either | cheap: text only |
| 19 | Do the default fees stay $30 and $41, without a claim that they are today's limits (L)? | Yes | the text of 2024-05-01 | cheap: two parameters |

**For the specialist first:** 14, because nothing read here speaks to it and it decides fees; 17, because the recommendation leaves a mark that the regulation would not want; then 10 and 15. For 11, what share of late fees an issuer gives back, and whether it does so in part, would replace two invented numbers.

**Not established.** Which penalty-fee amounts apply since the vacatur; the three notices named in §1 may say it. How samples G-18(A) to (D) look.
