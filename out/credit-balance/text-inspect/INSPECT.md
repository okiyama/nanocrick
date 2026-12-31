# Inspection of the design text of rules version 14: payout of a credit balance, take-back of a refund

**Verdict: DO NOT MERGE.** Code lanes may not start from this text as it is.

The rules are sound. My own model, written from the documents alone, agrees with all 74 worked examples, all 120 vectors and both models of the author on 400 streams of my own, without one difference. What blocks is wording. Five older requirement lines and two paragraphs still end at version 7 or 9, and read as they stand they refuse or misjudge every stream of version 14. One statement about how much cash can be drawn is wrong by 5,000,000 cents. All of it is mended by a few words in the places named below. No rule, example, vector or model has to change.

Inspected: branch `cc/v14-text`, commits `c9e66137..8e963b2b`, in `/home/julian/Projects/nanocrick-v14-text`. Requirement ids are given without `NC-GYM-CARD-`. Amounts are cents. "The limit" is 100,000 and "the credit" 5,000,000 in the money cases, as in the design. File names without a directory are in `docs/intent/gym/card-year/` of the branch.

## 1. Blocking findings

### B1. Three lines that this version should have reworded and did not

| Line | What it says | What it contradicts |
|---|---|---|
| `WORLD-506` `[ ]` | A manifest "whose `rules_version` is neither 7 nor 9" and that has a line of a part setting is refused with exit code 65 | `WORLD-507` and `WORLD-656`: a manifest of version 14 must have these lines. Together the lines refuse every manifest of version 14 |
| `WORLD-127` `[x]` | Where the version "is neither 7 nor 9", property W14 is reported | `WORLD-517`: at 14, W14 is not reported |
| `WORLD-521` `[ ]` | Where the version "is neither 7 nor 9", neither W21 nor W22 is reported | `WORLD-109`, `WORLD-519`, `WORLD-520`: at 14 both are |

How known: by a script over all sentences that end at version 9, then by reading. None of the three is among the author's 146 reworded lines.

Smallest change: "is none of 7, 9 and 14" in all three.

### B2. Faults of the base that need the number 14 as well

| Place | What is wrong | State at the head of version 9 (`0a0e6de1`) |
|---|---|---|
| `WORLD-304` `[x]` | `Rules::of` gives `Unknown` for "0, 6 and any number above 7". `WORLD-628` wants a `V14` for 14 | Reworded to "none of 1 to 5, 7 and 9". That still makes 14 `Unknown` |
| `world/world-specs.md`, third paragraph (line 7), the definitions | A reversal, a part, the hold settings and a line that names no version are defined for versions up to 7 only | Extended to 9; 14 is missing |
| `world/world-design.md` lines 581 and 582, the list of what the manifest reader refuses | "neither 5 nor 7" and "neither 7 nor 9": refuses every manifest of version 14 | The first now says "none of 5, 7 and 9", the second is unchanged; both still lack 14 |
| `WORLD-100` `[x]` | The manifest shall carry `slot_count` as `1 + accounts × (2 + statements + approvals)`. `WORLD-658` (and `WORLD-586` at version 9) refuse any manifest with that value | Unchanged, so version 9 has the fault too. With one account and the parameters of my check it gives 12 slots where the rules give 22 |

Smallest change: add 14 to the first three; begin `WORLD-100` with "Where the rules version is 7 or lower". The first three can be made while the branch is brought onto the head of version 9, but they have to be made: that head alone does not mend them.

### B3. "None of the three figures grows by the payout" is false for one of the three

Place: `rules/credit-balance-design.md` §9, last paragraph, and the same claim on the author's page.

What is wrong: when the merchant works with the cardholder and reverses each hold at once, the design gives `N × 5,100,000 − 5,000,000`, which is 5,217,400,000 with 1,024 approvals. With a payout made after the last hold was reversed and before the charges come, the same stream leaves **5,222,400,000** owed, and 5,000,000 of that is cash in hand. An accepted take-back in the same place does the same.

How known: played on my model with N = 4 (15,400,000 without, 20,400,000 with a payout, 20,400,000 with a take-back), N = 64 (321,400,000 and 326,400,000) and N = 1,024. The author's `cash` command plays the figure of the holds that run out with and without a payout (229,600,000 both times; I confirm it) and never plays the merchant's figure with one.

Why it blocks: the document exists to say how much money can leave, and the specialist will read this sentence.

Smallest change: "The first and the third do not grow by a payout. The second does: `N × 5,100,000`, 5,222,400,000 with 1,024."

## 2. Findings that do not block

**Rules and lines**

1. **`RULES-STMT-015` `[x]` is false at version 14.** It says that a cycle close leaves `LEDGER.posted_balance` unchanged, with no bound on the version. An aged payout is made inside the close (`PAYOUT-054`, `PAYOUT-057`). In my run a close takes the balance from −70,000 to 0. Change: bound it at 13, or add "but for an aged payout (`PAYOUT-054`)".
2. **`RULES-WIRE-020` `[x]` is false at version 14.** It says that the amount of every accepted data record but a `LIMIT_SET` is stored and summed as cents. The amount field of a `PAYOUT_REQUEST` is always 1, is no money and is stored nowhere. Change: except `category_code` 14 as well.
3. **`RULES-WIRE-017` `[x]` is false at versions 9 and 14.** Two streams that differ in one timestamp may differ only in two fields of an approval. `REFUND` byte 12 differs as well (the base's fault, still there at the head of version 9), and at 14 also `REFUND.take_back_s` and `PAYOUT.request_s`. Change: name the three fields.
4. **`PAYOUT-084` (invariant VC4) can be built in two ways.** "The greater of `START_DAY` and `PAYOUT.received_day` plus `PAYOUT_DAYS`" is either `max(START_DAY, received_day + PAYOUT_DAYS)` or `max(START_DAY, received_day) + PAYOUT_DAYS`. Both models of the author and mine take the first. A request received by the first TICK of the range has a `received_day` one day before `START_DAY`, and there the second reading lets a payout that is one day late pass. Change: write the formula.
5. **`WORLD-688` is ambiguous in "`x`".** It can be the day of the refund or the day of the take-back. The table in world design §17.5 decides for the day of the refund. Change: say so in the line.
6. **`PAYOUT-006` says "9 or lower", `PAYOUT-095` "13 or lower", design §3 "below version 14".** Use "13 or lower" in all three.
7. **No example states that a payout does not mark a refund whose take-back was refused earlier.** I planted that error in the author's model A; all 74 examples stayed right and only streams showed it (seed 4). The same holds for a step that takes the room as the last step left it (seed 6). One example for each is enough.
8. `ENGINE-RUN-004`, the list of what the engine takes from the manifest, lacks `payout_days` and `payout_cycles`.

**Statements in the design documents**

9. **World design §17.7: "the account ends as if the second had never come."** This is not true in general. I ran 500 streams once with and once without each of their 1,377 taken-back refunds. In 1,315 cases nothing differs. In 3 the balance at the end differs: once by a lower late fee, twice through purchases, payouts or another take-back. In the other 59 the balance is equal and something else differs: how a later refund is split or marked (34), a purchase approved or declined otherwise (23), payouts (11), a printed minimum (7), the judgement of another take-back (5). One case can count in several rows. Say "ends with the same balance unless something was decided while the refund stood".
10. **Design §11: "Wrong programs that satisfy every invariant."** The table names eight. In the author's own run (`credit_check.py misreadings`) six of the eight break an invariant on the streams (VC11 for all six, VC2, VC5 or VC6 for some). Two break none: a payout below 100 cents that is not made, and a taken-back refund that still uses up its purchase. The heading is true of the example in each row, not of the program. Say "that satisfy every invariant on the example named".
11. **The yearly figures of the hole stand in the design only.** `decisions/credit-balance.md`, which the owner and the specialist read, names 5,000,000 and not 229,600,000 or the figure of B3. It also does not say that the figures hold for a credit of 5,000,000 only and grow with it.
12. **Nobody owns the hole.** Design §9 and §14.2 leave it to the charge, that is to chargebacks. `chargebacks-design.md` §5.2, still so at its head `9c2093f1`, plays the same case (5,000,000 paid in, paid out, then charged) and says "That is for the rules of credit balances to prevent". Each text hands it to the other.
13. Row 14 of the table in §9 names only a payout. An accepted take-back opens the same way.
14. §14.2 gives chargebacks one further condition for a take-back. That area asks for two: no debit on the refund, and no ended exchange on its purchase (`CHARGEBACK-117`).
15. Sentences in `world/world-design.md` that now say something false: line 33 (which versions there are), 85 (§16.1 settings "which every other version refuses"), 831 (`unknown_kind` offers lack 16 at version 14), 1288, 1352 and 1369 (reversal and part settings belong to 7 "alone" or to 7 and 9), 1449 ("no other parameters have one"), 1540 ("at version 9 alone"). Also `rules/rules-design.md` line 730, "Only a version 9 stream has a `REFUND`".

**Checks that are too weak**

16. **No check compares the requirement lines with the models.** I changed numbers in requirement lines, in the layout of a slot and in design sections, and `credit_prose.py` noticed one of 16 (§4). The lines have been read against the model by me; nothing will notice when one is changed later.
17. **Three rows of the floor of the set `credits` rest on almost nothing:** `WORLD-650` on 1 payout, `WORLD-647` and `WORLD-649` on 3 each. I confirm the counts. Any change of the generator can empty them, and the author says so. Ask for a second seed or more accounts now.

## 3. The hard places

**(1) The five departures.**
- *(a) Up to one limit of returnable money can be paid out.* This text and the text of payments that can come back agree with each other; the rulings page says none. The texts are right: the loss stays within one limit for each round, and paying none would lock an honest overpayment for up to 60 days. The rulings page is what has to be corrected. On the joined line the held money has to enter the room of `PAYOUT-037` and the invariants VC5, VC6 and VC12, and "a payout causes no late fee" (§7.7) stops being true.
- *(b)* is B3.
- *(c) A credit that arises after an early payout* is paid only when asked for again. This departs from comment 11(a)-2, and the text says so. Asked on Monday 3 January and paid for 8 January, a credit that arises an hour later leaves without a new request on 1 July. Six statements are 151 to 184 days for every starting day of 2028 to 2031, never later than the same day six months on.
- *(d) A take-back takes exactly the refund.* A purchase of 10,000 that was paid, refunded with 12,000 and taken back whole leaves 0 owed; the manual's rule (at most the purchase) would leave the cardholder 2,000. A refund of 10,000 typed for 1,000 needs a take-back and a new refund.
- *(e) The first closed day `d` with `received_day + PAYOUT_DAYS <= d`* is right, also behind missing TICKs (CB56).

**(2) Take-back in every order.** Refused, and right by the rules: three days before its refund (the refund then stands), after a payout of a single cent (the account keeps 50,000 that were refunded by mistake), and half of the amount. Accepted: on a purchase reversed before its charge (0 owed); charged, refunded, reversed late and taken back (40,000 and one late fee of 2,500, as without the refund). A second take-back does nothing. For "as if it never came" see finding 9.

**(3) Business days and terms.** Seven business days always hold at least seven calendar days, so a term of up to 6 pays in time in every calendar; 6 is decided at 00:00 of the seventh day. `PAYOUT_DAYS` 0 and 6 and `PAYOUT_CYCLES` 0, 2 and 255 behave as stated; 255 never pays within a run and equals off.

**(4) The books.** On each of the 74 examples and 800 streams of mine: balance = purchases + late fees + payouts + take-backs − payments − refunds. No difference.

**(5) The 47 misreadings.** I ran all 47 at the head on 36 streams, in two halves. Each shows on at least one stream and breaks at least one example. Two pass every invariant, where the author's page says one: "a payout below 100 cents is not made" (caught by CB49) and "a refund that was taken back still uses up its purchase" (caught by CB38 and CB39). Both are in the table of design §11, so the text itself is complete there; its heading is not right (finding 10). The rarest are seen on 1 or 2 streams of 36: an amount cut to four bytes, a due test that forgets a taken-back refund, and the day of a take-back read from its stamp. The floors of the set `credits` are finding 17.

**(6) The 146 reworded lines.** By script, every one differs from the base in its version bound only; 88 are `[ ]`, 58 `[x]`; no marker changed. The bounds are right in all of them. What is wrong is what is not among them (B1, B2, findings 1 to 3).

**(7) Change of version in mid-year.** Consistent with §3 of `cc/year-change-text` at `79daa218`: a version that brings a slot kind can never be changed into, so version 14 is neither possible nor offered, and `PAYOUT-007` refuses it.

**(8) The neighbours.** See §8.

**(9) Rust.** See §4.

## 4. What I ran

All numbers are mine. The laptop was suspended from 21:43 on 30 December to 11:15 on 31 December. One Python run of the author's (`credit_world.py`) spanned it; I ran it again after the pause, with the same output, line for line. No other run quoted here spanned it.

**My model** (`model/`, Python). It extends my model of version 9 and was written from the design and the lines before I opened the author's code.

| Run | Result |
|---|---|
| 74 examples, value by value, and again with a restart at every barrier | 1,634 values, 0 differences (the author counts 1,946 values; we count cells differently) |
| 400 own streams, seed 1000 | 124,136 records, 26,294 barriers, 2,450 asked payouts of which 152 held something back, 67 aged ones, 1,081 take-backs accepted, 1,509 refused, every one of the six reasons met: 0 violations, 0 differences after a restart |
| 400 more, seed 5000, beside both models of the author | 127,193 records, 27,218 barriers: 0 differences at any TICK or CHECKPOINT |
| 120 vectors | 141,252 records: 0 differences |
| 59 example streams of version 9 at version 14 | equal but for RX2 and RX5, whose dead-letter reason goes from 8 to 11, as the text says |
| 500 streams with and without each taken-back refund | finding 9 |

**How independent are the author's two models?** They are differently built: A walks the steps, B works from sums and a floor under the balance. They have one author, each stands on that author's model of version 9, and the generator, the judge and the invariants all use A. A misreading that the author holds would be in both. That mine agrees with both is therefore worth more than that they agree with each other.

**The author's commands, rerun in a copy.** `examples`, `planted` (18 of 18), `cash`, `payer 60`, `vectors`, `raised` (855, 0 not noticed), `dropped` (448, 0 not noticed), `compare 120 0` (150 streams, 0 differences), `misreadings` (all 47), `credit_world.py`, `credit_world.py attacks` and `credit_prose.py` give what the page says. I did not rerun `compare 120 1000`, `write 120`, or the scripts of versions 4, 5 and 7; the script of version 9 ran out of time in my copy and has no result.

**Errors I planted: 42.**

| Where | Planted | Noticed by |
|---|---|---|
| Model A | 17 | 12 by the examples, 2 by streams only (finding 7), 3 by nothing |
| Prose and requirement lines | 16 | 1 (a row of the mutants) |
| Examples | 9 | 3; the other six change a word or a record without effect |

The three errors in model A that nothing noticed change no result that a stream can reach: a payout made before the due test of the same day, and two bounds that no amount gets to.

What nothing noticed in the prose: 229,600,000 and 5,217,400,000 in §9, a byte offset in §5, the bit of a mark, the five days of HR-C1, the 1,578 cents of §14.2, the number of an example, the range in `PAYOUT-001`, "plus 1" in `PAYOUT-038`, a byte in a slot layout, two numbers in the decision document, "71 credit streams" in the proof design, the marks in `PROOF-1480` and the offers in `WORLD-675`.

**Requirement lines.** 2,998 before, 3,247 now; 249 new, all `[ ]`; no id twice, none lost; every cited id exists; no card network is named in a specs file.

**Rust,** at `8e963b2b` in a clone, under the machine lock, 31 December 12:04:44 to 12:08:04, no suspend: library 826 passed, 2 ignored; `proof-core` 234 passed; `proof-errors` 74 passed, 2 ignored; 0 failed. More is not needed, because no Rust file differs from the base, and only two tests read the design tree: `tests/proof-errors.rs:164` (proof design §6.6) and `tests/proof-core/versions.rs:606` (lines with "scale `release`" in `world-specs.md`). Both are in what I ran. The author's list of Rust places is right and too short. Add, in `gym/card-year/`:

- `src/wire/consts.rs:6` (`RULES_VERSIONS` is a range, 1 to 4), and `src/run/inputs.rs:49-72` (its message says "follows … to …")
- `src/wire/plan.rs:180` and `tests/wire.rs:201-207` (`slot_count_of` has three arguments)
- `src/world/request.rs:9` and `62-64` (the number of mutation kinds, and slices per version), `src/world/gen_tests.rs:197`, `src/world/mutate/tests/payments.rs:216` (what `unknown_kind` offers)
- `oracle/src/state_tests.rs:859`, `tests/run-start.rs:1022`, `1040` and `1354`, `tests/wire.rs:348-385`, `tests/world-params/holds.rs:378` (tests that use a version as an unknown one)

### 4.1 Edge audit of 30 new lines

I took every eighth new line in the order of the files, from the fourth on (`model/edge14.py`), and read each alone, with only the lines it names.

**One real fork in 30:** `PAYOUT-084`, finding 4. `WORLD-688`, finding 5, is a second one that I met outside the sample. `PAYOUT-052` uses "the credit" without naming `PAYOUT-049`, which defines it; I found no second reading that a builder would take in earnest. The other 28 give one result. One in 30 suggests that the 219 lines outside the sample hold a few more; it does not prove a number.

### 4.2 Lines that say several things

A script marked 105 of the 249 new lines as candidates (more than one "shall", three byte positions, two semicolons, six commas or 70 words). I read those of the sample and the ones listed here, not all 105.

- **A slot layout in one line:** `PAYOUT-024`, `PAYOUT-025`, `PAYOUT-026`, `ENGINE-RUN-249`.
- **Several behaviours in one line:** `PAYOUT-038` (six conditions), `PAYOUT-036` (the whole order of a step), `PAYOUT-039`, `PAYOUT-053` and `PAYOUT-057` (four or five writes), `PAYOUT-081` (the form of three kinds of place), `PAYOUT-084` (two invariants), `PAYOUT-087` (six properties), `PAYOUT-071`, `ENGINE-TICK-052`, `WORLD-657`, `PROOF-1433`, `PROOF-1434`, `PROOF-1435`, `PROOF-1463`.

A layout reads better in one line than in ten, and version 9 does the same. `PAYOUT-038`, `PAYOUT-084` and `PAYOUT-087` are worth splitting, because a test that covers half of such a line will mark it done.

### 4.3 Older `[x]` lines without an upper bound

There are 2,016 `[x]` lines at the head. A script (`model/unbounded14.py`) finds 1,740 that name no upper bound: 110 say "N or higher", 1,630 name no version.

| Lines | Covered how |
|---|---|
| 110 "N or higher" | all read, to 330 characters; the rule lines on a close or a due test in full |
| 334 without a version, rules leaf and the operator, TICK and settlement lines of the engine | all read, to 270 characters |
| 473 without a version, engine run lines and world leaf | the 224 that name a version, a kind, a line or a slot read, to 210 characters; 249 not |
| 823 without a version, proof leaf | 83 read: 44 that name a version, a balance or an invariant, and every twentieth of the rest; 740 not |

So 751 of 1,740 were read and 989 were not. False at version 14 are `RULES-STMT-015`, `RULES-WIRE-017`, `RULES-WIRE-020` and `WORLD-100`. All four are confirmed on my model (`model/unbounded_check.py`). `WORLD-127` and `WORLD-304` are of the same kind but do name versions. The invariants among these lines also held on all 800 streams.

## 5. Where the text is silent or says a thing twice

- **Silent:** whether a cardholder may dispute a take-back as a billing error (1026.13). That can reopen what the merchant has just closed.
- **Silent:** what becomes of a dispute when the refund of its purchase is taken back (§8).
- **Double:** the bound below which the settings have no meaning (finding 6), and the slot count of a manifest (`WORLD-100`, `WORLD-586`, `WORLD-658`).
- A request whose pay day lies after the range stays waiting. This is stated (CB45).

## 6. Outside sources

| Statement of the text | Result |
|---|---|
| 1026.11(a) and its comments: credits above one dollar, refund within seven business days of a written request, good-faith effort after six months | confirmed, issue of 22 December 2026 |
| No sentence there about approved purchases that are not charged yet | confirmed: silent. Keeping something back is a departure, and the text says so |
| Comment 25(a)-1 as the source of "two years" for keeping records | not there. The period belongs to 1026.25(a) itself, which I did not read |
| Transaction Processing Rules, 2.11.1 and 2.13: reasons and the one-day term of a take-back | confirmed. 2.13 speaks of the purchase amount "or less"; the text takes the refund's own amount and says that it departs |
| 2.13.2, a hold for a take-back | incomplete: the manual calls the hold temporary and allows it only as far as the law does. Add both |
| That the merchant bears a refused take-back | an inference, and the text calls it one |
| Not cited: 1026.12(e)(2), by which the issuer credits a refund within three business days | belongs beside the terms |

## 7. My view on each fork, for a specialist

1. **The merchant wants a refund back, but the money has been paid out. Who bears it?** The text refuses the take-back in every case. I lean to the other option: refuse only when the account would end above its limit. Both stop the fraud: a refund of 50,000.00 that is paid out and then taken back stays with the merchant either way. With the text's rule an honest merchant loses a duplicate of 300.00 although the cardholder could simply owe it, and one paid-out cent is enough to block a take-back of 500.00. The decision document gives no reason for its choice. Ask the specialist.
2. **A payout is asked for while approved purchases are not charged yet.** The text sets them against the unused limit and keeps back only what goes beyond it. I agree. Paying everything lets the same money leave twice.
3. **What is due after a refund was taken back?** The text leaves the lower amount for that month. I agree: nobody should pay a fee who paid what was asked. The price, a month without a minimum that two people can arrange, is stated and stays within the limit.
4. **A credit that arises after the payout and before the seventh business day** is paid only on a new request. Acceptable because it is stated. A term of 6 instead of 5 days narrows the gap and does not close it.
5. **How much can a merchant take back?** Exactly the refund. Right for a duplicate. Where the refund was larger than the purchase it favours the merchant beyond the manual. A specialist should confirm it.
6. **An account that is not open is not paid.** I agree for now. The regulation knows no such exception, so the version that closes accounts has to decide it again.
7. **A request with nothing to pay ends.** I agree.
8. **Several take-backs of one refund: the first of a day is judged, and after a refusal another may come.** I agree.
9. **Money that can still return: up to one limit is paid.** I agree with the text; the rulings page has to be corrected.
10. **Charges that come after their hold has ended are posted in full.** This is the open hole, and it has no owner. *Once a hold ends or the merchant cancels it, the room is given back and can leave as cash, and the charge that comes all the same is still posted in full.* It has been there since version 4. For one stream a payout turns 0 owed into 5,000,000 owed (CB16). An honest case: a stay of 1,500.00 paid in advance and charged on the 15th day leaves nothing owed; with a payout in between the cardholder has 1,500.00 in hand and owes 1,525.00. Somebody has to be named for it before the area is built.

## 8. For the fix round and the join

I do not block on anything in this section.

**Merchant refunds, final at `cc/v9-text` `0a0e6de1`.**
- Six files conflict: engine design and specs, refunds design, rules design, world design and specs.
- **The ids `WORLD-624` and `ENGINE-TICK-048`, `049` are now taken by version 9.** This branch has to move its own.
- The surplus rule stands and nothing in this text contradicts it. `REFUND-083`, *left after refunds*, is new there and sums the credited refunds. Its design says that a refund taken back is no longer in that sum. This text agrees for `T` and `T_new` (`PAYOUT-043`) and does not yet name the new figure. Add it to that line.
- In the table of held bytes of `rules-design.md` take the version of `cc/v9-text`: REFUND `28..32` is held for chargebacks. This branch still says disputes.

**Disputes, `cc/v11-text` `da318e69`** (its round on `DISP-138` does not touch this area).
- RD3 with its 80,000 stands: 150,000 less a refund of 40,000 less a claim of 30,000. What it becomes when that refund is taken back before the due day follows from §14.2 here: 120,000 for the full balance, while the lower figure goes on counting in the test of the minimum. Neither text works the case; one example in the joined text should.
- In RD4 a claim finds nothing left and ends. When the refund is then taken back, the cardholder owes the 100,000 again and the claim is gone. Say that it has to be made again, or that the take-back reopens it.
- A refund that took a surplus off a credit granted in a dispute has to give it back when it is taken back. With 60,000 posted, 30,000 credited and 40,000 refunded, 10,000 are debited; without giving them back the cardholder is left with 20,000 instead of 30,000. Chargebacks refuses the take-back of a refund with a debit. The two have to agree.
- **VC12 (`PAYOUT-092`) becomes false.** It allows payouts up to payments and refunds. A credit granted in a dispute can be paid out as well.

**The statement, final at `cc/statement-text` `eeabad44`.**
- `statement-design.md` §13 calls "merchant refunds and refunds of a credit balance" further credits on the page. A payout is a debit, and so is a take-back (`PAYOUT-068`, `PAYOUT-065`). That sentence has to change there.
- A late fee given back can put an account in credit (`PAGE-049`), and this credit can be paid out. That is one more term for VC12, and for the equation of the statement in `PAYOUT-065`.

**Allotted bytes.** Kinds of authorization has dropped the announcement of a refund, so REFUND `20..28` and `60..64` are no longer contested. The text uses them exactly as allotted: the time and the amount of the take-back in `20..28`, its day in `60..64`, with byte `1` for the reason and byte `51` for the cycle. It leaves `28..32` free for chargebacks and byte `2` for acquirers. Record kinds 14 and 15 and the version number are used as allotted.

**A lowered credit limit, `cc/changes-text` `e416ff03`.** My prompt expected that text to pay a credit out when an account closes. It pays nothing out and closes no account. It asks that a payout be the lesser of the credit and the room plus an allowance for holds that were within the old limit. This text states the problem in §14.2 and not the allowance. Two examples there disagree with it: L21 (5,000 paid there, 0 here) and L22 (100,000 there, 0 here). `PAYOUT-049` needs the allowance on the joined line.

**Chargebacks, `cc/cb-text`,** has to say whether it closes the hole of fork 10. Finding 14 is the other point. **Acquirers, `cc/acq-text`:** consistent; the position moves in the step of the take-back.

**Numbers that collide on nearly every branch:** requirement ids from `WORLD-624`, `PROOF-1430`, `ENGINE-RUN-244`, `ENGINE-TICK-048`, `ENGINE-SETTLE-101` and `ENGINE-OPS-095` (between 1 and 131 shared ids for each branch); properties W25 (acquirers, disputes, chargebacks, interest line) and W26 (chargebacks); mutation kinds from 80; draw concerns 17 and 18; stream ranks 9 and 10; world design §17, proof design §19, engine design §13. Every area also puts its first slot directly behind the REFUND slots, so the formula of `PAYOUT-009` and `Y` move at each join. The names `PAYOUT-*`, `payout_*`, VC1 to VC12 and HR-C1 to HR-C12 are claimed by nobody else.

## 9. What I did not verify

- 989 of the older `[x]` lines without an upper bound (§4.3), most of the 105 candidates of §4.2 as to whether they should be split, and 219 new lines by the edge audit. I read all new lines when I built my model, but not each one alone.
- 1026.25(a) itself, state law on unclaimed money, and what a bank does in practice.
- The figures of the hole for another credit than 5,000,000.
- That the Rust generator will reach the floors of the set `credits`. Only the Python one exists.
- Anything about speed or memory of a full scan with PAYOUT slots.
- The other areas' texts beyond the places where they touch this one. The heads of chargebacks (`9c2093f1`) and acquirers (`aabfb6c0`) moved while I worked; I compared numbers with the heads of 30 December, and checked only findings 12 and 14 against the new head of chargebacks.
