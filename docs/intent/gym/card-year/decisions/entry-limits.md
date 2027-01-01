---
node: card-year
---

# Decision: Limits on Unproven Purchases, and Giving Back a Virtual Card's Limit

## Context

Up to rules version 12 two controls on the use of a card are missing.

1. **Unproven purchases.** A chip proves each purchase with a value that only its key can make. A purchase that is swiped, typed, taken from a merchant's file, or made online without a confirmed authentication carries nothing to check. It is approved on credit alone and recorded as *claimed*. Whoever knows the number can send one, and a chip card's number sent as "swiped" is believed as well.
2. **A virtual card's limit.** It falls with each approval and never comes back, also when the purchase is charged for less, never charged, or reversed.

The difficulty is room. The bytes of an account that the issuer owns are full. The network has one byte left there, and an approval has one bit. The network decides before the issuer, and cannot know what the issuer will say.

**What the public texts give.** One card network's rules, read in part and in their own text, leave a US issuer free to decline a fall back from chip to stripe, require stand-in limits of a US credit programme not to be below the network's own defaults, and count an approval as zero when its term is over, 7 days for a final one and 30 for a preauthorization. US law puts the loss of an unproven purchase on the issuer almost entirely. **No text that was read gives an issuer's figure** for a purchase by entry method, for a sum in a cycle, or for what comes back to a virtual card. `../rules/entry-limits-design.md` §12 has the places and what was not opened.

**Words.** *Proven* and *claimed* are those of `../rules/front-of-path-design.md` §1; *entry method*, *ceiling*, *points*, *use* and *amount left* those of `../rules/entry-limits-design.md` §1. Leg, settlement step, hold and barrier are the words of `../rules/rules-design.md`.

## Decision Elements

**Gates**

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier versions keep every byte** (inherited).
- **G3, the room there is**: one byte of the network on the account, one bit on the approval, one response code.

**Weighted criteria**

- **C1, one answer for each request, and every cent of a limit accounted for**: major.
- **C2, an outcome can be checked from the state**: major.
- **C3, an attack that can fail** lands with the area: major. A lost count, a thief's run of requests and a late charge have to be in the stream.
- **C4, the thinnest complete slice**: major.
- **C5, true to the published texts**, as far as they were read: moderate.

## Options in the Domain

### 1. What bounds claimed purchases?

A proven purchase is touched by no option. Ceilings in the examples: typed 200 dollars, on file 1,000; credit enough.

| Option | Judgement |
|---|---|
| Nothing but credit and the request limit | 60 purchases on file of 1,000 dollars take 60,000 |
| A ceiling for one purchase, by entry method | No state. The same 60 purchases still take 60,000 |
| A ceiling, and a count of 40 in a cycle | They take 40,000, which is as much as the highest credit limit of the year, so the count bounds little. An active cardholder with 60 small purchases is stopped at 40 |
| **A ceiling, and points: 1 for each purchase and 1 more for each full 100 dollars, 100 in a cycle** | They take 9,000, and no division of the points brings 10,000 between two closes. The 60 small purchases pass. One byte holds it (G3) |

Points are this house's invention; an issuer would keep a sum, for which there is no room.

### 2. Which requests use points?

| Option | Judgement |
|---|---|
| **Each claimed request that passes the limits, whatever the issuer then says** | The network counts in its own byte, before the issuer answers. The request limit counts in the same way. Requests on an account without credit use points too |
| Approved requests only | Fairer to an account without credit. The issuer would have to count and has no byte (G3) |

A request whose number was passed already is refused and uses none. The network cannot tell it from a repeat, and a thief could otherwise count downwards and pay once.

### 3. Do the limits bind the network when the issuer is late?

| Option | Judgement |
|---|---|
| **No, stand-in's own limits decide** | A thief who meets a slow issuer has stand-in's 500 dollars a day beside the points: up to 25,499.90 in a cycle, and 20,999.80 within minutes around the close of one |
| Yes | The network would be stricter than its own limits for the issuer's sake. The rules that were read bound how strict it may be for a US credit programme, by defaults that were not read (C5) |

**What the first option costs.** With a slow issuer a thief who only types the number gets up to 25,499.90 dollars in a cycle, and the same purchase is refused when the issuer is quick and approved when it is slow.

**Open: does the issuer's late yes use points?** The selection says no. The other reading is that late approvals count towards the points once the issuer knows of them, and it is what a specialist would more likely expect. It needs a way for the network to know the entry method of the request when the late answer comes, on the answer or in a byte of its own, and a rule for points that are used up by then. Nothing in the first option decides it: that the limits do not bind the network says nothing of what a later yes of the issuer uses.

### 4. When does a virtual card get an amount back?

A card limited to 100 dollars:

| Case | Never | After a reversal or a lower charge | **Also when the hold ends** |
|---|---|---|---|
| 80 approved and reversed; then 50 | declined | approved | approved |
| 80 approved, charged 60; then 30 | declined | approved, 10 left | approved, 10 left |
| 80 approved, never charged; then 50 | declined | declined | approved, 50 left |
| 80 approved, charged 95; then 10 | charged 105 | charged 105 | declined, 5 left |
| 100 approved again whenever a hold ends, all charged late, in a year of 366 days with holds of 7 days, no charge above its approval | 100 charged | 100 charged | **4,600 charged** |

The last column makes the amount left follow the use of the approvals in both directions. The middle one keeps a cap on the sum of the approvals, and an order that never ships then uses the card up for good, on an account that gets no second one in a run. When the hold ends the approved amount counts as zero, and a card that stayed blocked for it would contradict its own account (C1, C5).

### 5. What may a request without a proof do to the numbers?

Every request moves the account's window past its number, and whatever is below the window gets no answer. A run has 256 numbers for an account, a year 2,048.

| Option | One request of a cent with the last number | What a stranger needs to end the account |
|---|---|---|
| It may carry any number | No later purchase is answered, chip and phone included, for the rest of the run | one request |
| **It may leap over fifteen numbers at most, and is dropped beyond that** | Nothing happens | one request for every sixteen numbers that are left: 16, or 128 in a year. One an hour silences the account as long as it goes on |
| It pays a point for each number it leaps over, and is dropped when it cannot pay | Nothing happens | three cycles, or most of a year for a cardholder who needs most of the 2,048: while the issuer answers he moves the numbers by 100 in a cycle. But a purchase that is above its ceiling or finds no points gets no answer at all, and a run without points is not protected |

The second takes no answer from anybody. A cardholder feels it when sixteen of his own requests in a row are lost: then purchases without a proof get no answer until the card is used once with a chip, a phone or a confirmed checkout. Ordinary loss never does that. An outage of about three days can, at 2,048 requests a year. **An account that never proves anything, such as a number used for subscriptions alone, then stays dead for the rest of the run**; with the first option it would go on after one step. The dropped request leaves no trace in the state, because the engine lets only the first operator reject a record with one, and that one does not know the numbers.

### 6. Is the chip's own counter kept?

| Option | Judgement |
|---|---|
| **No** | *A copied chip that holds the card's key is not detected*, and the rules say so |
| The highest count seen is kept | A repeated request is known by its number, and a value moved to another request is wrong already. The count would find a second holder of the key and nothing else, and could not say which of the two is the copy: one high count from the copy would shut out the genuine card |

## Selection

**The marked option of each table is rules version 20**, on top of version 18. The rules are in `../rules/entry-limits-design.md`, and every value in them is a house rule (§13 there).

| Parameter | Example value |
|---|---|
| Ceiling, swiped | 500 dollars |
| Ceiling, typed | 200 dollars |
| Ceiling, on file | 1,000 dollars |
| Ceiling, online without a confirmed authentication | 500 dollars |
| Points of an account in a cycle | 100 |
| Numbers that a request without a proof may leap over | 15 |

**Why these belong together.** Both controls bound what a number can do in hands that prove nothing, and both rest on a record of use that a restart must not lose. The points stand with the network's other bytes of the account, and the mark that ties an approval to the virtual card stands on the approval, so one image brings both back.

**Its place.** It reads whether a purchase was proven, which comes from the front of the path, it leaves a late request to stand-in and to the issuer's late answer, and it changes what a virtual card is left with. So it comes after those three. Acquirers neither need it nor are needed by it.

**What is given up**

- *The account itself, when a stranger wants it so.* He needs the bare number and requests of one cent, and gains nothing. **One request for every sixteen numbers that are left ends the account**: no purchase is answered for the rest of the run, by chip or phone either. That is 16 requests with the 256 numbers of a run by default, and 128 in a year. One request an hour does the same for as long as he goes on, and one for each sixteen purchases nearly so. Sixteen in an hour with the next numbers silence that hour and the cardholder's 15 purchases after it. Before this version one single request was enough.
- *The cardholder's unproven purchases.* A hundred requests of one cent use up the points, and subscriptions are declined until the cycle closes. They also use the cardholder's next hundred numbers: his next 99 purchases after that hour get no answer, by chip or phone either, which is 18 days at 2,048 a year. Only then do chip, phone and confirmed purchases go on.
- *The virtual card as a hard cap.* The card approves nothing beyond what is left of its 100 dollars. It does not limit what a merchant bills. One who lets each hold end, charges late and never more than was approved, takes 46 times the limit in a year without reversals. One who charges more than was approved has no bound: 1,600 dollars in an hour on a card of 100, as before this version.
- *A bound on a thief who holds the key.*
- *The truth of the entry method.* The limits rest on what the terminal said.
- *The reason.* One code stands for a purchase that is too large, a number that was passed and points that are used up.
- *Exact sums when the two legs of a request contradict each other.* A card of 100 dollars can then have 150 or 189 left. The outcomes are defined, and the credit of the account still bounds each approval.
- *A change of version during a year.* Approvals of the first part have no mark, so their amounts would never come back, and points would start in the middle of a cycle.

**What would reopen the selection**

- *A byte of the issuer on the account.* Points could then be counted for approved purchases alone.
- *A figure from an issuer* for any of the limits, or the network's own defaults for stand-in.
- *The network's guide on chargebacks.* It would say whether a charge after the end of an approval can be sent back, which decides who bears the 4,600 dollars.
- *An engine in which an operator behind the first can reject a record with a trace.* A request out of reach would then be a dead letter.
- *Room for a sum in cents.* It would take the place of the points.
