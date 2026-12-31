# Payments completed: for the inspector

Rules version 15. The documents say 15 everywhere, as the plan for joining the texts asks; the templates in `parts/` say `PV`, and `parts/version.py` puts the number in. Sentences that list versions name 1 to 5, 7, 8 and 15, because 6 and 9 to 14 are not under this text: the merges add them. Branch `cc/pay-text`, base `cc/v8-text` at `0b46ff5a`, head `@HEAD@`, not pushed. Worktree `/home/julian/Projects/nanocrick-pay-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/payments/`. Source: the decision draft on `cc/sk-payments` at `c98822e1`, with the rulings of `out/payments/RULINGS-PAYMENTS.md`. Versions 6 and 9 to 14 are not under this text, and versions 7 and 8 were not inspected when it was written.

Read in this order: `rules/payments-design.md`; `rules/payments-examples.md` (P1, P3, P5, P8, P13, P16, P22, P31 to P33, P35, P36, P38, P46 to P49); `rules/payments-specs.md`; `decisions/payments.md`; then engine §13, world §17, proof §19; then the bounded lines at the end of this page. `NOTES.md` in this folder has the decisions on the way.

## Where my reading differs from the rulings page or the source

1. **A return names the time stamp of its payment as well as number and amount.** The draft matched on number and amount. A payment refused under a used number can have the same amount as the good one (two minimums of 2,500); its return would then take back the good one (P36).
2. **A number beyond the last place is counted on the account, not dead-lettered.** The draft said dead letter, the rulings page says counted and summed. One slot more for each account takes every number from `PLACES` on, 65,535 included (P38).
3. **"To try", tried and not taken.** Leaving the added interest out of the minimum does not end the dearer years. Figures below.

## What was run

Python 3 in the worktree, 30 December, between 17:20 and the time of the head commit. The kernel log shows no suspend in that time. Commands in `gym/card-year/third-model/payments/`.

| Command | Result |
|---|---|
| `pay_check.py examples` | @EXAMPLES@ |
| `pay_check.py raised` | @RAISED@ |
| `pay_check.py compare 120 5000`, `160 7000` | @COMPARE@ |
| equality alone, on aimed streams (a scratch script round `pay_equal.compare`) | @EQ@ |
| `pay_check.py same 60` | @SAME@ |
| `pay_check.py bound 60` | @BOUND@ |
| `pay_check.py misreadings 24` | @MIS@ |
| `pay_check.py planted` | 18 images each give exactly the invariants wanted, or none where none is expected |
| `pay_check.py write 80`, `vectors` | @VECTORS@ |
| `pay_years.py 3000 0`, `3000 3000` | 6,000 years, below. Run before the correction named under "What the runs found", which moves an amount from one slot to another and no balance |
| `pay_years.py ways` | the table of design §7.3 |
| `pay_world.py` | @WORLD@ |
| `pay_world.py attacks` | @ATTACKS@ |
| `pay_prose.py` | @PROSE@ |
| `lines_check.py`, `sections_check.py` in this folder | 250 new lines, all `[ ]`, one *shall* each, every one cited by a design document; no id twice, none lost, no marker changed; 202 old lines bounded (below); 295 references to sections exist; no card network is named in a specs file |

**How often each event occurred** in the equality run, and in how many streams:

@EVENTS@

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

@BOUNDS@
