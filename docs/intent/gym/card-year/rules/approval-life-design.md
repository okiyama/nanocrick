Provisional: built on the draft's recommended option, except that a posted part or a partial reversal does not renew the term of a hold, where the draft has a posted part renew it (`approval-life-design.md` §9, question 7). Julian has not ruled.

# rules — The Life of an Approval (rules versions 4 and 5)

Parent: `docs/intent/gym/card-year/card-year-design.md`
Base: `rules-design.md`, which this document extends and whose terms it uses
Specs: `approval-life-specs.md` (`NC-GYM-CARD-RULES-LIFE`)
Examples: `approval-life-examples.md`
Decision draft: `../decisions/approval-life.md`

## 1. Context

In rules versions 1 to 3 a hold ends in one way, by a single final clearing. A purchase that is never submitted keeps its hold for the rest of the run, a cancelled one cannot be told apart from it, and an order that ships in two parcels cannot be cleared as it happened.

| `R` | Contains |
|---|---|
| 4 | version 3 and **expiry**: a hold ends a set time after its approval was confirmed, and a clearing that comes later is posted in full and flagged |
| 5 | version 4, **reversal** and **clearing in parts**: a message that takes back all or part of an approval, and up to 32 clearings for one approval, the last of them marked |

Below version 4 every byte, bit, state and record kind named here is reserved, zero or rejected, and every output is what `rules-design.md` gives. The numbers 4 and 5 hold for these documents. An area that lands earlier takes the lower number, and this one then moves up unchanged.

Version 4 is all settlement: no record, no slot byte, one run parameter. Version 5 is mostly intake: one record kind, two payload bytes, eight slot bytes.

## 2. Terms

| Term | Meaning |
|---|---|
| Term | How long a hold may last: `HOLD_DAYS` days of 86,400 seconds, counted from the step that confirmed the approval |
| Expire | Of an open approval: to end at a step that closes a day, because its term has run out |
| Part | One `CLEARING` of an approval, with a number from 0 to 31. A part is *taken* when it is the first with its number |
| Final part | A part whose `more` is 0. The merchant claims nothing after it |
| Reversed | Of an approval: the total its merchant has taken back so far |
| Stands at | The requested amount less the reversed total, never below 0 |

## 3. Run Parameters

| Name | Meaning | Accepted | Default |
|---|---|---|---|
| `HOLD_DAYS` | version 4: term of a hold, in days | `1 ..= 3,660` | 7 |
| `N` | approvals per account | in version 5 `1 ..= 2,047` | 1,024 for a full year |

`HOLD_DAYS` reaches a run like the fee amounts: the manifest of a run with `R >= 4` always has the line `hold_days`, and the oracle's `Params` the field `hold_days: u32`. A manifest without the line is refused, and a run with `R <= 3` ignores a value it is handed.

In version 5 an approval can be posted to in 32 steps. `cycle_purchase_count` and `purchase_count` have 16 bits, and `32 × 2,047 = 65,504` is the greatest count that fits. `clearing_amount` and `posted` hold 32 greatest amounts, 3,199,999,968, in 32 bits.

## 4. Records (version 5)

| `category_code` | Kind | Addressed to | `primary_value` |
|---|---|---|---|
| 6 | `REVERSAL` | APPROVAL | total reversed so far |

The payload of a `REVERSAL` is that of an `AUTH_RECORD`. The payload of a `CLEARING` gains two bytes:

| Payload off | Type | Field | Meaning |
|---|---|---|---|
| 16 | u8 | `part` | `0 ..= 31` |
| 17 | u8 | `more` | 0 the final part, 1 more may follow |

A `CLEARING` with zeros there is part 0 and final, which is what the single clearing of the earlier versions means.

**Refusals.** Nothing here adds a reason code or a response code.

| What is refused | How |
|---|---|
| `R` not 1 to 5; `HOLD_DAYS` out of range or missing from the manifest; `N` above 2,047 in version 5 | the run is refused |
| `REVERSAL` below version 5; `part` above 31; `more` above 1; a byte that must be zero; a `REVERSAL` whose slots do not name one approval of one account | dead letter, reason 11 |
| every check that holds for any data record: CRC, time, amount, `secondary_value` | dead letter, as in `rules-design.md` §3.4 |

A repeated part, a reversal that is not greater than the last, and a message for an ended approval are not refused. They are accepted, and §6 and §7 say what they do.

## 5. The APPROVAL Slot

| Off | Type | Field | By | Meaning |
|---|---|---|---|---|
| 0 | u8 | `legs` | I | bit 0 `AUTH_RECORD` received; bit 1 a part taken; version 5: bit 2 a final part taken, bit 3 a second final part taken, bit 4 `REVERSAL` received |
| 16 | u32 | `clearing_amount` | I | version 5: sum of the parts taken |
| 20 | u32 | `clearing_s` | I | version 5: stored second of the part taken last |
| 24 | u32 | `parts` | I | version 5: bit `k` for part `k` |
| 28 | u32 | `reversed_amount` | I | version 5: the greatest total any `REVERSAL` has named |
| 48 | u8 | `state` | S | 4 `EXPIRED` (version 4), 5 `REVERSED` (version 5) |
| 50 | u8 | `flags` | S | bit 2 `AFTER_END` (version 4): something was posted after the approval had been cleared, had expired or had been reversed |
| 60 | u32 | `settled_s` | S | stored second of the step that last changed `state`, or posted to an approval that was not open. An expiry and a late posting set it in version 4 as well |

The other fields keep their meaning. While an approval is open, `settled_s` is the time of the step that confirmed it, so the term needs no byte of its own. All new bytes lie in the zone the issuer writes at intake (`rules-design.md` §4.1). Bytes 1, 32 to 47 and 51 stay reserved.

`PENDING` can move to every other state. `OPEN` can move to `CLEARED`, `EXPIRED` or `REVERSED`. The last four states are final: a later message can post, raise `reversed_amount` and set flags, and it never reopens a hold.

## 6. Intake (version 5)

**`CLEARING`.** When the bit of its number is clear, the part is taken: the bit is set, the amount added to `clearing_amount`, the time stored, and a final part noted. When the bit is set, nothing changes, even if amount or `more` differ. A second final part under another number sets bit 3 of `legs` and counts like any part.

**`REVERSAL`.** `reversed_amount` becomes the greater of its value and the record's amount, in every state of the slot. The amount is a total, so neither a repeat nor a change of order has an effect. A total above the approval is kept as it is and shows the excess.

Both legs are dropped. Neither touches AUTH or LEDGER, so credit returns at the next settlement step and not at intake.

## 7. Settlement

The window close, the payments and the end of the step stay as they are. For each approval the step applies the following rules, in this order.

| Rule | Version 4 | Version 5 |
|---|---|---|
| **Confirm** | as before | as before, with the whole request as the hold |
| **Post** | as before; also in state `EXPIRED` | posts `clearing_amount − posted` when it is above 0, in every state |
| **Release** | part of the post rule | sets the hold to what is left, or ends the approval |
| **Over-clearing** | part of the post rule | sets `OVER_CLEARED` when more is posted than the approval stands at |
| **Expire** | ends an open approval whose term has run out | the same |

**Post.** The amount goes to `posted`, `posted_balance` and `cycle_purchases`. `cycle_purchase_count` rises by 1 for the step, however many parts it posts. The state before the rule decides the flag:

| State before | Flag set | State after the rule |
|---|---|---|
| `PENDING` | `NO_APPROVAL` | `CLEARED`, also when the part was not final |
| `OPEN` | none | `OPEN`, for the release rule to judge |
| `DECLINED` | `NO_APPROVAL` | `DECLINED` |
| `CLEARED`, `EXPIRED`, `REVERSED` | `AFTER_END` | unchanged |

**Release.** The rest of an open approval is what it stands at less what is posted, and 0 once a final part was taken. The hold falls to the rest. A rest of 0 ends the approval: `CLEARED` when anything was posted, else `REVERSED`.

**Over-clearing.** An ended approval that was once confirmed gets `OVER_CLEARED` when `posted` exceeds what it stands at. A reversal that arrives after the last clearing can set the flag in a later step.

**Expire.** At a step that closes at least one day, an open approval whose `settled_s` lies `HOLD_DAYS × 86,400` seconds or more before the step ends as `EXPIRED`. Its hold leaves the slot and `confirmed_holds`, and the step's `open_to_buy` includes the credit.

Consequences:

- A hold confirmed at 10:00 on 1 January expires with a term of seven days at 00:00 on 9 January. One confirmed exactly at midnight expires exactly seven days later.
- The step posts before it expires. A single clearing in the last window of the term is in time. With parts, a part in that window is posted without a flag, and what is left of the hold expires in the same step.
- Neither a part nor a partial reversal renews the term. The draft has a part renew it; §9, question 7, puts the choice.
- A step that follows missing TICKs posts everything it finds and then expires what is left.
- A late clearing is posted although its credit may have been spent. `open_to_buy` can fall below 0.
- A final part that a repeat hides, because it reuses the number of an earlier part, does not end the approval. The rest of the hold ends with the term.
- A reversal returns no money. When the purchase is posted already, only the flag shows it.
- A posting before the request is confirmed ends the approval, as in version 1. The request confirms nothing later, and further parts carry both `NO_APPROVAL` and `AFTER_END`.
- `posted`, `clearing_amount`, `parts` and `reversed_amount` do not depend on the order of an approval's messages. `state`, `flags` and `cycle_purchase_count` do, because they record how it went.
- A statement shows what was posted in its cycle. Expiry and reversal leave no trace on it. The parts of one purchase can stand on two statements, each with the amounts that the steps of its own cycle posted; the slot then keeps their sum, and only the stream tells which amount belongs to which statement (12 CFR 1026.7(b)(2)).

## 8. Invariants

They are listed in `approval-life-specs.md`. Three are new in kind.

| Read from | Predicate | Catches |
|---|---|---|
| one table | no open approval has reached its term by the last closed day | a hold that never ends |
| two tables | an approval that was open at the first and is `EXPIRED` at the second has a `settled_s` at least one term later | a hold that ends too soon |
| two tables | an approval that is open at both has one `settled_s` | a term that something renewed |

Without the third, a program that renews the term with every part satisfies every other invariant: its holds end late by its own `settled_s`, which the first two trust.

Three predicates of version 5 hold at a clean barrier only, and a checker that does not know its barrier to be clean does not report them. The specs say which predicates a checker reads from one table and which need an earlier one.

## 9. Provisional Answers

Questions 1 to 6 are those of `../decisions/approval-life.md` §6, each with the option taken here, which is the one the draft recommends. Question 7 is not among them. There the text departs from the draft, which says in §4 that a posted part renews the term.

| Question | Option taken | What changes in the text if he takes the other |
|---|---|---|
| 1. May a run ever forget an approval? | No. Every request keeps its slot | A generation number in byte 1, the full request number on every leg, running totals on LEDGER, a new decline code; §5 to §8 are rewritten. The bound on `N` becomes the size of the ring |
| 2. Is expiry alone enough for the first version? | Yes: version 4 is expiry, version 5 the messages | The two versions merge. Every "version 4" line that differs from version 5 goes (the order line, the post rule of version 4 and two invariants), and the bound on `N` holds from the first version on |
| 3. How long does a hold live, and is it the same for every merchant? | Seven days for all, as a run parameter | Another single value changes only the default. A term by kind of approval, such as 30 days for an estimate and 7 for a final amount (Transaction Processing Rules 2.5.1, 2.7), needs a mark on `AUTH_RECORD`, a byte of the slot (51 is free) and a second parameter; the expiry condition reads the mark |
| 4. Is a clearing after the expiry charged in full, even above the limit? | Yes, with `AFTER_END` | The post rule skips states 4 and 5, the slot keeps the unposted amount, and the lines that tie `posted` to `clearing_amount` and to `AFTER_END` change |
| 5. Where do merchant refunds belong? | An entry of their own in the landing order, before disputes | A credit record, a posting rule with a negative amount and a statement field for credits would be added here. Nothing else changes |
| 6. Should the engine offer timers first? | No | Nothing: these rules say when an approval expires, not how a program finds it |
| 7. Does a posted part, or a partial reversal, renew the term of what is still held? | **No, against the draft.** The term runs once, from the step that confirms | See below |

**Question 7, both options.** Neither changes version 4, where nothing but the confirming step touches an open approval.

| | A. The term runs once (taken here) | B. A posted part renews it (the draft, §4) |
|---|---|---|
| What the cardholder sees | With a TICK at every midnight, a hold ends at most `HOLD_DAYS` and a day after its approval was confirmed | Each part keeps the rest held for up to `HOLD_DAYS` and a day more, 32 times at most |
| What the merchant sees | A part shipped after the term is posted, flagged `AFTER_END`, and nothing is held for it | A part within the term of the part before it is in time |
| P19: parts on 5 and 10 January | `EXPIRED` on 9 January, then `flags` 4 | `OPEN` until 10 January, then `CLEARED`, `flags` 0 |
| `settled_s` of an open approval | the confirming step | the last posting |
| Lines | as written | `LIFE-066` and `LIFE-078` set `settled_s` at every posting; `LIFE-119` compares only approvals whose `posted` is the same at both barriers; `LIFE-101` regains the draft's "with nothing posted" |
| Examples | as written | other values in P1, P4, P6, P7, P12, P13, P14, P19, R10, R15, R18 and R19 |
| Rest of this document | as written | §2 "Term", §7 and HR-L2; the row "Interest" of §10; two rows of §12 |

The draft is silent on a partial reversal: §3.2 counts "from the last step that changed the approval", §4 names only a part. If a partial reversal renews the term as well, `LIFE-091` and the clause on `hold` in `LIFE-097` change too, `LIFE-119` and `LIFE-101` compare only approvals with the same `hold` at both barriers, and R2, R3 and R11 get other values.

A is taken because it follows the public Mastercard rules 2.8 to 2.10 as far as they are known here. **They were read only through a summarising reader.** It reports that the period counts from the approval, that every part must fall within it, and that a further preauthorization extends it. It does not report a sentence that says a part leaves the period alone; that is an inference. A reading of the manual's own text could overturn it. A is also the cheaper to reverse: B needs no new byte, only the changes above.

## 10. How the Area Meets the Others

What this area offers and leaves alone. It assumes no rule of an area that is not built.

| Area | Meeting point |
|---|---|
| Stand-in | Only an open approval has a hold and a term. An approval that waits for anything stays `PENDING`: it does not expire, and a reversal waits in its slot until it is confirmed. Bytes 32 to 39 and response codes are untouched. Bits 5 to 7 of `legs` are free; an area that wants bit 2 takes another |
| Interest and the rest of the account | Every posting is a purchase of the step that made it. While an approval is open, `settled_s` is not the time of its last posting, so a rule that needs the day of each posting must take it at the step. LEDGER, AUTH and STATEMENT gain no byte |
| Disputes | Byte 51 is free. One byte cannot name the statements of an approval whose parts were posted in several cycles. `AFTER_END`, `OVER_CLEARED` and bit 3 of `legs` mark what a cardholder may contest |
| Refunds | A reversal never credits a posted amount. A refund needs its own record and its own sum |
| A rule added to a running year | Bytes 40 to 47 are untouched. A run changes its version only through whatever that area specifies |
| Clearing and settlement positions | Every amount posted is a difference of `posted` in one step, so a position can be the sum of these differences |
| Tokens and virtual card numbers | Nothing is claimed on the authorization legs |
| World | The parameter set `year` has `N = 2,048`, which version 5 refuses; a full year of version 4 or 5 takes 1,024. The generator needs purchases that are never cleared, some that are split and some that are reversed, and it refuses parameters under which an ordinary clearing would be late |
| Engine | An approval falls due by the passage of time and not only by a leg. Its term is fixed once it is confirmed, so an index of open approvals by `settled_s` is never reordered. Under option B of question 7 it would be |
| Proof | The predicates of §8 that need an earlier table; a floor for the number of holds that expire, that are posted after it, and that are cleared in the last window |

Record kind 6, `state` 4 and 5 and `flags` bit 2 come from the common supply. Two areas that claim one value settle it when the second one lands.

## 11. House Rules and Sources

| Id | Rule | Value |
|---|---|---|
| HR-L1 | Term of a hold | 7 days, one for every approval |
| HR-L2 | Start and end of the term | from the step that confirms, to the first step that closes a day at or after its end |
| HR-L3 | Clearing after the end | posted in full, flagged |
| HR-L4 | Amount of a reversal | the total reversed so far; the greatest holds |
| HR-L5 | Reversal after a posting | releases what is left, returns no money, flagged |
| HR-L6 | Parts | at most 32, each counted once by its number |
| HR-L7 | Final part | closes the approval; later parts are still posted, flagged |

| Used for | Source | Grade |
|---|---|---|
| Final authorizations clear within 7 days, preauthorizations within 30 | Transaction Processing Rules 2.5.1, 2.7, 2.8 | opened through a summarising reader |
| The period runs from the approval; the issuer releases the hold when it ends; amounts past it count as zero | 2.8 | the same: read only through a summarising reader |
| A further preauthorization extends the period. That nothing else does is inferred | 2.9 | the same: read only through a summarising reader |
| Several clearings for one approval, the last one marked; all within the original period. That a part does not restart the period is inferred | 2.10.1.1 | the same: read only through a summarising reader |
| Partial and full reversal; the message states the amount that remains; the issuer releases within 60 minutes | 2.11, 2.11.2 | the same |
| The amount charged may exceed the amount held | comments 55(b)(3)-4.iii and 56(b)(2)-1.ii, Supplement I to 12 CFR Part 1026 | opened and verified |
| An issuer may pay a transaction above the credit limit without the cardholder's consent if it charges no fee for it | comment 56(b)(2)-1, the same | opened and verified |
| The issuer credits a refund within 3 business days from receipt of the credit statement | 12 CFR 1026.12(e)(2) | opened and verified |
| Each transaction is identified on the statement | 12 CFR 1026.7(b)(2) | opened and verified |

The manual is https://www.mastercard.com/content/dam/mccom/shared/business/support/rules-pdfs/transaction-processing-rules.pdf, edition of 9 June 2026. Nobody has compared its wording with this document. The card year borrows its structure and claims no conformance. The Regulation Z texts are those of `../card-year-design.md` §8.2.

**Where the card year departs from the manual.** It has one term instead of one for each kind of authorization, and no message that extends it. A hold can outlast its term by up to a day, because it ends at a day boundary. An approval recorded a window late has a term that starts late. The reversal message carries the other half of the sum. The 60 minutes are kept when the settlement period is at most 3,600 seconds.

## 12. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Files** | A design, a specs and an examples file of the area, with a table of the base lines it replaces | Editing `rules-design.md` and `rules-specs.md` | The area can be taken, renumbered or dropped whole. |
| **Requirement ids** | A facet of its own, `LIFE` | The next free numbers of `WIRE`, `AUTH`, `SETTLE` and `INV` | Several areas extend the same base, and their numbers would collide. |
| **Start of the term** | The step that confirms | The request's timestamp; the last posting | A leg's timestamp decides nothing in these rules. The last posting is the draft's choice and stays open as question 7 of §9. |
| **`settled_s` of an open approval** | Not moved by a posting | Moved, with the confirming time in a new field | Follows from the row above: the term needs the confirming time, and there are no four free bytes that are not held for another area. The time of the last part is in `clearing_s`. |
| **What a reversal's amount means** | The total reversed | The amount that remains, as in the manual; a further deduction | A slot starts as zeros, so a remaining amount of 0 could not be told from no reversal, and an amount of 0 is rejected on every record. Deductions would count twice when repeated. |
| **End of an approval with nothing left** | `CLEARED` when anything was posted, else `REVERSED` | The kind of the message that came last | It follows from the slot alone and not from the order of messages. |
| **A posting to a `PENDING` approval** | Ends it, also when the part is not final | Waiting for the request; confirming the rest later | Version 1 does so for a single clearing. Waiting would hide a claim, perhaps for ever. |
| **A part after the final one** | Posted, `AFTER_END` | Dropped; posted without a flag | A claim is never lost. The flag also marks a part that the final one overtook, which is harmless; the table cannot tell the two apart. |
| **A second final part** | A bit of `legs`, set at intake | A flag set at settlement | Intake sees it, and both finals can arrive in one window, where neither comes after the end. |
| **Postings counted** | One for each step that posts | One for each part | Settlement sees a sum. Counting parts would need the count of the step before. |
| **`purchases` of a statement** | What the steps of the cycle posted | `posted` of the approvals posted to in the cycle | An approval posted to in two cycles would be charged twice, and the statement would not add up to its balance. |
| **Count of postings beyond 16 bits** | `N` bounded at 2,047 | A count that wraps | A statement would show a wrong number. The year needs 1,024. |
| **`HOLD_DAYS` range** | `1 ..= 3,660` | 0 as "never expires" | Version 3 is the run without expiry. The upper bound is that of `DAYS`. |
| **Bit for a received reversal** | Kept in `legs` | Reading it from `reversed_amount` | `legs` lists every kind of leg received, and a checker can compare the two. |

## 13. Open Questions

1. Whether an approval should say if it is an estimate or a final amount, with a term for each.
2. Whether a merchant may extend a hold or raise it by a further approval (Transaction Processing Rules 2.9).
3. Whether a day boundary is close enough to the end of the term, or every step should look for expiries.
