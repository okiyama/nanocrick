---
parent: rules
prefix: NC-GYM-CARD-RULES-TOKEN
---

# rules — Tokens and Virtual Card Numbers (rules version 12)

Parent: `rules-design.md`, which this document extends and whose terms it uses
Stands on: `front-of-path-design.md` (rules version 10), `refunds-design.md` (rules version 9), `interest-design.md` (rules version 8), `approval-parts-design.md` (rules version 7), `stand-in-design.md` (rules version 6), `mid-year-rule-design.md` (rules version 5)
Specs: `tokens-specs.md` (`NC-GYM-CARD-RULES-TOKEN`)
Examples: `tokens-examples.md`
Decision: `../decisions/tokens-and-virtual-cards.md`
Models, streams and test vectors: `gym/card-year/third-model/tokens/`

## 1. Context

A cardholder rarely shows the card's own number any more. A phone, a shop that keeps the card on file and an online checkout each hold a number that stands for the card and is good in one place only. And a cardholder who does not trust a shop can ask the issuer for a virtual card: a number with a limit of its own, perhaps for one shop, perhaps for one purchase.

In version 12 an account has, beside its card, up to two tokens and one virtual card. A record issues one or ends it. An authorization request may say which of these numbers was used. The network checks a token and refuses it where it is not good, whoever answers for the credit. The issuer checks a virtual card and keeps its money.

**What a number is here.** Below version 21 every request names its account by slot, as in every version, and that decides which account is asked. The number beside it is *checked against that account*. The pipeline does not look a card up by its token, puts no number in the place of another, and hides nothing: a number contains its account in plain digits, and the record that carries it names the account as well. What the version models is where a number is good, until when, for how much, and who says no. It does not model that a merchant is kept from knowing the card. In version 21 a request names a number alone and the number says nothing of its account; `card-numbers-design.md` has what then changes in §2, §3.1 and §9 here.

Version 12 contains the versions 1 to 10. It adds one record kind, sixteen bytes to an account and two response codes, and gives `secondary_value` a meaning on three record kinds. It adds no slot, no operator, no state, no run parameter and no byte to an approval, a ledger or a statement. "Version 12" as a mark means every run with `R >= 12`. Below it none of this exists. Version 20 changes three things of it: one test more in the order of §5.2, the amounts of §5.4 that come back, and VT1, VT3 and VT6 of §8 (`entry-limits-design.md`).

| Word | Meaning |
|---|---|
| Number | The 16 digits of §2. A record that carries one has it in `secondary_value` |
| Class | The second digit of a number: 1 first token, 2 second token, 3 virtual card. Also the place on the account that the number belongs to |
| Token | A number of class 1 or 2. The network answers for it |
| Virtual card | The number of class 3. The issuer answers for it |
| Credential | What an account holds in one of the three places: a kind, a state, a last good month and perhaps a merchant |
| By the card itself | Of a request: its `secondary_value` is 0 |
| Good | Of a credential, for a request: §5.1 |
| Amount left | `card_left`: what the virtual card may still approve |

*Routed*, *in time*, *late*, *overtaken*, *proven*, *claimed* and *refused* are those of `stand-in-design.md` §2 and `front-of-path-design.md` §1. A *refused leg* is one that ought to prove itself and does not. It is a dead letter, and no request comes of it. Where the network or the issuer refuses a number, the request has arrived and gets a code.

## 2. The Number

`9 C IIIII AAAAAAAA K`, sixteen decimal digits as one integer:

| Digits | Field | Value |
|---|---|---|
| 1 | — | 9, which no card network uses |
| 2 | `C` | the class: 1, 2, 3; 0 is kept for the card itself |
| 3 to 7 | `I…` | the issuer, `1 + a mod I`, with leading zeros |
| 8 to 15 | `A…` | the account within its issuer, `a div I` |
| 16 | `K` | check digit: with every second digit doubled, beginning at the one before it, and the digits of all products added, the sum over all sixteen is a multiple of 10 |

Account 41 with `I = 4` belongs to issuer 2 as its account 10. Its first token is `9100002000000105`.

An account has one number of each class for the whole year. An ended number is not replaced by another: its place stays taken (§4).

The number is computed from the account and never stored. Whoever sees one can compute the others. In version 21 the eight digits `A…` are drawn, and neither is true any more (`card-numbers-design.md` §3).

**Eight digits must be enough.** A run whose last account would need a ninth, `(A − 1) div I > 99,999,999`, is refused at the start under the name of `I`. With one issuer that happens above 100,000,000 accounts; a run with eleven issuers or more never reaches it.

**No record carries class 0.** A request by the card itself has 0 in `secondary_value`. If the card's own number meant the same, one fact could be written in two ways. An authorization leg or a `CREDENTIAL` with a number of class 0 is malformed.

## 3. Records

### 3.1 The number on an authorization leg

`AUTH_DECIDE` and `AUTH_RECORD` carry the number in `secondary_value`, or 0 for a request by the card itself. Both legs carry the same. A leg whose value is neither 0 nor the number of class 1, 2 or 3 of the account that its own `account_slot` names is malformed, and `card.edge` dead-letters it with reason 11. That covers a wrong check digit, a wrong issuer and the number of another account.

Such a request gets no answer. A real network would decline it; here a number that does not fit its record says that the program which wrote the record is broken, as with every other field that contradicts another.

Whether the number was ever issued is not a question of form. A leg with a number that the account does not hold is accepted and answered with 9.

**A number and a wrong value.** A leg whose keyed value is wrong or missing is a dead letter as well, as in version 10, whatever its number is. Both faults have reason 11 at operator 0, so a leg with both is one dead letter, and which test comes first cannot be seen (`TOKEN-008`, `TOKEN-080`). A number that belongs to the account and is not good is no fault of the leg: with a right value it is answered with 9, and with a wrong one it is a dead letter (T09).

A clearing, an advice, a payment, a reversal and a refund carry no number: `secondary_value` stays 0 on every other kind.

### 3.2 `CREDENTIAL`

Category code 12, `domain_id` the AUTH slot of the account, `secondary_value` the number to be issued or ended. `primary_value` is the limit of a virtual card in cents, 1 to 99,999,999, when one is issued. On every other `CREDENTIAL` it is 99,999,999, because no data record may carry 0 there (`WIRE-073`).

| Payload | Type | Field | On an issue | On an end |
|---|---|---|---|---|
| `0` | u8 | `action` | 1 | 2 |
| `1` | u8 | `kind` | §4.1, one that fits the class | 0 |
| `2` | u8 | `last_month` | 0 to 127 | 0 |
| `3` | u8 | — | 0 | 0 |
| `4..8` | u32 | `merchant` | 0 to 1,048,575 for kinds 2, 6 and 7, else 0 | 0 |
| `8..64` | — | — | 0 | 0 |

Everything else is malformed and dead-lettered with reason 11. A `CREDENTIAL` belongs to a day of the run and before its end, like a `LIMIT_SET`, and like one it is not limited to the month in which it arrives.

## 4. What an Account Holds

### 4.1 Four fields

| AUTH offset | Type | Field | Owner |
|---|---|---|---|
| 48 | u32 | `token_1` | network |
| 52 | u32 | `token_2` | network |
| 56 | u32 | `card_left` | issuer |
| 60 | u32 | `card_word` | issuer |

A word holds, from its lowest bit:

| Bits | Field | Values |
|---|---|---|
| 0 to 2 | kind | 0 none; tokens: 1 device wallet, 2 merchant's file, 3 online checkout; virtual cards: 4 reusable, 5 single use, 6 reusable at one merchant, 7 single use at one merchant |
| 3, 4 | state | 0 never issued, 1 active, 2 ended |
| 5 to 11 | last good month | counted from the calendar month of `START_DAY`, which is 0 |
| 12 to 31 | merchant | for kinds 2, 6 and 7, else 0 |

Twenty bits hold every merchant that the generator can make. A merchant id has 32 bits, and a request from a merchant beyond 1,048,575 is accepted like any other. It never matches a word: all 32 bits are compared.

### 4.2 Issue and end

- **Issue.** When the state is 0, the word takes kind, merchant and last good month from the record and becomes active, and `card_left` becomes the limit when the class is 3. In any other state the record changes nothing.
- **End.** The state becomes 2. Kind, merchant, month and `card_left` stay.

The state only rises, and this settles every order of the two:

| What comes | What it leaves |
|---|---|
| The same issue twice | One credential |
| Two issues that differ | The first. Nothing on the account shows that there was a second |
| An end, then the issue | An ended place that no issue fills. The number is lost for the year |
| An end twice, or an end after the last use of a single-use card | Ended |
| An issue after the end | Ended |
| A third token | Cannot be written: there are two classes |

**An account that is not open.** A `CREDENTIAL` takes effect there as on any other account and waits for the opening. This is what the earlier versions do with a `LIMIT_SET` (`LIMIT-010`) and with a payment (`WIRE-134`). No version has a rule that drops a record because the account is not open. The network could not follow one: whether an account is open stands in a byte of the issuer, and the network does not read it.

### 4.3 The last good month

In every settlement step, that is at every effective TICK, each active credential whose last good month lies before the month of the TICK is ended. The month of the TICK is that of its own timestamp: at 1 February 00:00 it is February, and the January numbers end; at 31 January 23:00 they do not.

A request is never compared with a date. Three things follow:

- When the step at the turn of a month is missing, a number stays good until the next effective TICK. With hourly steps that is one hour for each one missing (T31).
- A TICK that is ignored ends nothing (T31, T32).
- A number that is issued when its month is already over is good until the next effective TICK (T32).

The first is a price and not a fault. A decision operator has only the record and the account's bytes, and the record's timestamp is what its sender wrote.

## 5. The Decision

### 5.1 When a number is good

| Kind | Good when active and |
|---|---|
| 1 device wallet | `entry_mode` is 2, contactless |
| 2 merchant's file | `entry_mode` is 5, on file, and the merchant is the token's |
| 3 online checkout | `entry_mode` is 6, online, whatever came of the authentication |
| 4 to 7 virtual card | `entry_mode` is 4, 5 or 6. Nothing can read a card that does not exist |

The merchant lock of kinds 6 and 7 is not part of this. It is a control that the cardholder chose, and it has the other code.

A token takes its place among the entry modes of version 10. It needs no field of its own that says how it came.

### 5.2 Who refuses, and in which order

The first row that applies gives the answer. A refused leg comes to none of them.

| | In time | Code | Said by |
|---|---|---|---|
| 1 | the issuer named is not the account's | 4 | network |
| 2 | a token that is not good | 9 | network |
| 3 | a virtual card that is not good | 9 | issuer |
| 4 | the account is not open | 3 | issuer |
| 5 | the request limit is used up | 5 | issuer |
| 6 | a virtual card at another merchant than its own, or an amount above `card_left` | 10 | issuer |
| 7 | the amount is above the credit available | 2 | issuer |
| 8 | otherwise | 1 | issuer |

| | Late | Code | Said by |
|---|---|---|---|
| 1 | the issuer named is not the account's | 4 | network |
| 2 | a token that is not good | 9 | network |
| 3 | a virtual card, in whatever state | 7 | network |
| 4 | overtaken, or above a limit of the network | 7 | network |
| 5 | otherwise | 6 | network |

Code 9 is `DECLINED_CREDENTIAL`: this number is not good here. Code 10 is `DECLINED_CONTROL`: the number is good, and what its owner allowed it is not enough. `tokens-examples.md` T29 has the answer for every pair of reasons.

**The network refuses a bad token before it asks whether the issuer is late.** The answer is therefore the same on a good day and on a bad one, and the request never reaches the limits of stand-in.

**The network declines a virtual card for a late issuer.** Its controls are the issuer's bytes, and the network has no copy. Code 7 is stand-in's own refusal, and three things look alike in it: a virtual card, a request that was overtaken, and one above the network's limits. Nor does it say whether the virtual card was still good. The approval keeps the entry mode and not the number, so nothing in the state tells them apart. The stream does.

**What the order hides.** A number that is not good at an account that is not open gets 9, though a missing account is the greater fault. The network has to come first with a token, and one order for all three numbers is easier to know than two.

### 5.3 What a declined request leaves

A request that is answered with 9 or 10, and a virtual card that the network declines, leave what a request without a route leaves (but that from version 17 on the issuer's answer to a virtual card marks an open block, `stand-in-complete-design.md` §5.2): a log entry, `window_next` and `network_next`, a place in the count of the request limit. They leave no hold and no egress, and nothing in `standin_sum` and `standin_count`. They use nothing of the virtual card.

The request limit counts them because it reads nothing of a record but its request number. The price is that of a claimed request in version 10: whoever sends numbers that are not good can use a cardholder's limit up (T28), fill the log and move the window. He needs no key for it, since he can type the number. From version 21 on this holds of numbers that were issued: a request with one that nobody has finds no account and costs none anything (`card-numbers-design.md` §5.3).

**What the closed door gives a virtual card, and what it takes.** A forged confirmation at a checkout never reaches the issuer. It costs the cardholder no log entry, no request number and no place under the request limit, and nobody asks for the merchant or the amount (T14, T25). A genuine confirmation whose value was damaged on the way gets no answer at all, not even a decline. A virtual card that is typed in, on file or unconfirmed is claimed, and for it nothing changes.

**What a sender without the key learns.** From a wrong value nothing: the leg is a dead letter, whether its number is good, ended or was never issued. About a device wallet token he learns nothing in any other way either up to version 20, since every use of it that only claims gets 9. The other numbers may be claimed, and there the code tells him:

| He claims with | Ended, or up to version 20 never issued | Good |
|---|---|---|
| a virtual card, issuer in time | 9 | 1, or 10 at another merchant or above `card_left` |
| a virtual card, issuer late | 7 | 7 |
| a token of a merchant's file at that merchant, or a checkout token without a confirmation | 9 | 1, late 6 |

**From version 21 on a number that was never issued gets no answer, whatever its class** (`card-numbers-design.md` §5.3). So an answer, whichever code it has, tells him that the number was issued, also the 9 for a device wallet token and the 7 for a virtual card whose issuer is late. He can use the wallet token no more than before.

So one cent, typed in, shows whether a virtual card is good, and a 10 shows that an amount is above what is left. Each try that finds an account takes a place under the request limit from the cardholder, and an approved one takes the money too. Another code would not hide it, because the approval itself is the answer. To close it, every request with a number would have to prove itself. That ends virtual cards by telephone, in a merchant's file and at an unconfirmed checkout, and gives a merchant's file a value that version 10 does not know.

### 5.4 The money of a virtual card

Only code 1, written into the decision log, spends from it. In the same moment `card_left` falls by the amount, and a single-use card ends. So:

- Two requests in one settlement step cannot spend the same cent (T11).
- A decline for any reason, a late request and a refused leg use nothing (T13, T14, T25).
- A repeat uses nothing, nor does a request that comes after its window has closed (T16, T17).
- A seventeenth request of a window is answered by nobody and uses nothing (T18).
- `card_left` and the decision log entry are in the same slot and so in the same image. A kill takes both back or neither (T19).
- Which of two requests is paid depends on which arrives first, not on their numbers (T17).

A reusable card with 0 left stays active and answers 10. A used single-use card is ended and answers 9; what was left of its limit stays in `card_left` and can never be spent. So `card_left` and the sum of all approvals by the number always make up the limit.

**What was approved is gone.** `card_left` only falls. The account gets credit back in four cases, and the virtual card in none:

| Case | The account | The virtual card |
|---|---|---|
| The charge is lower than the approval | the hold goes, the charge is posted | keeps the whole approval as spent (T21) |
| No charge comes, and the hold expires | the hold goes | the same (T22) |
| The purchase is reversed, in full or in part | the hold falls or goes, or what was posted comes back | the same |
| The merchant refunds the purchase | the balance falls | the same |

*The price.* A cardholder with a limit of 100.00 whose purchase of 60.00 is cancelled has 40.00 on the virtual card. A petrol pump that asks for 100.00 and charges 40.00 uses up 100.00. A single-use card is gone after an approval that never became a purchase. The remedy is another number, and in this version an account has one for the year. To give an amount back, the approval would have to say which number it came under, and no approval has that below version 20.

**The limit binds what is approved, not what is charged.** A clearing carries no number and is posted in full, as in every version, and so are the parts of a purchase that is cleared in several. A merchant that charges 250.00 after an approval of 100.00 by a virtual card with a limit of 100.00 is paid 250.00. The clearing is flagged as every clearing above its approval is (T23).

## 6. The Keyed Value of a Token

A phone does not only send another number. It proves with each purchase that it may use it. Version 12 has this from version 10's evidence value and adds nothing to it: the message under the key contains `secondary_value` (`FRONT-012`, message bytes 32 to 39), so the value for a request by a number is another than the value for the same request by the card.

| Tried on a request with a device wallet token | The value | Outcome |
|---|---|---|
| The value of the same purchase by the card itself, or by the other token | wrong | dead letter |
| Another amount, another merchant, another account | wrong | dead letter |
| The value of an earlier request, on a new one | wrong, since the approval slot is covered | dead letter |
| The whole record again | right | none: the request has its answer |
| A token's value on a request by the card itself | wrong | dead letter |
| No value | missing | dead letter |

*The key.* Version 10 has one constant key for everything, and version 12 keeps it. There is no key of a token, so "the key of another token" cannot be tried. What takes its place is the value of another number, the first row.

*What is asked of which number* is version 10's table, unchanged. A device wallet always proves itself, because every contactless request does. An online checkout is proven when the authentication succeeded and otherwise only claimed. A token in a merchant's file and a virtual card typed in are claims. The merchant's file is not helped by a value either: version 10 refuses one there.

Because category, issuer and time are not in the message (`FRONT-015`), a token does not bind them.

## 7. The Versions Under This One

| Version | What a number changes there |
|---|---|
| 1 to 4 | Nothing: cycle, interest, payment, clearing, late fee and the lives of an approval read no number. A clearing is posted whether its number has ended or not (T24) |
| 5, request limit | Every request with a number counts, refused or not. The limit is tested before the controls of a virtual card (T14, T28) |
| 5, change of the rules | §11 |
| 6, stand-in | A good token is approved within the network's limits and counts there. A bad token and a virtual card count in neither `standin_sum` nor `standin_count` (T01, T07, T25). An approval under a token is advised like any other. From version 17 on the limits are those of the block (`stand-in-complete-design.md` §11) |
| 7, parts and reversal | Nothing on the account's side. A single-use card is used up by the approval, not by a clearing, so a purchase under it can be cleared in as many parts as any other. A reversal lowers a hold or a balance and gives the virtual card nothing back (§5.4). For a request that got 9 or 10 it does what it does for one that got 2 |
| 8, interest | Nothing: a purchase is part of the balance, whichever number it was made with, and the account has one rate |
| 9, refunds | Nothing: a refund names its purchase by the approval slot and never by a number, and gives the virtual card nothing back (§5.4) |
| 10, presentation | §6. A refused leg is a dead letter whatever its number is, and is not counted (T08, T09, T14). Of a request that arrives the result is stored, whatever the number did |

**A stream without numbers** gives the same results at versions 10 and 12. With no record of category 12 and `secondary_value` 0 on every authorization leg, two runs with equal other parameters, `RUN_TAG` included, agree in every byte of the slot table, of egress and of the dead letters. The one exception is a run that needs a ninth digit (§2): version 10 accepts it, and version 12 refuses it at the start.

## 8. Invariants

Beside those of version 10. "The ingress" means that the checker reads the stream as well.

| | Holds | Needs |
|---|---|---|
| **VT1** | Each word has a form: a kind of its class or 0, a state of 0 to 2, state 0 only with a word of 0, an active one only with a kind, a merchant only with kinds 2, 6 and 7. `card_left` is at most 99,999,999, and 0 when `card_word` has no kind | one image |
| **VT2** | Kind, merchant and month are those of the first issue that found its place empty. An ended word has a reason: an end, a use of a single-use card, or a month that is over | ingress |
| **VT3** | The limit issued less `card_left` is the sum of the egress records that carry the virtual card's number. A single-use card has at most one, and is ended when it has one | ingress, egress |
| **VT4** | No egress record carries a number that was not good, or a merchant that the card is not locked to, when the request came | ingress, egress |
| **VT5** | At a barrier right after a TICK, no active word has its last good month before that of `last_settle_ns` | one image |
| **VT6** | From one barrier to a later one no state falls, no kind, merchant or month of an issued word changes, and `card_left` does not rise once the card is issued | two images |
| **VT7** | A request by the card itself never has 9 or 10, a token never 10, a virtual card never 6 | ingress |

Two earlier ones have another form here. V13 no longer calls AUTH bytes `48..64` reserved. VS5 leaves 9 out beside 4 and 15, and 10 stays in, since only the issuer says it. VF1 to VF4 hold as they stand.

*What they miss.* An amount that was spent twice or not at all shows only when the limit and the egress are at hand (VT3). An image alone cannot tell a `card_left` that is a cent too high from a right one. The proof design lists the wrong programs that pass every invariant.

## 9. What No Check Can See

- **A number that is left out.** The account can be read off a virtual card's number. Whoever does so can ask by the card itself, typed in, and no limit, lock or single use applies (T34). *The controls protect against a merchant who uses the number as it is, and against nobody else.* In life the account cannot be read off the number, and this hole does not exist. In version 21 it does not exist here either: the card's own number has digits of its own (`card-numbers-design.md` §7).
- **Which number an approval came under.** The approval keeps the entry mode and what it proved. With the ingress at hand the decision leg says it.
- **Two legs that disagree.** The record leg's number is tested for its form alone. When it is another than the decision leg's, nothing shows it (T35).
- **A `CREDENTIAL` that is missing or late.** A lost end leaves a number good; a lost issue looks like a number never asked for; of two issues that differ, the first is believed. The record carries no counter that would show a gap.
- **Who sent it.** A `CREDENTIAL` proves nothing about its sender. Neither does a `LIMIT_SET` or an `ACCOUNT_OPEN`.
- **A claimed use.** A token at an online checkout without a confirmed authentication, one in the merchant's file and a virtual card carry no proof. A stranger who has the number can use it wherever it is good, until it is ended or used up. What limits the harm is the place it is good in, and that is what a token is for.
- **The month of a step that did not come** (§4.3).
- **A false TICK.** One TICK stamped months ahead ends every credential up to that month for good, as it closes cycles and lets holds expire.

## 10. Well-Formed Streams

Beside what the earlier versions ask: both legs of a request carry the same number; each place has at most one issue and at most one end, and the end does not come first; no `CREDENTIAL` and no leg is malformed; a request that is answered with 9 or 10, and a virtual card that the network declines, has neither clearing nor advice. No example, line or invariant but VS5 depends on it.

## 11. The Version of a Run

A manifest names 12 like any other version, and a run with `R = 12` takes the parameters of version 10. A run with `R = 11`, which this tree does not have, is refused, and so is 13.

**No year changes into version 12, or out of it.** In the words of `year-change-design.md` §3 the change from the version below is *possible and not offered*. Every image of that version has zeros in AUTH bytes `48..64`, and 0 says that no number was ever issued, which is true of every account at that barrier. No byte that the older version writes gets another meaning. It is not offered, because no stream, no comparison and no planted fault judges it, and a year that begins with version 12 can show everything that this version adds. So `--apply-rules` with 12 for the image of a run at another version is refused, and so is any other version for an image of version 12. A run that is resumed under its own version is no change.

## 12. What Later Areas Take from Here

| Area | What it finds, and what it needs |
|---|---|
| Giving an amount back to a virtual card | An approval does not say which number it came under, and a clearing, a reversal and a refund carry none. A reversal and a refund give a virtual card nothing back (§5.4) below version 20, whose approvals say that they are the virtual card's |
| Limits by entry method | Bit 7 of `APPROVAL.presentation` is kept for it, to say that an approval was made with a virtual card. The bit has to come from one of the two legs, and they may disagree (T35), so that area says which one counts. `card_left` becomes a signed number, since a charge can come after a later approval, and the rule that it only falls ends (`entry-limits-design.md` §5) |
| Card numbers resolved in front of the engine | Version 21 (`card-numbers-design.md`). A number no longer contains its account, `FRONT-012` covers it as it is, and the first point of §9 goes away. The form test of §3.1 compares with the issuer and the class alone, and the list decides the rest |
| An account that changes | A blocked card needs its numbers to stop as well, which is a test on the account and not on the word. A state "suspended" is not planned here or there: a word only moves forward |
| Kinds of authorization | A single-use card ends at the first approval. A hotel that asks for more later is refused with 9, and a card locked by amount with 10 |
| Disputes | A credit goes to the account. `card_left` does not rise, and a credit names no number |
| A second party before the network | The number is read by the network and the issuer. Who may store one is that area's question |

*Ending the card's own number* is not part of this version. It has no word on the account: a lost card would need one, and every request by the card itself a new test. The class digit 0 is kept for it.

## 13. House Rules

No public text that was read gives a value for any of these.

| | Rule | Value |
|---|---|---|
| HR-T1 | Layout of a number, its first digit, its classes | §2 |
| HR-T2 | Tokens and virtual cards on an account | two and one, one number of each for the year |
| HR-T3 | A number that does not fit its record | malformed, not declined |
| HR-T4 | The card's own number on a record | malformed; 0 means the card itself |
| HR-T5 | The record that issues and ends, its layout, and 99,999,999 where there is no limit | §3.2 |
| HR-T6 | Kinds, and the entry mode each token is good for | §4.1, §5.1 |
| HR-T7 | Virtual cards by keyed, on file and online alone | §5.1; the source has the principle, not the list |
| HR-T8 | Controls of a virtual card: one amount for its life, one merchant, single use | §5.4 |
| HR-T9 | The amount falls at the approval and never rises | §5.4 |
| HR-T10 | An end takes the place for good, also before the issue | §4.2 |
| HR-T11 | Issue and end take effect on an account that is not open | §4.2 |
| HR-T12 | Months are ended by the settlement step | §4.3 |
| HR-T13 | Codes 9 and 10 and the order of the tests | §5.2 |
| HR-T14 | A virtual card is declined with 7 for a late issuer | §5.2 |
| HR-T15 | One key for every number | §6 |

## 14. Sources

Rules of one card network, read as text; the tree keeps no copy. They speak of programs that members join. This document takes the shape of a few duties and none of their numbers.

| Text | What it carries | Used for |
|---|---|---|
| Mastercard Rules, 1 December 2026, 6.1.4 | The network allocates tokens and holds the mapping. A token's cryptogram, when there is one, has to be validated in the authorization | The network answers for a token; a value that is present is checked (§6) |
| The same, 9.2.4 | Who runs a device wallet uses a token only for the purpose for which it was made | The entry mode of kind 1 (§5.1). That kind 3 is good online only is the card year's own rule |
| The same, 9.3.1 | A token on a merchant's file is used between that cardholder and that merchant alone | The merchant of kind 2 |
| The same, 6.6 | A virtual account has no physical card and cannot be read electronically. The issuer tells the cardholder how it may be used. It marks a consumer's single-use virtual number as such in its answer to the merchant, with merchant advice code 41 | The modes 4, 5 and 6; that single-use numbers exist. No limit by amount or by merchant is described |
| The same, 6.6 | A number put into a phone for a card is no virtual account | Tokens and virtual cards are two things |
| Transaction Processing Rules, 9 June 2026, definitions | A token stands for the card number and passes the same check-digit test. The network's vault may also map and validate | The check digit of §2; the network's part |
| The same, on requests that a merchant starts and sends again | The cryptogram of the declined request must not be sent again | The value covers the request (`front-of-path-design.md` §4) |
| The same, 2.2.2 | A network that answers for an issuer validates chip cryptograms and authentication values | The network's order when late |
| Security Rules and Procedures, 4 August 2026 | Tokens bound to a device | Nothing taken |

**Not opened:** the framework in which the card networks describe tokens, with its layouts, its levels of assurance and its limits of use. The public overview that its owner gives of it was not used either. Everything here that resembles it is a house rule.

**Where this version departs from the texts.** Here the network does not map a token to a card, since the request names the account already; it only checks. A number contains its account. A token of a merchant's file carries no cryptogram and may not. A request with a bad number form is not answered. The answer to a merchant does not say that a number was good once only.

## 15. Decisions & Alternatives

The main choices are in `../decisions/tokens-and-virtual-cards.md`. This table has those made here.

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **An account that is not open** | Issue and end take effect | No effect, and counted | No version drops a record for that reason, and none counts it. The network cannot read whether an account is open. With the issuer alone obeying, a virtual card would behave otherwise than a token |
| **The card's own number, class 0** | Malformed on a record | Accepted as another way to write 0 | One fact, one way. A later version can accept it; to withdraw it later would break streams |
| **Late virtual card** | 7 | A code of its own | An observer of the codes cannot tell it from stand-in's other refusals. A code of its own would show, and the codes from 11 on belong to other areas |
| **The number before the open account** | For all three | The virtual card after it | The network must test a token first. Two orders would have to be remembered |
| **A number that is not good, with a wrong value** | Dead letter | An answer with 9, tested before the value | `card.edge` tests the value before anybody reads the account, and whether a number is good stands on the account. An answer would give a forger a log entry, a request number and a place under the request limit, which version 10 has just taken from him. By claiming he can still learn whether a virtual card is good (§5.3) |
| **The controls after the request limit, before the funds** | Yes | After the funds | A limit that the cardholder set is reported even when the credit would not suffice either. The price: whoever has the number learns whether an amount is above `card_left` (§5.3) |
| **Entry modes of a virtual card** | 4, 5, 6 | All | A chip that proves itself for a card without a chip would be proven, and wrong |
| **Merchant in the word** | 20 bits, compared as 32 | A hash of the merchant | Two merchants could share a hash, and one of them could spend the other's card |
| **`card_left` at the end** | Kept | Set to 0 | The sum of what was approved can always be read off |
| **What `primary_value` holds without a limit** | 99,999,999 | 0 | `WIRE-073` rejects 0 on every data record, and that line is older and implemented |
| **Two tokens as two words** | Fixed places | A list with token ids | Sixteen bytes, no search, and "a third token" cannot be written |
| **A value for the merchant's file** | None, as in version 10 | Every token leg must carry one | It would change version 10's table for requests by the card itself, or make the table depend on the number |

## 16. Specification Map

| Section | Lines of `TOKEN` |
|---|---|
| §2, §11, parameters and versions | 001 accepted parameters, 002 a ninth digit, 003 no part of a slot or a run beyond these, 004 versions 10 and 12 |
| §2, the number | 005 the digits, 006 the check digit, 007 known numbers |
| §3.1, the authorization legs | 008 a number that is none, 009 accepted, 010 every other kind, 011 the legs may disagree, 080 a refused leg |
| §3.2, `CREDENTIAL` | 012 payload, 013 its slot and its number, 014 an unknown action, 015 a malformed issue, 016 a malformed end, 017 the amount, 018 zero bytes, 019 accepted, 020 no money of the account, 021 record kinds, 022 a known record |
| §4.1, §4.2, what an account holds | 023 the slot, 024 a word, 025 an issue, 026 an issue that comes too late, 027 an end, 028 an account that is not open |
| §5.1, when a number is good | 029 a token, 030 a virtual card, 031 no date |
| §5.2, the answer | 032 not routed, 033 a token that is not good, 034 a virtual card that is not good, in time, 035 not open, 037 a control, 038 the credit decision, 040 a virtual card and a late issuer, 041 the network's answer, 042 the network approves, 043 what the network reads |
| §5.3, what a declined request leaves | 044 the counters of the network, 045 the limit test, 046 the network's answer stands, 047 the log entry, 048 no egress and no hold, 049 `window_next` |
| §5.4, the money of a virtual card | 050 an approval, 051 a single use, 052 nothing else spends, 053 nothing gives back, 054 no other record, 055 egress |
| §4.3, the last good month | 056 the month of a day, 057 the step ends a number, 058 nothing else does, 059 what a TICK changes |
| §5.2, §3, codes and bytes | 060 response codes, 061 declines, 062 bytes of each kind, 063 half slots |
| §6, the keyed value | 064 the value covers the number, 065 a known request |
| §8, invariants | 066 VT1, 067 VT2, 068 VT3, 069 VT4, 070 VT5, 071 VT6, 072 VT7, 073 V13, 076 VS5 |
| §8, the checker | 077 one table, 078 below version 12, 079 the slot reported |

## 17. Open Questions

1. Whether an amount should come back to a virtual card. It would need a mark on the approval (§12).
2. Whether every use of a token should have to prove itself (§6). It would make a token stronger than the card it stands for, as it is in life for phones.
3. Whether the entry modes of a virtual card should be fewer: "keyed" is a clerk who types a number read out over the telephone.
