# Rules version 24, an account that changes during the year: inspection of the text

Branch `cc/changes-text`, `8836746e..e416ff03`, seven commits, read in the worktree on 30 and 31 December 2026 without changing it. My model, streams and scripts are in `model/` beside this page; its version 24 part was written from the text before I opened the author's, and the part below version 24 is that of the version 7 inspector.

**DO NOT MERGE.** Code lanes should not start from this text as it is. Three things have to change first, each in one or two lines. No rule of version 24 and no stated value is wrong: my model equals all 64 examples, all 160 vectors and both of the author's models on 2,400 random streams of my own.

The order given to me describes a text that closes accounts and pays credit balances out. This one does neither. It changes the credit limit and the request limit, and closing stays out by the rulings page and by `NEVER.md`. What was asked about closing is answered below for a limit of 0, the nearest thing there is.

## Blocking

**1. A paragraph of the requirement lines still says that a count above the limit cannot happen, and lets a program stop there.**

- Place: `rules/mid-year-rule-specs.md`, line 13, *Tables outside the rules*: "No stream brings `AUTH.cycle_requests` above `AUTH.request_limit`. No `LIMIT` line about an `AUTH_DECIDE` applies to one that finds such a table: a program may stop there."
- What is wrong: at version 24 an ordinary stream does this. In the text's own example R1 the limit is lowered to 5 when 7 requests are counted. `CHANGE-043` then says what the limit test writes, but the answer to the cardholder, response code 5, stands only in `LIMIT-028`, and this paragraph switches that line off. A builder who reads the lines alone may let the program stop on the first cut of a request limit. The oracle is written from exactly these files.
- How known: the paragraph is not in the diff. The author saw the same sentence in the engine leaf and bounded it there (`ENGINE-OPS-060`, "where `R` is 23 or lower"). In my 2,400 streams 188 requests met such a table. The joined line (`cc/line`) carries the paragraph unchanged.
- Smallest change: begin the paragraph with "Where `R` is 23 or lower,". The bullet "A table no stream produces" in `engine/engine-design.md` §3.5 needs the same words.

**2. A floor asks for something that the stream it is asked of does not contain.**

- Place: `proof/proof-specs.md`, `PROOF-1384`, last part: `hostile-changes` shall hold "an approval of a request that was overtaken by a later one of an account without a limit by a change".
- What is wrong: such an approval needs two requests of one account in one window, exchanged, while the limit is removed. The set `changes` has 6,376 targets for `swap_messages`. In 46 of them both messages are requests of one window under a removed limit, and only 8 of these give the approval when exchanged. `PROOF-1382` exchanges six. The chance that the floor is met is below 1 in 100.
- How known: measured on the author's own generator with the kinds 69 to 73 and 5 six times each and 74 to 79 once each, 30 drawings. The three other parts of the floor were met in all 30 (on average 4, 6 and 9 changes). This part was met in none. Of the other old kinds only `request_number_beyond_log` could add one; it is applied once, to one of about 3,600 requests. I did not play it.
- The author says that the floor was not measured. A code lane would find it red and would have to weaken a proof line on its own.
- Smallest change: end the line after "one with bit 1 of `legs` set". Example R9, which `attack oracle` runs at every scale, states the case already.

**3. Inherited from version 7: no line sets the start of an approval's term from version 7 on.**

- Place: `SETTLE-047` ends at 6 and nothing in this branch replaces its half on the confirm rule. The base has been repaired since: `LIFE-117` on `cc/v7-text` at `de7851bc`, worded for "7 or higher", so it holds for 24 without a change.
- Smallest change: merge `cc/v7-text`. I tried the merge without a working tree: one conflict, in `world/world-design.md`.

## Not blocking

**4. The payout rule that §12 hands to the credit-balance area gives the result that the decision rejects.** This is the most important of the rest. It has to be settled before versions 14 and 24 are joined, but no code of version 24 builds it.

- Places: `rules/account-changes-design.md` §12, row *Credit balance*; `decisions/account-changes.md`, element 5, third case.
- The decision rejects "every cut is ignored" because, after a cut to 10,000, a credit of 50,000 and new approvals of 60,000, it "pays 50,000 and owes 60,000 on a limit of 10,000". The chosen rule, it says, pays 0.
- That is true only when nothing was on hold at the cut. Let 60,000 have been on hold and be reversed afterwards. The open holds now are 60,000, `held_before` is 60,000, the old limit less the new one is 90,000, so the allowance is 60,000 and 50,000 are paid. The account owes 60,000 on a limit of 10,000. Played on my model (`payout.py`).
- Why: the rule takes the least of two sums of holds and cannot tell whether they are the same holds. For the longest life of a hold after a cut, cardholder and merchant together get up to the old limit back.
- Smallest change that is right: count the open holds of approvals that were requested before the cut. The step knows them by number: every approval below `AUTH.window_next` at that step. Two of the four reserved bytes `60..64` of the CHANGE slot can keep that number, and no other slot is touched. If nothing is to be stored, the text has to say what the rule admits.

**5. Neither version 14 nor version 24 has a line for the payout after a cut.** `cc/v14-text` (credit balance design §14.2) names the case and says that 1026.11(a)(2) "knows no such reason", without a rule for it; what it hands to "that area" is a closed account, which this text leaves out. This text writes its rule as a need on version 14. Version 24 is the last on the line, so nobody comes after it to write the line. Compared line by line:

| Line of `cc/v14-text` | After a cut |
|---|---|
| `PAYOUT-037`, §7.5: the room is measured by the limit in force | pays 0 in L21 and L22, where version 24 wants 5,000 and 100,000 |
| `PAYOUT-085` (VC5): after an asked payout the balance is the lesser of 0 and limit less holds | broken by the 5,000 of L21 |
| `PAYOUT-089` (VC9): what is owed and held beyond the limit is at most what flagged approvals posted, plus late fees | **broken by any cut below debt and holds, without a payout** (L3: 80,000 on a limit of 70,000, nothing flagged) |

The requirement line belongs to version 24 and has to be written at the join. The text should say that it owes one.

**6. Three more lines of other versions become false after a cut, and §12 does not name them.**

- `STANDIN-129` (`cc/standin2-text`, version 17) refuses a late answer when the request limit is "equal to" the count. In R1 the count is 7 and the limit 5, so the late answer would be confirmed. This is the misreading that `CHANGE-043` exists to prevent.
- `PAY-078` (`cc/pay-text`, version 15) bounds debt and holds by the limit times one more than the number of returned payments. L3 breaks it. §12 says of payments that none of their rules reads a limit; that is true of version 2 and not of 15.
- `CHARGEBACK-044` (`cc/cb-text`, version 23) asks whether a late charge fits the open-to-buy as the step found it. After a cut it can stop fitting, and the charge can go back to the merchant because the issuer lowered a limit. §12 has no row for chargebacks. A sentence is enough: only an account that is not in good standing is affected.

**7. A cheap invariant catches both programs that pass all the others.** `held_before` stands beside the sum it was copied from until the next step. So: of two images whose `WORLD.windows_settled` differs by one, the later one clean, every change of kind 1 that is `APPLIED` in the later and was not in the earlier has `held_before = LEDGER.confirmed_holds`. It needs no ingress. On 69 random streams it was silent on the right program and found "the holds before the step" on 4 and "for a cut only" on 3; it could judge 37 of 151 changes there. The set `changes` has one step and one barrier a day, so there it judges every change. It is silent on L17 and L15, so `PROOF-1412` stays true. §11 of the design says that "only a comparison with a second program" shows this value; that would have to change.

**8. The reason for the place of `held_before` holds only for one operator.** `engine/engine-design.md` §12.6 puts it at `40..48` because ownership verification could not see `card.issuer` write to `16..24`. But `40..48` is the mask of `card.limit`, and a mask holds on every kind of slot (§3). The guard against `card.limit` is `ENGINE-OPS-064` with `OPS-095`, and the text should say so. On the joined line the reason goes altogether: from version 12 on `card.network` owns `48..56` and `card.issuer` `56..64`, so every byte of a CHANGE slot lies in some operator's mask, `state`, `day` and `old_value` too. The place can stay; what guards it is the test that calls each operator directly.

**9. A sentence on `change_number_ahead` is wrong or cannot be understood.** `world/world-design.md` §16.5: the change three numbers ahead is refused "unless a change that stands above it is taken as well". Changes are judged in ascending number, so one with a higher number never helps it. What helps is the change with the next number, one or two places below it, in the same window. No line depends on it.

**10. `CHANGE-038` forbids what `CHANGE-041` asks for.** The first says that a step shall change "for" the changes no byte of the AUTH slot but 24 to 27 and 40 to 41. The second makes the same step compute `open_to_buy`, bytes 8 to 15, from the new limit. A test built from the first line alone, one table with the change and one without, fails on a right program. Smallest change: add "and, through `CHANGE-041`, 8 to 15".

**11. `SETTLE-011` is loose at version 24.** It is `[x]`, names no version, and says that the effect of a data record on other slots is visible "at the next effective TICK". A change for an account that is not open waits longer (O1 to O3). The line was loose before: a `CLEARING` read before its `AUTH_RECORD` waits too. Smallest change: "not before the next effective TICK".

**12. Most stated numbers in the lines and the design are guarded by nothing.** See the planted errors: a wrong bound in `CHANGE-031`, a wrong greatest limit in `CHANGE-014`, a wrong known CRC and a wrong clause of the regulation all pass every script of the author.

## The hard places

**Numbers, gaps, places.** My generator sends changes late, twice, with two contents, out of order, with one, two, three and more numbers missing, before the opening, in the millisecond of a purchase, and beyond the range. The bound and the number of places decide on one record:

| Stream | Bound 1 | **Bound 2** | Bound 3 |
|---|---|---|---|
| Limit 100,000; change 2 alone, a cut to 50,000; then a purchase of 80,000 | refused, approved | **applied, declined** | applied, declined |
| The same with change 3 alone | refused, approved | **refused, approved** | applied, declined |

So a smaller bound leaves the issuer with 50,000 more at risk after two lost messages, and for a raise takes 50,000 from the cardholder. A greater one believes a wrong number sooner. With `Q` places the first number that is a dead letter is `Q`. With 7, 8 and 9 places nine cuts of 5,000 from 90,000 on end at 60,000, 55,000 and 50,000. After the last place is used, neither a cut nor a raise is possible for the rest of the run, and the dead letter is the only sign. Example N1 to N22 cover both.

**A refused change stays refused.** Limit 100,000. Change 3 arrives first, then 0, 1 and 2 with 90,000, 80,000 and 70,000. When change 3 is a cut to 50,000, the text ends at 70,000 and approves a purchase of 60,000. If it were judged again, the limit would be 50,000 and the purchase declined. When it is a raise to 150,000, the text gives 70,000 and the other reading 150,000. An issuer expects the highest number to hold, so in both cases the text is against what a reader expects first. It says so without a second reading: §6, `CHANGE-031` ("waiting changes"), `CHANGE-040` and N9. `run` and `report changes` show the refusal, so the issuer can find out.

**A lowered limit.** `cycle_requests < request_limit` is stated in `CHANGE-043` and in engine §12.1. The other quantities that only grew are found: VL2, VL4 and VL5 have a form of their own, and `open_to_buy` may be below 0. Nothing else in versions 1 to 7 rests on a limit that never falls, apart from finding 1. A change between a request and the step is decided as written: the old limit holds. Minimum payment, due test, late fee and statement do not read the limit (played: limit 0, 60,000 owed, minimum 2,500, then a late fee of 2,500 and a minimum of 3,125).

**Closing.** There is none, so no purchase, refund or interest can follow it. With a limit of 0 the approvals of before are charged in full, payments are taken, statements go on, and a cardholder in credit can spend the credit (L12, L13). A close of a cycle and a change in one step are ordered: the close first (R13).

**Versions 7 and 24.** *Eligible* is a pair of runs of one stream in which no data record is addressed to a CHANGE slot and version 24 accepts no `LIMIT_SET` of 65,535 (`CHANGE-044`). I made 900 pairs with seeds of my own: 831 eligible, and all 831 give the same egress, the same dead letters and the same slots at each of 26,570 barriers, byte for byte. In 393 of them version 7 and version 24 dead-letter a record of kind 21 alike. Of the 69 others 43 differ.

**The year change.** `cc/year-change-text` at `79daa218` calls a change of version possible under five conditions and offered only with a comparison. Version 24 fails the first (new slots) and, with `Q = 0`, the fourth (a stored 65,535 changes its meaning). Design §9 gives both reasons, and the refusal agrees with that text.

**Other areas: the case that most needs a rule, and whether this text has a sentence.**

| Area | Case | Sentence here |
|---|---|---|
| Openings (18) | A cut waits for an account that opens and spends in one window: the purchase is decided by the limit of the opening | yes, §12 and `CHANGE-028` |
| Second rate (16) | none; no rule there reads a limit, and there is no penalty rate | yes, and it is right |
| Payments completed (15) | A payment returns after a cut: debt above `PAY-078` | **no** (finding 6) |
| Disputes (11) | none that I found; no line there reads a limit | yes |
| Chargebacks (23) | A late charge that fitted before the cut | **no** (finding 6) |
| Statement completeness (22) | none; a fee credit raises the room by the limit in force (`PAGE-048`) | yes |
| Credit balance (14) | A payout after a cut | a need, but see 4 and 5 |
| Stand-in completed (17) | A late answer with the count above the limit | the fact, not the line (finding 6) |

## Forks: my view, for a specialist

1. **Two missing numbers.** Agree, as a labelled guess. Its price falls on whoever the change was good for; the case above says how much.
2. **Eight places.** Agree. An issuer that moves both limits every quarter uses all eight, so a user of this version has to set `Q`. The text should give that sentence.
3. **A refused change stays refused.** Agree, less firmly. The usual expectation is the other one. What decides for me is that the number is visible in the table and that the issuer can send its value again under a new number. The author's page says that the limit stays "until the issuer repeats one of 1 to 3"; that repeats 1, and the 80,000 of change 4 still do not hold.
4. **A cut below what is owed.** Agree. 1026.56(b)(2) supports it.
5. **At the next step.** Agree.
6. **Payout after a cut.** Agree with the aim, not with the formula (finding 4). A specialist should also be asked whether a hold may delay a refund at all; comment 11(a)-2 speaks of debits.
7. **65,535 means no limit, whoever wrote it.** Agree. The slot cannot say who wrote it.
8. **No letter after a cut.** Agree as a stated omission.

## Outside sources

Read by me in the eCFR issue of 2026-12-22. The hashes of 1026.9, 1026.51, 1026.56, 1002.2 and 1002.9 are those of `card-year-design.md` §8.2.

- **Confirmed**: 1026.9(c)(2)(vi); comment 9(c)(2)(v)-1.i; 1026.56(b)(2) and its comment 1; 1026.51(a)(1)(i); 1026.52(a)(2)(i); comment 52(a)(1)-3.ii; 1026.11(a)(2) and comment 11(a)-2; 1026.55(b)(2) and (b)(4); 1002.2(c); 1002.9(a)(1)(iii).
- **Confirmed with a nuance**: 1026.52(a)(1) speaks of 25% of the limit in effect when the account is opened; the design says "of the credit limit". 1002.2(c)(2) excludes an action for inactivity, default or delinquency; "with exceptions" covers it.
- **Not named**: 1026.9(g)(4), the notice before a penalty rate after a lowered limit, the sister of (c)(2)(vi). Nothing follows, since there is no penalty rate.
- **Contradicted**: none.

## What I ran

| What | Result |
|---|---|
| My model on the 64 examples, also with a restart at every barrier | 1,849 values, no difference; both known CRCs right; no invariant broken |
| My model on the author's 160 vectors | 77,402 records, no difference |
| My 2,400 streams on my model and both of the author's | 466,602 records, 69,001 barriers, no difference in a table, in egress or in dead letters; no invariant broken |
| What stood in them | 3,548 credit limits and 2,488 request limits applied, 1,389 changes overtaken, 2,130 refused, 1,530 places with two contents, 1,211 changes before the opening, 188 requests with the count above the limit, 1,356 cuts that leave nothing |
| Versions 7 and 24 on my 900 pairs | 831 eligible, all equal |
| My 400 streams with the changes dealt out in other orders | no fault |
| Author: `examples`, `planted`, `raised`, `vectors` | 64 of 64 (2,012 values); 11 of 11; 1,356 numbers raised by one, all noticed; vectors equal |
| Author: `compare 300 5000` | 375 streams, 128,105 records, no difference, no violation |
| Author: `order 150` | 614 orders compared, no fault |
| Author: `misreadings 200` | 55 of 55 shown by a stream and by an example; the same 2 pass every invariant |
| Author: `changes_prose`, `changes_world`, `changes_world attacks` | pass; the set `changes` has the counts and the eight floors of the author's page; the kinds 69 to 79 break what the table says |
| The table of mutants in `proof-design.md` §18.7 | 51 rows. In 50 the named example breaks the mutant; the last, a program that remembers across a restart, cannot be played on a model |
| Requirement lines and section references, by script | as in the sections below; 255 references, all lead somewhere |
| Rust at the head, once, under the machine lock: `cargo test -p nc-gym-card --lib --test proof-core --test proof-errors` | 826, 234 and 74 passed, none failed, 4 ignored; 31 December, 12:43 to 12:46, after the suspend |

All Python runs ended before the laptop was suspended at 21:43 on 30 December, or began after it.

## Planted errors

44 of my own, one at a time: 15 in one model, 1 in the other, 5 in both alike, 23 in the documents. Each was offered to the author's `examples` and `compare` (20 streams, then 300 where nothing noticed), or to the scripts that read documents. Without a plant all are silent. `lines_check` and `sections_check` were run with a fixed hash seed, because the first prints a set in changing order.

**In the models**

- 20 of 21 are noticed.
- 11 are noticed by an example, all of them but one (`m21`, a change of an account opened in the same window waits a step) by the first 20 streams as well.
- Three are noticed by the first 20 streams and by no example: the stored second rounded up, 65,534 read as "no limit", and a dead letter with the wrong bytes.
- One is noticed on a single stream of the 20 and by no example: a contradiction of a *refused* change leaves no mark.
- Five need more than 20 streams and no example shows them: the empty places are not counted afresh after a change of the other kind; places above 8 are never judged; the last step of the range judges nothing; a change at the last instant of the range is accepted; one at the first instant is refused. A sentence with an example for each would help the oracle, which is written from the examples: the text has no example with `Q` above 8 that is judged, and none at either end of the range.
- One is not an error after all: the greatest number taken, counted over applied changes only. The greatest number taken in an account is always applied, because nothing of its kind stands above it.

The two silent programs of the author, `held_before` "before the step" and "for a cut only", are finding 7.

**In the documents: 5 of 23 are noticed.** Noticed were a wrong value in example L3 (by both models), a line marked `[x]`, a cited line that does not exist, a cited section that does not exist, and a changed list of numbers in design §6.2 (by `changes_prose`, which reads it).

Nothing noticed the other 18:

- *Examples:* the time of a record moved inside its window; three wrong words in the sentences below N4 and N9.
- *Requirement lines:* "more than 3" for "more than 2" in `CHANGE-031`; 9,999,999 for 99,999,999 in `CHANGE-014`; one digit of a known CRC; `S / DAY_NS` for `(S − 1) / DAY_NS` in `CHANGE-035`.
- *Design:* the bound in HR-G3; the offset of `held_before`; 30 days of notice for 45; a wrong clause of 1026.9; the greatest amount in dollars; the allowance of L21; changes judged before the closed days instead of after them.
- *Other leaves:* the example named for a mutant; `cut_permille` of the set `changes`; the constant for "no limit".

So the lines, from which the oracle is written, are guarded by reading alone. The smallest help is a script that reads the known CRCs, the four ranges and the bound out of the lines and compares them with the models.

## What the author's two models share

No code: `changes_a` stands on the chain of A models down to version 1 and `changes_b` on that of the B models. The new parts are written in two ways, a list with a filter and one walk with a counter. They share the author, the stream generator (which drives model A) and the reader of the examples, which builds its records with model A. An error made in both is therefore found by the worked examples alone; the plants marked "both" test that.

## Allotment

By script over the 2,527 added lines: record kind 21, slot kind CHANGE, the run parameter `Q`, and nothing else. No response code, no reason code, no byte of AUTH, LEDGER, STATEMENT or APPROVAL, and LEDGER `30..32` untouched. The other four settings are the generator's.

## Requirement lines

2,762 before, 2,958 now, 196 new. All new ones are `[ ]` with one "shall", every one is cited, no id is lost or doubled, no marker moved. 136 old lines are reworded, 69 of them `[x]`: each is a list of versions made longer or an end set at 23, and each keeps its marker by the rule of the preamble. I read all of them.

## Edge audit

I drew 30 of the 196 new lines with a fixed seed (`edge30.py`) and read each as a builder who has only that line and those it names. 29 build one way. One is a real contradiction, `CHANGE-038` with `CHANGE-041` (finding 10). Outside the sample, `CHANGE-043` leaves the response code to `LIMIT-028`, which is finding 1.

By script and reading over all 196, these state more than one behaviour or carry a list, and are split or point to a table if the rule is kept strictly:

- Layouts and lists of values: `CHANGE-020`, `WORLD-549`, `WORLD-572`, `WORLD-605`, `PROOF-1379`.
- Several conditions or behaviours in one line: `CHANGE-046` (nine conditions of VG1), `CHANGE-053` (two bounds), `CHANGE-056` (what is judged and what is skipped), `CHANGE-036` and `CHANGE-043` (two or three writes), `WORLD-562` (time and number), `WORLD-564` and `WORLD-565` (three cases each), `PROOF-1384` (four floors), `PROOF-1396`, `PROOF-1401`, `PROOF-1414`, `PROOF-1419`.

The base has lines of both sorts (`WIRE-104`, `WIRE-114`), so this is the house style and no fault of this branch alone.

## Older `[x]` lines that name no upper version

There are 2,016 `[x]` lines at the head. 1,756 name no version or are open upwards.

- By script: 427 of them mention a limit, a slot kind, a record kind, a version, the open-to-buy or a table.
- By reading: I read the opening part (260 to 520 characters) of 217 of the 276 rules, operator and settlement lines among these, and of 45 of the 150 proof, world and run lines, those that speak of limits, kinds or slot counts. I did not read the rest of the 427, nor the other 1,329.
- By my model: the old invariants hold on every table of my 2,400 streams, in the version 24 form where the text gives one.
- Result: one line, `SETTLE-011` (finding 11). The false statement of finding 1 is no line but a paragraph above lines, so a search over lines misses it.

## Merge collisions

- `cc/v7-text` at `de7851bc`: one conflict, `world/world-design.md`. `cc/openings-text` as it stood on 30 December: eleven files.
- As of 30 December, ids taken twice against the base: openings 109, payments, second rate, disputes, chargebacks and statement 131 each, credit balance 136, year change 76, stand-in completed 120. `CHANGE-…`, VG and HR-G are free. The renumbering of `out/vfinal/join/` covers them.
- **`unknown_kind` offers 22.** Record kind 22 belongs to version 22, which stands below 24 on the joined line. The number has to move, and the lists "1 to 6, 8 and 21" with it (`WORLD-598`, `WORLD-614`, `LIFE-051`).
- **Versions as a range.** The text turns `RULES_VERSIONS` into a list. In the program: `src/wire/consts.rs:6` (`1..=4`), `src/wire/plan.rs:245`, `src/run/inputs.rs:49`, `:55` (the message "follows {start} to {end}") and `:72`; `src/world/params.rs:547` and `:613` ("none of 1, 2, 3 and 4"); in the oracle `src/plan.rs:47` (`1..=5`). `src/settle/settlement.rs` compares with `>=`, which is right for a list. `src/proof/check.rs`, `digest.rs`, `report_cmd.rs` and `rundir.rs` ask for `== 2` in a dozen places, which is not a range but the same trap. In tests: `tests/world-check.rs:216` (`1..=4` as the known record kinds), `tests/world-params/pay.rs:522`, `:525`, `:762` and `tests/world-check/payments.rs:121`. In the text: `8 ..= 23` in `ENGINE-RUN-231`. In the models: `min(R, 7)` and `KNOWN`.
- `slot_count` grows behind the approvals, so every version that adds slots moves each CHANGE slot number in the examples.

## For the fix round and the join

None of this blocks.

- **Openings (18), `10ed4274`.** `AUTH 46..48` is `stated_day` now. This text writes neither byte: `CHANGE-038` names 24 to 27 and 40 to 41, and `CHANGE-042` leaves "bytes 40 to 47" alone for an `AUTH_DECIDE`, which stays true. It changes no cycle day, so the first statement day does not move. An account is found and its waiting changes are judged in one step; `CHANGE.day` is the last day of the window, so it never lies before the opening day. To change at the join: V13 and the AUTH layout of version 24 must leave 46 and 47 out.
- **Card numbers (21) and tokens (12), `cc/line`.** This text changes no card number and closes no account, and it touches no byte of AUTH `48..64`. A limit stays with the account whatever token or number asks. `ENTRY-019` (version 20) lets a stolen request keep its place in the count; that agrees with `CHANGE-043`. The masks are in finding 8.
- **Kinds of authorization (13), `e26ff640`.** `LIFE-140` approves a request of amount 0 also with a negative open-to-buy, so an account whose limit was cut below its debt still passes a card check. The two agree. `LIFE-140` names `LIMIT-020` to `LIMIT-023` as the ways to be within the limit; at version 24 `CHANGE-042` is one more and has to be named.
- **Statement text (22), `eeabad44`, and disputes (11), `df5829d6`.** Neither has a new line that reads a limit, but `PAGE-048`, which takes the limit in force.

## Rust tests that read documents

`tests/proof-errors.rs:164` and `tests/proof-core/versions.rs:606`, as the author says. My search for reads of `docs/` in `src`, `tests` and `oracle` found no other. The two programs they stand in, `proof-errors` and `proof-core`, pass at the head.

## Not verified

- No Rust of version 24 exists, so nothing here says that the engine part can be built as written. I read the engine leaf; I did not try it.
- The floor of `PROOF-1384` was measured without the mutation kinds 1 to 68 other than 5.
- The scales `release` and `long`, and every number that the text itself calls unmeasured.
- The rest of the older `[x]` lines, as said above.
- Whether the 45 days and the notices are what an issuer does in practice. That is for the specialist.
- The Mastercard text was not needed: this branch cites none of it.
- The joined line was read at the places named above only. I ran nothing on it.
- Trying the merges with `git merge-tree --write-tree` left some unreferenced objects in the canonical repository. No branch and no tree changed.

# Second look

Head `68cf9246`, two commits after `e416ff03`, read on 31 December 2026. This section is about what changed and does not repeat the first.

**MERGE.** The blocking points are met. No rule, example, vector or model changed, and I found no wrong value in the lines. Two things go with the merge:

- Code of version 24 starts from the joined line, not from this branch alone, because `LIFE-117` is missing here. `cc/line` and `cc/v7-text` have it.
- The payout fork is decided before the CHANGE slot is coded. The reading I would take needs two bytes of that slot.

## 1. The blocking points

- **The paragraph in `mid-year-rule-specs.md`: accepted.** It is bounded to `R` 23 or lower. For 24 it says that every `LIMIT` line applies, with `CHANGE-043` in the place of `LIMIT-024`. That is the right line: `LIMIT-024` speaks of a count equal to the limit, `CHANGE-043` of one above it, and `LIMIT-028` now gives response code 5.
- **`PROOF-1384`: accepted.** Dropping the part is right, and R9 states the case. One number is wrong: `proof-design.md` says "8 of the 6,986 exchanges that `swap_messages` can make". That kind takes requests and clearings only (`world-design.md` §8.3), and these give 6,376. Counted over every kind of message I get 6,985. The chance stays below 1 in 100. Smallest change: 6,376.
- **`LIFE-117`: the list is right.** On my model a program that never starts the term fails L5, L17 and R13. One that starts it a day late fails L5 and R1. One that starts it an hour late, or at the second of the request, fails no example of version 24. So these examples guard the line only roughly.

## 2. Lines

33 lines changed, 12 of them new. No id is lost and no marker moved; each has one "shall".

- By script: the 29 fields that these lines give with a type and a byte agree with the layouts of my own model (`layout2.py`).
- By reading, each of the 33: one reading each. The eight splits keep everything the old lines said. `CHANGE-038` names bytes 8 to 15 and no longer contradicts `CHANGE-041`. `PROOF-1409` and `CHANGE-060` now name the same slot.
- `SETTLE-011` and `WORLD-304` are right as reworded.

## 3. Planted errors in documents

- **My 23: 22 are noticed**, as the author says. I planted them again with my own script. The clause of the regulation needed a new anchor, since that row was reworded. The one left, e02, changes no stated value.
- **Five new ones: none is noticed.** `state` 2 for 3 in `PROOF-1421`; `16..60` for `16..64` in `ENGINE-OPS-095`; `LIMIT-023` for `LIMIT-024` in the new paragraph of point 1; changes numbered from 1 in `WORLD-616`; 40,000 for 50,000 paid in the open case of design §12.

The new script guards the `CHANGE` lines and the tables well. Numbers in the engine, world and proof lines, in the mid-year paragraph and in the text about the fork are guarded by reading alone. The author says this of the engine, world and proof lines. Not blocking.

## 4. Older lines

- 40 `[x]` lines of the proof leaf, drawn with seed 68 from 840 that carry no upper bound by my pattern. I read the first 520 characters of each, which is the whole of all but one (`PROOF-1009`). None is false at version 24.
- The author's `old_lines_v24.py`, run again: 259 lines without a bound, 8,444,579 tests, none broken. Both control lines in their old words break, as they should. I did not check its predicates one by one.

## 5. The payout fork

The fork is stated fairly, and its amounts are right where I checked them: I ran the author's script on 150 streams and the set `changes`, and worked the three small cases again. The case against "refuse while over the limit" is right: when the payout is asked for, the account stands exactly at its limit, so that rule lets the 50,000 go. Only a rule that looks at the account *after* the payout closes it, and that is reading 3, which keeps back the cardholder's own 5,000 in L21. Two things are missing from the statement. The fault is not confined to hostile streams: in the well-formed set `changes` readings 1 and 4 differ in 2 of 155 questions, by 14,870 cents. And the choice cannot wait for the join of the payout rule, because version 24 is the last, its slot has the room now, and a byte added after its code exists changes a finished layout. I would put reading 4 first (only holds approved before the cut count): it alone pays L21 in full and lends nothing on new purchases. Reading 1, pay as today, is a sound second and what I would take if no byte is to be stored. Its error favours the cardholder, never exceeds the old limit, and ends when a hold from before the cut could no longer be alive. If the owner has not decided when coding starts, store the two bytes anyway: that costs one field and its lines, and both readings stay open. The question whether a hold may delay a refund at all still goes to a specialist first.

## 6. What I ran at the new head

| What | Result |
|---|---|
| My model on the 64 examples, also with a restart at every barrier | 1,849 values, no difference; both known CRCs right |
| My model on the 160 vectors | 77,402 records, no difference |
| 200 new streams (seeds from 70,000) on my model and both of the author's | 38,934 records, 5,772 barriers, no difference, no invariant broken |
| The author's `changes_values`, `raise`, `changes_prose`, `lines_check`, `sections_check` | right; 409 numbers raised, all noticed |

No Rust was run. Two Rust tests read these documents. The table of `proof-design.md` and the lines of `world-specs.md` that they read are the same at both commits.

Not verified: the author's reading of all 1,785 older lines; the cost table over 1,000 streams, of which I ran 150; the list of what moved for the join, beyond what the first look covers.

# Third look

Head `495d6b45`, one commit after `68cf9246`, read on 31 December 2026. A rule changed, so I built it into my model from the text, in `model/model3/`, before I compared.

**MERGE.** The payout rule has one reading, and my model gives every stated value. The coordinator's condition to stop is not met: version 24 refuses nothing that version 14 alone would pay. The conditions of the second look stand, except the payout fork, which is taken.

## 1. The rule

`CHANGE-070`: the payout limit is the least of the greatest limit the account has had and, for each applied change of the credit limit, the greatest limit since it plus what is still held of the requests from before it, at most `held_before`.

- **One reading.** The line names every field, which changes count and what "since" is (the changes with a higher number). Three cuts and a cut with a raise follow from the same words.
- **Layout.** `next_request` is a `u16` at bytes 60 and 61. Only the step that applies a change of the credit limit writes it, with `AUTH.window_next`. Requests are numbered below `N`, at most 2,047, so it never comes near the end of its range. A request in the window of the change counts as old; that is right, since the old limit decided it. Bytes 62 and 63 stay reserved, and `CHANGE-020`, `-038`, `LIMIT-042`, `INV-013` and `ENGINE-RUN-240` agree on it.
- **Lines.** 16 changed, 8 of them new, no marker moved, one "shall" each. The 28 fields that they give with a type and a byte agree with my layout. Each new line states one behaviour.

Worked by hand first, then played. Payout limit, credit, room, paid:

| Case | By hand | My model |
|---|---|---|
| The first case: 60,000 held, cut to 10,000, hold reversed, credit 50,000, new purchase of 60,000 | 10,000; 50,000; 0; **0** | the same |
| Three cuts, 100,000 to 60,000, 30,000 and 5,000, with purchases of 40,000, 20,000 and 10,000 before each; credit 50,000 | 75,000; 50,000; 55,000; **50,000** | the same |
| The same, the first hold gone and a new purchase of 25,000 | 35,000; 50,000; 30,000; **30,000** | the same |
| Cut to 10,000, raise to 40,000, cut to 0; purchases of 50,000 before all and 60,000 before the last; credit 70,000 | 90,000; 70,000; 50,000; **50,000**, as before the last cut | the same |
| Limit 10,000, credit 50,000, purchase of 60,000, so 0 is paid. Then a raise to 100,000 by mistake, taken back at the next step | 70,000; 50,000; 60,000; **50,000** | the same |

The last case is a price that the text does not show: a wrong raise that stood for one hour frees the credit for as long as the hold lives, and 60,000 are then owed on a limit of 10,000. The rule before paid it too. It follows from "a cut never lowers a payout" and is no reason to change the rule. One sentence in §12.1 would tell the owner.

## 2. The three things that were not known

**Two cuts: the wider rule is right.** The aim is that the issuer's own act never keeps back money that was free. Judged one by one, the second cut of L27 does that: 40,000 after 50,000. Judged together it does not. In my runs over 1,000 streams and 75 streams of cuts, 571 cuts and 603 other changes met an account in credit, and none lowered the payout. With one cut the two rules are the same.

**Extensions of version 13: stated, and the author is right that the two bytes cannot repair it.** When an extension joins, `LIFE-152` adds its amount to the first request and `LIFE-154` sets its own amount to 0, so afterwards no table says how much of a hold is newer. In the worked case 100,000 are paid where 50,000 would be right, and 80,000 are owed on a limit of 10,000 where 30,000 would be. The error is at most what was held at the cut and never leads beyond the greatest limit. Design §12.1 has the figures. The decision says it in words, without an amount; it should give the 50,000, since that page is what the owner reads. Versions 13 and 24 meet at the join, and that step has to write down that the case is accepted.

**The condition to stop is not met.** It is so that version 14 already pays only what the holds leave free, at a limit that never changed:

- `PAYOUT-037` takes the room from the limit in force less balance less holds, `PAYOUT-049` pays the lesser of credit and room, and `PAYOUT-054` makes an aged payout only when the room covers it.
- Its choice is HR-C2. Its decision, element 3, says that this "departs from the regulation's words", and only where open purchases are larger than the limit. Its first open question asks whether issuers do this.
- CB15 is L24 at an unchanged limit: credit 50,000, holds 150,000, limit 100,000, and nothing is paid.

L24 under version 14 alone: 10,000 + 50,000 − 60,000 = 0, so nothing is paid either. This holds in general. Both parts of the payout limit are at least the limit in force, so version 24 never pays less than version 14 alone. In my 14,514 questions it never did. What L24 does refuse is money that the earlier formula of this text would have paid. If a specialist says that an open hold may not delay a refund, HR-C2 falls and this rule with it.

## 3. The price

On my model, with the author's streams:

| Streams | Questions | Paid before | Paid now | Less | More | Version 14 alone |
|---|---|---|---|---|---|---|
| 300 | 499 | 263,148,672 | 263,199,572 | 6 questions, 60,000 | 5 questions, 110,900 | 260,761,190 |
| 1,000 | 1,454 | 831,980,830 | 832,157,675 | 21 questions, 141,861 | 30 questions, 318,706 | 824,314,694 |
| 75 of cuts | 13,060 | 8,693,891,797 | 8,580,789,230 | 2,434 questions, 115,144,739 | 138 questions, 2,042,172 | 8,181,082,086 |

All the author's figures for 1,000 streams are confirmed. In one line: a cardholder whose limit was cut more than once gains, one who buys anew after a cut and then asks for the credit waits, and the issuer no longer lends an ended limit to new purchases.

## 4. Planted errors

- The five of the second look are noticed now, all by `changes_values.py`. The sentence of the fifth is gone, so I planted its successor, the row of L24. Ten of my older ones, again: noticed. e02 still is not, and states no value.
- Three new ones, all in words, are noticed by nothing: in `CHANGE-070` "a lower number" for "a higher number", and "the greater of" for "the lesser of"; in `PROOF-1424` "after a CHECKPOINT" for "after a TICK". The first two turn the rule round. The examples would show it in a program, but not in the line. Since the oracle is written from that line, the script should read those two words. Not blocking.
- 6,376 is corrected.

## 5. Runs, and the lines of version 14

| What | Result |
|---|---|
| My model on the 70 examples, also with a restart at every barrier | 2,168 values, no difference, the `next_request` and the payouts included; no invariant broken |
| My model on the 170 vectors | 83,282 records, no difference; all 170 stated payouts equal |
| 200 new streams (seeds from 90,000) on my model and both of the author's | no difference in a table, egress or dead letters; VG1, VG3 and VG7 in the new form hold |
| The author's `examples` | 70 of 70 on both models |

**For the joining step.** I searched the specs of `cc/v14-text` at `14b43681` for every line that speaks of the room or compares with the credit limit. The author's list is complete:

- New form, by the payout limit: `PAYOUT-049`, `-054`, `-085`, `-086`, `-124`.
- New form, by the greatest limit the account has had: `PAYOUT-089`.
- `PAYOUT-085` and `-124` cannot be judged from the table for a day on which a change of the credit limit was applied.
- Unchanged: `PAYOUT-037`, and with it `-104` and `WORLD-645`, the merchant's take-back; `PAYOUT-052`, `-062`, `-063`.
- The sentence of its design §14.2 on a lowered limit becomes untrue.

No Rust was run. The two passages that Rust tests read are the same at both commits. For a short time three of my Python processes ran at once instead of two.

Not verified: the author's `payouts`, `misreadings`, `compare 1000` and `order` were not run again; the 250 streams of cuts, of which I ran 75; an extension in a stream, since no model here has version 13.
