# The five provisional rules texts: rulings, build order, numbers

Prepared 27 December 2026. Basis: the five branches read with `git show`, their diffs against `origin/cc/card-year`, the specs files parsed by script, the authoring sessions' reports. **[S]** marks a statement taken from a session's report and not rerun. Nothing was built; no Python model was run.

## 0. Three facts to know first

1. **None of the five can be built yet.** Each says "version 3 and ...". Version 3, the late fee, is a text on `origin/cc/m-a6` (`cea9fd6`) that each branch carries. It is not on `cc/card-year` or `claude/card-year-next`, where the code accepts rules versions 1 and 2 only (`oracle/src/plan.rs`, `world/params.rs`). The oracle for version 3 is unfinished (`claude/a6-oracle` `237f4ec`); the pipeline is one untested commit (`cc/m-a6-pipe` `075b00b`). A trial merge of `cc/m-a6` into `claude/card-year-next` conflicts in six documents (engine, proof and world leaves). Finishing version 3 is step 0 of every order.
2. **The five were written in parallel, not as a sequence.** Each defines "4" as version 3 plus itself. Whatever lands second needs rule text for how the two meet, not only new numbers. Section 3 lists where.
3. **Agreement of the two models is weaker evidence than it sounds.** After each fold one agent edited the text and had both models in hand. For interest, disputes and the mid-year rule it changed model code, so on the changed lines they are not two readings. For stand-in and approval life the report says no logic changed **[S]**, but both had their findings folded into the text. The corrected texts have had no fresh inspection, except the mid-year rule, which was inspected twice and changed again after the second. Every "accept" below assumes one zero-context inspection of the renumbered text before code.

No branch changes `crates/`, `conformance/`, Rust under `gym/` or `BREAKS.md`.

| Area | Ruling asked | Recommendation |
|---|---|---|
| Approval life | Expiry first, then reversal and parts; does a part renew a hold? | **Accept expiry as written. Accept reversal and parts with named changes** |
| Mid-year rule | A request limit, begun by a record, run under one manifest | **Accept with named changes** |
| Stand-in | A blind network with its own limits; lost advices stay lost | **Accept with named changes** |
| Interest | One balance, one rate, grace lost at the due day | **Accept with named changes** |
| Disputes | Issuer's side only; related late fees are credited | **Accept the decisions, send the text back** until parts and interest are fixed |

## 1. The areas

In each list "yes" accepts what the text took. My answer is yes unless it says otherwise.

### 1.1 Stand-in (`claude/sk-stand-in` `73c6fcf`)

**Decision.** How a late issuer enters a file-driven run, and what the network may then do. The text took the draft's 1A (answer time on the request; not an issuer state or an answer record), 2A (the network's own counters; not a copy of the issuer's figures), 3A (the advice is a leg, no repair) and 4A (inside `card.network`; no fourth operator).

| # | Yes or no | Note |
|---|---|---|
| 1 | House values and a house advice, on a public shape read only as a summary? | |
| 2 | Is comparing an answer time with the timer enough of a race? | "Both answered" is then excluded by construction and never attacked |
| 3 | May the network approve for an account with no credit, or not open? | This is the point of the area |
| 4 | Does a lost advice stay lost until the clearing? | |
| 5 | 2,000 ms, $200, $500 and five approvals as defaults? | Visa's reported figure is 10 s; these are run parameters |
| 6 | May a late request that a higher number overtook be declined though nobody answered it? | Not in the draft |
| 7 | Do limits end with the settlement step, so that a missing midnight TICK lets a UTC day hold up to two sets? | Not in the draft |
| 8 | Does the manifest count advices? | Not in the draft |

**Case.** This is the only area in which two parties hold different books, and a kill must bring both back. It needs no new slot kind and no new operator: seven AUTH bytes already in `card.network`'s mask, one bit, two codes and one record kind. A lost, repeated or late advice is an edit of the file, so each failure can be attacked.

**Weak.**
- The Mastercard and Visa rules were read through a summarising tool only. No value rests on them.
- In a well-formed stream every CHECKPOINT follows the midnight reset, so the counters are 0 at every barrier. Only streams with a CHECKPOINT inside a day test them.
- The seven manifest lines (`STANDIN-090` to `098`) are covered by no model **[S]**.
- The world leaf does not say what a generator draws (design §13).
- 26 lines of `rules-specs.md` and many world and proof lines read differently at this version, so it touches the most text.

**Accept with these changes.** (a) New numbers, and "`R` is 4" becomes "or higher"; the specs say it exactly 97 times. (b) A rule for a late request on an account with a request limit (section 3.3). (c) World lines for answer times, silences and advice mutations before the generator is written.

### 1.2 Interest (`claude/sk-interest` `2893348`)

**Decision.** The text took daily balances including new purchases with one addition per closed day (A, K1), grace lost at the due day and regained with the next cycle (G1), basis points with one truncating division (R1), and one balance in squeezed bytes (B1). Rejected: no grace, regaining within the cycle, a decimal daily rate, a carried remainder, a second statement slot, a balance per rate.

| # | Yes or no | Note |
|---|---|---|
| 1 | Does an account that pays in full pay no interest? | |
| 2 | Do purchases cost interest from posting while a balance is carried? | |
| 3 | One balance and one rate for now? | Then nothing may claim that 12 CFR 1026.53 is met |
| 4 | Does the minimum become 1% plus interest? | It also raises the late-fee cap: 3,784 instead of 2,834 in one example **[S]** |
| 5 | Any rate from 0 to 100%, fixed at opening, with invented bands in the generator? | |
| 6 | Does the cardholder keep the part of a cent? | |
| 7 | Is a purchase posted by a step after midnight owed on none of the days it closes? | Departs from the draft; only when a TICK is missing |
| 8 | Do unpaid interest and late fees bear interest? | The regulation does not prohibit it; other law may |
| 9 | Does a statement without grace say that there is no interest-free date? | |
| 10 | May interest take the last eight free bytes of STATEMENT? | Asked nowhere. See "Weak" |

**Case.** It is the area with the strongest check: the sum in cent-days must *equal* a sum of exact fractions, with no tolerance. All of it is settlement. It adds a sum that lives a whole cycle and that every kill must preserve.

**Weak.**
- With one rate, payment allocation (1026.53) is not exercised. The design says so.
- Only one invariant, V30, recomputes a sum. It needs the ingress and judges cut statements only.
- One planted misreading, of `STMT-120`, is exposed by no example **[S]**. The 240 vectors hold only three statements that regain grace **[S]**.
- **Bytes.** `regulation-z-gaps.md` question 2 recommends refunding credit balances "with the rest of the account" and needs a place on STATEMENT. Interest takes `56..64`, the last. Say yes to both and the refund needs a second statement slot, which this text rejected, or a figure derived elsewhere.
- **Its lines break under clearing in parts, though design §7 says that the rule needs no change.** `SETTLE-093` and `SETTLE-094` take a step's postings as `clearing_amount` of approvals whose `posted` "this step changed from 0": a second part is missed, and the field is by then a running sum. `INV-048` (V30) dates all of `posted` by `clearing_s`, the day of the last part only. I found this by reading; no session reports it.
- Statement text needs new code.

**Accept with these changes.** (a) A facet of its own: it shares 33 requirement ids with the mid-year rule. (b) Rule on the refund first, or say that a refund brings its own slot. (c) An example that exposes `STMT-120`. (d) If parts land first, as I propose: `u` becomes the amount the step added to `posted`, and V30 takes posting days from the ingress `CLEARING` records.

### 1.3 Disputes (`claude/sk-disputes` `e54ee8e`)

**Decision.** The text took a block of `D` DISPUTE slots per account (Q1 B), deadlines as stored epoch days (Q2 A), the amount left in the balance but out of the due test (Q3 A), and a verdict from the stream with silence crediting (Q4 A). Rejected: fields in APPROVAL, one slot per approval, timer records, provisional credit, the network's side.

| # | Yes or no | Note |
|---|---|---|
| 1 | Leave the network out, and never say "chargeback"? | The landing order's row 8 names chargebacks; it needs an edit |
| 2 | Disputes before interest? | **No.** The draft's reason was that the late fee should come after disputes. The late fee is already version 3 |
| 3 | Does silence credit in full? | |
| 4 | Is the minimum of the balance without the item still owed? | The alternative takes the whole amount off the minimum |
| 5 | May an item be disputed before a statement shows it? | |
| 6 | May disputes take APPROVAL byte 51 and a STATEMENT flag bit? | **Not as designed.** See "Weak" |
| 7 | May unauthorized use be claimed at any time? | |
| 8 | One dispute per purchase? | |
| 9 | Does a payment after the due day, up to the next cut, count when a fee is judged again? | Favours the cardholder |
| 10 | Does a fee credited in full not make the next a repeat? | Comment 52(b)(1)(ii)-1.i would allow it to |
| 11 | May all that is owed of an earlier related fee be withheld? | |
| 12 | May all of a later repeat fee above the first amount be withheld? | |
| 13 | Does the past-due mark stay after a credit shows the smaller minimum was met? | The one reading against the cardholder. Acceptable while nothing reports from the mark |

**Case.** It is the only area whose rules come mostly from published text that its session opened **[S]**. Its deadlines differ by single days that move money, so an error shows. The stored deadline lets a checker judge a barrier without the stream.

**Weak.**
- The inspector and both models found the first text wrong against 1026.13(e)(1): a fee on a fee survived a fully upheld dispute **[S]**. The repair is a recursion over statements (`DISP-051` to `055`, `061` to `063`, `082`, `083`). It is the hardest text of the five, was written by the agent that then changed both models, and has not been inspected.
- **It breaks under clearing in parts.** `posted_cycle` is one byte per approval, and DV10 sums the whole `posted` into one statement. An approval posted in two cycles defeats both. Design §9 says a dispute must then name the presentment.
- **It breaks under interest.** Credits must then include interest, withholding must not cost grace, and the date of a credit must be stored. Design §9 lists these and does not write them.
- `slot_count` changes, so no run can switch into this version mid-year.

**Accept the decisions; send the text back.** Build it last. Rework it once against parts and interest, then inspect it afresh. Building it now would mean writing the fee recursion twice.

### 1.4 Life of an approval (`claude/sk-approval-life` `2d4b60e`)

**Decision.** The text took slots never reused (3.1 A), expiry at the step that closes a day (3.2 A), reversal as one leg with a running total (3.3 A) and numbered parts (3.4 A), in two versions: expiry, then reversal and parts.

| # | Yes or no | Note |
|---|---|---|
| 1 | May a run never forget an approval? | |
| 2 | Expiry alone first, reversal and parts later? | They need not be adjacent versions |
| 3 | Seven days for every merchant? | The manual is reported to give 7 for final amounts and 30 for estimates |
| 4 | Is a clearing after expiry posted in full, even over the limit? | |
| 5 | Do refunds get their own entry in the landing order, before disputes? | No area has them today |
| 6 | No timer library in the engine first? | |
| 7 | Does a part, or a partial reversal, leave the term as it is? | **Departs from the draft.** Yes, once the source is read. It matters only from the second version on |
| 8 | Does one step that posts several parts count as one purchase? | |
| 9 | At most 32 parts, and at most 2,047 approvals per account? | The set `year` has 2,048 and would be refused by the second version, not by expiry |

**Case.** Today a purchase that is never submitted holds the cardholder's credit for the rest of the run. Expiry ends that with one parameter, one state value and one flag bit: no record, no slot byte, no response code. It is also the first work in the card year that falls due because time passed and not because a record arrived, so a handler that forgets something across a restart becomes visible.

**Weak.**
- Question 7 rests on Mastercard rules 2.8 to 2.10, which no session has read as text. That a part leaves the period alone is an inference, and the design says so. I tried the public link twice on 27 December and got 403 both times. **You would have to open it in a browser.**
- If the oracle and pipeline share a wrong renewal rule, only invariant `LIFE-119` sees it.
- Six planted misreadings pass every invariant; only the vectors or a second program catch them **[S]**. One is expiry at a step that closes no day, which concerns the first version.
- Expected values of the 13 new examples were generated by a model and read through, not worked by hand **[S]**.

**Expiry: accept as written**, apart from version bounds. Neither question 7 nor the unread source touches it: the design says neither option changes that version. **Reversal and parts: accept with these changes.** (a) Read rules 2.8 to 2.10.1.1 before building. (b) New version, record kind and `legs` bits. (c) Work the 13 examples by hand.

### 1.5 Mid-year rule (`claude/sk-mid-year-rule` `5835ebf`)

**Decision.** The text took a limit on requests per cycle (Q1 A), begun by a record per account (Q2 A), one manifest with the version chosen by the command (Q3 A), and a decline with its own code (Q4 A).

| # | Yes or no | Note |
|---|---|---|
| 1 | Limit requests and not money? | |
| 2 | Begin by a record and not on a date? | This makes every byte comparable |
| 3 | One manifest for the year? | The first part then knows that a rule is coming |
| 4 | May the new rule touch edge, issuer and settlement by a few lines? | |
| 5 | Need the area not wait for its place in the landing order? | |
| 6 | May a leg repeated from before the limit use it up? | |
| 7 | May a program refuse a harmless change after any record of kind 6? | |
| 8 | Must a pass have every floor, every kill and all five runs that must differ? | |
| 9 | Must a year-long stream have a hold and a late fee at its July change? | |
| 10 | Are the refusals switched off in all runs of a comparison? | Those runs are then not made quite as a user makes them |

**Case.** "A savepoint survives a changed pipeline" is one of nanocrick's three public ideas, and the proof leaf lists it (R4) as not attacked. This is the only area that attacks it with a rule that changes money. The rule itself is tiny: six slack bytes, one record kind, one code.

**Weak.**
- **It cannot observe which version ran.** Before the first limit is set the two versions write the same bytes, and the savepoint header holds no version. "Version 3 ran" is attested by the life's own record. Two forgeries still pass and are named in design §8.5.
- Half of the area (50 of 101 lines) specifies the comparison. The comparison judge, the lines it implements and its test stream have one author, and nothing has run on nanocrick.
- `SWITCH-029` wants one executable with fixed arguments, while today's kill runs draw topology and batch size for each life. The harness needs work.
- From this version on the chain has four operators and eight partitions instead of four, a lasting cost on the test matrix.

**Accept with these changes.** (a) New ids in a facet of its own. (b) The text names version 3 as the old one throughout; make that "the version before". (c) R4 is worded as "attested" wherever it is claimed. (d) A test on the assembled chain that a life of the old version has three operators: cheap, and closer to an observation. (e) If expiry lands first, one more floor: a hold open at `E` that expires after it. (f) The successor manifest (draft Q3 C) stays the named next step, because only it lets a program that never knew the rule write the first half.

## 2. Build order

**Step 0: version 3, the late fee. Then: expiry, request limit, stand-in, reversal and parts, interest, disputes.** That is all five areas with approval life split in two, as its own text splits it.

By area: **1. approval life (expiry), 2. mid-year rule, 3. stand-in, then approval life's second half, 4. interest, 5. disputes.**

| Version | Lands | Requirement lines | New in the table | Depends on | Disturbs |
|---|---|---|---|---|---|
| 4 | Expiry | up to 49 of 128 | 1 state, 1 flag bit | version 3 | least: settlement, checker, one manifest line |
| 5 | Request limit | 101, half on the comparison | AUTH `40..46`, 1 kind, 1 code | the version before it | chain length, run command, kill harness |
| 6 | Stand-in | 98 | AUTH `32..39`, 1 kind, 2 codes, 1 bit | version 3 | the most existing lines; the generator |
| 7 | Reversal and parts | 79 of 128 | APPROVAL `24..32`, 1 kind, 1 state, 3 bits | expiry | intake and posting; the set `year` needs `N = 1,024` |
| 8 | Interest | 77 | LEDGER `40..48`, `57`; STATEMENT `56..64`; AUTH `6..8` | version 3 | every closed day, minimum payment, statement text |
| 9 | Disputes | 84, to be reworked | a slot kind, 2 kinds, 1 byte, 1 bit | version 3; meets parts and interest | `slot_count`, due test, late fee, five sums |

The line counts for approval life come from sorting its lines by the version they name; lines common to both, or naming neither, are counted with the first.

**Engine.** By their designs none of the five needs an engine change, and I found nothing that contradicts it. Expiry relies on the handler rebuilding an index from the table, which `NC-CORE-RT-083` already requires. The request limit relies on `stop_at_epoch`, which exists. Only a savepoint header that names a version would be an engine change, and the text does not ask for one. So all five may live on card-year branches.

**Existing digests.** Each text keeps every byte of the earlier versions. The two recorded digests are of versions 1 and 2 (January and the set `year`) and should not move for any of the five. If one moves, that is a defect. New versions need their own digests.

**Why this order**

1. **Expiry first.** It has the least text and claims nothing that another area wants. It repairs a visible gap and adds a new kind of failure to attack. It also does not wait for the unread source.
2. **Request limit second.** It proves the most: the headline claim, unattacked today. It depends on no other area. After expiry it proves more, since the second half of the year must find holds that fall due by time. It is not first, because its harness is the largest new proof work and its passing cannot be observed fully. If you want the public claim before anything else, swapping 1 and 2 costs only that extra case.
3. **Stand-in third.** It is independent, but shares 15 replaced base lines with the request limit, second only to interest and disputes (16). Building them next to each other settles the decision path once.
4. **Reversal and parts fourth,** after you have read the source, and before disputes, which must know what an item is.
5. **Interest fifth.** Its lines on a step's postings and its main invariant change under parts (1.2), so they are better written once, after parts. Its exact check is strong and does not depend on its place.
6. **Disputes last.** It is the only text that has to be rewritten for two others. Last means once.

Refunds, if you answer yes to question 5 of approval life, go between interest and disputes. They have no text yet.

## 3. Number collisions

### 3.1 Found by reading and grepping the five branches

| Number | Stand-in | Interest | Disputes | Approval life | Mid-year rule | Collision |
|---|---|---|---|---|---|---|
| Rules version | 4 | 4 | 4 | 4 and 5 | 4 | **all five on 4** |
| Record kind | 6 `ADVICE` | none | 6 claim, 7 verdict | 6 `REVERSAL` | 6 `LIMIT_SET` | **four on 6** |
| Response code | 5 approved, 6 declined | none | none | none | 5 `DECLINED_LIMIT` | **5: an approval against a decline** |
| APPROVAL `legs` | bit 2 advice | none | none | bits 2, 3, 4 | none | **bit 2** |
| STATEMENT `flags` | none | bit 1 `NO_GRACE` | bit 1 `IN_DISPUTE` | none | none | **bit 1; not in the handover's list** |
| APPROVAL `state`, `flags` | none | none | none | states 4, 5; flag bit 2 | none | none |
| Slot bytes | AUTH `32..39` | AUTH `6..8`, LEDGER `40..48`, `57`, STATEMENT `56..64` | APPROVAL `51` | APPROVAL `24..32` | AUTH `40..46` | none in bytes; `51` fails in meaning under parts |
| Requirement ids | `STANDIN-001` to `098` | `WIRE-148` to `162`, `AUTH-055`, `056`, `SETTLE-092` to `110`, `STMT-102` to `124`, `INV-039` to `056` | `DISP-001` to `084` | `LIFE-001` to `128` | `WIRE-148` to `161`, `AUTH-055` to `074`, `SETTLE-092` to `095`, `STMT-102` to `105`, `INV-039` to `047`, `SWITCH-001` to `050` | **interest and mid-year rule only: 33 equal ids** |
| Invariants | VS1 to VS5 | V26 to V31 | DV1 to DV13 | by `LIFE` id | V26 to V30 | **V26 to V30** |
| House rules | HR-S | HR-37 to 43 | HR-D | HR-L | HR-37 to 45 | **HR-37 to 43** |
| Layout, profile ids | none | none | none | none | none | none |
| Break numbers | none | none | none | none | none | none |
| Section numbers | none: the shared documents are identical on all five branches and equal to `cc/m-a6` | | | | | none |

LEDGER `40..48` is not a double claim, but the added operator's mask covers those bytes on every kind of slot. A test must show that it writes AUTH only; ownership checking cannot see it. Both texts say so.

The front-of-path draft adds a test "after open and before funds", which is where the request limit already stands, and wants payload `20..32`, held for stand-in. Stand-in uses only `16..20`.

### 3.2 Proposed numbers

| | Expiry | Request limit | Stand-in | Reversal, parts | Interest | Disputes |
|---|---|---|---|---|---|---|
| Rules version | 4 | 5 | 6 | 7 | 8 | 9 |
| Record kind | none | 6 | 7 | 8 | none | 9 and 10 |
| Response code | none | 5 | 6 approved, 7 declined | none | none | none |
| `legs` bits | none | none | 2 | 3 final, 4 second final, 5 reversal | none | none |
| STATEMENT `flags` | none | none | none | none | 1 | 2 |
| Facet | `LIFE` | `LIMIT` (new), `SWITCH` | `STANDIN` | `LIFE` | `INTEREST` (new) | `DISP` |
| Invariants | `LIFE` ids | VL1 to VL5 | VS1 to VS5 | `LIFE` ids | VI1 to VI6 | DV1 to DV13 |
| House rules | HR-L | HR-M | HR-S | HR-L | HR-I | HR-D |

Only a landed text gets a number. An area that jumps the queue takes the next free one and the rest move up.

**What renumbering costs.** It is no search and replace. A record's kind is under its CRC, so known-answer records change (`WIRE-158` of the mid-year rule, `LIFE-028` to `030`). The 240 saved vectors per area name the version, and where kinds move the records and hashes change too, so they must be regenerated from the models. "`R` is 4" must become "or higher" where a later version contains the rule. Lines that say version 4 "differs from version 3" must name the version before.

### 3.3 What a renumbering does not settle

| Pair | Missing rule | My reading |
|---|---|---|
| Request limit, stand-in | Does the limit refuse a request that the network answers? | It counts, and the network's answer stands: the network does not know the issuer's limit. `VS5` and the order of tests need a line |
| Stand-in, approval life | Does an approval that is never advised end? | No: it has no hold. It stays `PENDING` |
| Parts, interest | What did this step post, and on which day? | The step's own additions; days from the ingress (1.2) |
| Parts, disputes | What is the item? | A dispute names the posting. This is the rework of 1.3 |
| Interest, disputes | Interest on a credited item; grace while withholding | Written with disputes, which land second |
| Expiry, interest and disputes | One order for a closed day (`SETTLE-009` is replaced by all three) | One combined order, restated by each version that lands |

All five replace `WIRE-008`, `WIRE-013`, `WIRE-124`, `WIRE-143`, `AUTH-048` and `INV-013`. Interest and disputes share 16 replaced lines, the most of any pair; stand-in shares 15 with the mid-year rule and 15 with approval life.

### 3.4 What you have to choose

1. **One version per area (recommended), or several sharing one?** Separate versions let each area be compared with the one before it, which most of the texts require and the request limit cannot do without. The cost is six versions to keep running. Sharing saves versions and loses the ability to say which area broke a digest.
2. **May approval life be split,** with other areas between its halves? Recommended: yes.
3. **Numbers by landing order (recommended), or reserved now?** Reserving leaves gaps that every checker has to refuse.
4. **Do interest and the request limit move to facets of their own?** Recommended: yes. The other three did, and have no id collisions.

## 4. Not verified

- No model, vector, scorer or comparison judge was run. Every count of streams and misreadings is the authoring sessions'.
- Regulation Z was not opened. The clauses are as the texts and their inspectors cite them.
- The Mastercard manual could not be opened (403), nor was the Visa text tried.
- Not every requirement line was read. Designs and drafts were read in full; the specs were parsed for ids, replaced lines and version bounds, and read in part; the examples were not read.
- "No engine change" comes from the designs and a look at the operator masks, `stop_at_epoch` and `NC-CORE-RT-083`. It was not tried in code.
