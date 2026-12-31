# Rules version 23, chargebacks (the network's side of a dispute): for the inspector

Branch `cc/cb-text`, base `cc/v11-text` at `78a76198`, head `89e4048e` after the last round (`ad75ea3f` after the fix round, `77cde989` before it), not pushed by me. Worktree `/home/julian/Projects/nanocrick-cb-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/chargebacks/`. Source text: `decisions/chargebacks.md` on `cc/sk-chargebacks` at `ef5c5167`. Rulings: `out/chargebacks/RULINGS-CHARGEBACKS.md`. Beside this page: `NOTES.md` (what was worked by hand before any model ran), `NEED-OF-DISPUTES.md` (for the author of version 11).

**What the later rounds changed stands in the last two sections, "Fix round" and "Last round". The later one holds.**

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

## Fix round (31 December)

**One rule changed.** A claim that was withdrawn bars nothing, also when it was credited in part, and nothing is set aside for it once it has ended (`CHARGEBACK-128`, `-129`, `-130`). Every other change states the same rule better, or checks it.

### 1. C1: old lines that version 23 broke

I checked the five and agree with all of them. The same search found twelve more, so 17 lines now end at 22, each with a form for 23:

| Line | Broken at 23 by | Form for 23 |
|---|---|---|
| `LIFE-008`, `-054`, `-079` | bit 6 of `flags`, bytes 32 to 39 and 51 | `CHARGEBACK-121`, `-031`, `-139` |
| `LIFE-105`, `-112` | `FINAL_COMPLETE` on a reversed or an ordinary approval | `-123`, `-124` |
| `SETTLE-049`, `ENGINE-TICK-040` | settlement writes bytes 32 to 39 and 51 | `-125`, `ENGINE-TICK-065` |
| `ENGINE-TICK-039` | `posted_balance` falls when an exchange ends | `ENGINE-TICK-064` |
| `DISP-036`, `-045`, `-108` | the APPROVAL layout; the ledger in a step that closes no day; the shown difference | `-122`, `-126`, `-127` |
| `DISP-049`, `-096`, `-126` | the new rule on withdrawn claims | `-128`, `-129`, `-130` |
| `WORLD-486`, `PROOF-186`, `PROOF-1194` | `FINAL_COMPLETE` on every ordinary purchase | `WORLD-654`, `PROOF-1493` to `-1497` |

**What the script can judge.** `chargebacks_old_lines.py` holds 91 old lines to the letter against the right tables of model A: 90 on 138 streams (every example with a stream, and 16 seeds of each kind), 75 of these and `WORLD-486` on two whole worlds. 14 of the 17 broke there: all but `DISP-049` and `-096` (from the new rule itself, RB57) and `PROOF-1194` (by eye). No line without an end at 22 breaks. By eye I read all 742 lines that name no upper end and touch a slot, a record or a printed line (409 in the rules and engine leaves, 333 in world and proof), out of 2,854 without an end. The other 2,112 were passed over by a search for the fields, kinds and counts that version 23 changes; I did not read them. `INTEREST-065` has a list in brackets that is no longer complete, but it is not broken; I left it.

`ENGINE-TICK-039` is already untrue at version 11, for a credit by a verdict in a step that closes no day. That is for the disputes text.

Before this round the checker blanked the new approval bytes for version 11's invariants. It no longer does.

### 2. C2: the withdrawn claim

The rule is the working reading. RB57 was worked by hand first (`interest_sum` 715,000 and 55,000 at the end); both models gave it at the first run. Two misreadings were added for it.

### 3. The value check

`chargebacks_values.py` takes the numbers and the deciding words (less, at most, the lesser of, before, or, never) out of a sentence and uses them on every case of that rule in the examples and in 31 streams of version 23. It reads 352 of them in 107 of the 217 lines, 39 numbers of cited lines, 195 versions in conditions, and 86 values and words in design sentences and titles. Each is then changed: 0 unnoticed. 31 lines have numbers it does not read; it lists them. Mostly they are zeros and house choices that are said once, such as the seeds and kills of `PROOF-1473`. A wrong number of another `CHARGEBACK` line is not noticed; those are rendered from names.

**The inspector's 19: all 19 are noticed now**, 17 by this check (8 in design and decision sentences, 8 in requirement lines, 1 title), and 2 in the models by RB47 and RB58. One of the 40, `CHARGEBACK-085` "2 → 3", is in fact "`R` is 23" made 33. Three of his model plants are still shown by streams and by no example: an exchange for a dispute counted as contested, the open-to-buy held against all that was posted, a claim cut without the open claims.

The check found a gap of my own: no example showed the third bound of `CHARGEBACK-058` or the first of `-059` alone. RB61 does; its values were worked by hand first and both models agreed.

### 4. Edge audit

`WORLD-637` now says that the claim is left out. I then drew 30 more lines by a fixed random draw and read the 35 lines of this round the same way.

| Line | Fork | Closed by |
|---|---|---|
| `CHARGEBACK-114` | "the lesser of … and … with … added" can be grouped in two ways | a formula, `min(g, s + min(o, l))` |
| `ENGINE-TICK-061` | an order for an open dispute about another purchase: judged (`-053`) or left waiting | "every waiting order but those that `CHARGEBACK-053` leaves waiting"; "a day that the TICK closes" |
| `CHARGEBACK-129` (new) | in a step over several days, whether days before the verdict still set money aside | said: they do not |

"Its refunds" in `-110`, `-111` and `-114` is no fork, because the head of that section defines a refund as a credited one.

**More than one behaviour.** Split or shortened: `-003`, `-004`, `-006`, `-049`, `-060`, `WORLD-642`, `WORLD-643`. Refused: `-031` and `-032` (one group of bytes), `-046` (one bit), `-097`, `-098`, `-100`, `-102`, `-103` (one named invariant each, reported under one name) and `-107` (one call of the checker). Split, one invariant would have several names.

### 5. The other findings

| Finding | What I did |
|---|---|
| N1 `VB4` after a refund | `CHARGEBACK-138` judges its second clause only without a refund; `-116` judges the others |
| N2 a reversal and the time to send | §13: only for a cleared approval it starts no new time |
| N3 fee and interest after a denied or withdrawn claim | §8 says it with 13,207 against 0; open question 3 in §18. His view: a second decision, to be asked apart. Mine: the same, and it stays with the purchase until a specialist says otherwise |
| N4 the bank wins although the merchant refunded | §8, as the price of fork 8 |
| N5 the two conditions of comment 13(c)(2)-2 | §15.1 names both and why they hold |
| N6 the order of two subtractions | `-082` subtracts before the comparison with 0 |
| N7 | `-087` reworded |
| N8 three places behind missing TICKs | §4.1 gives the reason. 128 cases (16 order days, 8 lengths of gap, 50 days to answer): never more than three |
| N9 four checks | VB10 to VB13 in design §12, lines `-140` to `-145`, proof §20.4, four planted images |
| N10 | see 3 |
| N11 three examples | RB58, RB59, and the edges of the range in RB47; RB60 for `LIFE-105` |
| Payments completed, account changes | two entries in design §13 |
| `-076` cited the wrong comment | now 13(c)(2)-2, and 13(c)-1 for the time before |

**Forks.** He agrees on 1, 2, 6 to 10. On 3 he wants a specialist, and so do I. **On 4 and 5 we differ in weight:** he finds them hard to defend to a customer whose purchase nobody stands behind. I keep them, because no rule asks for the return and the record that would let a desk return them comes with statement completeness; the specialist should be asked.

### 6. The base has moved: what rests on the old wording

**On the wording of `78a76198`:** `CHARGEBACK-078` to `-081` (through `D`, `T` and `E`; `-080` stands for `DISP-084`), the charges that `-075` returns (through `DISP-090` to `-092`), and `-040`, `-074`, `-085`, `-096`, `-106` to `-108`, `-113`, `-128` to `-130`. Examples with a dispute beside an exchange, or two claims for one part: RB37 to RB46, RB53 to RB57.

**No stated value changes.** I put model A over the disputes model of `da318e69` in a scratch copy, with an adapter for the figures whose shape changed (`D` by `DISP-139`, what is left by `DISP-142`, the cap of `-085` on the figure of `DISP-096`). All 61 examples hold, 2,589 values. **One condition:** a claim withdrawn in state 2 or 3 has to be treated like one in state 6 (I wrote "`-129` has to stay", which is wrong: see "Last round", 1). `DISP-140` read literally keeps money aside for a claim withdrawn in state 3, and RB57 would then have an `interest_sum` of 390,000 for 715,000. Not run there: model B, the invariants, the streams, the digest of the set.

**For the join:**

1. An exchange's credit is no correction in the sense of `DISP-144` and `-145`. Design §9.2 says it now, without the numbers, which are not on this base; put them in.
2. `-040` and `-074`: name the exchanges' `credited` as what `DISP-142` leaves open. `DISP-052` goes back to "11 or higher"; `-113` gives way to `DISP-143`.
3. `-075`: take the end of `DISP-061` and `-062` at 22 back and state only the greater amount. The state there follows from the credit before the cut of `DISP-143`, here from what is credited.
4. Define `D(p, i, t)` by `DISP-139`, with only the disputes about `p`. `-078` still looks behind it.
5. Done here: the figure of `-079` is now `Y(i, t)` and no longer shares the name `L`. `DISP-084`, ended here at 22, has a new wording there.
6. `-085`: write the cap on the one figure that `DISP-096` now gives by `H`.
7. The additions for kinds 18 and 19 move to `DISP-147` to `-149`.
8. `-096` against the new `DISP-124`; `-106` to `-108` must name DV10 and DV11.
9. Design §13: the first and the fourth need are given.
10. `REFUND-022`, `-054` and `-065` need an end at 22, and `REFUND-062` and `-064` a form with the debit.
11. RD3 is 80,000. `refunds-design.md` line 337, read literally, gives 110,000 and has to be reworded.
12. Added by me: `-129` against `DISP-140` and `DISP-138`. Read "in state 6" there as "was withdrawn". In a step over several days `DISP-140` keeps the money aside until the day before the verdict, `-129` does not; take the rule of `DISP-140`, and say so in `-129`.
13. `CHARGEBACK-120` against `statement-design.md` §7.5 and §13, which now give *counts as missed*.

**The third round of the disputes text, `df5829d6`** (DISPUTE bytes 32 to 35 are `turn` and `beside`; the marks `TAKEN_UP` and `AGAIN` are gone). Nothing here was reworked for it.

| What reads the old slot | How |
|---|---|
| Lines | None of mine names the two marks. Through a line they name: `CHARGEBACK-093` (bytes 32 to 39 of DISPUTE as zero, by `DISP-116`, which now says 36 to 39); `-130` (marks, by `DISP-126`, which now asks for `turn` and `beside`); `-129` and `-085` (by `DISP-096`, `-140`, `-141`; `DISP-140` now reads the end of a withdrawn claim from `credited_on`, and for one that was credited here in part that field holds the last day of the step, which after missing TICKs is later than the day of the verdict); `-128` (by `DISP-049`, unchanged in sense, but `turn` counts withdrawn claims too, which fits) |
| Design | §13: "Bytes 32 to 39 of the DISPUTE slot are not needed here. They are free for another use" has to say 36 to 39. The same sentence stands in `NEED-OF-DISPUTES.md` and in claim 11 of this page |
| Model code | `chargebacks_invariants.py`: the import and the `DV3` check use both marks, and will fail to load. `chargebacks_old_lines.py`: the check of `DISP-069` uses `TAKEN_UP` and bytes 28 to 40. `chargebacks_values.py`: the phrase for `DISP-116`. `chargebacks_a.py` puts marks back when it refuses a claim that finds nothing left; it must clear `turn` and `beside` of that claim as well, or leave the finding to `Model.left`. Models A and B take the rest from version 11's models |
| Vectors | All vectors with an opened dispute hold slot bytes and digests of the old layout (`turn` is 1 even for a single claim): write them again |
| Examples | None states a dispute's marks or a byte of a DISPUTE slot. RB57 is the only one with two claims on one part |

**Can a stated value change? None did:** model A over `disputes_a.py` of `df5829d6`, by the same adapter, gives all 61 examples, 2,589 values, RB57 among them, again only if a claim withdrawn in state 3 is treated like one in state 6 (otherwise 390,000 for 715,000). Not covered: a chargeback on a part with two claims of which neither was withdrawn. No example has that case, so the join should add one.

**One violation that is the base's.** Stream `affair 1671` breaks `VI5` in the final comparison. Shrunk, it has no exchange and no withdrawn claim: a purchase claimed twice, first denied, then upheld in part. Version 11 alone breaks `VI5` on it at `78a76198`, and not at `da318e69`.

### 7. The tenets, and rule numbers in the design

`card-year-design.md` §9, second row: changed. It spoke of one slot for every request; versions 11 and 23 also allocate one for every claim and every order. The other rows: no change, since version 23 commits the same whole table and its runs fit the tiers that exist.

The design now has the rule number or the HR id at the sentences that state an outside rule or a house choice. The value check compares them with the sources of the lines that the same paragraph names.

### 8. Reruns at the end

| Command | Result |
|---|---|
| `examples` | 61 of 61 on both models, 2,589 values each |
| `raised` | 2,114 numbers raised by one, 0 not noticed |
| `planted` | 24 of 24 |
| `compare 60 800` | 315 streams, 87,263 records, 29,637 barriers: 0 differences, 1 violation, the base's (see 6). An earlier run from seed 600, before VB10 to VB13 existed: 315 streams, 0 and 0 |
| `misreadings 6` | 68 planted; 63 shown by a stream and an example, 5 by an example alone (the two about stand-in approvals, RB57, RB58, RB47) |
| `write 24`, `vectors` | 95 vectors, 0 differences |
| `chargebacks_prose.py`, `mutants` | 0 wrong; 711 facts changed, 0 not noticed; 0 wrong |
| `chargebacks_values.py` | see 3 |
| `chargebacks_money.py` | 17,520 orders without a fault |
| `chargebacks_world.py` | the set `chargebacks` is unchanged, sha256 `4f4782bc…b1e923`; attacks: the kinds 83 to 94 on one record each, each breaks what world §18.5 names |
| `lines_check.py`, `sections_check.py` | 3,418 lines, 230 new; ids unique, none lost, no marker changed, each new line with one "shall" and cited by a design; 140 references exist |

**The 29 programs that passed every invariant: 28 are caught now.** 25 on the streams: by VB10 "the last day before the one allowed", "run from the claim", "a tip of exactly the percentage", "a reversal does not lower what was approved", "money that the issuer holds can be charged back again", "a day more to charge back", "run from the second of the step", "only what lies above the tip", "the mark for want of approval decides", "an order does not wait"; by VB11 "every late claim", "a late claim to an account past due", "good standing is the ledger's mark", "only an expired approval can be late", "a part after the final one is no ground", "the final part itself is a ground", "a cent free", "late at once", "over by a second"; by VB12 "the contested amount is asked for", "withheld twice", "all that is contested is left out"; by VB13 "the newest part comes back first", "a credit after the due day counts for it", "all of the credit is old". Three more only on the table of an example: "an order is as late as the last day of its step" (VB10), "a late claim that does not fit" (VB11), "a chargeback for a dispute is withheld as well" (VB12). **Not caught:** "an open chargeback bars a claim"; `DISP-152` on the moved base is a check of that kind. Two of the new misreadings pass as well, a withdrawn claim that bars the same one and an answer taken at the end of the range (design §12.1).

**New numbers taken:** `RULES-CHARGEBACK` 121 to 145, `ENGINE-TICK` 064 and 065, `WORLD` 654 to 656, `PROOF` 1493 to 1497, invariants VB10 to VB13.

**Not verified in this round:** no Rust was run and no `.rs` file changed. `PROOF-186` and `PROOF-1194` have builders' code at `src/proof/check.rs:35` and `:162`.

No command was refused by the permission system in this round. Once I ran two replays of planted errors on one copy at the same time; I stopped both and ran them again one after the other. For short moments a third small script ran beside the two long ones.

### 9. Existing lines changed in this round

From `77cde989` on, `"before" -> "after"`. Markers unchanged.

- ENGINE-TICK-039 [ ]: "7 or higher, when" -> "7 to 22, when"
- ENGINE-TICK-040 [ ]: "7 or higher, `Settlement`" -> "7 to 22, `Settlement`"
- ENGINE-TICK-061 [ ]: "every order" -> "every waiting order"; "order that" -> "order but those that"; "that waits and whose dispute is not open, and" -> "that `CHARGEBACK-053` leaves waiting, and"; "end at every effective TICK that closes a day every" -> "end every"; "is that" -> "is a day that"; "that day, also" -> "that the TICK closes, also"
- PROOF-186 [x]: "Where the" -> "Where the rules version of the manifest is 22 or lower and the"
- PROOF-1194 [ ]: "4 or higher, when" -> "4 to 22, when"
- PROOF-1475 [ ]: "than 51 chargeback" -> "than 56 chargeback"
- PROOF-1484 [ ]: "VI3, VI5 and" -> "VI3, VI5, VP2, DV1 and"; "and DV1 in" -> "and DV3 in"; "to `CHARGEBACK-096` give" -> "to `CHARGEBACK-096`, `CHARGEBACK-123` and `CHARGEBACK-130` give"
- PROOF-1485 [ ]: "to VB9 as" -> "to VB13 as"; "to `CHARGEBACK-109` say." -> "to `CHARGEBACK-109`, `CHARGEBACK-144` and `CHARGEBACK-145` say."
- RULES-LIFE-008 [x]: "4 or higher, the" -> "4 to 22, the"
- RULES-LIFE-054 [ ]: "7 or higher, the" -> "7 to 22, the"
- RULES-LIFE-079 [ ]: "7 or higher, when" -> "7 to 22, when"
- RULES-LIFE-105 [ ]: "7 or higher, when" -> "7 to 22, when"
- RULES-LIFE-112 [ ]: "7 or higher, for" -> "7 to 22, for"
- RULES-DISP-036 [ ]: "11 or higher, the" -> "11 to 22, the"
- RULES-DISP-045 [ ]: "11 or higher, when" -> "11 to 22, when"
- RULES-DISP-049 [ ]: "11 or higher, when" -> "11 to 22, when"
- RULES-DISP-096 [ ]: "11 or higher, the" -> "11 to 22, the"
- RULES-DISP-108 [ ]: "11 or higher, when" -> "11 to 22, when"
- RULES-DISP-126 [ ]: "11 or higher, when" -> "11 to 22, when"
- RULES-SETTLE-049 [x]: "When an" -> "Where the run parameter `R` is 22 or lower, when an"
- WORLD-486 [ ]: "7 or higher, the" -> "7 to 22, the"
- WORLD-637 [ ]: "23, `world::generate` shall write no `DISPUTE_CLAIM` with" -> "23, when a claim with"; "3 for" -> "3 that the draws of version 11 ask for"; "for an" -> "for names an"; "that moment." -> "that moment, `world::generate` shall leave the claim out, with its verdict, and not lower its amount."
- WORLD-642 [ ]: "`records_dispute_verdict`, and the line `chargebacks_most_per_account` directly after the line `disputes_most_per_account`, as" -> "`records_dispute_verdict`, as"; "the stream and the greatest number of `CHARGEBACK` records of one account." -> "the stream."
- WORLD-643 [ ]: "+ chargebacks_per_account)`, and `world::generate` refuse parameters that give one above `2^32 − 1` with exit code 64." -> "+ chargebacks_per_account)`."

## Last round (31 December)

Branch `ad75ea3f..89e4048e`. The disputes text was read at `df5829d6` and at `d7646ce1`, which changes wording only. It is not merged. Everything called "over the final layout" ran in a scratch copy with an adapter for model A; model B, the invariants, the streams and the set's digest were not run there.

### 1. `CHARGEBACK-129`

**The finding is right.** By hand: 990,000 at version 11, 1,170,000 at version 23 by the old wording. Model A over the final layout gives both.

**The line now says:** a claim that was withdrawn and is in state 2 or 3 is set aside as `DISP-096` has it for one in state 6, with the day of its verdict for any `credited_on` read there. It holds on both layouts. On this branch `DISP-096` gives 0 in state 6 on every day, so versions 11 and 23 agree here too, both at 1,170,000. No `turn` is needed in it: which of two claims takes over is `DISP-138`'s, and it reads `turn` for withdrawn claims like for others.

**What the join must still do:**

1. Models: this branch returns 0 for a withdrawn claim (`chargebacks_a.py`, `kept_aside`; `chargebacks_b.py`, `given_back` in `off_sum`). Put the day in.
2. **Store that day.** `DISP-074` reads whether a claim was set aside on a day long past, in later steps too, and the day of a verdict that came late cannot be found again from `verdict_s`. For a claim withdrawn with a credit, `credited_on` is the last day of the step (`DISP-066`). I recommend that `credited_on` be the day of the verdict for every claim ended by verdict 3, as `DISP-154` has it for state 6: `DISP-140` then reads one field. It moves the start of the days to send (`-057`) by the days of one step at most, and `DISP-130` has to know it. This is a small choice of rule, so it is not made here. All 67 examples hold both ways.
3. Add two examples, which would be wrong on this base:

| 1 Jan 60,000 (the last) and 40,000; no TICK from 27 to 30 January; `DAYS = 30`; rate 0 | `interest_sum` | as the old wording had it |
|---|---|---|
| claim of 60,000 on 5 Jan, payment of 10,000 on 10 Jan, withdrawn on 29 Jan | `30,000 × 27 + 90,000 × 2 = 990,000`, at 11 and 23 | 1,170,000 |
| the same with a chargeback of 60,000 on 5 Jan for want of approval, the claim on 8 Jan and an answer of 25,000 on 12 Jan: state 3, credited 35,000 | `30,000 × 27 + 55,000 × 2 = 920,000` | 995,000 |

Without the gap in the TICKs this branch gives 990,000 and 920,000 as well. So the final layout also makes the result independent of missing TICKs.

### 2. A chargeback beside two claims

RB62 (A) and RB63 (B). They need neither `turn` nor `beside`, so no model changed for them. Both models give them here, and model A over the final layout. **For the join, to state beside them:** claim 0 `turn` 1, `beside` 0; claim 1 `turn` 2 and `beside` 1 in RB62, 0 in RB63.

### 3. What reads the old DISPUTE slot: the whole list

The inspector's six are right. I then compared all lines and all names mechanically (61 lines of the base differ on `cc/v11-text`).

| What | Which |
|---|---|
| Changed on both branches, so they conflict | `DISP-046`, `-052`, `-061`, `-062`, `-084`, `-096`, `-116`, `-124`, `-126`, `-133`, `ENGINE-TICK-054`, `INTEREST-012`, `WIRE-016`, `-017` |
| Lines here that name a changed line | `CHARGEBACK-074` (`DISP-052`, `-053`), `-075` (`-061`, `-062`), `-080` (`-084`), `-093` (`-116`), `-096` (`-124`), `-106` (`-133`), `-129` (`-096`), `-130` (`-126`), `-147` (`-053`), `ENGINE-TICK-060` (`-054`: settlement may now write `27..36`) |
| Through a line between | `-049` and `-136` (`DISP-042`), `-146` (`-047`), `-107` (`-134`, DV7 in `DISP-130`: `credited_on` in state 6), `-085` (`-097`, `-098`, `-102`), `-128` (its place in `-047`), `ENGINE-RUN-248` (`-241`: reserved `36..40`) |
| Compare whole DISPUTE slots, so they stay right only if both versions write the fields | `CHARGEBACK-007`, `-052`, `ENGINE-TICK-062`, `PROOF-1482` |
| Design | §13 no longer names the bytes. `NEED-OF-DISPUTES.md` is corrected |
| `chargebacks_a.py` | `held`, `kept_aside`; `Book.left_out` has the name of a new function; `Model.slot` there makes every slot from `Q0` on a DISPUTE; `open` has to clear `turn` and `beside` of a refused claim, or leave the finding to `Model.left`; `end` hands on the verdict's day for a withdrawal that credits, where `DISP-066` asks for the last day of the step |
| `chargebacks_b.py` | `shares`, twice (`off_sum` and the due test). It loads and fails when it runs |
| `chargebacks_invariants.py` | `AGAIN`, `TAKEN_UP`: does not load, and with it `_check`, `_old_lines`, `_prose` and `_values` |
| `chargebacks_old_lines.py` | the check of `DISP-069` (`TAKEN_UP`, bytes 28 to 40) |
| `chargebacks_values.py` | `kept_aside` in `Watched`, the phrase for `DISP-116`, the reader of `-129` |
| `vectors.json` | every vector with an opened dispute |

### 4. DV11

This branch has no DV11, so its content at version 23 stands as VB14 and VB15 (6). For the join: DV11 at 23 takes "left" by `CHARGEBACK-040`, which is `DISP-142` with the exchanges' `credited` as what the merchant's side has given back. Nothing comes off for an open exchange. Duplicates go by `-128`. Plant "an open chargeback bars a claim" there: on RB62 on 4 January, state 11 and `disputed` 0. VB14 can then stay or be named as DV11's form at 23, without `turn` and `beside`.

**A fault in DV11 itself, for the disputes text:** its checker at `d7646ce1` raises a false alarm when an account is opened, or the claimed part arrives, between the TICK that refuses the claim and the CHECKPOINT. I ran both cases: `DV11 23` each time. VB14 had the same fault, found by a random stream (`mixed 1226`); its line now has the exception. Written to `NEED-OF-DISPUTES.md`.

### 5. The value check

It now reads `-128` and `-129`, and the words that passed in `-041`, `-043`, `-045`, `-057` and `-078`. **The inspector's plants: all noticed,** the 11 and the two in `-128` and `-129` (`-129` in its new wording).

**What still passes, and why:**

- *"The day of its verdict" in `-129`.* On this base no line reads a day in state 6, so no value depends on it. The join's two examples close that.
- *The names of lines in `-146` and `-147`,* such as `DISP-052` for `DISP-053`: both are about the same thing, and the check looks only at the next number.
- *Everything that no pattern takes.* "Read" means that something in a line is read, not the line. Of 219 lines 110 are read in part, 109 not at all. In the 110, 426 words of the kind before, less, open, not are taken by no pattern. The check prints this count now. What holds those lines is the models, the examples and a reader.

**It found two gaps again:** no case, in examples or streams, told apart whether a credit after the due day is added again (`-078`), or one before the cut. RB65 and RB67 do. RB66 is new for state 2.

### 6. "An open chargeback bars a claim"

VB14 (`CHARGEBACK-146`) judges every claim that a step took in again on the table before the step; VB15 (`-147`) does the same for `disputed`. They catch it on all 11 examples with records that show it (ten by VB14, RB64 by VB15) and on the streams tried, and "a withdrawn claim bars the same claim" as well. A new misreading, a claim cut to what is in no exchange, is shown by RB64 and caught by VB15.

**Two wrong programs still pass every invariant** (design §12.1): an answer at the end of the range (RB47), and a new one, what a claim made after the due day took is not added again (RB65). The second shows only where one step closes the due day and later days.

### 7. Smaller things

`PROOF-1464`, proof design §20 and `rules-design.md` (two places) say VB1 to VB15 now; the second place there has VP2 and DV3. New: RB62 to RB67, `CHARGEBACK-146` and `-147`, VB14, VB15, two misreadings, two planted images. Changed lines: `-109`, `-129`, `-144`, `-145`, `PROOF-1464`, `-1475` (62 streams), `-1485`.

### 8. Reruns

| Command | Result |
|---|---|
| `examples` | 67 of 67 on both models, 2,856 values each; over the final layout model A the same |
| `compare 40 1200` | 210 streams, 57,047 records, 20,278 barriers: 0 differences, 0 violations. The first run had one, the false alarm of VB14 (see 4) |
| misreadings that touch claims, disputes or the due test, 25 of 70, `6` seeds | 22 shown by a stream and an example, 3 by an example alone (RB47, RB57, RB65). The other 45 were not run again |
| `raised` | 2,346 numbers, 0 not noticed |
| `planted` | 26 of 26 |
| `write 24`, `vectors` | 101 vectors, 0 differences |
| `chargebacks_prose.py`, `mutants` | 0 wrong; 751 facts changed, 0 not noticed; 0 wrong |
| `chargebacks_values.py` | 385 values and words in 110 lines, 0 not noticed |
| `chargebacks_old_lines.py 2` | no line without an end breaks |
| `lines_check.py`, `sections_check.py` | 3,420 lines, 232 new; ids unique, none lost, no marker changed, each new line with one "shall" and cited by a design; 140 references exist |

**Not verified:** no Rust, the world's set and its attacks (nothing there changed), the money orders (same). A few times a third small script ran beside the two long ones, for under a minute.
