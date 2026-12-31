# Step 7 needs one rule: a part, or a reversal, for a purchase the issuer has not been told of yet

**The situation.** The bank that issued the card (the issuer) is silent, and the card network approves a purchase in its place (version 6). The issuer learns of it later by a report, the *advice*. Until then it knows nothing and holds no credit. Version 7 lets the merchant claim a purchase in parts, or take some or all of it back (a *reversal*). Neither text says what happens when such a part or reversal reaches the issuer **before** the advice.

What both texts say already, each for itself: a clearing before the advice is posted in full and marked `NO_APPROVAL` (version 6, §6); a part before its *request* is posted and ends the approval, and the request that comes later creates no hold (version 7, example P12); a reversal before its request waits in the slot (B8, B9).

## One case for a part

Credit limit 500.00, nothing owed. The network approves 300.00. The merchant ships in two parts and claims **120.00, "more to come"**, before the advice. A settlement step runs. Then the advice arrives, and another step runs. Then the cardholder asks for 380.00, the issuer answering in time. At the end the merchant claims the second part, 180.00.

| | **A. The first part ends it** | **B. The first part counts as the news** | **C. It waits for the advice** |
|---|---|---|---|
| After the first part | 120.00 owed; the approval is `CLEARED` and marked `NO_APPROVAL`; nothing held | 120.00 owed; the approval is `OPEN`; 180.00 held | 120.00 owed; the approval still waits (`PENDING`); nothing held |
| After the advice | the same: the advice only sets its bit | the same: the advice only sets its bit | `OPEN`; 180.00 held |
| The request for 380.00 | **approved** (500.00 − 120.00 are free) | refused (200.00 are free) | refused (200.00 are free) |
| After the second part | 300.00 owed and 380.00 held, together **180.00 above the limit**; that part is marked `AFTER_END` too | 300.00 owed, no mark, approval `CLEARED` | 300.00 owed, approval `CLEARED` |
| When the advice never comes | as above | as above, right all the same | nothing is ever held, as in A; the approval stays `PENDING` with money posted to it |
| What it changes | no rule of either text; one sentence and two examples | the confirm rule (`STANDIN-058`) and its invariants; the mark `NO_APPROVAL` no longer finds each purchase the issuer was not told of in time | the post rule (`LIFE-080`), and every invariant that says a `PENDING` approval has nothing posted |

## One case for a reversal

Same account. The network approves 300.00, and the merchant takes all of it back before the advice.

| | **A. It waits in the slot** | **B. It ends the approval at once** |
|---|---|---|
| Before the advice | `PENDING`, 300.00 noted as reversed, nothing held | `REVERSED`, nothing held |
| After the advice | the step makes the hold of 300.00 and releases it in the same step: `REVERSED`, nothing held | nothing changes |
| When the advice never comes | `PENDING` to the end of the run. No money is concerned | `REVERSED` |
| What it changes | nothing: B8 and B9 hold as they stand | the release rule gets a second state it acts on |

In both, the network's count for the day is **not** given back: a reversal changes no byte of the account's request slot (`LIFE-071`), and the count ends with the day. So a customer whose stand-in purchase was taken back can still be refused by the network that day.

## Recommendation

**A for both.** It follows from the two texts as they are, a program that merges their rules does it without a special case, and it is the cheapest to reverse: going from A to B later touches one rule, two examples, the models and the invariants that speak of `response` 6. Its price is the 180.00 above. That needs three things together: a silent issuer, a purchase in parts, and a first part that overtakes the advice. A clearing usually comes a day or more later, the advice as soon as the issuer answers again.

**For a specialist:** does an issuer that posts a first partial clearing without an authorization on file, and then receives the network's advice, place a hold for the rest? If the answer is "always", take B.

The amounts are worked by hand from the two texts; no program has run them, because no joined model exists yet. Until there is a ruling I write step 7 with A and mark the sentence and both examples.

## Ruled by the coordinator (30 December, 21:15; Julian has not seen it; it goes into the register)

**A for both.** A first part that overtakes the advice is posted and ends the approval, marked `NO_APPROVAL`; a reversal that overtakes the advice waits in the slot. Each gets a requirement line of its own in the joined line, both cases become examples with their price stated, B is recorded as the other reading of the fork with the question for a specialist, and programs that do B or C are rows in the planted misreadings.

## Ruled by the coordinator, 30 December: A for both

The coordinator's working reading; the owner has not seen it. For step 7 it means:

- One requirement line for the part and one for the reversal, at the next free numbers of version 7's range on the line. Each says the rule outright, for runs whose version has both stand-in and parts.
- Both cases above as examples in the text, each with its price in it: 180.00 above the limit for the part; the network's count for the day not given back for the reversal.
- A fork in the form the texts use: A taken, B the other reading (180.00 held), the case, what it costs to reverse, and the question for a specialist above.
- Two rows in the planted misreadings of the proof design, a program that does B and one that does C, each with the example that catches it, and whether an invariant exists that would. None is asked for.
- The joined model runs these two cases among its first. Until then the step page, not the text, marks both "worked by hand, no program".
