---
node: card-year
---

# Decision: Estimates, Final Requests and Extensions

## Context

A shop asks for the exact price and sends its claim within days. A hotel asks at check-in for what the stay may cost, may ask again when the guest stays longer, and claims weeks later. Up to rules version 12 the card year treats both alike: every approval holds its amount for one term, by default seven days, and nothing extends it (`approval-life.md`). The hold for a long stay ends while the guest is still there. The credit is free, can be spent, and the hotel's claim comes on top.

This document decides whether a request says what its amount is, how long each kind is held, what a further request for the same purchase does, and the questions on which these rules depend. The rules are specified in `../rules/approval-kinds-design.md`, as rules version 13. Its §14 has the sources by rule number, §14.1 each departure from them, and its examples the cases named here.

**What published text says.** The Mastercard Transaction Processing Rules, edition of 9 June 2026, were read in their own text (`../card-year-design.md` §8). They tell acquirers to mark a request as a preauthorization when the amount is an estimate and as final when it is final (2.5.1, 2.7). They protect the first for 30 calendar days and the second for seven, and count the amount as zero afterwards (2.8). A merchant can send a further preauthorization, for zero or for more, which extends the period; after the period it has to be for the full amount; and the claim carries the identifiers of the first request (2.9). The issuer matches every approval of the purchase to the claim and releases what it holds above it (2.9). They name no greatest number of extensions and no longest total time, and do not say how an issuer answers an extension whose first approval it cannot find or that comes for an account over its limit. Regulation Z sets no length for a hold and knows no kinds of request. These rules bind real issuers and merchants. The network of the card year is fictional: it takes the structure and sets what is missing by house rules.

## Decision Elements

**Gates**

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier versions keep every byte** (inherited). In particular the start of the term of rules version 4 does not move, and a stream without a mark has the outcome that it has in version 12.

**Weighted criteria**

- **C1, no claim disappears and no answer is taken back**: major. A merchant that was told "approved" has credit held for that amount, or the slot says why not.
- **C2, no hold stands beside the claim it was for**: major. Whatever the order of the messages, a claim uses up what is held for its purchase.
- **C3, an outcome rests on what can be checked**: major. An invariant can judge from the table at a barrier why a hold is there and why it has its size.
- **C4, a hold cannot last without end**: major. Credit that is held and never claimed is credit the cardholder has lost, with nothing on a statement to dispute.
- **C5, state bounded by the run parameters, and few bytes**: moderate. A record reaches one slot, and an operator writes only bytes that it owns.
- **C6, a rule rests on a text that was read**: moderate. Where the source is silent the rule must stand as a house rule by itself.

## Options in the Domain

### 1. How does the card year know that an amount is an estimate?

| Option | Judgement |
|---|---|
| It does not; one term for all | The case of the hotel stays unsolved |
| From the merchant's category | Needs no byte. But the merchant marks each request, and a hotel's shop sells at final prices |
| **From a mark on the request**, kept on the approval | One payload byte and one bit. Agrees with 2.5.1 and 2.7. Nobody checks the mark |

### 2. When does the term start?

| Option | Judgement |
|---|---|
| **At the step that confirms the approval**, as in version 4 | One way to count for both kinds. For a request that is confirmed in time it ends the hold on the same day as the network's calendar count. A late message lengthens the hold by its delay |
| On the calendar day of the request's own timestamp | Right for late messages too, and wrong for a wrong timestamp. A timestamp would decide something for the first time, in a program where nothing vouches for one |

### 3. What does an extending request do?

| Option | Judgement |
|---|---|
| Nothing; there is none | A stay longer than 30 days cannot be shown |
| It stands beside the first approval with a hold of its own | A claim under the first number leaves the second hold standing (C2) |
| **It joins the first approval**: adds its amount, which can be 0, and starts the term again | One hold for one purchase, which one claim uses up. The sum lies in `request_amount`, so the slot no longer shows what was first asked |

### 4. What if there is no open approval to join?

| Option | Judgement |
|---|---|
| Decline it | The answer goes out at intake, where no operator sees the first approval |
| Approve it and hold nothing | A merchant that asks for the full amount after the end, as 2.9 requires, has nothing held (C1) |
| **It stands by itself**, for its own amount, with a term and a life of its own | For an amount above 0. One for 0 finds nothing, holds nothing and is marked `UNMATCHED` |

### 5. Under which number may the merchant claim?

| Option | Judgement |
|---|---|
| The number it claims under, by itself | A merchant that follows 2.9 after an end claims under the first number, and the hold of the new request stays for a month beside the posted claim (example W1) |
| **Any number of the purchase**: a claim or reversal above what its own number has left uses up the others, and a final part ends them all | Agrees with 2.9. One approval changes because of a message to another, so a step has to look at the whole purchase |

### 6. How long can a hold be renewed?

| Option | Judgement |
|---|---|
| Without end | What the source allows. With an extension for 0 each month, credit is held all year without a credit decision after the first (C4) |
| A greatest number of extensions | A merchant that extends early and often is cut off sooner than one that extends late. Needs a count |
| **A longest total life**, a run parameter, 90 days by default | Two bytes for the first day. After it the merchant asks for the full amount as for any purchase, and that can be declined. A stay of more than 90 days that is claimed late carries a mark that 3.15.1 would not justify |

### 7. Is an extension for 0 tested against the credit?

| Option | Judgement |
|---|---|
| **No** | It asks for no credit that was not granted. Declining it frees credit that the merchant will still claim (example E8) |
| Yes, so that an account over its limit cannot extend | Many an issuer may do so. The account ends deeper over its limit when the claim comes |

### 8. Does an extension use up a request of the account's limit?

| Option | Judgement |
|---|---|
| **Yes, like any request** | At intake a true extension cannot be told from a false one, so the mark is no way around the limit (example Q2). An account at its limit can lose a hold |
| No | The limit stops nobody who sets the mark |

### 9. Is the merchant of an extension compared with that of the request it names?

| Option | Judgement |
|---|---|
| **No** | 2.9 matches by identifiers, and a clearing is not compared either. One merchant's mistake can raise or lengthen another's hold, up to the longest life |
| Yes; another merchant's extension stands by itself | A mistaken number does no harm to a stranger's hold. An honest extension by another shop of the same group leaves two holds for one purchase (C2) |

### 10. What does an extension after the final part do?

| Option | Judgement |
|---|---|
| **It holds nothing and is marked** | The merchant has said that it claims no more, and 2.10.1.1 allows no part after the final one |
| It is held as a new purchase | A merchant that was told "approved" has its hold (C1), but for a purchase that is over, and nothing would claim it |

### 11. A final request that is claimed for another amount

| Option | Judgement |
|---|---|
| **Posted; more than approved is flagged, less is not** | As before. The slot shows the kind, the amount and what is posted, so any reader can find the difference |
| A flag for any difference | One more bit for a fact that the table already shows |

### 12. Requests for a refund

| Option | Judgement |
|---|---|
| A third kind, with five days | It moves no money, since the issuer is advised to wait for the clearing (2.13.2). It would go through the credit decision as a purchase |
| **Left out, and stated** | A refund is credited with or without an announcement. The source itself says two things on whether one is required (2.13.1, 3.14.1) |

### 13. May a running year change into this version?

| Option | Judgement |
|---|---|
| Yes, at a barrier | Possible: no slot kind is added, a 0 in the new places is true of every older approval, and up to the first mark the two versions agree byte for byte. A request with a mark that came before the change was rejected and stays so. It would need streams, a comparison and planted faults of its own |
| **Possible, and not offered**: a version for a whole run | Nothing that this area is to show needs the change |

### 14. What does a further request for a final one do?

| Option | Judgement |
|---|---|
| **It raises the amount and leaves the term** | One hold for one purchase (C2), and seven days stay seven days. An amount that is added on the sixth day is held for one day only, although the network protects a further preauthorization for 30 and counts a claim from the latest approval (3.15.1) |
| It stands by itself, with a term of its own | Nearer to the source, which knows a further request for a preauthorization alone. But one cent makes seven days into thirty: the claim is late only when no request of the purchase is open (example E17). The same cent sent after the end of the hold does that today, and then the merchant has asked for a new approval |

### 15. A reversal under a number that has ended

| Option | Judgement |
|---|---|
| **Under a number that has expired it takes nothing from a request that comes later, and is taken from one that stands. Under one that was used up it is an excess like a claim** | A merchant that cancels an expired approval late and then asks anew has its hold (C1, example W32). A merchant that cancels under the first number, as 2.11 asks, frees the hold of its new request (example W11). When both come in one window the hold stays, and the merchant has to name the total of both to cancel (example W34) |
| It takes nothing from a later request under any number that has ended | A merchant that takes back a claimed part and asks for more has the whole new amount held (C1, 25,000 and not 15,000 in example W37). But the slot is the same as after a claim above what was left, and there the new hold would stand beside the claim that it covers (C2, example W38), and the invariant that sets the sum of the requests equal to what was approved (VK10) could only give bounds for it (C3) |
| It never touches the hold of another request | The cancellation of W11 would leave credit held for up to 30 days (C2) |
| It is an excess like a claim, whenever it came | The merchant is told "approved" and has nothing held, and its claim is marked late and above the approval (C1) |

## Selection

**Estimates, final requests and extensions are rules version 13**, which stands on version 12, with the marked option of every question.

| Question | Answer |
|---|---|
| What is a request without a mark? | Final |
| How long is a final request held? | `HOLD_DAYS`, 7 by default |
| How long is an estimate held? | `ESTIMATE_DAYS`, 30 by default, from the last request that joined |
| How long in all? | `ESTIMATE_LIFE_DAYS`, 90 by default, from the end of the day in which it was confirmed |
| Can a final request be extended? | No. A further request raises its amount and leaves its term |
| Which leg decides about the kind? | The record leg, as for the amount |
| When is a claim late? | When no request of its purchase is open |

**What is given up.** The slot of an extended estimate no longer shows the first amount. A merchant can be told "approved" and have nothing held, because its first approval had ended a moment before. A claim under an extension's own number that overtakes the record of that extension stands beside the hold until the record comes (example W22). A mark on a claim, `AFTER_END` or `OVER_CLEARED`, is no longer proof that the network would call the claim late or uncovered; `../rules/approval-kinds-design.md` §13 names the cases. Partial approvals, the allowance for tips and the larger hold at a fuel pump are not modelled.

**What would reopen a question.**

- The sixth: honest stays that are claimed after more than 90 days turn out to be common, or a source names a limit.
- The seventh and the ninth: an issuer's published practice, or an area that judges a merchant.
- The fourth: the approvals of an account come into sight at intake, so that an extension can be answered by what it finds.
- The twelfth: a cardholder's view of pending refunds is wanted.
