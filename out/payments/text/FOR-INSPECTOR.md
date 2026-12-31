# Payments completed: for the inspector

Rules version 15. The documents say 15 everywhere, as the plan for joining the texts asks; the templates in `parts/` say `PV`, and `parts/version.py` puts the number in. Sentences that list versions name 1 to 5, 7, 8 and 15, because 6 and 9 to 14 are not under this text: the merges add them. Branch `cc/pay-text`, base `cc/v8-text` at `0b46ff5a`, head `2c95f5f4`, not pushed. Worktree `/home/julian/Projects/nanocrick-pay-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/payments/`. Source: the decision draft on `cc/sk-payments` at `c98822e1`, with the rulings of `out/payments/RULINGS-PAYMENTS.md`. Versions 6 and 9 to 14 are not under this text, and versions 7 and 8 were not inspected when it was written.

Read in this order: `rules/payments-design.md`; `rules/payments-examples.md` (P1, P3, P5, P8, P13, P16, P22, P31 to P33, P35, P36, P38, P46 to P49); `rules/payments-specs.md`; `decisions/payments.md`; then engine §13, world §17, proof §19; then the bounded lines at the end of this page. `NOTES.md` in this folder has the decisions on the way.

## Where my reading differs from the rulings page or the source

1. **A return names the time stamp of its payment as well as number and amount.** The draft matched on number and amount. A payment refused under a used number can have the same amount as the good one (two minimums of 2,500); its return would then take back the good one (P36).
2. **A number beyond the last place is counted on the account, not dead-lettered.** The draft said dead letter, the rulings page says counted and summed. One slot more for each account takes every number from `PLACES` on, 65,535 included (P38).
3. **"To try", tried and not taken.** Leaving the added interest out of the minimum does not end the dearer years. Figures below.

## What was run

Python 3 in the worktree, 30 December, between 17:20 and the time of the head commit. The kernel log shows no suspend in that time. Commands in `gym/card-year/third-model/payments/`.

| Command | Result |
|---|---|
| `pay_check.py examples` | 55 of 55 examples on both models, 1,598 hand-worked values each; 3,588 states equal to those without the returned payments |
| `pay_check.py raised` | 1,214 numbers of the examples raised by one; 0 not noticed |
| `pay_check.py compare 120 5000`, `160 7000` | 420 streams on seeds 5000 on and 7000 on: 0 differences between the models, 0 violated invariants; 157,196 records, 48,943 barriers, a restart after every one of them in each model (97,886); 1153 returned payments; 4,831 refused payments; 59,156 states compared for equality |
| equality alone, on aimed streams (a scratch script round `pay_equal.compare`) | 2,280 aimed streams, 173,976 states: 0 differences |
| `pay_check.py same 60` | 120 streams of versions up to 8 unchanged in the models; 5,153 tables of version 8 and 15 compared: 0 differences. 29 streams were left at the first payment above what was owed |
| `pay_check.py bound 60` | 60 hostile streams, 0 over the bound; 100,000 after one returned payment and 150,000 after two, on a limit of 50,000 |
| `pay_check.py misreadings 24` | All 53 break an example. 50 of 53 show on the 36 streams of `misreadings 24`; the other three are rare: "the 61st day is accepted" and "capped by its own minimum alone" on 7 of 160 aimed streams each, "the added interest stands on the lowest number" on mixed stream 5114 (I looked at no larger set to the end). `misreadings 60`, on 90 streams and before the last corrections, showed 51 of the 52 that then existed. Four pass every invariant on the streams judged (design §13) |
| `pay_check.py planted` | 18 images each give exactly the invariants wanted, or none where none is expected |
| `pay_check.py write 80`, `vectors` | 128 vectors, 25,177 records, 0 differences, both models |
| `pay_years.py 3000 0`, `3000 3000` | 6,000 years, below. Run before the correction named under "What the runs found", which moves an amount from one slot to another and no balance |
| `pay_years.py ways` | the table of design §7.3 |
| `pay_world.py` | without returns the 14,886 records of version 8 but for the addresses of payments; the set `returns`: 13,795 records, 397 payments, 154 returns; W24 holds; all ten floors reached, the least by 5 (too late) and 6 (held money that goes) |
| `pay_world.py attacks` | the ten new kinds and three of the old ones, four targets each, on eight accounts: only 79, 80 and 81 dead-letter anything; every other stray return or number is counted at its place |
| `pay_prose.py` | 63 equations, 55 examples named, 107 lines cited, 4 programs of design §13, 18 images, 53 mutant rows, 11 settings, 7 bounds, the five rows of design §7.3: 0 wrong. 216 numbers raised in the equations, 0 not noticed |
| `lines_check.py`, `sections_check.py` in this folder | 250 new lines, all `[ ]`, one *shall* each, every one cited by a design document; no id twice, none lost, no marker changed; 202 old lines bounded (below); 295 references to sections exist; no card network is named in a specs file |

**How often each event occurred** in the equality run, and in how many streams:

| Event | Times | Streams |
|---|---|---|
| TICKs missing across a close between credit and return | 95 | 79 |
| a fee charged by a return | 186 | 141 |
| a minimum missed by a return | 310 | 253 |
| a return refused because it is late | 364 | 236 |
| another returned payment stood at the same time | 4,261 | 1,411 |
| held money of a returned payment | 1,399 | 908 |
| interest added | 2,736 | 1,666 |
| payments credited | 7,158 | 2,280 |
| returned | 5,320 | 2,147 |
| returned after 0 closes | 506 | 293 |
| returned after 1 closes | 655 | 361 |
| returned after 2 closes | 3,748 | 1,625 |
| returned after 3 closes | 411 | 317 |
| returned on a closing day | 1,335 | 998 |
| returned on a due day | 285 | 199 |
| returned on the 60th day | 3,822 | 1,520 |
| returned the day after a closing day | 989 | 718 |
| returned while another payment of its cycle stands | 752 | 495 |

**The comparison of years**, each side with its own late fees, 6,000 years, 29,034 returned payments. *Dearer*: the account whose payments came back owes more at the end than the same account without them.

| The good payments are | Years | Dearer, interest in the minimum (kept) | Left out | Left out with the return's fee |
|---|---|---|---|---|
| drawn amounts | 2,000 | 33 | 13 | 0 |
| the minimum the account reads itself | 2,000 | 10 | 2 | 0 |
| the minimum the account without bad payments reads | 2,000 | 596 | 165 | 0 |
| greatest difference, cents | | 40,184 | 31,701 | none |

Leaving both out is a third reading that nobody had asked for. It has no dearer year, and it opens a cheaper way to carry debt: 30,000 at 24% with a bad cheque in every second month costs 15,000 in late fees and ends at 54,959, against 22,977 and 63,771.

**What the runs found.** The first shape of the streams never showed that the fee of the month before must be capped by both minimums; a shape was written for it. **The judge found an error of the rule itself:** the added interest was written on the lowest number taken back, also when that payment had come and gone in one step and another had cost the interest (VY6 of mixed stream 5114). It now stands on the lowest number credited before the running cycle (`PAY-071`, P55); balances were never touched by it. Four misreadings broke no example until P51 to P54 were written. The generator's first set never refused a purchase that held money would have paid (W24); its limits were lowered. Two errors of mine in examples (P53, P35) were found by the models.

## Claims to check

1. **Equality** (design §8.2, `PAY-073`): after a return, balance, sum and grace equal those of the stream in which the payment was credited with 0, late fees held as charged. No tolerance.
2. **24 HISTORY slots are enough** (§8.3, `PAY-074`): 30 + 1 + 59 = 90 days of 92, and at most four statements of four. The longest case is P5, and `pay_prose.py` finds the same 90 and 4 over all cycle days and start days it tries.
3. **The bound** (§9.3, `PAY-078`): never more than `L × (1 + n)` owed for `n` returned payments. The proof goes over `B = D + W`. The reviewer's stream that took 3,650,000 on a limit of 50,000 ends at 100,000 (P32).
4. **Nothing vanishes** (§5.3, VY1): accepted payments = credited or waiting in their place + refused + exact copies, in number and amount, per account, at every barrier. Two payments with one number, one amount and one nanosecond are taken for one record delivered twice; no check can tell them apart.
5. **Versions 8 and 15 agree byte for byte** in the case of §1 (`PAY-006`): payments in order, none beyond what is owed, addresses translated.
6. **The three streams the area exists for** cost the 8,064 cents of interest that carrying 30,000 for the year costs (P46 to P49, without fees). With fees they are charged 2,708, 22,977 and 2,519 where never paying is charged 46,955.
7. **A minimum is tested again only in the cycle of the credit and the one after it.** That is my reading of comment 52(b)(2)(ii)-1.vii, and it is what makes the third stream cheap in fees.

## Changed against the source, and why

- The 60 days are a constant. The 24 slots are proved for 60. `PLACES` is a run parameter, at least `2 × C + 51`, and a line `payment_places` of the manifest.
- The whole time stamp of a payment is kept, not its second: two payments of one amount within a second would have been one.
- No marks for "after the test" and "grace lost". The day of the credit says the first by itself, also with TICKs missing.
- A step takes back, credits, and takes back again. With the credit first, a replacement cheque is held as if nothing were owed (P8).
- A replacement cheque that contains the interest the return brings is held by that part (611 cents in P47), since that interest is added after the money of the step has moved.
- V4 and V14 of the tree are bounded too. The draft did not list them.

## What reading the sources changed

Read by me as text in the issue of 2026-12-22: 1026.5, .10, .11, .52, .54 with their comments in Supplement I, 12 CFR 229.31 and 1005.6.

- **Comment 14(c)-5.ii.B** names a cheque returned unpaid as a case in which a finance charge of an earlier cycle is shown as an adjustment. The draft did not have it. The added interest has a line of its own on the statement (design §10).
- **1026.5(b)(2)(ii)(B)(1)(ii)** has no exception for returned payments, and 1026.54(b)(2) lifts only 1026.54. In the strictest reading even the bad cheque kept its own statement free. The design says so (§8.4).
- **Comment 52(b)(2)(i)-2** dates the cap of a returned payment by the day of the *return*. The rule takes the lesser of that and the minimum that was missed.
- **1005.6(b)(3)** counts 60 days from the bank's statement, not from the transfer. The 60 days are a house rule and graded so.
- The transaction rules of the card network say nothing on a cardholder who pays the card bill. Searched, 6.1 and 6.11.7 read.

## Forks taken, for Julian

All 26 questions of the draft are taken as it recommends, except as said at the top. For a specialist, with cases in cents:

1. **A statement paid in time still bears interest when the payment for the one before it comes back.** 30,000 on the January statement paid on 20 January by a cheque that bounces on 3 February; 50,000 on the February statement paid in full and in time. By the rule the next cycle costs 1,189, exactly as for a cardholder who never paid January. The kinder reading spares the 50,000: 598. This is version 8's own fork and not a second one: if that is turned, this turns with it and no line here changes. *Recommended:* leave both or turn both. *Rests on* 1026.54(b)(2) against 1026.5(b)(2)(ii)(B). *Cost to reverse:* one mark, in version 8.
2. **The interest and the fee that a return adds are in the next minimum.** A cardholder who goes on paying the old minimum can miss the new one, and is charged a late fee more (up to 40,184 over a year in the drawn cases). *Recommended:* keep. *Cost to reverse:* one term of a formula, and `returned_interest` has the amount already.
3. **Late fees are held as charged, and there is no returned-payment fee.** Who owes 30,000 and sends a bad cheque for all of it each month pays 2,708 in fees in a year; who sends nothing pays 46,955. *Recommended:* keep for this version; the regulation allows a returned-payment fee in place of the late fee, and it would take most of the gap back. *Cost to reverse:* a parameter and a few lines.
4. **60 days from the credit.** No source gives a number. *Cost to reverse:* a smaller number is one constant; a larger one needs more HISTORY slots.
5. **Money beyond what was owed waits 60 days**, also for honest cardholders who pay ahead: with a limit of 50,000 and nothing owed, a payment of 20,000 leaves 50,000 to spend, not 70,000. It departs from 1026.11(a)(2). *Recommended:* keep; it is what bounds the loss. *Cost to reverse:* one term of the room.
6. **A second payment under a used number is not credited.** It departs from 1026.10. *Recommended:* keep; no generated stream has one, and the count shows it. *Cost to reverse:* a rule for giving it a number of its own.

## Numbers taken

Record kind 20; slot kinds PAYMENT and HISTORY; LEDGER `32..40`; VY1 to VY10; HR-Y1 to HR-Y10; facet `PAY`, 001 to 107; engine lines OPS-097 on, TICK-053 on, SETTLE-098 on, RUN-240 on; WORLD-604 to 671; PROOF-1427 to 1479; property W24; draw concern 19; mutation kinds 73 to 82; engine §13, world §17, proof §19. **The line numbers, W24, the mutation kinds and the section numbers collide with `cc/rate-text`**, which stands on the same base. The later merge renumbers; here that is `parts/expand.py`.

## Shared-file changes to revisit

One script writes all of them from the base: `shared_edits.py` with `parts/leaves.py` in this folder. After a merge, the lists of versions are what conflicts.

- `rules/rules-design.md`: header, §1, §2.1, §2.4, §3.2, §3.4, §4.1, §4.4, §5.6, §6.1, §6.3, §6.5, §6.6, §7, §9, §10, §11, §14, §17. `rules/rules-specs.md`: 44 lines. `rules/approval-parts-specs.md`: 1 line.
- `card-year-design.md`: 4 lines in §4, §5 and §6.
- `engine/engine-design.md`: §13 is new, older lines in §3.2, §4.3, §5.1, §5.4, §7 and §12.5. `engine/engine-specs.md`: 27 lines.
- `world/world-design.md`: §17 is new, 29 older lines in §1, §2, §4.6, §5, §6.1, §7.1, §8.1, §9, §11, §15.3 and §16.7. `world/world-specs.md`: 106 lines, nearly all lists of versions.
- `proof/proof-design.md`: §19 is new, two lines of §2. `proof/proof-specs.md`: 24 lines.
- "lower than 15" and "up to version 14" bound the window of payment numbers and the due test. They cover versions 9 to 14 as they land.
- Lists such as "5, 7, 8 or 15" need 6 and 9 to 14 at the merge, and "Eight rules versions" in the world leaf its count.
- Six needs on version 8 are appended to `out/v8/FOR-FIX-ROUND.md`.
- When refunds, disputes, a payout, an offer or a changed limit land: design §14 says what each has to take up.

## For the builders

Rust tests that read a file changed here, found by a search; I ran none:

- `tests/proof-core/versions.rs:606` reads `world/world-specs.md` and asks that every line with "scale `release`" has an ignored test. No new line has these words.
- `tests/proof-errors.rs:164` reads the table after "The suite must be able to fail." in `proof/proof-design.md`. That passage was not touched.

What will need work: `RULES_VERSIONS` and every list of known versions; the record kinds (20 is unknown today); `slot_count` in the wire module, the manifest writer and `check`; the operator that writes a PAYMENT slot; a table that is larger by `PLACES + 25` slots for each account. `vectors.json` has streams for the oracle.

## Not verified

- No Rust was written or run. The models were not compared with the Rust oracle.
- Models, judge and examples come from one author. They are written two ways, and the judge recounts from the records alone, but a misreading that I share with myself is in all of them.
- The rules of the US clearing house for bank debits were not opened. No value rests on them.
- 1026.7(b), .12 and .13 were not read closely. Disputes are a need here, no rule.
- The commands, the manifest reader and `set_rules_version` have no model. Run times and the size of a full-size table on disk were not measured.
- The largest amounts were tried on few streams; the 128-bit product in the interest of a closed cycle is argued, not forced.
- Refunds, payouts, offers, disputes and changing accounts are in no stream.
- `WORLD-304` and `WORLD-562` disagree about version 8 on the base. Left as they are.

## The bounded lines, before and after

- RULES-WIRE-124 [x]: "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 15,"; "5, 7 and 8, then the" -> "7, 8 and 15, then the"
- RULES-WIRE-013 [ ]: "3, 4, 5, 7 or 8)," -> "3, 4, 5, 7, 8 or 15),"; "5, 7 or 8), in a" -> "7, 8 or 15), in a"
- RULES-WIRE-126 [x]: "is 2 or higher, the card" -> "is 2 or higher and lower than 15, the card"
- RULES-WIRE-030 [x]: "The card year's" -> "Where the run parameter `R` is lower than 15, the card year's"
- RULES-WIRE-127 [x]: "is 2 or higher, the card" -> "is 2 or higher and lower than 15, the card"
- RULES-WIRE-072 [x]: "× C ..= slot_count − 1`), then the" -> "× C ..= A × (2 + C + N)`), then the"
- RULES-WIRE-078 [x]: "× C ..= slot_count − 1`), then the" -> "× C ..= A × (2 + C + N)`), then the"
- RULES-WIRE-130 [x]: "is 2 or higher, if a" -> "is 2 or higher and lower than 15, if a"
- RULES-WIRE-131 [x]: "is 2 or higher, if a" -> "is 2 or higher and lower than 15, if a"
- RULES-WIRE-132 [x]: "is 2 or higher, if a" -> "is 2 or higher and lower than 15, if a"
- RULES-WIRE-134 [x]: "is 2 or higher, when a" -> "is 2 or higher and lower than 15, when a"
- RULES-WIRE-148 [x]: "is 3 or higher, the card" -> "is 3 or higher and lower than 15, the card"
- RULES-WIRE-149 [x]: "is 3 or higher, the card" -> "is 3 or higher and lower than 15, the card"
- RULES-AUTH-049 [x]: "parameter `R` >= 2, every host" -> "parameter `R` >= 2 and < 15, every host"
- RULES-AUTH-050 [x]: "parameter `R` >= 2, every host" -> "parameter `R` >= 2 and < 15, every host"
- RULES-AUTH-053 [x]: "is 2 or higher, when two" -> "is 2 or higher and lower than 15, when two"
- RULES-AUTH-055 [x]: "is 3 or higher, when an" -> "is 3 or higher and lower than 15, when an"
- RULES-AUTH-056 [x]: "is 3 or higher, when an" -> "is 3 or higher and lower than 15, when an"
- RULES-AUTH-057 [x]: "is 3 or higher, when an" -> "is 3 or higher and lower than 15, when an"
- RULES-AUTH-073 [x]: "is 3 or higher, when an" -> "is 3 or higher and lower than 15, when an"
- RULES-AUTH-074 [x]: "is 3 or higher, when an" -> "is 3 or higher and lower than 15, when an"
- RULES-SETTLE-060 [x]: "is 2 or higher, when an" -> "is 2 or higher and lower than 15, when an"
- RULES-SETTLE-061 [x]: "is 2 or higher, when an" -> "is 2 or higher and lower than 15, when an"
- RULES-SETTLE-062 [x]: "is 2 or higher, when an" -> "is 2 or higher and lower than 15, when an"
- RULES-SETTLE-063 [x]: "is 2 or higher, when an" -> "is 2 or higher and lower than 15, when an"
- RULES-SETTLE-064 [x]: "is 2 or higher, when an" -> "is 2 or higher and lower than 15, when an"
- RULES-SETTLE-092 [x]: "is 3 or higher, when an" -> "is 3 or higher and lower than 15, when an"
- RULES-SETTLE-093 [x]: "is 3 or higher, when an" -> "is 3 or higher and lower than 15, when an"
- RULES-SETTLE-069 [x]: "is 3 or higher, when the" -> "is 3 or higher and lower than 15, when the"
- RULES-SETTLE-070 [x]: "is 3 or higher, when the" -> "is 3 or higher and lower than 15, when the"
- RULES-SETTLE-071 [x]: "is 3 or higher, when the" -> "is 3 or higher and lower than 15, when the"
- RULES-SETTLE-072 [x]: "is 3 or higher, when the" -> "is 3 or higher and lower than 15, when the"
- RULES-SETTLE-073 [x]: "is 3 or higher, when the" -> "is 3 or higher and lower than 15, when the"
- RULES-SETTLE-050 [x]: "When an effective" -> "Where the run parameter `R` is lower than 15, when an effective"
- RULES-SETTLE-066 [x]: "is 2 or higher, when an" -> "is 2 or higher and lower than 15, when an"
- RULES-STMT-045 [x]: "is 2 or higher, when the" -> "is 2 or higher and lower than 15, when the"
- RULES-STMT-046 [x]: "is 2 or higher, when the" -> "is 2 or higher and lower than 15, when the"
- RULES-INV-004 [ ]: "When a CHECKPOINT" -> "Where the run parameter `R` is lower than 15, when a CHECKPOINT"
- RULES-INV-014 [x]: "When a CHECKPOINT" -> "Where the run parameter `R` is lower than 15, when a CHECKPOINT"
- RULES-INV-032 [ ]: "is 2 or higher, when a" -> "is 2 or higher and lower than 15, when a"
- RULES-INV-033 [ ]: "is 2 or higher, when a" -> "is 2 or higher and lower than 15, when a"
- RULES-INV-036 [ ]: "is 3 or higher, when a" -> "is 3 or higher and lower than 15, when a"
- RULES-INV-037 [ ]: "is 3 or higher, when a" -> "is 3 or higher and lower than 15, when a"
- RULES-INV-021 [ ]: "is 3 or higher, V24 and" -> "is 3 or higher and lower than 15, V24 and"; "(`INV-036`, `INV-037`); V22 (`INV-033`) needs also" -> "(`INV-036`, `INV-037`); V22 (`INV-033`), which is not evaluated where `R` is 15 or higher, needs also"
- RULES-LIFE-048 [ ]: "× C ..= slot_count − 1`) or differs" -> "× C ..= A × (2 + C + N)`) or differs"
- ENGINE-OPS-049 [x]: "is 2 or higher, if the" -> "is 2 or higher and lower than 15, if the"
- ENGINE-OPS-046 [x]: "is 2 or higher, if `account_slot" -> "is 2 or higher and lower than 15, if `account_slot"
- ENGINE-OPS-039 [x]: "is 2 or higher, when `card.network`" -> "is 2 or higher and lower than 15, when `card.network`"
- ENGINE-OPS-041 [x]: "is 2 or higher, the slot" -> "is 2 or higher and lower than 15, the slot"
- ENGINE-OPS-045 [x]: "is 2 or higher, when `card.network`" -> "is 2 or higher and lower than 15, when `card.network`"
- ENGINE-OPS-047 [x]: "is 2 or higher, when `card.network`" -> "is 2 or higher and lower than 15, when `card.network`"
- ENGINE-OPS-051 [x]: "is 3 or higher, the slot" -> "is 3 or higher and lower than 15, the slot"
- ENGINE-OPS-052 [x]: "is 3 or higher, when `card.network`" -> "is 3 or higher and lower than 15, when `card.network`"
- ENGINE-OPS-053 [x]: "is 3 or higher, when `card.network`" -> "is 3 or higher and lower than 15, when `card.network`"
- ENGINE-OPS-054 [x]: "is 3 or higher, the slot" -> "is 3 or higher and lower than 15, the slot"
- ENGINE-OPS-048 [x]: "is 2 or higher, when a" -> "is 2 or higher and lower than 15, when a"
- ENGINE-TICK-020 [x]: "is 2 or higher, at an" -> "is 2 or higher and lower than 15, at an"
- ENGINE-TICK-021 [x]: "is 2 or higher, when `LEDGER.payments_window`" -> "is 2 or higher and lower than 15, when `LEDGER.payments_window`"
- ENGINE-TICK-026 [x]: "is 3 or higher, when a" -> "is 3 or higher and lower than 15, when a"
- ENGINE-TICK-029 [x]: "is 3 or higher, when `LEDGER.payments_window`" -> "is 3 or higher and lower than 15, when `LEDGER.payments_window`"
- ENGINE-TICK-030 [x]: "is 3 or higher, when a" -> "is 3 or higher and lower than 15, when a"
- ENGINE-RUN-144 [x]: "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 15,"; "5, 7 or 8, `Options::apply_version` is" -> "7, 8 or 15, `Options::apply_version` is"
- ENGINE-RUN-145 [x]: "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 15,"; "5, 7 and 8, then it" -> "7, 8 and 15, then it"
- ENGINE-RUN-146 [x]: "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 15,"; "5, 7 and 8, then it" -> "7, 8 and 15, then it"
- ENGINE-RUN-148 [x]: "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 15,"; "5, 7 and 8, then it" -> "7, 8 and 15, then it"
- ENGINE-RUN-036 [x]: "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 15,"; "5, 7 and 8, then `start`" -> "7, 8 and 15, then `start`"
- ENGINE-RUN-228 [ ]: "parameters with `R` 7 or 8" -> "parameters with `R` 7, 8 or 15"; "`R` 7 or 8 and an" -> "7, 8 or 15 and an"
- ENGINE-RUN-229 [ ]: "parameters with `R` 7 or 8" -> "parameters with `R` 7, 8 or 15"; "`R` 7 or 8 and `N`" -> "7, 8 or 15 and `N`"
- ENGINE-RUN-234 [ ]: "at rules versions 7 and 8" -> "at rules versions 7, 8 and 15"; "versions 7 and 8 and `None`" -> "7, 8 and 15 and `None`"
- ENGINE-OPS-091 [ ]: "is 8 or higher, the operators" -> "is 8 or higher and lower than 15, the operators"
- ENGINE-TICK-044 [ ]: "is 8 or higher, when the" -> "is 8 or higher and lower than 15, when the"
- ENGINE-TICK-045 [ ]: "is 8 or higher, `Settlement` shall" -> "is 8 or higher and lower than 15, `Settlement` shall"
- WORLD-005 [x]: "§2.5, §2.6, §2.7, §15.1 or §16.1" -> "§2.5, §2.6, §2.7, §15.1, §16.1 or §17.1"; "§2.7, §15.1 or §16.1 the broken" -> "§15.1, §16.1 or §17.1 the broken"
- WORLD-007 [x]: "If the parameters" -> "Where the rules version is lower than 15, if the parameters"
- WORLD-243 [x]: "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 15,"; "5, 7 and 8, then it" -> "7, 8 and 15, then it"
- WORLD-244 [x]: "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 15,"; "5, 7 and 8, an unknown" -> "7, 8 and 15, an unknown"
- WORLD-303 [x]: "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 15,"; "5, 7 or 8, and none" -> "7, 8 or 15, and none"; "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 15,"; "5, 7 or 8, and neither" -> "7, 8 or 15, and neither"; "is 4, 5, 7 or 8," -> "is 4, 5, 7, 8 or 15,"; "5, 7 or 8, and none" -> "7, 8 or 15, and none"
- WORLD-305 [x]: "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 15,"; "5, 7 and 8, then `world::generate`" -> "7, 8 and 15, then `world::generate`"
- WORLD-344 [x]: "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 15,"; "5, 7 and 8, an unknown" -> "7, 8 and 15, an unknown"
- WORLD-345 [x]: "3, 4, 5, 7 or 8" -> "3, 4, 5, 7, 8 or 15"; "5, 7 or 8 parameters lies" -> "7, 8 or 15 parameters lies"
- WORLD-346 [x]: "3, 4, 5, 7 or 8" -> "3, 4, 5, 7, 8 or 15"; "5, 7 or 8 parameters whose" -> "7, 8 or 15 parameters whose"
- WORLD-374 [x]: "than 4, 5, 7 and 8," -> "than 4, 5, 7, 8 and 15,"; "5, 7 and 8, an unknown" -> "7, 8 and 15, an unknown"
- WORLD-375 [x]: "version 4, 5, 7 or 8" -> "version 4, 5, 7, 8 or 15"; "5, 7 or 8 parameters lies" -> "7, 8 or 15 parameters lies"
- WORLD-376 [x]: "version 4, 5, 7 or 8" -> "version 4, 5, 7, 8 or 15"; "5, 7 or 8 parameters is" -> "7, 8 or 15 parameters is"
- WORLD-377 [x]: "version 4, 5, 7 or 8" -> "version 4, 5, 7, 8 or 15"; "5, 7 or 8 parameters whose" -> "7, 8 or 15 parameters whose"
- WORLD-409 [ ]: "version than 5, 7 and 8," -> "version than 5, 7, 8 and 15,"; "5, 7 and 8, an unknown" -> "7, 8 and 15, an unknown"
- WORLD-410 [ ]: "rules version 5, 7 or 8" -> "rules version 5, 7, 8 or 15"; "5, 7 or 8 have a" -> "7, 8 or 15 have a"
- WORLD-411 [ ]: "rules version 5, 7 or 8" -> "rules version 5, 7, 8 or 15"; "5, 7 or 8 have a" -> "7, 8 or 15 have a"
- WORLD-412 [ ]: "rules version 5, 7 or 8" -> "rules version 5, 7, 8 or 15"; "5, 7 or 8 whose `request_limit_permille`" -> "7, 8 or 15 whose `request_limit_permille`"
- WORLD-270 [x]: "with `domain_id = ledger(a)`, `account_slot =" -> "with `domain_id = ledger(a)` where the rules version is lower than 15, `account_slot ="
- WORLD-085 [x]: "3, 4, 5, 7 or 8)," -> "3, 4, 5, 7, 8 or 15),"; "5, 7 or 8), or another" -> "7, 8 or 15), or another"
- WORLD-088 [x]: "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 15,"; "5, 7 or 8, and the" -> "7, 8 or 15, and the"
- WORLD-091 [x]: "2 to 5, 7 and 8" -> "2 to 5, 7, 8 and 15"; "5, 7 and 8 with the" -> "7, 8 and 15 with the"
- WORLD-100 [x]: "The card year's" -> "Where the rules version is lower than 15, the card year's"
- WORLD-216 [x]: "§2.5, §2.6, §2.7, §15.1 or §16.1," -> "§2.5, §2.6, §2.7, §15.1, §16.1 or §17.1,"; "§2.7, §15.1 or §16.1, or parameters" -> "§15.1, §16.1 or §17.1, or parameters"
- WORLD-273 [x]: "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 15,"; "5, 7 or 8, the card" -> "7, 8 or 15, the card"
- WORLD-276 [x]: "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 15,"; "5, 7 or 8, the card" -> "7, 8 or 15, the card"
- WORLD-278 [x]: "3, 4, 5, 7 and 8" -> "3, 4, 5, 7, 8 and 15"; "5, 7 and 8 has a" -> "7, 8 and 15 has a"
- WORLD-279 [x]: "3, 4, 5, 7 or 8" -> "3, 4, 5, 7, 8 or 15"; "5, 7 or 8 lacks a" -> "7, 8 or 15 lacks a"
- WORLD-358 [x]: "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 15,"; "5, 7 or 8, the card" -> "7, 8 or 15, the card"
- WORLD-359 [x]: "3, 4, 5, 7 and 8" -> "3, 4, 5, 7, 8 and 15"; "5, 7 and 8 has a" -> "7, 8 and 15 has a"
- WORLD-360 [x]: "3, 4, 5, 7 or 8" -> "3, 4, 5, 7, 8 or 15"; "5, 7 or 8 lacks the" -> "7, 8 or 15 lacks the"
- WORLD-361 [x]: "3, 4, 5, 7 or 8" -> "3, 4, 5, 7, 8 or 15"; "5, 7 or 8 manifest has" -> "7, 8 or 15 manifest has"
- WORLD-381 [x]: "is 4, 5, 7 or 8," -> "is 4, 5, 7, 8 or 15,"; "5, 7 or 8, the card" -> "7, 8 or 15, the card"
- WORLD-382 [x]: "is 4, 5, 7 or 8," -> "is 4, 5, 7, 8 or 15,"; "5, 7 or 8, the card" -> "7, 8 or 15, the card"
- WORLD-383 [x]: "of 4, 5, 7 and 8" -> "of 4, 5, 7, 8 and 15"; "5, 7 and 8 has one" -> "7, 8 and 15 has one"
- WORLD-384 [x]: "is 4, 5, 7 or 8" -> "is 4, 5, 7, 8 or 15"; "5, 7 or 8 lacks one" -> "7, 8 or 15 lacks one"
- WORLD-385 [x]: "version 4, 5, 7 or 8" -> "version 4, 5, 7, 8 or 15"; "5, 7 or 8 manifest has" -> "7, 8 or 15 manifest has"
- WORLD-423 [ ]: "version is 5, 7 or 8," -> "version is 5, 7, 8 or 15,"; "5, 7 or 8, the card" -> "7, 8 or 15, the card"
- WORLD-424 [ ]: "version is 5, 7 or 8," -> "version is 5, 7, 8 or 15,"; "5, 7 or 8, the card" -> "7, 8 or 15, the card"
- WORLD-425 [ ]: "none of 5, 7 and 8" -> "none of 5, 7, 8 and 15"; "5, 7 and 8 has a" -> "7, 8 and 15 has a"
- WORLD-426 [ ]: "`rules_version` is 5, 7 or 8" -> "`rules_version` is 5, 7, 8 or 15"; "5, 7 or 8 lacks a" -> "7, 8 or 15 lacks a"
- WORLD-427 [ ]: "rules version 5, 7 or 8" -> "rules version 5, 7, 8 or 15"; "5, 7 or 8 has a" -> "7, 8 or 15 has a"
- WORLD-429 [ ]: "version is 5, 7 or 8," -> "version is 5, 7, 8 or 15,"; "5, 7 or 8, and none" -> "7, 8 or 15, and none"
- WORLD-280 [x]: "3, 4, 5, 7 and 8" -> "3, 4, 5, 7, 8 and 15"; "5, 7 and 8 and nothing" -> "7, 8 and 15 and nothing"
- WORLD-313 [x]: "3, 4, 5, 7 and 8." -> "3, 4, 5, 7, 8 and 15."; "5, 7 and 8." -> "7, 8 and 15."
- WORLD-325 [x]: "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 15,"; "5, 7 or 8, then the" -> "7, 8 or 15, then the"
- WORLD-109 [x]: "version is 5, 7 or 8," -> "version is 5, 7, 8 or 15,"; "5, 7 or 8, and, in" -> "7, 8 or 15, and, in"; "where it is 7 or 8," -> "where it is 7, 8 or 15,"; "is 7 or 8, and W23 where" -> "7, 8 or 15, W23 where"; "where it is 8, that the" -> "where it is 8 or 15, and W24 where it is 15, that the"
- WORLD-113 [x]: "none of 5, 7 and 8," -> "none of 5, 7, 8 and 15,"; "5, 7 and 8, if a" -> "7, 8 and 15, if a"
- WORLD-121 [x]: "none of 5, 7 and 8," -> "none of 5, 7, 8 and 15,"; "5, 7 and 8, if a" -> "7, 8 and 15, if a"
- WORLD-127 [x]: "rules version is neither 7 nor 8, if the" -> "rules version is none of 7, 8 and 15, if the"
- WORLD-128 [x]: "none of 5, 7 and 8," -> "none of 5, 7, 8 and 15,"; "5, 7 and 8, if, in" -> "7, 8 and 15, if, in"
- WORLD-223 [x]: "none of 5, 7 and 8," -> "none of 5, 7, 8 and 15,"; "5, 7 and 8, `world::check` shall" -> "7, 8 and 15, `world::check` shall"
- WORLD-225 [x]: "none of 5, 7 and 8," -> "none of 5, 7, 8 and 15,"; "5, 7 and 8, when the" -> "7, 8 and 15, when the"
- WORLD-282 [x]: "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 15,"; "5, 7 or 8, the manifest's" -> "7, 8 or 15, the manifest's"
- WORLD-283 [x]: "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 15,"; "5, 7 or 8, the `PAYMENT`" -> "7, 8 or 15, the `PAYMENT`"
- WORLD-284 [x]: "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 15,"; "5, 7 or 8, a `PAYMENT`" -> "7, 8 or 15, a `PAYMENT`"
- WORLD-285 [x]: "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 15,"; "5, 7 or 8, a `PAYMENT`" -> "7, 8 or 15, a `PAYMENT`"
- WORLD-286 [x]: "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 15,"; "5, 7 and 8, `world::check` shall" -> "7, 8 and 15, `world::check` shall"
- WORLD-388 [x]: "version 4, 5, 7 or 8," -> "version 4, 5, 7, 8 or 15,"; "5, 7 or 8, a `CLEARING`" -> "7, 8 or 15, a `CLEARING`"
- WORLD-389 [x]: "of 4, 5, 7 and 8," -> "of 4, 5, 7, 8 and 15,"; "5, 7 and 8, where a" -> "7, 8 and 15, where a"
- WORLD-437 [ ]: "version is 5, 7 or 8," -> "version is 5, 7, 8 or 15,"; "5, 7 or 8, if the" -> "7, 8 or 15, if the"
- WORLD-438 [ ]: "version is 5, 7 or 8," -> "version is 5, 7, 8 or 15,"; "5, 7 or 8, if a" -> "7, 8 or 15, if a"
- WORLD-439 [ ]: "none of 5, 7 and 8," -> "none of 5, 7, 8 and 15,"; "5, 7 and 8, `world::check` shall" -> "7, 8 and 15, `world::check` shall"
- WORLD-312 [x]: "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 15,"; "5, 7 and 8, `world::check` shall" -> "7, 8 and 15, `world::check` shall"
- WORLD-132 [x]: "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 15,"; "5, 7 and 8, or the" -> "7, 8 and 15, or the"
- WORLD-150 [x]: "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 15,"; "5, 7 or 8, `payments` and" -> "7, 8 or 15, `payments` and"
- WORLD-289 [x]: "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 15,"; "5, 7 or 8, `world::mutate` shall" -> "7, 8 or 15, `world::mutate` shall"
- WORLD-445 [ ]: "rules version 5, 7 or 8," -> "rules version 5, 7, 8 or 15,"; "5, 7 or 8, `world::mutate` shall" -> "7, 8 or 15, `world::mutate` shall"
- WORLD-364 [x]: "3, 4, 5, 7 or 8" -> "3, 4, 5, 7, 8 or 15"; "5, 7 or 8 base unchanged" -> "7, 8 or 15 base unchanged"
- WORLD-394 [x]: "version 4, 5, 7 or 8" -> "version 4, 5, 7, 8 or 15"; "5, 7 or 8 base unchanged" -> "7, 8 or 15 base unchanged"
- WORLD-447 [ ]: "rules version 5, 7 or 8" -> "rules version 5, 7, 8 or 15"; "5, 7 or 8 base unchanged" -> "7, 8 or 15 base unchanged"
- WORLD-165 [x]: "(LEDGER for a `PAYMENT`) and `v" -> "(LEDGER for a `PAYMENT` of a rules version below 15) and `v"
- WORLD-295 [x]: "its `domain_id` to `ledger(b)`, with `v" -> "its `domain_id` to `ledger(b)` where the rules version is lower than 15, with `v"
- WORLD-301 [x]: "in ascending order, and in" -> "in ascending order, at rules version 15 in `domain_id`, and in"
- WORLD-191 [x]: "none of 5, 7 and 8" -> "none of 5, 7, 8 and 15"; "5, 7 and 8 and the" -> "7, 8 and 15 and the"
- WORLD-194 [x]: "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 15,"; "5, 7 or 8, `payments` and" -> "7, 8 or 15, `payments` and"
- WORLD-469 [ ]: "rules version than 7 and 8," -> "rules version than 7, 8 and 15,"; "than 7 and 8, an unknown" -> "7, 8 and 15, an unknown"
- WORLD-470 [ ]: "of rules version 7 or 8" -> "of rules version 7, 8 or 15"; "version 7 or 8 have a" -> "7, 8 or 15 have a"
- WORLD-471 [ ]: "of rules version 7 or 8" -> "of rules version 7, 8 or 15"; "version 7 or 8 have an" -> "7, 8 or 15 have an"
- WORLD-472 [ ]: "of rules version 7 or 8" -> "of rules version 7, 8 or 15"; "version 7 or 8 whose `split_permille`," -> "7, 8 or 15 whose `split_permille`,"
- WORLD-503 [ ]: "rules version is 7 or 8," -> "rules version is 7, 8 or 15,"; "is 7 or 8, the card" -> "7, 8 or 15, the card"
- WORLD-504 [ ]: "rules version is 7 or 8," -> "rules version is 7, 8 or 15,"; "is 7 or 8, the card" -> "7, 8 or 15, the card"
- WORLD-506 [ ]: "whose `rules_version` is neither 7 nor 8 has" -> "whose `rules_version` is none of 7, 8 and"; "7 nor 8 has a" -> "of 7, 8 and 15 has a"
- WORLD-507 [ ]: "whose `rules_version` is 7 or 8" -> "whose `rules_version` is 7, 8 or 15"; "is 7 or 8 lacks a" -> "7, 8 or 15 lacks a"
- WORLD-508 [ ]: "of rules version 7 or 8" -> "of rules version 7, 8 or 15"; "version 7 or 8 has a" -> "7, 8 or 15 has a"
- WORLD-510 [ ]: "rules version is 7 or 8," -> "rules version is 7, 8 or 15,"; "is 7 or 8, and none" -> "7, 8 or 15, and none"
- WORLD-516 [ ]: "rules version is 7 or 8," -> "rules version is 7, 8 or 15,"; "is 7 or 8, `world::check` shall" -> "7, 8 or 15, `world::check` shall"
- WORLD-517 [ ]: "rules version is 7 or 8," -> "rules version is 7, 8 or 15,"; "is 7 or 8, `world::check` shall" -> "7, 8 or 15, `world::check` shall"
- WORLD-518 [ ]: "rules version is 7 or 8," -> "rules version is 7, 8 or 15,"; "is 7 or 8, `world::check` shall" -> "7, 8 or 15, `world::check` shall"
- WORLD-519 [ ]: "rules version is 7 or 8," -> "rules version is 7, 8 or 15,"; "is 7 or 8, if a" -> "7, 8 or 15, if a"
- WORLD-520 [ ]: "rules version is 7 or 8," -> "rules version is 7, 8 or 15,"; "is 7 or 8, if a" -> "7, 8 or 15, if a"
- WORLD-521 [ ]: "rules version is neither 7 nor 8, `world::check` shall" -> "rules version is none of 7, 8 and 15, `world::check` shall"
- WORLD-524 [ ]: "has rules version 7 or 8," -> "has rules version 7, 8 or 15,"; "version 7 or 8, `world::mutate` shall" -> "7, 8 or 15, `world::mutate` shall"
- WORLD-526 [ ]: "a rules version 7 or 8" -> "a rules version 7, 8 or 15"; "version 7 or 8 base unchanged" -> "7, 8 or 15 base unchanged"
- WORLD-527 [ ]: "has rules version 7 or 8," -> "has rules version 7, 8 or 15,"; "version 7 or 8, `world::mutate` shall" -> "7, 8 or 15, `world::mutate` shall"
- WORLD-558 [ ]: "rules version than 8, an unknown" -> "rules version than 8 and 15, an unknown"
- WORLD-559 [ ]: "rules version 8 have in" -> "rules version 8 or 15 have in"
- WORLD-560 [ ]: "rules version 8 have a" -> "rules version 8 or 15 have a"
- WORLD-561 [ ]: "rules version 8 with one" -> "rules version 8 or 15 with one"
- WORLD-584 [ ]: "rules version is 8, the card" -> "rules version is 8 or 15, the card"
- WORLD-585 [ ]: "whose `rules_version` is not 8 has" -> "whose `rules_version` is neither 8 nor"; "is not 8 has a" -> "is neither 8 nor 15 has a"
- WORLD-586 [ ]: "`rules_version` is 8 lacks a" -> "`rules_version` is 8 or 15 lacks a"
- WORLD-587 [ ]: "rules version 8 has an" -> "rules version 8 or 15 has an"
- WORLD-589 [ ]: "rules version is 8, and none" -> "rules version is 8 or 15, and none"
- WORLD-591 [ ]: "rules version is 8, if the" -> "rules version is 8 or 15, if the"
- WORLD-592 [ ]: "rules version is not 8, `world::check` shall" -> "rules version is neither 8 nor 15, `world::check` shall"
- WORLD-596 [ ]: "rules version 8 base unchanged" -> "rules version 8 or 15 base unchanged"
- PROOF-575 [ ]: "3, 4, 5, 7 or 8." -> "3, 4, 5, 7, 8 or 15."; "5, 7 or 8." -> "7, 8 or 15."
- PROOF-577 [ ]: "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 15,"; "5, 7 and 8, then `card-year`" -> "7, 8 and 15, then `card-year`"
- PROOF-646 [ ]: "3, 4, 5, 7 or 8" -> "3, 4, 5, 7, 8 or 15"; "5, 7 or 8 and is" -> "7, 8 or 15 and is"
- PROOF-666 [ ]: "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 15,"; "5, 7 and 8, also one" -> "7, 8 and 15, also one"
- PROOF-583 [ ]: "is 2 or higher, when `card-year" -> "is 2 or higher and lower than 15, when `card-year"
- PROOF-175 [x]: "the invariants V14, V15 and" -> "the invariants V14, where the rules version of the manifest is lower than 15, V15 and"
- PROOF-586 [ ]: "the invariants V19 and V20 of" -> "the invariants V19 and, where that version is lower than 15, V20 of"
- PROOF-587 [ ]: "is 2 or higher, when the" -> "is 2 or higher and lower than 15, when the"
- PROOF-588 [ ]: "is 2 or higher, when the" -> "is 2 or higher and lower than 15, when the"
- PROOF-589 [ ]: "is 2 or higher, when the" -> "is 2 or higher and lower than 15, when the"
- PROOF-591 [ ]: "is 2 or higher, when `card-year" -> "is 2 or higher and lower than 15, when `card-year"
- PROOF-176 [x]: "shall report V14, V15 and" -> "shall report V14, where the rules version of the manifest is lower than 15, V15 and"
- PROOF-182 [x]: "shall report V14, V15, V16" -> "shall report V14, where the rules version of the manifest is lower than 15, V15, V16"
- PROOF-597 [ ]: "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 15,"; "5, 7 and 8, then it" -> "7, 8 and 15, then it"
- PROOF-1056 [ ]: "is 3 or higher, when the" -> "is 3 or higher and lower than 15, when the"
- PROOF-1171 [ ]: "is 3 or higher, when the" -> "is 3 or higher and lower than 15, when the"
- PROOF-1174 [ ]: "is 3 or higher, when the" -> "is 3 or higher and lower than 15, when the"
- PROOF-1177 [ ]: "is 3 or higher, when `card-year" -> "is 3 or higher and lower than 15, when `card-year"
- PROOF-1319 [ ]: "rules version than 7 and 8," -> "rules version than 7, 8 and 15,"; "than 7 and 8, whatever stream" -> "7, 8 and 15, whatever stream"
- PROOF-1375 [ ]: "rules version than 8, whatever stream" -> "rules version than 8 and 15, whatever stream"
- PROOF-1377 [ ]: "in `proof-design.md` §18.1, with the" -> "in `proof-design.md` §18.1, at version 15 with the additions of §19.1 there, with the"
- PROOF-1395 [ ]: "it shall evaluate VI1, VI2, VI3" -> "it shall evaluate VI1 and VI2, where"; "evaluate VI1, VI2, VI3 and" -> "VI1 and VI2, where that version is lower than 15, VI3 and"
- PROOF-1396 [ ]: "is 8 or higher, when the" -> "is 8 or higher and lower than 15, when the"
- PROOF-1398 [ ]: "is 8 or higher, the invariant" -> "is 8 or higher and lower than 15, the invariant"
