---
parent: rules
---

# rules — The Card Year's Records beside Published Card Messages

Parent: `rules-design.md`, whose terms it uses. It covers rules versions 1 to 5
Decision: `../decisions/wire-edge.md`

This document owns no requirement lines and changes no byte. No program reads or writes the messages named here.

## 1. Context

The card year reads and writes 128-byte records of its own. Card systems exchange messages in two families of formats: ISO 8583, a bitmap of numbered *data elements* (DE), and the acquirer-to-issuer card messages of ISO 20022 (ATICA, message names `cain.…`), which are XML. This document sets every field of every record beside its place in both. It says

- what each record would be as a real message, and where the meanings differ (§3 to §7);
- which fields of a real message the card year has no home for (§8);
- which of its own fields no message carries, and what must stand beside a file of messages (§9);
- which rows later areas owe (§10), and what is not claimed (§12).

A *message* below is one document or byte string in a published format, except in *message number*, which is the card year's `sequence_id`. *Request*, *leg*, *approval* and *settlement step* are those of `rules-design.md` §1.1. A *writer* turns a stream into messages, a *reader* turns messages into a stream. Neither exists.

## 2. Sources and Grades

| Mark | Source | What was read | What it supports |
|---|---|---|---|
| **M** | Transaction Processing Rules (Mastercard), 9 June 2026 | In part, as text: the passages that name a data element or message type | Which message and element carry a thing, as this one network uses them, and the names of values. It is a rule book, not a format: lengths and layouts are elsewhere, in documents that are not public |
| **P** | `moov-io/iso8583`, commit `a94a3c21e8cfae2d4aed4765a99404401f2030a2` | `specs/spec87ascii.go` and `docs/mti.md`, whole | Name and length of a data element in the 1987 edition; the digits of a message type. A secondary description: the standard is sold and was not opened |
| **G** | ATICA, from `rust_iso20022` 0.1.6 (commit `760787ff5b5014d045bc22a974a952e7af1bf057`) | The Rust types that this package generated from the schemas | That an element of this name stands at this path, its type and its length. Nothing about its meaning in prose, and nothing certain about which elements are mandatory |
| **L** | Message function codes, from the package `@taprsvp/iso20022_external_codes` 1.0.1 | One file, `external_message_function_code.json` | The words for a function code, in a republished copy |

The schemas, the definition report and the code lists of ISO 20022 were not opened: the publisher refuses scripted downloads. Every ATICA name here is therefore graded **G**, a name from a generated copy. §11 says what would raise the grade. Both marks on one name mean that both sources have it. "None" means that no source read has a place for the field, not that none exists.

An ATICA path is written below the message's root element, with the short element names of the schemas. The versions are V05 for cain.001 to cain.006 and V04 for the others.

**Where M was read**, by the manual's own numbers:

| Rule | Data elements and types |
|---|---|
| 2.1, 2.2 | DE 3 value 00; DE 39 value 00; DE 105 repeated through the life of a transaction; 0100, 0110, 0120, 0400, 0420 |
| 2.6, 2.7, 2.7.1 | DE 61 subfield 7, DE 48 subelement 61 (final amount); retries after a decline |
| 2.8 | The end of a hold; reason 4808 |
| 2.9 | DE 22; DE 48 subelement 63; DE 63; DE 104; DE 15 |
| 2.10.1 | 1240; DE 25 values 1403 and 1404; DE 6; matching a clearing |
| 2.11, 2.11.1 | DE 95, DE 90; DE 39 values of a reversal |
| 2.13 to 2.13.2 | DE 3 value 20; answers to a refund; link to the purchase |
| 3.3.1 | DE 39 value 10 with DE 6; DE 48 subelement 84; values that bar a retry |
| 3.8.4, 4.1, 4.9, 4.10.1 | DE 49; DE 55, DE 35; DE 54, DE 28; DE 4 in a 1240 |
| 4.5.5 | Names of most DE 39 values; DE 2 in a 1240 |
| 5.4.2, 5.5.1, 5.5.2, 6.1 | DE 42; DE 38; DE 43, DE 18, DE 26; DE 3 value 28 |
| Appendices C and D | DE 12, DE 45; 1442 |

**Two editions of ISO 8583 meet here.** The first digit of a message type is the edition (P): 0 for 1987, 1 for 1993. The manual's authorization messages are 0100, 0110 and 0400, its clearing messages 1240 and 1442 (M). A data element can change its meaning between them. DE 25 is a point-of-service condition code in the 1987 table (P) and a message reason code in the 1240 (M). The merchant category is DE 18 in a 0100 and DE 26 in a 1240 (M). P alone therefore says nothing about a 1240, and such an entry is marked **P, 1987 only**: the element is a guess carried over from the older edition.

## 3. What Every Record Has

The envelope of `rules-design.md` §3.1. Fields whose place depends on the record kind are in the tables of §4 to §6.

| Field | ISO 8583 | Grade | ATICA | Grade | Note |
|---|---|---|---|---|---|
| `category_code`, `status_flag` | message type, four digits | M, P | the message itself, and `Hdr/MsgFctn` | G, L | A request is one message and two records. `status_flag` also tells an egress record, `0x02`, from its request |
| `domain_id` | none | — | none | — | The slot addressed. It follows from the account, the request number and the run parameters |
| `layout_id` | none | — | none | — | A constant, `0xA0`. `Hdr/PrtcolVrsn` names the version of a protocol, which is another thing |
| `secondary_value` | none | — | none | — | Zero in versions 1 to 5 |
| `record_crc32`, `record_flags` | none; DE 64 is a message authentication code | P | none; `SctyTrlr` | G | The CRC finds accidents. The two published places are for proof of origin, which needs a key |
| `dlq_op_index`, `dlq_reason` | none | — | `PrcgRslt/ErrDtl` of a response | G | Zero on input (§6.3) |
| `op_scratch` | none | — | none | — | Zero in every file |

## 4. Records That Are Real Messages

### 4.1 An authorization request: `AUTH_DECIDE` and `AUTH_RECORD`

Both records together are one request: **0100** (M, P) or **cain.001** `AuthorisationInitiation`, root `AuthstnInitn` (G), with the function `REQU` (L).

| Field, on both records | ISO 8583 | Grade | ATICA | Grade | Where the meanings differ |
|---|---|---|---|---|---|
| `sequence_id` | DE 11, 6 digits, holds its last six | P | `Hdr/XchgId`, 35 characters | G | The card year's number is unique in the whole stream. DE 11 starts again after 999,999. §9.3 settles where the whole number goes |
| `timestamp_ns` | DE 7, 10 characters | P | `TxId/TrnsmssnDtTm` | G | The record has the time of the event; the message the time of sending. The card year does not tell them apart. Ten characters cannot hold a year and a fraction of a second beside month, day and time. How finely ATICA may state a time is not known here |
| `primary_value` | DE 4, 12 digits | M, P | `TxAmts/Amt` | G | Whole cents of one currency. How ATICA writes the minor unit has to be read first: the type is called "implied currency and amount" |
| `account_slot` | DE 2, a card number of up to 19 digits | M, P | `Card/PAN`, 19 digits; or `AcctFr/Id`, 70 characters | G | **No true home yet.** The card year has an account and no card. A card number names a card, and several can belong to one account |
| `approval_slot` | DE 37, 12 characters | P | `TxId/LifeCyclId`, 36 characters | G | The card year's sender knows the approval's place before it asks. In the manual the network gives the identifier in the *answer*, and later messages repeat it: DE 63 with DE 15, and DE 105 subelement 001 (M). §4.4 |
| `merchant` | DE 42, 15 characters | M, P | `Accptr/Id`, 35 characters | G | A number without a name or a place. Written as digits |
| `mcc` | DE 18, 4 digits | M, P | `Cntxt/MrchntCtgyCd` | G | The record admits up to 65,535; a message has four digits. Every code of the generator has four |
| `issuer` | none | — | `Issr/Id`, 11 digits | G | In ISO 8583 no source read has an element for it; the card number leads to the issuer. In the card year it is what the sender claims, and a wrong one is a reason to decline |

- **Two records, one message.** A reader writes both records from the one message. A writer refuses a request whose two records disagree or of which one is missing: it has no message form.
- **What `AUTH_RECORD` is.** The issuer's own record of the request. It is never sent anywhere, and no second message corresponds to it.

### 4.2 The answer to a request

The answer is **0110** (M, P) or **cain.002** `AuthorisationResponse`, root `AuthstnRspn` (G). The card year writes it in two places:

- **Approved:** an egress record, the `AUTH_DECIDE` leg with `status_flag` `0x02` and a new CRC.
- **Declined:** no record. The code stands in the approval's `response` once its window has closed. A file of all answers therefore needs the savepoint export beside egress.

| Field | ISO 8583 | Grade | ATICA | Grade | Where the meanings differ |
|---|---|---|---|---|---|
| egress `sequence_id`, `primary_value`, `account_slot`, `approval_slot`, `merchant`, `mcc`, `issuer` | as in the request | as there | as in the request; `OrgnlDataElmts` can name the original | G | The egress record repeats the request. Which elements a real answer has to repeat was not read |
| egress `timestamp_ns` | DE 7 | P | `TxId/TrnsmssnDtTm` | G | Still the time of the request. The card year has no time of the answer |
| response code | DE 39, 2 characters | M, P | `PrcgRslt/RspnCd` | G | §4.3 |
| approval code, absent | DE 38, 6 characters | M, P | `PrcgRslt/ApprvlCd`, 6 characters | G | §8 |

### 4.3 Response codes

The values are the names that the manual prints for DE 39 (M). They are read here from lists made for other purposes, such as which declines may be tried again; no source read defines them. The type of `PrcgRslt/RspnCd` is called an ISO 8583 response code (G), so the same values are assumed there. The type states neither a list of values nor a length, nor the edition it follows.

| Card year | Value | Its name in the manual | How well it fits |
|---|---|---|---|
| 1 `APPROVED` | 00 | Approved or completed successfully | Well |
| 2 `DECLINED_FUNDS` | 51 | Insufficient funds/over credit limit | Well |
| 3 `DECLINED_NOT_OPEN` | 14 | Invalid card number | A choice (HR-W3). The issuer knows nothing of the account until it is opened. The manual bars another attempt after 14 for a card-not-present purchase, and in the resubmission of a deferred request (M), while an account of the card year may be opened later and then approve. 72, account not yet activated, supposes that the issuer knows the account, and the manual lists it with 14 as unrecoverable (M); 46, closed account, does not occur |
| 4 `DECLINED_NO_ROUTE` | 92 | Unable to route transaction | A choice (HR-W4). The message names an issuer that does not hold the account. 15, invalid issuer, is the other reading. In ISO 8583 no message can lead to this code, because none names an issuer (§9.1) |
| 5 `DECLINED_LIMIT` (version 5) | 65 | Exceeds withdrawal count limit | A choice (HR-W5). The one value read that speaks of a count. The card year counts requests, also declined ones; the name speaks of withdrawals. The manual lets a declined deferred request be tried again after 65 (M), which suits a limit that starts anew each cycle |
| 15 `UNLOGGED` | no message | — | A choice (HR-W6). Nobody decided the request and nobody was told. It counts as declined in the books. 91, authorization system or issuer system inoperative, would be an answer the card year did not give |
| 0, no code yet | no message | — | The request's window is open, or its `AUTH_DECIDE` never came |

Codes 6 to 14 are reserved and occur in no stream. A repeated request gets no second answer.

### 4.4 A clearing: `CLEARING`

**1240**, the first presentment (M), or **cain.003** `FinancialInitiation`, root `FinInitn` (G). Which function code a presentment has in ATICA is not known here.

| Field | ISO 8583 | Grade | ATICA | Grade | Where the meanings differ |
|---|---|---|---|---|---|
| `sequence_id` | DE 11, its last six digits | P, 1987 only | `Hdr/XchgId` | G | As in the request (§9.3). No source read has a DE 11 in a 1240 |
| `timestamp_ns` | DE 7 | P, 1987 only | `TxId/TrnsmssnDtTm` | G | The time at which the merchant submits. DE 12, by the manual's account, is the date on which the goods change hands or are shipped (M), which the record does not have; the nearest is the time of the approval's request. No source read says that a 1240 has a DE 7 |
| `primary_value` | DE 4 | M, P | `TxAmts/Amt` | G | The final amount. The manual states the hold that a clearing of a partial amount releases in DE 6, the amount billed to the cardholder (M); with one currency it equals DE 4. Which amount an issuer posts was not read |
| `account_slot` | DE 2 | M, P | `Card/PAN` or `AcctFr/Id` | G | As in the request |
| `approval_slot` | DE 37 | P, 1987 only | `TxId/LifeCyclId`, exactly 15 characters | G | Below. No source read has a DE 37 in a 1240 |
| `merchant` | DE 42 | M, P | `Accptr/Id` | G | Carried; the card year does not compare it with the request. The manual names DE 42 for a transaction and not for a 1240 in particular |
| `mcc` | DE 26, not DE 18 | M | `Cntxt/MrchntCtgyCd` | G | The manual asks for the same value as in the request, in the case of instalments |
| `issuer` | none | — | `Issr/Id` | G | Carried and not read |

**How a clearing finds its request.** For a clearing marked 1403 or 1404 the manual has the issuer compare identifiers that the network assigned: DE 63 subfield 2 of the 1240 with DE 63 subfield 2 and DE 15 of the authorization, and DE 105 subelement 001 (M). How it matches an unmarked clearing was not read. Such a match can fail. In the card year the record names the approval, so a match never fails, and a clearing without a request is one whose approval slot is empty. That is a property of the card year and of no message.

**The length of the identifier.** `TxId/LifeCyclId` holds up to 36 characters in cain.001, 002, 004, 005 and 006 and exactly 15 in cain.003, cain.027 and cain.028 and wherever a message names an original transaction (G). One text can serve all of them only if it has 15 characters. HR-W1 gives it that length.

**One presentment.** Nothing in the record says that it is final, because every clearing of versions 1 to 5 is. DE 25 (M) stays empty: 1403 and 1404 speak of partial amounts.

## 5. Records That Are the Issuer's Own Events

No card message of the two families was found for these three. All go into the companion file (§9.2). None passes between an acquirer and an issuer.

### 5.1 `ACCOUNT_OPEN`

| Field | ISO 8583 | Grade | ATICA | Grade | Note |
|---|---|---|---|---|---|
| `sequence_id` | none | — | none | — | Places the event among the messages |
| `timestamp_ns` | none | — | none | — | Time of the opening |
| `domain_id`, which is `auth(a)` | none | — | none | — | The account; this record has no `account_slot` |
| `primary_value` | none | — | none | — | Credit limit in cents |
| `cycle_day` | none | — | none | — | Day of the month on which the cycle closes |

The nearest things are the class of file actions, message types 0300 to 0399 (P), and cain.023 `CardManagementInitiation` (G). By their names they maintain a file at another party and a card. Neither was found to carry a credit limit with a cycle day, and they are not used.

### 5.2 `PAYMENT` (version 2)

| Field | ISO 8583 | Grade | ATICA | Grade | Note |
|---|---|---|---|---|---|
| `sequence_id` | none | — | none | — | As above |
| `timestamp_ns` | none | — | none | — | It decides nothing: the window decides the day of receipt |
| `primary_value` | none | — | none | — | Amount paid, in cents |
| `account_slot` | none | — | none | — | The account that is paid |
| `payment_number` | none | — | none | — | Tells the account's payments apart. A real payment has an identifier of the system that brought it |

A cardholder pays a card bill through a bank, by means that no source read here describes. It must not be written as the manual's *Payment Transaction*, value 28 in DE 3 subfield 1, nor as a refund, value 20 there (M). Both are card transactions with a merchant or a sender.

### 5.3 `LIMIT_SET` (version 5)

| Field | ISO 8583 | Grade | ATICA | Grade | Note |
|---|---|---|---|---|---|
| `sequence_id` | none | — | none | — | As above |
| `timestamp_ns` | none | — | none | — | It decides nothing |
| `domain_id`, which is `auth(a)` | none | — | none | — | The account |
| `primary_value` | none | — | none | — | A number of requests, not an amount |

## 6. Records That Belong to the Stream

### 6.1 `TICK`

| Field | ISO 8583 | Grade | ATICA | Grade | Note |
|---|---|---|---|---|---|
| `sequence_id` | none | — | none | — | Number of the tick; no rule reads it |
| `timestamp_ns` | none | — | none | — | The settlement time |

A TICK tells the issuer's own books to settle. DE 15 (M, P) and `Rcncltn/Dt` (G) are dates of settlement *between parties*, printed on a message; the card year has no such settlement.

### 6.2 `CHECKPOINT` and `END_OF_STREAM`

| Field | ISO 8583 | Grade | ATICA | Grade | Note |
|---|---|---|---|---|---|
| `sequence_id` | none | — | none | — | Of a `CHECKPOINT` the epoch, of an `END_OF_STREAM` 0 |
| `timestamp_ns` | none | — | none | — | Virtual time of the barrier or the end |

They tell the engine to commit and to stop. The message class of reconciliation, 05xx (P), and `Rcncltn/ChckptRef` (G) are, by their names, about totals agreed between two parties.

### 6.3 Dead letters

A dead letter is an input record with a reason. No sender is told. In a real system a malformed message is either lost, or answered with an error.

| Reason | Fails | ISO 8583 | Grade | ATICA | Grade |
|---|---|---|---|---|---|
| 1 to 10 | the host's checks of the envelope (`rules-design.md` §3.3) | none: the record is not readable as a message | — | none; the function `ERNO` tells of a message with errors | L |
| 11 | the application's checks (§3.4 there) | DE 39 value 30, format error | M | `PrcgRslt/ErrDtl` | G |

A reader of messages cannot produce reasons 1 to 10, because it writes the envelope itself. It keeps its own list of refused messages.

## 7. Results That Are State

These are read from the savepoint export. None is sent.

| Result | In a real system |
|---|---|
| `response` of an approval | The answer of §4.2 |
| Hold, open-to-buy, posted balance | The issuer's books. An answer can state balances: `AcctBal` (G) |
| `EXPIRED` (version 4) | The manual has the issuer release the hold after a period, and names no message for it (M) |
| `NO_APPROVAL`, `OVER_CLEARED`, `AFTER_END` | Grounds on which an issuer may contest a clearing, by a message of area 8. The manual's reason 4808 is "authorization-related" (M) |
| Statement, minimum payment, late fee, past-due mark | A document for the cardholder, no card message |

## 8. In a Real Message, Not in the Card Year

The card year has no value for these. A writer that filled them would invent, and any value it put there would be filler.

| Field | ISO 8583 | Grade | ATICA | Grade | What the card year does instead | Area that would bring it |
|---|---|---|---|---|---|---|
| Card number | DE 2 | M, P | `Card/PAN` | G | the account is its number | 9, tokens |
| Expiry date | DE 14 | P | `Card/XpryDt` | G | — | 9 |
| Token in place of the card number | DE 104, its cryptogram | M | `Tkn` | G | — | 9 |
| Transaction type | DE 3 | M, P | `TxChrtcs/TxTp` | G | every request is a purchase, value 00 in DE 3 subfield 1 (M) | refunds, before 8 |
| Currency | DE 49 | M, P | `TxAmts/Ccy` | G | always the US dollar, stated in the rules and on no record | none; a constant, written as the currency's numeric code |
| Amount billed to the cardholder | DE 6 | M, P | `TxAmts/CrdhldrBllgAmt` | G | equal to the amount | none; conversion is out of scope |
| Acquirer | DE 32 | P | `Acqrr/Id` | G | the stream enters as if from one acquirer | 10, or the first that needs a second party |
| Sender and receiver on the way | DE 33 | P | `Sndr/Id`, `Rcvr/Id` | G | — | 10 |
| Merchant's name and place | DE 43 | M, P | `Accptr/BizNm`, `Accptr/NmAndLctn` | G | a number; a statement lacks the name as well | 10 |
| Terminal | DE 41 | P | `Termnl/Id` | G | — | 10 |
| How the card was read | DE 22 | M, P | `Cntxt/CardDataNtryMd` | G | — | 10 |
| Conditions at the point of sale | DE 61 | M | `Cntxt/POSCondCd`, `Cntxt/CardPres`, `Cntxt/CrdhldrPres` | G | — | 10 |
| Chip, track and cardholder check data | DE 55, DE 35, DE 45 | M, P | `ICCRltdData`, `Card/Trck2`, `Vrfctn` | G | — | 10, as facts, without cryptography |
| Estimate or final amount | DE 61 subfield 7; DE 48 subelement 61 subfield 5 | M | `TxChrtcs/TxAttr`, `Cntxt/FnlAuthstn`, `TxAmts/AmtQlfr` | G | one term for every hold | none planned |
| Merchant's local date and time | DE 12, with DE 13 in the 1987 table | M, P; DE 13 P | `TxId/LclDt`, `TxId/LclTm` | G | all time is UTC | 10 |
| Settlement date | DE 15 | M, P | `Rcncltn/Dt` | G | — | the first with clearing positions |
| Identifier given by the network | DE 63, DE 105 | M | `TxId/LifeCyclId` | G | the approval's place, chosen by the sender | 4 or 10 |
| Approval code | DE 38 | M, P | `PrcgRslt/ApprvlCd` | G | an approval is an egress record | none planned; a house value could be derived |
| Approval of a part of the amount | DE 39 value 10, with DE 6 | M | `Cntxt/PrtlApprvlSpprtd` for the merchant's side | G | all or nothing | none planned |
| Advice to the merchant whether to try again | DE 48 subelement 84 | M | not looked for | — | — | none planned |
| Who gave the answer | not found | — | `PrcgRslt/RspnSrcTp` | G | always the issuer | 4 |
| Cash back, surcharge | DE 54, DE 28 | M, P | `AddtlAmt`, `AddtlFee` | G | — | none planned |
| Authentication of the message | DE 64 | P | `SctyTrlr` | G | — | none; keys are out of scope |

## 9. In the Card Year, Not in Any Message

*Well-formed* means here and in the decision a stream with the properties W1 to W20 of `../world/world-design.md` §7. They are stricter than the list in `rules-design.md` §9: W11 also fixes the issuer of every leg, and W13 the category codes, which have four digits.

### 9.1 What is missing from a file of messages

**Every field of a record, and where a reader gets it.** *Message*: a request or a clearing. *Event*: an opening, a payment or a limit, which stands in the companion file (§9.2).

| Field | Message, ISO 8583 | Message, ATICA | Event |
|---|---|---|---|
| `sequence_id` | DE 62, checked against DE 11 | `Hdr/XchgId` | companion |
| `timestamp_ns` | DE 7 and DE 62 | `TxId/TrnsmssnDtTm`, if it is fine enough (§9.3) | companion |
| `domain_id` | computed from the account and the approval | computed, the same | computed from the account and the kind |
| `category_code` | message type | the message | companion |
| `primary_value` | DE 4 | `TxAmts/Amt` | companion |
| `account_slot` | computed from `approval_slot`; DE 2 from area 9 on | `AcctFr/Id` | companion, as the account number |
| `approval_slot` | DE 37 | `TxId/LifeCyclId` | not on the record |
| `merchant` | DE 42 | `Accptr/Id` | not on the record |
| `mcc` | DE 18, in a clearing DE 26 | `Cntxt/MrchntCtgyCd` | not on the record |
| `issuer` | **computed**: `1 + (a mod I)`. Right only because of W11 | `Issr/Id` | not on the record |
| `cycle_day`, `payment_number` | not on the record | not on the record | companion |
| `status_flag`, `layout_id`, `record_flags` | constant | constant | constant |
| `secondary_value`, `dlq_op_index`, `dlq_reason`, `op_scratch` | zero | zero | zero |
| `record_crc32` | computed | computed | computed |

**The issuer.** A stream in which a request names a wrong issuer keeps every property of `rules-design.md` §9 and is declined with code 4. Read back from ISO 8583 it would name the right issuer and might be approved. A writer of ISO 8583 therefore refuses a request or clearing whose issuer is not its account's. In ATICA `Issr/Id` carries the value, also a wrong one. HR-W9 names the alternative.

**Everything else that a stream or a run needs:**

| What | Can a reader do without it? |
|---|---|
| Openings, payments and request limits (§5) | No. They change decisions and balances |
| Run parameters: rules version, accounts, dates, approvals per account, issuers, the two late fee amounts, the term of a hold | No. The slot of an account and an approval depends on them, and so does every rule |
| `TICK`, `CHECKPOINT`, `END_OF_STREAM` | Yes, for a well-formed stream: they follow from the dates and the settlement period (W5 to W7). The period is a parameter of the generator and has to be stated |
| Order of the records | Yes, given the message numbers: messages stand in ascending order, and each after every TICK stamped at or before its time |
| Provisional figures: `decision_log`, `holds_window`, `window_base`, `window_next`, `payments_window` | Yes. They are state between two settlement steps and stand on no record. A run over the converted stream starts at its first record and builds them again. A converter therefore never carries a savepoint, and a run cannot be continued from messages in its middle |

### 9.2 The companion file

Three ways to carry what §9.1 says cannot be done without:

| Option | Judgement |
|---|---|
| **A companion file of text**: the stream's manifest, then one line for each event of §5 | The events keep their own names and claim to be nothing else. The manifest exists, states every run parameter and the settlement period, protects itself with a hash and names the SHA-256 of the stream |
| The nearest published message: file actions for openings, a payment transaction for payments | One kind of file. It gives a real message a meaning it does not have, which a payments engineer would take for an error |
| Run parameters as arguments of the command, events left out | Short. A stream without openings declines every request |

**Recommended: the companion file.** Its content:

| Part | Content |
|---|---|
| Header | `ingress.manifest` of the stream, byte for byte |
| One line per event, in ascending message number | message number; kind; `timestamp_ns`; account number; then for `ACCOUNT_OPEN` the credit limit and the cycle day, for `PAYMENT` the amount and the payment number, for `LIMIT_SET` the number of requests |

- **A check that costs nothing.** After a round trip the stream must have the `ingress_sha256` of the header. It then has the same manifest, and so the same `RUN_TAG` and the same digest.
- **After a change.** When a message was edited, the stream is another one. The world leaf has a manifest for it, of kind `edited`, which names the base and has a label of up to 64 characters (`../world/world-design.md` §8.4). The SHA-256 of the message file in hexadecimal is such a label. The base is always the stream of the header. A stream of kind `edited` cannot be a base in its turn, so a second change starts from the same header again.
- **What the header must not do.** It holds the seed, from which the whole stream can be generated without a look at any message. A reader that did so would pass every round trip. The test that changes a message and expects the changed record finds it (`../decisions/wire-edge.md`, *The attack*).
- **Messages of another origin** have no manifest. They need the run parameters alone, and a way to find an approval from foreign identifiers. Neither is designed.

### 9.3 The message number and the time

DE 11 has six digits, so it repeats after 999,999 messages, which a large world passes. A round trip byte for byte needs the whole number, because an egress record and a dead letter repeat it.

| Option | Judgement |
|---|---|
| **Carry the whole number**: in ATICA as `Hdr/XchgId`; in ISO 8583 in a private element, with its last six digits in DE 11 | Works for every number a record can hold, 20 digits at most. The private element is the card year's own, and marked so |
| Count again: the numbers of a well-formed stream are 1, 2, 3, … | Needs no element. It fails on the first message that is left out or added, silently, and gives every later one another number |
| Recover the higher digits from the order in the file | Works while no more than 999,999 events of the companion file stand between two messages. A world with more accounts than that opens with such a gap |

**Recommended: the first.** In ISO 8583 the same private element holds what DE 7 cannot: the year, and the nanoseconds within the second. It is DE 62, "reserved (private)" in the table read (P), and not DE 48, whose content the manual defines (M). That a 1240 has a DE 11 or a DE 62 is said by no source read (**P, 1987 only**). If it has not, the clearing needs another private place, and the content stays as below:

| Characters | Content |
|---|---|
| 1 to 20 | message number, decimal, zeros in front |
| 21 to 24 | year of `timestamp_ns` |
| 25 to 33 | nanoseconds within the second |

It holds nothing else. A reader refuses a message whose DE 11 is not the last six digits of its number. In ATICA no private element is needed if `TrnsmssnDtTm` takes nine digits after the second, or three, which is what the generator's times need. That has to be read in the schema.

## 10. Rows Owed by Later Areas

When an area lands it adds its tables to this document. This is what each has to answer.

- **Stand-in (area 4).**
  - The message that tells the issuer what was answered for it: 0120 (M, P), or cain.001 with the function `ADVC`, whose text asks for a response (L). Will the area have that response, 0130 (P)?
  - Who answered: `PrcgRslt/RspnSrcTp`, and the reason for the advice.
  - The time of the answer, which the records of versions 1 to 5 lack.
  - The DE 39 values of a stand-in approval and a stand-in decline.
- **Reversal (area 5).**
  - The message: 0400, or 0420 as an advice (M, P), or cain.005 `ReversalInitiation` (G). The answer is 0410 (P) or cain.006.
  - The amount. DE 95 holds what *remains* of the approved amount, and is zero or absent for a full reversal (M). Will the area's record hold the same, or the amount taken back? If it holds the total taken back so far, then remaining = approved amount − total, and a writer and a reader both need the approved amount. Which ATICA element holds the remaining amount was not found by its name.
  - The reference to the original request: DE 90, and DE 48 subelement 63 (M).
  - The reason in DE 39, 32 for a part, 06 and 17 for the whole (M). Will the record state one?
- **Clearing in parts (area 5).**
  - The mark in DE 25: 1403 when more may follow, 1404 when this part is the last (M). In ATICA `TxChrtcs/MsgRsn` (G).
  - The number of the part: `TxId/PresntmntSeqNb` and `TxId/PresntmntSeqCnt`, two digits each (G).
  - What an unmarked 1240 means beside a marked one.
- **Refund by a merchant (before area 8).**
  - An authorization and a presentment of their own, with value 20 in DE 3 subfield 1 (M).
  - The link to the purchase, which the manual recommends and does not require (M).
  - The answer: 51 is not a valid one for a refund (M).
- **Interest and other fees (area 6).** No message: they are the issuer's entries on the statement. The area adds a line to §7. A refund of a credit balance is an event for the companion file.
- **Disputes (area 8).**
  - The chargeback: 1442 (M), or cain.027 `ChargeBackInitiation` (G); its reason, such as 4808 (M).
  - The second presentment: 1240 again (M), or cain.003 with `DsptData` (G).
  - The cardholder's claim, which is a letter or a form to the issuer and no card message: a line for the companion file.
- **Tokens (area 9).** The rows of §8 that name it. The account leaves `AcctFr/Id`, and DE 2 gets its true content.
- **Front of the path, acquirers and clearing positions (area 10).** The rows of §8 that name them, and whether `TICK` or a settlement between parties then deserves a reconciliation message.

A new response code needs a row in §4.3, and a new run parameter needs none, because the manifest states it.

## 11. House Rules, and What a Specialist Should Check

The values of HR-W3 to HR-W6 rest on names in lists that the manual prints for other purposes, and on no definition (§4.3). Each choice is the cheaper one to reverse: no program depends on it, and a change edits this document alone until a converter exists. After that it also changes the converter and the files made with it, and never a record, a slot or a digest.

| Id | Choice | Alternative | It rests on |
|---|---|---|---|
| HR-W1 | The approval is named by its slot number in decimal, zeros in front: 12 digits in DE 37, 15 in `LifeCyclId` | Account (10 digits) and request number (5): the same 15 characters, readable without the run parameters, too long for DE 37 | The length of 15 in cain.003 (G) and of 12 in DE 37 (P, 1987 only: open for a 1240); a slot number has at most 10 digits |
| HR-W2 | The whole message number travels, in `XchgId` or the private DE 62 | §9.3 | The six digits of DE 11 (P, 1987 only: open for a 1240, as DE 62 is) |
| HR-W3 | `DECLINED_NOT_OPEN` is 14 | 72 | The issuer has no account, no limit and no cycle day before the opening. Against it: after 14 a merchant may be barred from trying again (M), though the account may be opened later |
| HR-W4 | `DECLINED_NO_ROUTE` is 92 | 15, or 14, the answer an issuer might give for an account it does not hold | The issuer named exists, and the message reached the wrong one |
| HR-W5 | `DECLINED_LIMIT` is 65 | 61, which speaks of an amount, or 05, do not honor | It is a limit on a count, and the manual allows a retry after 65 (M) |
| HR-W6 | `UNLOGGED` has no answer | 91 or 96, system error | No answer was given. Stand-in (area 4) opens the question again |
| HR-W7 | Openings, payments and limits stand in a companion file whose header is the manifest | §9.2 | No card message was found for them |
| HR-W8 | A clearing is a 1240, the message of a system that authorizes and clears in two steps | 0220, the advice of a system that does both in one | The card year holds first and posts later |
| HR-W9 | In ISO 8583 the issuer is computed, and a leg with a wrong one has no form as a message | Five more digits in the private DE 62. A wrong issuer could then be written and read back, by an element that no real message has | In a real message the card number leads to the issuer, and area 9 brings card numbers |

**What would raise the grade of the ATICA names.** The publisher's own files, fetched with a browser and kept out of the repository: the schemas of cain.001 to cain.006, `001.05` each, and of cain.027 and cain.028, `001.04`; the message definition report of the set, for meanings and mandatory elements; and the external code sets, for `MsgFctn`. The generated copy states the SHA-256 of each schema it was made from, so equal hashes confirm every path of these messages at once:

| Schema | SHA-256 stated by the generated copy |
|---|---|
| cain.001.001.05 | `a83b71ecb3a9aad7eab934903a82046f2f308e5a73433217c0eca3765a3a2c73` |
| cain.002.001.05 | `30d8626773d100679e80ddc8d6b487bfd47ad929292f571a0bb795da67695f19` |
| cain.003.001.05 | `c5b5b2813a6e64b5f93652d3ddee27af9d6ec195b678eec603cbaf8198f80b9c` |
| cain.004.001.05 | `fd599a43997a6095d5690fdaee05b3c296d2774e491c03c179e7e9f688993e11` |
| cain.005.001.05 | `bbea3b63f2f4589c5fd8d070b3674f190249c91ac1d739b745abe4fc282c33d3` |
| cain.006.001.05 | `90506297e693f1cb735a00198488df1fd51ec4c97bb987491fadb0021f8f47c0` |
| cain.027.001.04 | `20d8191c1221e19429013e28ea30710cef1bf5b346d1ea8f2bf1a851368b551e` |
| cain.028.001.04 | `f32a9b0e2ec17c0baf8445bf0a19ba4a62f485aff42fa5b69ea2de1756a7166a` |

## 12. What This Mapping Does Not Claim

- **No conformance.** The card year speaks neither format. A message built from these tables alone would lack fields that a real counterparty demands; which ones is not known here.
- **No complete list.** §8 names the fields a card engineer looks for first. Both formats have many more.
- **No meaning from a name.** For an element graded P or G alone, what it carries is inferred from its name and length.
- **No network's dialect.** The manual shows how one network uses some elements. Its formats are in documents that are not public, and the card year's network is fictional.
- **No tested round trip.** §9 says what one would need. Nothing here has been run.
- **Well-formed streams only.** A stream with repeated, damaged or contradictory records has no defined form as messages, and neither has one that names a wrong issuer (§9).
