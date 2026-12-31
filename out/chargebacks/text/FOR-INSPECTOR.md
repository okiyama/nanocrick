# Rules version 23, chargebacks (the network's side of a dispute): for the inspector

Branch `cc/cb-text`, base `cc/v11-text` at `78a76198`, head `02cb8ab3`, not pushed. Worktree `/home/julian/Projects/nanocrick-cb-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/chargebacks/`. Source text: `decisions/chargebacks.md` on `cc/sk-chargebacks` at `ef5c5167`. Rulings: `out/chargebacks/RULINGS-CHARGEBACKS.md`. Beside this page: `NOTES.md` (what was worked by hand before any model ran), `NEED-OF-DISPUTES.md` (for the author of version 11).

Read in this order: `rules/chargebacks-design.md` (§5, §8 and §9.2 carry the weight), `rules/chargebacks-examples.md`, `rules/chargebacks-specs.md`, `decisions/chargebacks.md`, the two pair files (`rules/chargebacks-refunds-examples.md`, `rules/chargebacks-acquirers-examples.md`); then engine §14, world §18, proof §20. Not under this branch: merchant refunds, acquirers, versions 6, 10 and 12 to 22.

**The base has a known blocking fault** (B1 of `out/v11/text-inspect/INSPECT.md`: money claimed again comes off twice). No rule here rests on `DISP-071`, `-074`, `-075` or `-084` as they stand; they are read only through one figure, `D(p, i, t)`. The models here load version 11's models from the base, so every value of a stream in which money is claimed again is to be computed anew when the fix is merged.

## What was run

Python 3, 30 December, `nice -n 15`, machine load about 50, so times mean nothing. Commands in `gym/card-year/third-model/chargebacks/`.

| Command | Result |
|---|---|
| `chargebacks_check.py examples` | both models equal the examples on 56 of 56, 2,343 values each |
| `chargebacks_check.py raised` | 1,924 numbers in the results raised by one, one at a time: 0 not noticed |
| `chargebacks_check.py compare`, seeds from 400 and from 500 | 316 streams, 84,372 records, 30,380 barriers (the seeds from 400 before the last change to the streams `edge`): 0 differences between the models, 0 violated invariants. A restart after every barrier and single restarts change nothing. Each stream of version 23, without its orders and answers, gives version 11's bytes as `CHARGEBACK-007` says |
| `chargebacks_check.py misreadings 5`, in two halves | 63 planted misreadings. 61 are shown by a stream and an example. The two about stand-in approvals are shown by RB22 alone, on none of 342 streams. 29 of the 61 pass every invariant on the streams tried and stand in design §12.1 |
| `chargebacks_check.py planted` | 20 of 20 planted images give what proof §20.4 says |
| `chargebacks_check.py write 24`, `vectors` | 90 vectors, 50 of them examples; both models give them, 0 differences |
| `chargebacks_money.py` | one purchase, 17,520 orders of events, 120,000 events, with refunds: nobody is paid twice and nothing is lost; 7 of 7 planted wrong rules noticed. This is a small model of design §8 on its own, not one of the two models |
| `chargebacks_prose.py` | equations, orderings, due days, refund and bank tables, images, settings and counts in the text: 0 wrong; 667 facts changed one at a time, 0 not noticed |
| `chargebacks_prose.py mutants` | every misreading has a row in proof §20.7, and each row's example breaks; the 29 rows of design §12.1 the same |
| `chargebacks_world.py` | version 23 without grounds and orders is byte for byte version 11's set `disputes` (15,454 records). The set `chargebacks`: 15,519 records, 541 orders, 211 answers, 436 claims, at most 35 orders of one account, no invariant or world property violated, no dead letter, every situation of the floor present ("late and not honoured" once only); sha256 `4f4782bc…b1e923` |
| `chargebacks_world.py attacks 2` | the kinds 83 to 94, on 2 records each: each breaks what world §18.5 names. Kind 85 was run again after a repair of the check |
| `lines_check.py`, `sections_check.py` (beside this page) | 3,383 lines, 195 new, ids unique, none lost, all new ones `[ ]`, each with one "shall", each cited by a design document; no marker changed; no card network named in a specs file; all section references exist |

**Faults the runs found, all repaired.** The random streams that count as well formed held two orders for more than the dispute had left (the desk asked again while an order still waited): the generator and `CHARGEBACK-090` now say that a purchase has one unjudged order at a time. The check of the world set counted a dead-lettered order as one that takes its place (kind 85). The harness for misreadings let a plant in one model leak into version 11's; a plant that changes nothing is now run first and has to show nowhere. Two misreadings broke no example ("contested and disputed money is withheld twice", "a chargeback for a dispute is withheld as well"); RB55 and RB56 were written for them.

**Hand values that were wrong at first.** RB54 (the amount left out), RB55 and RB56 (the mark of lost grace, the mark of an open dispute, the interest after the cut). Both models disagreed with me, the lines confirmed the models, and I corrected the examples. For these values the models are therefore not checked by an independent hand result.

**Rust: not run.** Two tests read a changed document, found by search: `tests/proof-errors.rs:164` (the table after "The suite must be able to fail" in `proof-design.md`) and `tests/proof-core/versions.rs:606` (lines of `world-specs.md` with "scale `release`"). No line of the first part changed, and no added line has that scale. No `.rs`, `.toml`, `README.md` or `BREAKS.md` differs from the base.

## Claims to check

1. **No cent comes back twice and none is lost** (§8). Everything reads one figure, what is left of a purchase. The table has 20 orders of events, each with balance, asked, bank and issuer.
2. **The dispute credits money that is in dispute, not the exchange** (`CHARGEBACK-069`, `-075`). So a denied dispute can end with a credit (RB38, RB53).
3. **What a due test leaves out** is `max(contested, held)`, at most the old part, less what the dispute already takes off (`CHARGEBACK-078`), and it is stored on the slot. RB55 is the smallest case where sum and maximum differ.
4. **Three places for it are enough** because `ANSWER_DAYS` is at most 50 (RB20).
5. **Late** needs both: past due, and no room (§5.2). Both as the step found the account.
6. **An answer and a silence meet on one day**: an answer taken in by the step that closes `answer_by` is in time (RB2, RB3).
7. **A restart changes nothing**: settlement keeps no list of its own (`ENGINE-SETTLE-101`).
8. **Version 11 is untouched**: a stream without orders gives version 11's bytes at version 23, but for the APPROVAL fields of `CHARGEBACK-031` and `-032` and the longer table.
9. **No change of version in mid-year**: `--apply-rules` with 23 on another year, or another version on a year of 23, is refused (`CHARGEBACK-008`, `ENGINE-RUN-251`, `-252`).
10. **Wrong programs that satisfy every invariant** are listed in §12.1, not repaired.
11. **No byte of AUTH, LEDGER, STATEMENT or WORLD is taken.** DISPUTE `32..40` and APPROVAL `44..48` go back.

## The rulings, where each stands

| Item | Where |
|---|---|
| 27 questions of the draft, taken as recommended | §5 to §9 and the decision page, with the departures under *Changed* |
| 10, 14, 24 (practice without a source) | HR-B12 and HR-B13; HR-B11; `CHARGEBACK-110` |
| 15 (decide, then charge back) departs from the network's general rules 6.2.3 | §15.1, first row |
| Late record, late report, estimate of 90 days | `CHARGEBACK-118`, `-119`; needs of version 13 |
| Good standing with statement completeness | `CHARGEBACK-043` reads the mark; `CHARGEBACK-120` waits for version 22 |
| Every step looks at all waiting and all open exchanges | `CHARGEBACK-051`, `ENGINE-TICK-061` |
| The four things assumed of disputes | §13, second table: one not given, one given in part |
| No pre-arbitration, two grounds, no duty to charge back | §14 "Left out for good", §15.1 |

## Changed against the source text, and why

- **Money in an open dispute is credited by the dispute.** The draft lets the exchange credit at once. The open dispute would then hold the same amount back a second time, and the cardholder would lose the fee and interest that come back with an upheld claim.
- **What a due test left out is stored**, 12 bytes and 3 numbers. The draft works it out again, but a later dispute credit judges old statements, and by then the table no longer says what was open.
- **`ANSWER_DAYS` is at most 50**, not 366, so that three places suffice.
- **The mark for a complete final part** is set by any posting step that fills the last gap, not only by the step of the final part.
- **Days on the slot** count from `START_DAY`, as on a DISPUTE slot.
- **An answer for another purchase** is kept and marked instead of dead-lettered.

**What outside sources changed.** The public overview of the dispute cycle (16 pages), the manual for processing transactions (9 June 2026), the general rules (1 December 2026) and 12 CFR 1026.12 and .13 with comments (22 December 2026) were read; design §15 says how far each. They fixed the shape and gave one departure that has to stay stated (6.2.3). The guide to chargebacks is not public and was not opened, so 60, 30 and 30% are house numbers.

## Numbers taken

`RULES-CHARGEBACK` 001 to 120; `ENGINE-OPS` 104 to 107; `ENGINE-TICK` 059 to 063; `ENGINE-SETTLE` 100 and 101; `ENGINE-RUN` 247 to 253; `WORLD` 629 to 653; `PROOF` 1461 to 1492. World properties W26 and W27, mutation kinds 83 to 94. House rules HR-B1 to HR-B17, invariants VB1 to VB9. Record kinds 18 and 19. The numbers in shared files are the next free ones on this base and collide with other branches at the merge. `CHARGEBACK-110` to `-120` wait for other areas.

## Forks taken, for Julian

All are in the text as recommended. Amounts in dollars, worked by hand.

1. **Who credits when the merchant's side is silent while the cardholder's claim is still open?** Purchase 600, contested on 5 January, claimed on 8 January; silence on 4 February; the issuer upholds the claim on 20 February. *Recommended: the dispute, on 20 February*, together with the late fee and interest it caused. Alternative: the exchange on 4 February, 16 days earlier; the dispute then finds nothing to credit and the charges stay. Rests on 1026.13(e)(1). Turning it round: `CHARGEBACK-069`, `-075`, a new field on DISPUTE, six examples.
2. **A denied claim whose money the merchant's side has let go.** Same case, denied. *Recommended: the cardholder gets the 600.* Alternative: he owes 600, and the issuer holds 600 that belong to nobody. No source. Turning it round: `CHARGEBACK-075` and a rule for who keeps the money.
3. **The merchant's side wins against a claim already credited.** 600 credited on 10 January, charged back on 11 January, answered in full on 8 February. *Recommended: the issuer bears 600.* Alternative: charge the cardholder again while the issuer's own deadline still runs (comment 13(c)(2)-2 allows it only until then). This is practice, without a source for what issuers do. Turning it round: a new state on DISPUTE and a second posting; expensive.
4. **Interest on a contested purchase.** 600 at 24.99%, contested without a complaint, 30 days, no grace: about 12.32 dollars that the cardholder never gets back. *Recommended: it stays.* Alternative: return it with the credit. No published text says. Turning it round: the recursion of version 11 would have to run for exchanges too; moderate.
5. **A late fee on such a purchase.** Statement 600, nothing paid, minimum 25; the fee is charged on the due day, the purchase is contested a week later and credited in silence. *Recommended: the fee of 25 stays unless the desk returns it.* Turning it round: as 4.
6. **How many days, and how large a tip.** 60 to send, 30 to answer, 30% for every kind of purchase. Approved 400, posted 520: exactly 30%, not contestable; 520.01: all of 120.01 is. *Recommended as house numbers.* They are run parameters, so changing them costs a flag; the bound of 50 days costs a layout.
7. **The day of a message is that of the step that takes it in**, as for payments and not as for claims. An answer stamped 4 February 23:59 whose TICK is missing until 6 February still counts. A lost TICK favours the sender. Turning it round: one definition and four examples.
8. **How much a later refund takes back.** 600 posted, 300 credited after a dispute, then a refund of 300. *Recommended: nothing*, since 600 of 600 have come back in all. The inspection of version 11 proposes the lesser of refund and credit, 300, which leaves him 300. **The two texts have to agree before both are merged.** One line, `CHARGEBACK-110`.
9. **A stand-in approval that nobody reported.** The network approved 200 and the issuer never heard of it: the table shows no approval, so 200 can be contested. *Recommended*, since the issuer knows no better; a report ends the ground (RB22).
10. **A late part of a purchase that was already final.** *Recommended: contestable in full*, but let pass when it may have been overtaken by the final part. Turning it round: `CHARGEBACK-045`, `-046`.

A specialist is most useful on 3, 4, 5 and 6; 1, 2 and 8 decide who holds money.

## Existing lines changed

37 lines, 5 of them `[x]`: 24 in `disputes-specs.md`, 6 in `rules-specs.md`, 4 in `engine-specs.md`, 2 in `interest-specs.md`, 1 in `mid-year-rule-specs.md`; the list is at the end. The 5 `[x]` lines are lines on layouts and kinds of `rules-specs.md` that name version 23 beside the others or gain a clause for it; below version 23 they say what they said.

No marker changed, none lost. The world and proof specs, and now the engine specs, have one paragraph at the head of their version-23 section: a line that names version 11 holds for 23 as well, with the exceptions listed. The other branches used longer version lists in each line instead; I chose the paragraph because those lists conflict at every merge.

**Shared-file changes to revisit at the merges**

- `rules/disputes-specs.md`: 24 lines now end at version 22 and have a counterpart in `chargebacks-specs.md`. If the fix round rewords one of them, the counterpart has to be read again: 027, 052, 061, 062, 084, 097, 098, 102 and 113 to 124 first.
- Slot order: CHARGEBACK is the last kind, from `X0` on, "the number of slots of all kinds below". Any version that adds a kind moves it; slot numbers in the examples follow.
- `WIRE-007`, `-013`, `-016`, `-017`, `-106`, `-124`, `INTEREST-012`, `-068`, `LIMIT-048`: other branches edit the same lines.
- World properties, mutation kinds and draw concerns, proof section and suite numbers: next free on this base.
- "The highest version below 23 that the program follows" stands where the text would otherwise say 11.

## Needs of areas not under this branch

Design §13 has all of them, and the last section of `chargebacks-specs.md` the lines. In short: **disputes** apply the bound on a credit again when a dispute ends (`NEED-OF-DISPUTES.md`); **merchant refunds** carry a `debit` in REFUND `28..32`; **acquirers** let this area write `position` and `day_net` before the banks' days close; **stand-in** sets bit 2 of `APPROVAL.legs`; **kinds of authorization** give the three late cases; **credit balances** book a refund with its debit before a payout; **statement completeness** gives one more reason for returning a fee.

## For the builders

By search, not complete: `tests/run-start.rs:1513`, `tests/world-check.rs:575`, `:1075` and `:1114`, `src/wire/record.rs:43`, `src/wire/plan.rs:93`, `src/proof/check.rs:502`, `src/world/params.rs:547`, `:613` and `:780` name versions, kinds or counts that change. `ENGINE-TICK-061` is the line most easily built wrong: a waiting order becomes due through a verdict on another slot, or through a lapse with no record at all.

## Not verified

- No Rust was written or run, and the models were not compared with the Rust oracle.
- Both models, the invariants, the examples and the checks come from one author. Their agreement is weaker evidence than two strangers would give.
- The two pair files were worked by hand. The script checks their sums, but no program joins these rules with refunds or with acquirers' settlement.
- That three places suffice at 50 days, and that no order of events gives money twice, was argued and tried, not proved.
- "A reported stand-in approval does not count" shows on no random stream, since version 6, which sets the bit, is not on this branch; RB22 alone shows it.
- `CHARGEBACK-110` to `-120` were exercised by no stream.
- The digest of the set `chargebacks` comes from the Python generator alone. Run times, the floors of the hostile sets and the kills were not computed.
- Whether real issuers take the forks as written is not known.

Some of my commits brought in compiled Python files (`__pycache__`); the last commit removes them, and they stay in the branch's history.

One of my commands was refused by the permission system early on: it would have extracted a shell script from my own transcript and run it unseen. I did not run it and wrote the script openly instead.

## The changed lines, before and after

`"before" -> "after"`, with a word of context on each side.

- ENGINE-OPS-102 [ ]: "is 11 or higher," -> "is 11 to 22,"; "11 or higher, the" -> "11 to 22, the"
- ENGINE-TICK-053 [ ]: "is 11 or higher," -> "is 11 to 22,"; "11 or higher, when" -> "11 to 22, when"
- ENGINE-TICK-054 [ ]: "is 11 or higher," -> "is 11 to 22,"; "11 or higher, `Settlement`" -> "11 to 22, `Settlement`"
- ENGINE-TICK-057 [ ]: "is 11 or higher," -> "is 11 to 22,"; "11 or higher, `Settlement`" -> "11 to 22, `Settlement`"
- RULES-DISP-011 [ ]: "is 11 or higher," -> "is 11 to 22,"; "11 or higher, the" -> "11 to 22, the"
- RULES-DISP-027 [ ]: "is 11 or higher," -> "is 11 to 22,"; "11 or higher, if" -> "11 to 22, if"
- RULES-DISP-042 [ ]: "is 11 or higher," -> "is 11 to 22,"; "11 or higher, when" -> "11 to 22, when"
- RULES-DISP-046 [ ]: "is 11 or higher," -> "is 11 to 22,"; "11 or higher, when" -> "11 to 22, when"
- RULES-DISP-052 [ ]: "is 11 or higher," -> "is 11 to 22,"; "11 or higher, when" -> "11 to 22, when"
- RULES-DISP-061 [ ]: "is 11 or higher," -> "is 11 to 22,"; "11 or higher, when" -> "11 to 22, when"
- RULES-DISP-062 [ ]: "is 11 or higher," -> "is 11 to 22,"; "11 or higher, when" -> "11 to 22, when"
- RULES-DISP-079 [ ]: "is 11 or higher," -> "is 11 to 22,"; "11 or higher, the" -> "11 to 22, the"
- RULES-DISP-084 [ ]: "is 11 or higher," -> "is 11 to 22,"; "11 or higher, the" -> "11 to 22, the"
- RULES-DISP-097 [ ]: "is 11 or higher," -> "is 11 to 22,"; "11 or higher, when" -> "11 to 22, when"
- RULES-DISP-098 [ ]: "is 11 or higher," -> "is 11 to 22,"; "11 or higher, when" -> "11 to 22, when"
- RULES-DISP-102 [ ]: "is 11 or higher," -> "is 11 to 22,"; "11 or higher, when" -> "11 to 22, when"
- RULES-DISP-113 [ ]: "is 11 or higher," -> "is 11 to 22,"; "11 or higher, when" -> "11 to 22, when"
- RULES-DISP-114 [ ]: "is 11 or higher," -> "is 11 to 22,"; "11 or higher, when" -> "11 to 22, when"
- RULES-DISP-115 [ ]: "is 11 or higher," -> "is 11 to 22,"; "11 or higher, when" -> "11 to 22, when"
- RULES-DISP-116 [ ]: "is 11 or higher," -> "is 11 to 22,"; "11 or higher, when" -> "11 to 22, when"
- RULES-DISP-118 [ ]: "is 11 or higher," -> "is 11 to 22,"; "11 or higher, when" -> "11 to 22, when"
- RULES-DISP-119 [ ]: "is 11 or higher," -> "is 11 to 22,"; "11 or higher, when" -> "11 to 22, when"
- RULES-DISP-120 [ ]: "is 11 or higher," -> "is 11 to 22,"; "11 or higher, when" -> "11 to 22, when"
- RULES-DISP-121 [ ]: "is 11 or higher," -> "is 11 to 22,"; "11 or higher, when" -> "11 to 22, when"
- RULES-DISP-122 [ ]: "is 11 or higher," -> "is 11 to 22,"; "11 or higher, when" -> "11 to 22, when"
- RULES-DISP-124 [ ]: "is 11 or higher," -> "is 11 to 22,"; "11 or higher, when" -> "11 to 22, when"
- RULES-DISP-133 [ ]: "is 11 or higher," -> "is 11 to 22,"; "11 or higher, when" -> "11 to 22, when"
- RULES-DISP-134 [ ]: "is 11 or higher," -> "is 11 to 22,"; "11 or higher, when" -> "11 to 22, when"
- RULES-INTEREST-012 [ ]: "6 to 7, and" -> "6 to 7 and, where it is 23 or higher, for a record of a kind of `CHARGEBACK-012` or `CHARGEBACK-014`, bytes 0 to 31, and"; "LIMIT, a LIFE or an" -> "LIMIT, a LIFE, an"; "an INTEREST line" -> "an INTEREST or a CHARGEBACK line"
- RULES-INTEREST-068 [ ]: "is 8 or higher," -> "is 8 to 22,"; "8 or higher, when" -> "8 to 22, when"
- RULES-LIMIT-048 [ ]: "version 11 or" -> "version 11 to 22, `DISP-133` or, in version 23 or"; "or higher, `DISP-133` give" -> "or higher, `CHARGEBACK-106` give"
- RULES-WIRE-007 [x]: "10 or lower and `1" -> "10 or lower, `1"; "is 11 or" -> "is 11 to 22 and that of `CHARGEBACK-011` where it is 23 or"
- RULES-WIRE-124 [x]: "5, 7, 8 and" -> "5, 7, 8, 11 and"; "8 and 11, then" -> "11 and 23, then"
- RULES-WIRE-013 [ ]: "5, 7, 8 or" -> "5, 7, 8, 11 or"; "8 or 11), in" -> "11 or 23), in"
- RULES-WIRE-016 [x]: "`clearing_s` and `settled_s`) from" -> "`clearing_s` and `settled_s` and, where the run parameter `R` is 23 or higher, CHARGEBACK fields `sent_s` and `answer_s`) from"
- RULES-WIRE-017 [x]: "byte 20) of" -> "byte 20) and, where the run parameter `R` is 23 or higher, `CHARGEBACK.sent_s` (`u32` at byte 24) and `CHARGEBACK.answer_s` (`u32` at byte 28) of"
- RULES-WIRE-106 [x]: "7 or higher)," -> "7 or higher, and 32 to 39 those of `CHARGEBACK-031` and `CHARGEBACK-032` where it is 23 or higher),"; "reserved byte 51, `APPROVAL.hold`" -> "reserved byte 51 (a field of `CHARGEBACK-032` where the run parameter `R` is 23 or higher), `APPROVAL.hold`"
