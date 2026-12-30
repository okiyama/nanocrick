# Acquirers, entry limits, counter, slot per card number: review of the decision draft

**ACCEPT-WITH-CHANGES**

30 December 2026. Read: `decisions/entry-limits.md` on `cc/sk-entry-limits` at `a4399cad`, cold, then the author's report. The reviewer did not write it. Nothing was built and no Rust was run; statements about the engine come from reading its code. Arithmetic was done by hand and checked with a few lines of Python.

A rules text may be written once the seven points of section 1 are closed. The acquirer part needs points 2, 3 and 4. The card-control part needs 5, 6 and 7. Point 1 is the question that goes to the owner, and it is wrong as put.

**For the owner, on the slot per card number.** The draft says that finding an account from a card number needs a change to the engine. **It does not.** It can be done in the card year's own code, inside the process that is killed and restarted, with a mapping that a wrong restart can lose. Not building it is still a reasonable choice, but because of its cost and small yield, not because the engine forbids it.

---

## 1. To be closed before a text is written

### 1. Choice E and question 8: "must change the engine" is false

**Place.** §2 last table ("**no** / **must change**"), Choice E rows E4 to E6, question 8, and the top of the report.

**What the code does.** Three things in the draft are right:

- An operator is handed the slot that the record's `domain_id` names (`crates/nanocrick-core/src/pipeline/mod.rs:331`, the default `apply_batch`), and nothing before it looks up a key.
- The key directory (`NC-CORE-STATE-041`) does not exist. The code has only the entry's layout and a reserved reason number, 14 (`nanocrick-abi/src/lib.rs`). As designed it gives each key a slot of its own, so it would not lead several numbers to one account.
- A program in front of the run (E4) shows the proof nothing.

**What the draft missed: the card year's own source.** `Source` is a public trait (`pipeline/mod.rs`, `pull` at line 378). It runs inside the pipeline's process, on its first stage, *before* the engine validates a record or looks up a slot. The card year already puts a wrapper of its own there, to note addressed approvals (`engine-design.md` §4.1). A second wrapper could:

1. check the raw record's CRC, and pass a damaged record on unchanged so that the engine rejects it;
2. follow the `CREDENTIAL` records as they pass, and keep a table from number to account;
3. for an authorization leg that carries only a number, write the account's slot and the approval's slot into the record and compute the CRC again;
4. for an unknown number, write a `domain_id` outside the table, which the engine already dead-letters (`validate.rs`, last check).

The table is then a function of the records before the current one. After a kill it is either rebuilt by reading the ingress up to the restored position, or kept in a side file. The engine already commits a length for such a file with every savepoint and hands it back at restore (`sidecar_offset`, `restore_sidecar`; `exec.rs:380`, `:512`, `:701`). The repository does the same thing today for another purpose: the ingress adapter's dense interner maps an external account key to a slot and is cut back at a restore (`crates/nanocrick-ingress/src/engine.rs`).

**It is not invisible to the proof.** A table restored wrongly sends a purchase to another account or to the dead letters, and the comparison with the oracle sees either. This is not option C of `intake-and-settlement.md`: that log holds consequences of the run, while this table follows from the input alone.

**What it costs.** It is real work, all of it in the card year:

- `NC-GYM-CARD-ENGINE-SETTLE-078` (the wrapper returns records unchanged) and the principle "nothing outside the table matters" need an exception.
- The oracle must resolve numbers too.
- The validity of a `CREDENTIAL` is judged in two places.
- The dead letter of a resolved record differs from the bytes in the file.
- The stream still names the request number.

**E6 is also misdescribed.** The code of a release build already gives an operator the whole table: `apply_batch` receives `&StateTable`, whose `slot()` and `read_slot()` are public.

- *Reading* another slot's bytes that the operator owns would be safe under every partition, because only that operator and the settlement step write them.
- *Writing* there is not marked dirty (`exec.rs:187` marks only the addressed slot), although a public `mark_all_dirty()` exists.
- What forbids both is the written contract (`abi-design.md` §9; the card year's own `OPS-029`, which a test enforces). The engine would have to grant a permission; for reading, no code has to change.

**Smallest change.** Add this option (E7, a resolving source) with its costs. Correct the table and rows E4 and E6. Reword question 8 to: *"Is it enough that the simulation checks a number against the account named beside it? Finding the account from the number is possible without touching the engine, as a further piece of work of moderate size."* Recommended stays **yes, enough**: tokens already bring "a mapping lost by a kill", so the new failure is the same kind in a second place. If the owner wants every set-aside item covered, E7 is how, as a version of its own after tokens.

### 2. A clearing that names another merchant *and* that merchant's bank diverts the money

**Place.** Choice B, last paragraph; §4.1, "On an accepted `CLEARING`".

**What is wrong.** B1 compares two fields of one message with each other, not the message with the approval. The draft rejects B2 because it "pays the wrong bank and drops the right bank's claim". Its own rule still does exactly that:

> `Q = 3`. Merchant 77 has bank 3. An approval of 10,000 exists for merchant 77. A clearing for that approval arrives naming merchant 78 and bank `1 + (78 mod 3) = 1`. It agrees with itself, so it is accepted. The account is charged 10,000 and **bank 1 is owed 10,000**. The true clearing from bank 3, with the same part number, is dropped as a repeat. Bank 3 is owed 0.

With parts it is worse, because the first clearing fixes the bank for all later ones: 6,000 cleared by bank 1 as above, then 4,000 correctly by bank 3, leaves bank 1 owed 10,000. Every invariant of §4.1 holds in both cases except the last, which is claimed only for well-formed streams.

**Smallest change.** Let the step that first posts decide who is owed. If the approval has its `AUTH_RECORD`, it is the bank of *that* merchant, and otherwise the one from the clearing. State the outcome, add the two cases above to §5, and claim the last invariant for every approval that had its record when first posted.

### 3. Question 3 bundles three messages, and the refund half harms the cardholder

**Place.** Choice B from "The same holds for a refund", the third row of the intake table in §4.1, question 3.

The rule covers clearings, refunds **and reversals**. The question names a charge and a refund only. The three have different answers.

**A charge.** Refusal is defensible. The network's clearing system rejects and the sender corrects and resubmits (2.18.1). Nobody is charged wrongly.

**A refund.** Refusal costs the cardholder money:

> Statement of 60,000, minimum 2,500. The cardholder returns everything. The refund of 60,000 arrives before the due day from the wrong bank.
> *Refused:* nothing is credited and the due test fails. The late fee is min(3,000; 2,500) = **2,500**, with a **past-due mark**, and from version 8 on the grace period is lost. The right refund comes later: the account owes 2,500 for goods it returned in time.
> *Accepted:* the balance is 0, nothing is required, no fee, no mark.

Two sources that the draft does not mention stand against it:

- 12 CFR 1026.12(e)(2): the issuer credits the refund within 3 business days of receiving the credit statement. Whether a message refused at the network's edge was "received" is arguable, but the text gives no exception for a wrong sender.
- Rule 2.13.2: the issuer must post a refund within one day of receiving its clearing message, and must not decline a refund solely for a message format error.

The draft's "Nothing read covers this very case" is true and leaves both out. Accepting opens no new attack: the refunds draft already credits a refund that names no purchase at all.

**A reversal.** Refusal keeps the hold:

> Credit 50,000, approval of 30,000. The reversal comes from the wrong bank on day 1. *Refused:* 20,000 stay free until the hold ends, 7 days by default, and a purchase of 25,000 on day 3 is declined. *Accepted:* 50,000 are free and it is approved.

Rule 2.11.2 asks for the release within 60 minutes of *matching* the reversal to its approval, and lists the identifiers to match by. The sender's bank is not among them.

**Smallest change.** Three questions instead of one. Refuse the charge. Credit the refund, book it to the bank of the merchant it names, and mark it. Let the reversal take effect. The right bank's resent refund then has the same number and is a harmless repeat.

### 4. "Acquirers before chargebacks" is not forced, and the bytes asked for are claimed three times

**Place.** Choice A table ("Used by"), Choice G ("the network's side of disputes needs them"), §4.4, question 11.

**The order.** The chargebacks draft (`cc/sk-chargebacks`) recommends its option A2: one position of the issuer against the network, 8 bytes on WORLD, **no acquirer**. It mentions acquirers only "if they have landed". So the need is a convenience. Before is cheaper, because chargebacks can then use the bank slots and leave WORLD alone. After also works, but this area must then add chargebacks and answers to its sums.

**The bytes.** `INVENTORY.md` lists APPROVAL `36..40` as asked for by kinds of authorization (all four, `added_amount`), by chargebacks (all four) and here (`36..38`). The author's report says it could not see those drafts.

**Smallest change.** Reword the dependency as a preference. Bound `Q` to 255, so that one byte is enough. Name a fallback that needs none: a posting made while the approval was `PENDING` (it ends `CLEARED` with `NO_APPROVAL`) goes to one "unassigned" bank slot, and every other posting to the bank of the approval's own merchant, which is on the slot. That rule can be read from the table alone. It also closes point 2. Its price is that a posting without an approval has no known creditor.

### 5. The rule for giving back a virtual card's limit (F3) gives wrong amounts

**Place.** §4.2, "Settlement"; Choice F, "The field has 32 bits … so a sign fits". Four faults:

**a. The most ordinary case comes out wrong.** Limit 10,000; 8,000 approved; cleared finally at 6,000 **in the same window**. The decision leaves 2,000. The step confirms and posts at once. The right result is 4,000. The text says "whatever the step adds to hold plus posted comes off", and "the confirming step moves nothing". By the first sentence the card loses 6,000 more and stands at **−4,000**. By the second it stays at **2,000**. *Change:* say it by rule and not by step: for an approval with the bit, confirming moves nothing; every later change of hold plus posted in the same or a later step moves the amount left by the opposite.

**b. The field overflows, and the card becomes rich.** Since version 7 an approval can be cleared in 32 parts of up to 99,999,999. On a card with the greatest limit, fully used, 23 such parts post 2,299,999,977. The amount left is 99,999,999 − 2,299,999,977 = −2,199,999,978, below −2,147,483,648, and wraps to **+2,094,967,318 cents**, almost $21 million of new spending limit. *Change:* stop at the lowest value the field holds, and add the case to §5.

**c. Legs that contradict each other raise the limit.** The decision reads one leg, the bit comes from the other, and no record reaches both.

| Decision leg | Record leg | Then | Left on a card of 10,000 |
|---|---|---|---|
| card's own number, 5,000 | virtual number, 5,000 | reversed | **15,000** |
| virtual, 100 | virtual, 9,000 | expires | 10,000 − 100 + 9,000 = **18,900** |

Such streams are part of the suites ("Legs that differ"). There is no room to store what the decision took, so this cannot be repaired cheaply. *Change:* state both outcomes, state that the account's own credit still bounds every approval, and keep the invariant to well-formed streams, as the draft does.

**d. A clearing before its decision takes the limit twice.** The record leg and a clearing of 4,000 arrive in one window, the decision leg in the next. The post takes 4,000 and the later approval takes 4,000 again: 2,000 left on a card of 10,000 for one purchase of 4,000. No hold ever forms, so nothing comes back. The draft gives no answer. *Change:* give one and add the case.

### 6. The limits are applied to a late issuer's requests against a rule the draft misreports

**Place.** §1, "Limits by entry method exist in stand-in … That concerns debit"; Choice C, "The limits then also hold when the issuer is late"; §4.4.

The United States addition to 2.2.2 says the opposite for credit: for all Mastercard programmes **except debit**, stand-in parameters must be set **at or above** the network's default limits. Only debit programmes may go lower by entry method. The draft reports the exception and not the rule. Its recommendation lets an issuer's own ceiling cut what the network approves in its place on a US credit card. Whether that breaks the rule depends on the network's default figures (Form 041f), which nobody here has read.

**Smallest change.** Report the rule correctly and make this its own yes-or-no question: *"Do the issuer's limits on unproven purchases also bind the network when it answers for a late issuer?"* Either answer can be built. "No" follows the rule and costs little: stand-in has its own limits, 20,000 a purchase and 50,000 a day by default.

### 7. The counter: drop it (D1)

**Is there a stream that a counter refuses and the keyed value does not?** Yes, exactly one kind: a request with a **correct** value and a fresh request number, but a counter already used. The value covers account, request number, merchant, amount, mode and authentication, so only a holder of the key can make such a request. The draft says this honestly. Everything else a thief can send is refused by the value or is a harmless repeat.

It still brings the proof nothing new, and it does harm:

- **The clone exists only as a label.** The key is one published constant for all cards (`front-of-path-design.md` §4). A "clone" is a request to which the generator gave an old number.
- **The failure is one that is already attacked.** A highest-number-seen lost at a restart is `limit_next`, `network_next` and `payment_next`. The draft admits the likeness for the request limit.
- **It refuses genuine purchases** (the draft's cases 4 and 5). One clone request with counter 4,095, the largest, disables the genuine chip **for the rest of the run**. The draft lists 4,095 as an edge and does not say this.
- **It takes the last two free bytes of AUTH.**
- **No text asks for it.** The manual never mentions a chip's counter; the reviewer's own search confirms that.

**Smallest change.** Recommend D1 with the sentence the draft already has: *a copied chip that holds the card's key is not detected.*

---

## 2. Other findings

1. **Question 5 hides a lock-out.** Anyone with the bare number can send 40 typed requests of one cent. Every unproven purchase of the cardholder, subscriptions included, is then declined until the cycle closes. With question 6 the 40 need not even be approved. No money is lost. The front-of-the-path text states the same for the request limit; this draft must too.
2. **The recommended figures bound little.** "Only C4 bounds what a stolen number can take" is shown with 3 × 20,000. At the recommended values a thief picks the method with the highest ceiling: 40 × 100,000 = 4,000,000 cents, **$40,000**. The highest credit limit of the `year` set is also 4,000,000 cents. At its defaults C4 never binds before credit does. Either say so or count amounts as well as requests; one byte cannot hold a sum.
3. **The number test needs its field and its scope.** "A request number below the highest seen" must be `network_next` (AUTH `36..38`), read before it is raised; the request limit's own number lies outside this operator's bytes. The draft does not say whether the test applies when the count is switched off and only ceilings are on. It also gives `DECLINED_ENTRY` a third cause, an overtaken request, so "a reader can tell which one refused" is not true.
4. **The parent design has to change.** `card-year-design.md` §6 says the acquirers' attack "is that positions sum to zero at every barrier". The draft rightly calls that weak. The sentence there should become the strong test.
5. **Code 4 gets two causes**, a wrong issuer and a wrong bank. Only the ingress tells them apart. Say so.
6. **The last free places.** With this draft as recommended, AUTH has 0 free bytes and APPROVAL byte `1` no free bit; response codes 12 to 14 remain (`INVENTORY.md`). With D1, AUTH keeps `46..48`.
7. **One statement will be overtaken.** Choice D counts "a new layout of the message" as a cost. The front-of-the-path text in progress already has the two counter bytes in the message. With D1 this falls away.
8. **Form.** The draft reads cold, claims no number or byte as taken, and says plainly what it leaves out. "None of which is built at the base of this draft" (§1) is about the draft and not the design; drop it.

---

## 3. The hard places

**Hard place 2, a refused clearing.** It changes no slot. The hold stays, its term keeps running from the step that confirmed it, and it ends by expiry: 7 days by default, 30 for an estimate if that area lands. The cardholder's available credit is lower for that time and returns by itself. **A hostile stream cannot pin credit longer this way than by sending no clearing at all**, and a refused message renews nothing. If the right clearing comes after the expiry it is posted in full and marked late. Worked: credit 10,000; 8,000 approved on day 1; wrong clearing refused on day 3; expiry on day 8; 9,000 approved on day 9; right clearing on day 10. Balance once the 9,000 are cleared: 17,000, over the credit limit by 7,000. The cardholder owes what was bought and nothing more, since there is no over-limit fee. Neither Regulation Z nor the manual speaks of a presentment by the wrong bank.

**Hard place 3, the limit that comes back at expiry.** What a reusable card of 10,000 can cost under F3:

| Case | Charged | Who bears it |
|---|---|---|
| Expiry, new 5,000, late 8,000 (draft's case 4) | 13,000 | the cardholder owes both, and bought both |
| One merchant lets 10,000 expire, asks again, and clears everything late; 52 terms of 7 days in a year | **up to 520,000** | the cardholder first |
| The same with terms of 30 days | up to 120,000 | the same |
| The same under F2 (nothing back at expiry) | 10,000, plus any over-clearing | — |

The same attack works on the account's own credit since version 4, so F3 opens nothing new for the issuer. But a virtual card is sold as a cap on one merchant, and here it is none. The question must carry this figure and not "can take a virtual card above its limit". In favour of F3 is a rule the draft does not cite: 2.8 obliges the issuer to release the hold when the protection period ends (7 days for a final authorization) and deems the approved amount to be zero from then on. The reviewer infers that such a late clearing can be charged back; the Chargeback Guide was not read. If so, the loss can go to the merchant's side once chargebacks land; until then the cardholder carries it.

**Hard place 4, positions.** "Sum to zero" is a tautology: one step writes both sides, so it can fail only if one line of code is missing. The draft says so. The strong form (each bank's position added up again from the approvals) is a real check of the rules. **It exposes little that a kill could cause.** Positions are written in the settlement step alone, together with `posted`, into one table that one commit saves whole. A restart cannot lose one side, and a purchase posted twice already breaks V2. What is new is modest: the only figure that all accounts write, and `last_net`, which is not 0 at midnight. The reason to build it is realism and the chargebacks area, not a new class of failure. A refund, a chargeback or a refund taken back each adds one term to the strong form. An issuer's own dispute credit adds none; the draft is right there.

**Hard place 5, published figures.** The limits for contactless payment without verification are **not in the manual's text**: Appendix E only points to a separate spreadsheet. The text prints single figures for special cases:

- chip purchases a terminal may approve offline, up to $200 (3.3.1);
- unattended terminals without verification, mostly $40 (Appendix D);
- transit in China, CNY 300, and Brazil, BRL 50.

These say when a cardholder must be verified or a request may stay offline, not when an issuer declines. The nearest comparators are in 2.2.2 and the draft does not give them. For US debit in stand-in: a count of at least 4 on the first day and 6 over four days, with 6 and 24 recommended for standard cards; amounts of at least $50 on the first day; $50, $100 or $400 as the lowest limit for one card-present purchase of certain categories. For US credit nothing is printed. **The house figures are honestly labelled.** They should be shown beside these, so that a specialist sees that 40 a cycle is a different scale from 24 in four days.

**Hard place 7, two versions.** Two are right: the parts share nothing. The plan has one number, 17, and needs a second. What is forced:

- acquirers after refunds, because they book them;
- entry limits after stand-in and the front of the path;
- giving back after tokens.

Acquirers before chargebacks is only cheaper.

---

## 4. Cases

The draft's worked tables were redone. **Choices B, C, D, E3 and F are arithmetically right**, and so are 2,135 and 2,139 slots. The reviewer's own cases:

| # | Case | Outcome by the draft | Finding |
|---|---|---|---|
| 1 | Clearing names another merchant with that merchant's bank | wrong bank owed 10,000, right claim dropped | point 2 |
| 2 | Two parts, the first as in 1 | wrong bank owed 10,000, not 6,000 | point 2 |
| 3 | Refund from the wrong bank before the due day | fee 2,500 and a mark | point 3 |
| 4 | Reversal from the wrong bank | 30,000 held 7 days; 25,000 declined | point 3 |
| 5 | Request and smaller clearing in one window, virtual card | −4,000 or 2,000; right is 4,000 | point 5a |
| 6 | 23 parts of 99,999,999 on a virtual card | +2,094,967,318 left | point 5b |
| 7 | Decision with the card's number, record with the virtual one, reversed | 15,000 left of 10,000 | point 5c |
| 8 | Clearing before its decision, virtual card | 4,000 taken twice | point 5d |
| 9 | Merchant repeats approve, expire, clear late | up to 520,000 on a 10,000 card | hard place 3 |
| 10 | 40 typed requests of one cent | unproven purchases blocked until the cycle closes | other 1 |
| 11 | Clone sends counter 4,095 once | genuine chip refused to the end of the run | point 7 |
| 12 | Wrong clearing, expiry, new purchase, right clearing | 17,000 on 10,000 of credit; no fee | no fault |
| 13 | Three TICKs missing, then one that closes three days | all of `day_net` stands under the last day | defined, no fault |
| 14 | Kill between two postings of one day | table and positions go back together; replay repeats both | no fault, nothing new shown |
| 15 | Refund for a merchant whose purchases never posted | that bank's position goes negative | allowed by 64 signed bits, no fault |
| 16 | `Q = 1` | every bank number but 1 is refused | defined, no fault |
| 17 | Request declined with code 4 for its bank | takes its log entry and its place in the request limit; not counted as an entry | consistent with version 5 |

---

## 5. Sources

Regulation Z was fetched for this review (eCFR, issue 2026-12-22); both files have the hashes the author gives. The manual was read as text.

| Statement of the draft | Finding |
|---|---|
| 1026.12(b): at most $50; nothing when neither card nor other identification is presented; the telephone and internet example | **Says it** (comment 12(b)(2)(iii)-3) |
| A stripe without a secret code does not identify the cardholder | **Says it** (comment -2) |
| 1.2: an acquirer obtains authorizations for its merchants, by account range | **Says it** |
| 2.18.1: accurate data, correct and resubmit rejected messages, balance against the daily net settlement advisement, which is definitive | **Says it.** Definitive only where the two differ. It is silent on a wrong sender |
| 3.15.1: present within a set time | **Says it.** Left out: the issuer must accept a late one if the account is in good standing or it can be honoured, which supports posting late clearings |
| 3.1.1: typing a number is no proof that the card was present | **Says it** ("in a fraud-related dispute") |
| 2.2: fall from chip to stripe; must decline in several regions, may elsewhere | **Says it** |
| 2.2.2, US: separate limits by entry method, "that concerns debit" | **Says it, but the opposite rule for credit is left out** (point 6) |
| The manual never mentions a chip's transaction counter | **Confirmed.** "Transaction counters" occurs twice in the European additions, for low-value payments without strong authentication: an issuer's count, not a chip's |
| No figure for an issuer's own limit by entry method, US credit | **Confirmed.** Comparators exist (hard place 5) |
| "Nothing read says what happens" when the wrong bank presents | **Confirmed** by search |
| EMV books, Chargeback Guide, message specifications, Form 041f: not opened | Honest |

**Should be cited and is not:** 1026.12(e)(2) with its comment, and rules 2.13.2 and 2.11.2 (point 3); 2.8 (hard place 3); the US addition to 2.2.2 for programmes other than debit (point 6).

---

## 6. The questions

| # | One choice? | View | What a specialist would object to; is the cost of reversing true? |
|---|---|---|---|
| 1 Bank by formula | yes | agree | Large merchants use several banks. Cost true |
| 2 Positions | yes | agree, for realism and chargebacks | "Where is interchange?" The draft says it is left out. Cost true |
| 3 Refuse the wrong bank | **no, three** | charge yes; **refund no; reversal no** | A cardholder left without a refund. Cost true |
| 4 Ceilings | four values under one yes | agree, as house figures | "By amount alone?" Issuers score risk. Cost true |
| 5 Count per cycle | yes | agree if the lock-out and the $40,000 are stated | A subscription declined because of a thief. Cost true |
| 6 Counts when declined | yes | agree | Same lock-out. Cost true: the issuer has no free byte |
| 7 Counter | yes | **disagree: drop it** | Real issuers use it against replay, which is stopped here already |
| 8 Check, never swap | yes | agree with the answer, **not with the reason** | "Expensive at any time" and "a change to the engine" are both wrong; moderate, and in the card year's own code |
| 9 Back on reversal or lower clearing | two events, one rule | agree, after point 5 | — |
| 10 Back on expiry | yes | agree, **with the figure of hard place 3 in the question** | A card sold as a hard cap that is none |
| 11 Two versions | yes | agree on two; the reason given is wrong | — |

**Missing questions, each a choice the draft made silently:**

- Who is owed when a clearing names another merchant (point 2)?
- What becomes of a reversal from the wrong bank (point 3)?
- Do the entry limits bind the network while the issuer is late (point 6)?
- May 40 requests by a stranger block a cardholder's unproven purchases for the rest of a cycle?

---

## 7. Worth

| Item | New failure for the proof | Asked for by a published rule | View |
|---|---|---|---|
| Acquirers with positions | small: one figure written by all accounts | a daily net figure exists (2.18.1) | build |
| Entry ceilings | none; stateless | no | build, cheap |
| Entry count | the same kind as the request limit's | no | build or drop; little is lost |
| Counter | none | no | **drop** |
| Slot per number | a mapping outside the table lost at a restart, close to what tokens bring | no | leave out with a stated omission, or E7 as its own version |
| Giving back | yes: a balance that must follow reversal, parts and expiry in any order | no | build after point 5 |

## 8. Not verified

- No Rust was run and no resolving source was tried. That it works is a conclusion from the trait, the order of calls in `exec.rs` and the existing adapter. Its speed and its fit with the proof harness are unknown.
- The front-of-the-path text (uncommitted) and the chargebacks draft were read while still being written, and only in the passages that touch this area. The claims about other drafts' bytes rest partly on `INVENTORY.md`.
- Of the manual, rule 2.1 was read only in part, and rules 5.3 and the rest of 3.15 and 7.6 not at all.
- No model of the draft's rules was built. The cases are worked by hand.
- The network's default stand-in limits, the Chargeback Guide, the EMV books and the spreadsheet of Appendix E were not read. The spreadsheet, `cvm_and_transit_limits_month_year.xlsx`, is attached to the online manual behind a login, and has to be fetched by hand.
- What issuers do in practice with virtual cards at expiry, and with presentments from the wrong bank, rests on no source here.
- Interest (version 8) was used only for the statement that a missed payment in full costs the grace period; no interest was computed.
