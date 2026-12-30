# Rules version 9, merchant refunds: for the inspector

Branch `cc/v9-text`, base `cc/v7-text` at `8836746e`, head `c9e66137`, not pushed. Worktree `/home/julian/Projects/nanocrick-v9-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/refunds/`. Source: `decisions/refunds.md` on `cc/sk-refunds` at `c2b994eb`.

## First: the draft's rule fails in one case

The draft says that only the part of a refund whose purchase was posted in the current cycle is new, and that everything else lowers what the last statement asks for. It left open which part comes first when one purchase was posted **on both sides of a cut**, and its own wording takes the newest first. Its ground for the whole rule is that a tie between two stories with the same records is broken for the cardholder. In this case (H8 of `NOTES.md`, RF17) it breaks the tie the other way:

- An order of 300.00 comes in two parcels. The first, 120.00, is charged on 1 January and stands on the statement of that day. The second, 180.00, is charged on 3 January.
- The first parcel goes back. On 10 January 120.00 is refunded for the order. No message says which parcel it was.
- *Newest first:* the 120.00 come off the second parcel. The statement still asks for its 25.00. Nothing is paid, so on 24 January the account is past due and is charged 25.00, although everything on the statement has gone back.
- *Oldest first:* the 120.00 come off the statement. Nothing is left, nothing is asked for, no fee.

**The repair:** a refund gives back the oldest money first. It needs no byte beyond those the draft asked for. Its price is the mirror case (H9, RF18): when the *second* parcel goes back, the statement's minimum is passed over once, and the account owes the money without being asked for it until the next statement. That is what the draft already accepts for a refund without a link. Fork 1 below.

Everything else of the revised rule held: in 11 cases of the review and 36 of my own, all by hand, a statement never asked for more than the account owed.

## What to read

`rules/refunds-design.md`, `rules/refunds-examples.md` (RF1, RF2, RF6, RF8, RF16 to RF22, RF28, RF39, RF44 to RF46, RF50 to RF56, RX2), `rules/refunds-specs.md`, `decisions/refunds.md`; then engine design §12, world design §16, proof design §18, each with its lines at the end of the specs file; `rules/refunds-interest-examples.md` last.

## What was run

On 30 December 2026, Python 3, no lock, on a machine with a load of 40 to 60, so times mean nothing. All of it in the worktree, with the models of the head.

| Command (in `gym/card-year/third-model/refunds/`) | Result |
|---|---|
| `refunds_check.py examples` | both models equal the hand-worked values on 62 of 62 examples, 2,417 values each |
| `refunds_check.py raised` | 1,821 numbers of the results raised by one, one at a time: 0 not noticed |
| `refunds_check.py dropped` | 445 rows of records and results left out, one at a time: 0 not noticed |
| `refunds_check.py misreadings 100`, in shares | 46 of 46 planted misreadings show on a stream and break an example. Two are rare on the streams: a refund of the last window before the due day (first on seed 524) and a late fee bounded by the printed minimum (first on seed 124). Not one run: 41 ran before RF54 to RF56 were added, and the five that showed on no stream or in no example ran again after it, on up to 1,000 streams |
| `refunds_check.py compare 160 0` and `160 160`, each with 40 regular streams | 400 streams, 132,368 records, 25,487 barriers: 0 differences between the models, 0 violated invariants, 4,414 restarts equal. 1,040 due tests, 590 of them after a refund. Newest first asks for another amount on 14 of them and marks 3 otherwise. |
| `refunds_check.py planted` | 10 of 10 planted images report the invariant of their row and no other; 4 wrong tables pass every invariant, as the design says |
| `refunds_check.py write 120`, `vectors` | 120 vectors, 60 examples and 60 seeded streams, 0 differences. 11.6 MB, version 7 has 8.4 MB |
| `refunds_world.py` | the set `parts` made at version 9 without refunds has the bytes of version 7 (8,210 records). The set `refunds`: 8,966 records, 1,218 refunds, at most 58 for one account, 144 due tests. All 14 situations of the floor occur; the scarcest are a fee below the printed minimum (2) and an amount that newest first gets wrong (3) |
| `refunds_world.py attacks` | the kinds 69 to 79, three targets each, act as world design §16.5 says. The script judges W23 and W24 only; what the table says of W3 to W12 is read off their definitions. Its W24 did not compare the account at first and missed one edit of kind 75; corrected, and kind 75 tried again on 8 targets: W24 on each |
| `refunds_prose.py` | the equations, the numbers in the sentences, the wrong programs, the mutants, the planted images and the names agree with the models; 333 numbers raised by one: 0 not noticed |
| `refunds_interest.py` | 10 pair examples, 168 values, 0 wrong, over my own reading of interest |
| examples of versions 4, 5 and 7 with their own scripts | 34 of 34, 49 of 49, 47 of 47, unchanged |

Scripts in this folder: `lines_check.py` (2,762 lines before, 2,998 now, 236 new; ids unique, none lost, every new line cited by a design, every cited id exists, no marker changed, no network named, the 132 reworded lines are exactly those of `bound.json`) and `sections_check.py` (269 references between sections, none empty).

**The two scarce rows of the floor** (`WORLD-578`, `WORLD-583`) hold by 2 and 3 due tests. A change of the generator can move them to 0; then the set needs another seed or more accounts.

**Rust: not run.** Two test files read a design document: `tests/proof-errors.rs:164` reads the table of proof design §6.6, which I did not touch, and `tests/proof-core/versions.rs:606` reads the lines of `world-specs.md` that name scale `release`: two before, two now. No `.rs`, `.toml`, `README.md` or `BREAKS.md` differs from the base.

## Claims to check

1. **A statement never asks for more than the account owes** before the payments since the cut (design §7.4, last paragraph). The argument is two lines long; it rests on VR3.
2. **Both tests of the due day** say in words whether a refund counts (design §7.4). The full-balance test is not on this tree; the answer is given for the version that has it.
3. **Order in a step**: approvals, payments, refunds in ascending number, then closed days. RF25, RF26, RF47, RF48.
4. **Versions 7 and 9** differ only in the two fields of a posting on a stream without refunds (`REFUND-004`, `-005`).
5. **No refund disappears in silence.** Refused at the start by the manifest's `refunds_most_per_account`, else dead-lettered and counted by `run`. An edited stream keeps the count of its base, on purpose, so that the dead letters are reached.
6. **What no check sees** (design §9), with the table of wrong programs that satisfy every invariant. The table of proof design §18.4 has no row for VR5, because it follows from others.
7. **`report statements`** adds a sum of refunds to its line at version 9 and a line for each refund, from the REFUND slots. `PROOF-1324` is bounded for it.
8. **Interest**: needs 1 to 6 of design §11 against the text on `cc/v8-text`, which I read at `84f0e0a2` and which has moved since.

## Changed against the source, and why

- **Oldest first**, above.
- **More refunds than places is refused at the start** when the manifest shows it. The draft dead-lettered only.
- **`F` has a default that follows from the refund rate.** The draft had 64 for everybody. Year 66, slice 26.
- **A third mark, `AFTER_TEST`.** Without it nobody can tell from the slot whether a refund counted: behind missing TICKs the day misleads.
- **`new_part` is stored** and not computed at the test, because a later posting of the same approval would change the split.
- The draft's grades of the manual were those of a summary. All passages are now read as text.

### What reading the outside sources changed

| Source | Result |
|---|---|
| Regulation Z 1026.12(e), 1026.11(a), 1026.7(b)(3), 1026.13(a)(4), 1026.52(b)(2)(i) with interpretations | read as text. (e)(2) asks for the amount of the refund: hence no cap, and hence the dead letter beyond the last place is a departure and says so. None says whether a refund counts toward a minimum |
| Transaction Processing Rules, 9 June 2026: 2.11.1, 2.13 to 2.13.2, 3.3.1, 3.14, 3.14.1, 3.15 | read as text. The manual contradicts itself: 2.13.1 and 3.3.1 want a refund authorized in the United States since 1 October 2025, the table of 3.14.1 lets some go without. The version has the clearing only |
| Switch Rules, 16 December 2025, 5.4.14 | read as text. Since 17 October 2025 a refund has a field for the link to its purchase. A missing link should be rarer than the generator's invented 100 in 1,000 |
| Chargebacks Made Simple, July 2025, 6.1 | read as text. A refund and a chargeback for one purchase both credit the cardholder; left to disputes |
| Help pages of one company | the only source for "a refund is no payment". Not an agreement |

## Numbers taken

`RULES-REFUND` 001 to 082 (own facet); `ENGINE-OPS` 090 to 094; `ENGINE-TICK` 044 to 047; `ENGINE-SETTLE` 095 to 100; `ENGINE-RUN` 236 to 243; `WORLD` 549 to 623; `PROOF` 1374 to 1429. **The four leaf ranges collide with `cc/v8-text`**, and so do engine §12, world §16, proof §18, W23 and W24, draw concern 16, rank 8 and the mutation kinds 69 to 79. Expected by the brief: the branch that is brought onto the other moves.

As allotted: version 9, record kind 11, slot kind REFUND, APPROVAL `32..36` and `51`, VR1 to VR8, HR-R1 to HR-R8. Nothing else claimed. REFUND `1..4`, `20..48`, `51` and `60..64` stay free and zero.

## Forks taken, for Julian

Written for a specialist who has not seen the project. Each has the reading I took, which is also my recommendation.

1. **An order charged in parts, partly before and partly after the statement date. Which part does a refund give back first?** Taken: the oldest charge. *Cases* (120.00 on the statement, 180.00 after it, nothing paid): the first parcel comes back: oldest first charges nothing, newest first 25.00 and a past-due mark. The second comes back: oldest first charges nothing, although 120.00 of the statement are still owed; newest first charges 25.00, rightly. Rests on the tie-break of fork 2. Reversing: one formula, no byte; but late fees around such refunds move, so every recorded result with one changes.
2. **A refund that names no purchase. Does it lower what the last statement asks for?** Taken: yes. *Cases* (600.00 on the statement, 600.00 bought since, one refund of 600.00 without a link, nothing paid): if the old purchase came back, yes is right, and no would charge 25.00 to somebody who owes nothing on the statement. If the new one came back, yes passes over a minimum once; it can happen again in each cycle (RF45). The debt stays on every statement. Rests on the wish not to charge a cardholder for a merchant's omission. Reversing: as fork 1.
3. **A refund is no payment, but it lowers what is asked for.** Taken: a refund of something on the statement comes off it, and the minimum is due up to what is left; a refund of something bought since does not help. *Cases* (600.00 on the statement): all of it returned: nothing due. 580.00 returned: 20.00 due, and a missed one costs 20.00, not 25.00. A new purchase of 600.00 returned: 25.00 due. The alternative "a refund never changes the minimum" charges 25.00 to an account that owes nothing; "a refund counts as a payment" lets buying and returning replace every payment. Rests on two help pages and no agreement. **This is the question to put to a specialist first.**
4. **A late fee charged before the refund arrived stays** (RF16). A merchant that waits a day too long costs the cardholder 25.00. The alternative gives it back when the refund shows that nothing was left; that needs a second look at a closed test and a credit of its own. Can be added later as a version.
5. **A refund that does not fit is credited in full and marked,** also when it exceeds the purchase or the purchase was never charged. The alternative holds it for a person to look at; there is none in the model. Reversing: a queue and a state.
6. **Places.** Each account has a fixed number of places for refunds, by default twice the expected number and 16 more. A stream that shows more is refused at the start. One that hides it loses the refund to the dead letters, which departs from 12 CFR 1026.12(e)(2) and is stated. The alternative is one sum per account, which cannot tell a repeat from a second refund.
7. **The generator's rates are invented**: 30 of 1,000 purchases refunded, 100 of 1,000 refunds without a link, 20 with shipping, up to 30 days. The small test world has 850 of 1,000, because the refunds that decide something are rare. Changing them is a setting.

## Existing lines changed

132 lines are bounded, none lost, no marker changed, no id renumbered; 74 of them are `[x]` and keep it by the marker rule. They are at the end of this page. Most are lists of versions that now end with 9, or an "or higher" that now stops at 8 where version 9 has its own line.

## Shared-file changes to revisit

After the merges of versions 6 and 8 these sentences have to be read again, because each lists versions or free bytes:

- **Lists of versions** "5 or 7" and "5 and 7" now end with 9 in `world-design.md` before §15, `engine-design.md` before §11 and `proof-design.md` before §17. New rows: version 9 in the table of `rules-design.md` §1; two documents in the source table of `card-year-design.md` §8.1.
- **`rules/rules-design.md`**
  - "parts)" -> "parts), 'refunds-design.md' (rules version 9, merchant refunds)"
  - "and an optional limit on the number of an account's requests in a cycle" -> "an optional limit on the number of an account's requests in a cycle, and from version 9 on the money that a merchant sends back"
  - "and "version 7" every run with 'R >= 7'. No rules have the number 6, which is held for stand-in" -> ""version 7" every run with 'R >= 7', and "version 9" every run with 'R >= 9'. No rules have the number 6, which is held for s ..."
  - "5 or 7" -> "5, 7 or 9"
  - after "comes as a record. Nor has version": "7." -> "7. Version 9 has one, 'F', the refunds per account ('refunds-design.md' §3)."
  - "'slot_count = 1 + A × (2 + C + N" -> "In version 9 'A × F' REFUND slots follow ('refunds-design.md' §3). 'slot_count = 1 + A × (2 + C + N)', in version 9 '1 + A ×  ..."
  - after "or, in version 7,": "8" -> "8, or, in version 9, 11"
  - added "What a 'REFUND' (version 9) has to satisfy is in 'refunds-design.md' §4."
  - "bytes." -> "bytes. That of a 'REFUND' (version 9) is in 'refunds-design.md' §4."
  - "stand-in" -> "stand-in, but for the first four bytes on APPROVAL, which settlement writes in version 9"
  - after "| 32 |": "8" -> "u32 | 'last_cycle_posted' | S | version 9: what was posted in the cycle 'last_cycle' ('refunds-design.md' §5.2) | | 36 | 4"
  - "reserved | — |" -> "'last_cycle' | S | version 9: the cycle of the last posting"
  - after "rsion 7 is in 'approval-parts-design.md' §5.": added "The REFUND slot of version 9 is in 'refunds-design.md' §5.1."
  - "'REVERSAL'." -> "'REVERSAL'. That of a 'REFUND' (version 9) is in 'refunds-design.md' §6."
  - "4 'mid-year-rule-design.md' §6 in version 5 and 'approval-parts-design.md' §7 in version 7" -> "4, 'mid-year-rule-design.md' §6 in version 5, 'approval-parts-design.md' §7 in version 7 and 'refunds-design.md' §7 in version 9"
  - "and those that 'approval-parts-design.md' §6 names in version 7" -> "those that 'approval-parts-design.md' §6 names in version 7, and those that 'refunds-design.md' §6 names in version 9"
  - after "-": "**V" -> "**VR1 to VR8** belong to version 9 and are stated in 'refunds-design.md' §8, with V2, V3, V4, V13, V20, V24 and V25 in the fo ..."
  - after "-": "**" -> "**Refunds.** Only a version 9 stream has a 'REFUND'; its properties are in 'refunds-design.md' §10. - **"
  - "'approval-parts-examples.md'" -> "'approval-parts-examples.md', those of version 9 in 'refunds-examples.md'"
  - "5 or 7" -> "5, 7 or 9"
  - "3,660" -> "3,660; in version 9 'F' 0 to 65,535"
  - "'REVERSAL'" -> "'REVERSAL', 11 'REFUND'"
  - "limit" -> "limit; 7, with these, reversal and clearing in parts; 9, with these and merchant refunds"
  - "refunds" -> "refunds. In version 9 a merchant's refund brings credit balances as well ('refunds-design.md' §12.1)"
  - "and APPROVAL '32" -> "'32..40', APPROVAL '36"
  - "'1', '51'" -> "'1'"
  - "none held" -> "REFUND '28..32'"
  - "'32..64'" -> "'32..64'; payload '16..64' of a 'REFUND', for the acquirer"
  - after "its lines are in 'approval-parts-specs.md' |": added "| 'REFUND' | 'refunds-design.md': all of version 9, with V2, V3, V4, V13, V20, V24 and V25 in the form of that version and VR ..."
  - after "s-design.md': reversal and clearing in parts": added "- 'refunds-design.md': merchant refunds"
- **`rules/approval-parts-design.md`**
  - "stay reserved and zero in version 7, so that a later version can keep something of a posting there" -> "are reserved and zero in version 7. Version 9 keeps there what the last cycle with a posting brought ('refunds-design.md' §5.2)"
  - after "None is defined to or from version": "7" -> "7, nor to or from version 9"
- **`decisions/regulation-z-gaps.md`**
  - after "-": added "A payout of credit balances is asked for. Merchant refunds ('../rules/refunds-design.md') make a credit balance more common,  ..."
- **`card-year-design.md`**
  - after "ization request | at intake and settlement |": added "| next 'A × F' | REFUND | refund, for 'F' refunds per account (rules version 9) | at intake and settlement |"
  - "5 or 7" -> "5, 7 or 9"
  - after "|": added "Refund by a merchant | simplified (version 9) | one leg, credited at the next settlement step, also when it fits no purchase  ..."
  - "own, which" -> "own and rules version 9 ('rules/refunds-design.md', 'decisions/refunds.md'). It"
  - "2.11.2 and 3.15.1, read as a summary for rules 2.2.2 and 2.3 | areas 4 and 5" -> "2.11.2, 2.13 to 2.13.2, 3.3.1 and 3.14 to 3.15.1, read as a summary for rules 2.2.2 and 2.3 | areas 4 and 5, and merchant refunds"
- **`world/world-design.md`**
  - "stream" -> "stream, version 9 stream"
  - "7. *Version 1 parameters* to *version 7" -> "7 or 9; 9. *Version 1 parameters* to *version 9"
  - after "All that this leaf has of it is in §15.": added "**Version 9 adds one kind of record,** the refund, and a slot for each. All that this leaf has of it is in §16."
  - "and version 7 fifteen more (§15" -> "version 7 fifteen more (§15.5), and version 9 eleven more (§16"
  - "and version 7 also those of §15" -> "version 7 also those of §15.1, which every lower version refuses, and version 9 also those of §16"
  - "(§15.1)" -> "(§15.1); - 'refunds': a small version 9 world whose merchants send money back (§16.1)"
  - "§2.7 or §15" -> "§2.7, §15.1 or §16"
  - "(§15.2)" -> "(§15.2); - the set 'refunds', and the set with every mutation kind of rules version 9 applied once (§16.2)"
  - after "| 7 | Reversal (§15.2) | approval slot id |": added "| 8 | Refund (§16.2) | REFUND slot id |"
  - "and a version 7 manifest eight more (§15" -> "a version 7 manifest eight more (§15.3), and a version 9 manifest eleven more (§16"
  - "§2.7 or §15" -> "§2.7, §15.1 or §16"
  - "not 7, and the lack of one when it is" -> "neither 7 nor 9, and the lack of one when it is one of them; - a line of the version 9 additions (§16.3) when 'rules_version' ..."
  - "and at 7 on to 'reversal_permille' (§15" -> "at 7 on to 'reversal_permille' (§15.3) and at 9 on to 'refund_days_max' (§16"
  - "also 8" -> "or 9 also 8, with 9 also 11"
  - after "7 at version 5, 9 at version": "7" -> "7, 12 at version 9"
  - "(§15.6)" -> "(§15.6), version 9 the refunds and their slots (§16.6)"
  - "and at 7 those of parts and reversals (§15" -> "from 7 on those of parts and reversals (§15.6) and at 9 those of refunds (§16"
  - "§2.7 or §15" -> "§2.7, §15.1 or §16"
  - "without those of §15" -> "or 9 without those of §15.1, one of version 9 without those of §16"
  - "and the version 7 additions exactly when it is 7" -> "the version 7 additions exactly when it is 7 or 9, and the version 9 additions exactly when it is 9"
  - "other parameters have one" -> "parameters but those of version 9 have one beside them"
- **`engine/engine-design.md`**
  - "5, 7 and 9** have no run parameter of their own, so nothing travels but 'R'. Limits, parts and reversals come as records" -> "5 and 7** have no run parameter of their own, so nothing travels but 'R'. Limits, parts and reversals come as records. Versio ..."
  - "§11.4" -> "§11.4, what version 9 adds in §12.4"
  - after "The lines of version 7 (§11)": added "and of version 9 (§12)"
- **`proof/proof-design.md`**
  - after "--rules-version 1|2|3|4|5|": "7" -> "7|9"
  - "and only version 7 those of §17" -> "only versions 7 and 9 those of §17.1, and only version 9 those of §18"
  - "or those of parts and reversals, which it knows for version 7" -> "those of parts and reversals, which it knows for versions 7 and 9, or those of refunds, which it knows for version 9"
  - "VL5 and, for version 7, VP1 to VP8 (§17" -> "VL5, from version 7 on VP1 to VP8 (§17.4) and, for version 9, VR1 to VR8 (§18"
- **`rules/rules-specs.md`**
  - after "No rules have the number 6.": added "**Rules version 9.** The lines of what version 9 adds, merchant refunds, are in 'refunds-specs.md'. A line here, in 'approval ..."

- **The lines that end at 8 but name a version 8 that this base does not have** ("8 or lower", "7 or 8"). On `cc/v8-text` several of them are bounded at 7 with a counterpart for 8. The merge needs the union: 8's counterpart ends at 8, and mine begins at 9 and has to include interest where it repeats a whole order or list (`REFUND-017`, `-023`, `-024`, `-034`, `-054` to `-056`, `-062` to `-067`).
- `RUN-242`, `RUN-243`, `WORLD-553` and the version lists of the new lines leave out 6 and 8, which this base refuses.
- `rules/refunds-interest-examples.md` and `refunds_interest.py` wait for that merge. Until then the pair is checked against my reading of the needs, not against version 8's model.

## For the builders

Tests found by a search for the numbers, so perhaps not all. The program follows versions 1 to 5 today, so version 7's builders meet most of them first.

- **9 as an unknown version:** `tests/run-start.rs:1513` writes `rules_version = 9` and expects a refusal. This one breaks on the day version 9 is accepted.
- **Ranges that end at 5:** `oracle/src/plan.rs:47`, `oracle/src/state_tests.rs:850`; unknown versions in `oracle/tests/payments.rs:154`, `oracle/tests/late_fee.rs:1165`, `tests/world-params/pay.rs:223`.
- **Kinds taken as unknown:** `oracle/tests/request_limit.rs:463` and `oracle/tests/payments.rs:448` (every kind but 1 to 5 up to 600, so 11 as well).
- **Slot kinds:** `SlotKind::ALL` has five entries and `SlotId` five variants (`src/wire/plan.rs:93` on); `slot_count_of` takes three factors.
- The oracle's `Params` get `refunds_per_account`.
- The pre-pass has to count refunds; the counter counts twice where the second draw hits.

An oracle built from the examples should be run on `vectors.json` as well.

## Not verified

- Nothing of version 9 has been run in Rust.
- Refunds beside stand-in (version 6). I expect no meeting point: a refund is no request.
- Refunds beside interest only by hand and by a layer over my own model, not by version 8's models.
- How often a link is missing, how many purchases are refunded, and what an issuer's agreement says about refunds and the minimum. No source found.
- The sentences without a number. `refunds_prose.py` checks equations, numbers of four digits or more in the examples, the two tables of wrong programs, the planted images and the names of examples.
- The properties W3 to W12 under the new mutation kinds, and `merchant`, `mcc` and `issuer` in W24: no model of mine judges them.
- "One shall each": seven of my lines have a second verb that a script flags (`REFUND-065`, `-069`, `-071`, `-074`, `WORLD-558`, `-584`, `-586`). I read them as one demand each.

## The changed lines, before and after

- ENGINE-TICK-022 [x]: "is 2 or higher," -> "is 2 to 8,"; "2 or higher, when" -> "2 to 8, when"
- ENGINE-TICK-036 [ ]: "is 5 or higher," -> "is 5 to 8,"; "5 or higher, `Settlement`" -> "5 to 8, `Settlement`"
- ENGINE-RUN-144 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, `Options::apply_version`" -> "7 or 9, `Options::apply_version`"
- ENGINE-RUN-145 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 9, then"
- ENGINE-RUN-146 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 9, then"
- ENGINE-RUN-148 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 9, then"
- ENGINE-RUN-036 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 9, then"
- ENGINE-OPS-080 [ ]: "7 or higher, `card.edge`" -> "7 or 8, `card.edge`"
- ENGINE-OPS-086 [ ]: "7 or higher, the" -> "7 or 8, the"
- ENGINE-RUN-228 [ ]: "`R` 7 and" -> "`R` 7 or 9 and"
- ENGINE-RUN-229 [ ]: "`R` 7 and" -> "`R` 7 or 9 and"
- PROOF-575 [ ]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7." -> "7 or 9."
- PROOF-577 [ ]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 9, then"
- PROOF-646 [ ]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 and" -> "7 or 9 and"
- PROOF-666 [ ]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, also" -> "7 and 9, also"
- PROOF-597 [ ]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 9, then"
- PROOF-1319 [ ]: "version than 7, whatever" -> "version than 7 and 9, whatever"
- PROOF-1324 [ ]: "7 or higher, `card-year" -> "7 or 8, `card-year"
- RULES-LIFE-048 [ ]: "C ..= slot_count −" -> "C ..= A ×"; "..= slot_count − 1`)" -> "..= A × (2"; "slot_count − 1`) or" -> "A × (2 + C + N)`) or"
- RULES-LIFE-059 [ ]: "7 or higher, the" -> "7 or 8, the"
- RULES-LIFE-072 [ ]: "7 or higher, when" -> "7 or 8, when"
- RULES-LIFE-096 [ ]: "7 or higher, when" -> "7 or 8, when"
- RULES-LIMIT-042 [ ]: "is 5 or higher," -> "is 5 to 8,"; "5 or higher, when" -> "5 to 8, when"
- RULES-WIRE-007 [x]: "If `1" -> "Where the run parameter `R` is 8 or lower, if `1"
- RULES-WIRE-124 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 9, then"
- RULES-WIRE-013 [ ]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7), in" -> "7 or 9), in"
- RULES-WIRE-023 [x]: "(for 7 or" -> "(for 7 and 8 see `LIFE-059`, for 9 or"; "or higher see `LIFE-059`)." -> "or higher `REFUND-024`)."
- RULES-WIRE-030 [x]: "The card" -> "Where the run parameter `R` is 8 or lower, the card"
- RULES-WIRE-072 [x]: "C ..= slot_count −" -> "C ..= A ×"; "..= slot_count − 1`)," -> "..= A × (2"; "slot_count − 1`), then" -> "A × (2 + C + N)`), then"
- RULES-WIRE-078 [x]: "C ..= slot_count −" -> "C ..= A ×"; "..= slot_count − 1`)," -> "..= A × (2"; "slot_count − 1`), then" -> "A × (2 + C + N)`), then"
- RULES-WIRE-106 [x]: "7 or higher)," -> "7 or higher, and 32 to 35 the field of `REFUND-022` where it is 9 or higher),"; "reserved byte 51, `APPROVAL.hold`" -> "reserved byte 51 (the other field of `REFUND-022` where `R` is 9 or higher), `APPROVAL.hold`"
- RULES-SETTLE-049 [x]: "When an" -> "Where the run parameter `R` is 8 or lower, when an"
- RULES-SETTLE-069 [x]: "is 3 or higher," -> "is 3 to 8,"; "3 or higher, when" -> "3 to 8, when"
- RULES-SETTLE-070 [x]: "is 3 or higher," -> "is 3 to 8,"; "3 or higher, when" -> "3 to 8, when"
- RULES-SETTLE-071 [x]: "is 3 or higher," -> "is 3 to 8,"; "3 or higher, when" -> "3 to 8, when"
- RULES-SETTLE-072 [x]: "is 3 or higher," -> "is 3 to 8,"; "3 or higher, when" -> "3 to 8, when"
- RULES-STMT-045 [x]: "is 2 or higher," -> "is 2 to 8,"; "2 or higher, when" -> "2 to 8, when"
- RULES-INV-002 [ ]: "When a" -> "Where the run parameter `R` is 8 or lower, when a"
- RULES-INV-003 [ ]: "When a" -> "Where the run parameter `R` is 8 or lower, when a"
- RULES-INV-004 [ ]: "When a" -> "Where the run parameter `R` is 8 or lower, when a"
- RULES-INV-013 [ ]: "When a" -> "Where the run parameter `R` is 8 or lower, when a"
- RULES-INV-031 [ ]: "is 2 or higher," -> "is 2 to 8,"; "2 or higher, when" -> "2 to 8, when"
- RULES-INV-036 [ ]: "is 3 or higher," -> "is 3 to 8,"; "3 or higher, when" -> "3 to 8, when"
- RULES-INV-037 [ ]: "is 3 or higher," -> "is 3 to 8,"; "3 or higher, when" -> "3 to 8, when"
- WORLD-005 [x]: "§2.5, §2.6, §2.7 or" -> "§2.5, §2.6, §2.7, §15.1 or"; "§2.7 or §15.1 the" -> "§15.1 or §16.1 the"
- WORLD-243 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 9, then"
- WORLD-244 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, an" -> "7 and 9, an"
- WORLD-303 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, and" -> "7 or 9, and"; "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, and" -> "7 or 9, and"; "is 4, 5 or" -> "is 4, 5, 7 or"; "5 or 7, and" -> "7 or 9, and"
- WORLD-305 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 9, then"
- WORLD-344 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, an" -> "7 and 9, an"
- WORLD-345 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 parameters" -> "7 or 9 parameters"
- WORLD-346 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 parameters" -> "7 or 9 parameters"
- WORLD-374 [x]: "than 4, 5 and" -> "than 4, 5, 7 and"; "5 and 7, an" -> "7 and 9, an"
- WORLD-375 [x]: "version 4, 5 or" -> "version 4, 5, 7 or"; "5 or 7 parameters" -> "7 or 9 parameters"
- WORLD-376 [x]: "version 4, 5 or" -> "version 4, 5, 7 or"; "5 or 7 parameters" -> "7 or 9 parameters"
- WORLD-377 [x]: "version 4, 5 or" -> "version 4, 5, 7 or"; "5 or 7 parameters" -> "7 or 9 parameters"
- WORLD-409 [ ]: "version than 5 and" -> "version than 5, 7 and"; "5 and 7, an" -> "7 and 9, an"
- WORLD-410 [ ]: "rules version 5 or" -> "rules version 5, 7 or"; "5 or 7 have" -> "7 or 9 have"
- WORLD-411 [ ]: "rules version 5 or" -> "rules version 5, 7 or"; "5 or 7 have" -> "7 or 9 have"
- WORLD-412 [ ]: "rules version 5 or" -> "rules version 5, 7 or"; "5 or 7 whose" -> "7 or 9 whose"
- WORLD-085 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7), or" -> "7 or 9), or"
- WORLD-088 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, and" -> "7 or 9, and"
- WORLD-091 [x]: "2 to 5 and" -> "2 to 5, 7 and"; "5 and 7 with" -> "7 and 9 with"
- WORLD-216 [x]: "§2.5, §2.6, §2.7 or" -> "§2.5, §2.6, §2.7, §15.1 or"; "§2.7 or §15.1, or" -> "§15.1 or §16.1, or"
- WORLD-273 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, the" -> "7 or 9, the"
- WORLD-276 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, the" -> "7 or 9, the"
- WORLD-278 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7 has" -> "7 and 9 has"
- WORLD-279 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 lacks" -> "7 or 9 lacks"
- WORLD-358 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, the" -> "7 or 9, the"
- WORLD-359 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7 has" -> "7 and 9 has"
- WORLD-360 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 lacks" -> "7 or 9 lacks"
- WORLD-361 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 manifest" -> "7 or 9 manifest"
- WORLD-381 [x]: "is 4, 5 or" -> "is 4, 5, 7 or"; "5 or 7, the" -> "7 or 9, the"
- WORLD-382 [x]: "is 4, 5 or" -> "is 4, 5, 7 or"; "5 or 7, the" -> "7 or 9, the"
- WORLD-383 [x]: "of 4, 5 and" -> "of 4, 5, 7 and"; "5 and 7 has" -> "7 and 9 has"
- WORLD-384 [x]: "is 4, 5 or" -> "is 4, 5, 7 or"; "5 or 7 lacks" -> "7 or 9 lacks"
- WORLD-385 [x]: "version 4, 5 or" -> "version 4, 5, 7 or"; "5 or 7 manifest" -> "7 or 9 manifest"
- WORLD-423 [ ]: "version is 5 or" -> "version is 5, 7 or"; "5 or 7, the" -> "7 or 9, the"
- WORLD-424 [ ]: "version is 5 or" -> "version is 5, 7 or"; "5 or 7, the" -> "7 or 9, the"
- WORLD-425 [ ]: "`rules_version` is neither 5" -> "`rules_version` is none of"; "is neither 5 nor" -> "is none of 5,"; "neither 5 nor 7" -> "none of 5, 7"; "nor 7 has" -> "5, 7 and 9 has"
- WORLD-426 [ ]: "`rules_version` is 5 or" -> "`rules_version` is 5, 7 or"; "5 or 7 lacks" -> "7 or 9 lacks"
- WORLD-427 [ ]: "rules version 5 or" -> "rules version 5, 7 or"; "5 or 7 has" -> "7 or 9 has"
- WORLD-429 [ ]: "version is 5 or" -> "version is 5, 7 or"; "5 or 7, and" -> "7 or 9, and"
- WORLD-280 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7 and" -> "7 and 9 and"
- WORLD-313 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7." -> "7 and 9."
- WORLD-325 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, then" -> "7 or 9, then"
- WORLD-109 [x]: "version is 5 or" -> "version is 5, 7 or"; "5 or 7, and," -> "7 or 9, W21"; "or 7, and, in" -> "or 9, W21 and W22, in"; "of W14, W21 and" -> "of W14, where it is 7 or 9, and"; "W21 and W22 where" -> "9, and W23 and W24 where"; "it is 7, that" -> "it is 9, that"
- WORLD-113 [x]: "version is neither 5" -> "version is none of"; "is neither 5 nor" -> "is none of 5,"; "neither 5 nor 7," -> "none of 5, 7"; "5 nor 7, if" -> "of 5, 7 and 9, if"
- WORLD-121 [x]: "version is neither 5" -> "version is none of"; "is neither 5 nor" -> "is none of 5,"; "neither 5 nor 7," -> "none of 5, 7"; "5 nor 7, if" -> "of 5, 7 and 9, if"
- WORLD-127 [x]: "version is not 7," -> "version is neither 7"; "is not 7, if" -> "is neither 7 nor 9, if"
- WORLD-128 [x]: "version is neither 5" -> "version is none of"; "is neither 5 nor" -> "is none of 5,"; "neither 5 nor 7," -> "none of 5, 7"; "5 nor 7, if," -> "of 5, 7 and 9, if,"
- WORLD-223 [x]: "version is neither 5" -> "version is none of"; "is neither 5 nor" -> "is none of 5,"; "neither 5 nor 7," -> "none of 5, 7"; "5 nor 7, `world::check`" -> "of 5, 7 and 9, `world::check`"
- WORLD-225 [x]: "version is neither 5" -> "version is none of"; "is neither 5 nor" -> "is none of 5,"; "neither 5 nor 7," -> "none of 5, 7"; "5 nor 7, when" -> "of 5, 7 and 9, when"
- WORLD-281 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 is" -> "7 or 9 is"
- WORLD-282 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, the" -> "7 or 9, the"
- WORLD-283 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, the" -> "7 or 9, the"
- WORLD-284 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, a" -> "7 or 9, a"
- WORLD-285 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, a" -> "7 or 9, a"
- WORLD-286 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, `world::check`" -> "7 and 9, `world::check`"
- WORLD-388 [x]: "version 4, 5 or" -> "version 4, 5, 7 or"; "5 or 7, a" -> "7 or 9, a"
- WORLD-389 [x]: "of 4, 5 and" -> "of 4, 5, 7 and"; "5 and 7, where" -> "7 and 9, where"
- WORLD-437 [ ]: "version is 5 or" -> "version is 5, 7 or"; "5 or 7, if" -> "7 or 9, if"
- WORLD-438 [ ]: "version is 5 or" -> "version is 5, 7 or"; "5 or 7, if" -> "7 or 9, if"
- WORLD-439 [ ]: "version is neither 5" -> "version is none of"; "is neither 5 nor" -> "is none of 5,"; "neither 5 nor 7," -> "none of 5, 7"; "5 nor 7, `world::check`" -> "of 5, 7 and 9, `world::check`"
- WORLD-312 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, `world::check`" -> "7 and 9, `world::check`"
- WORLD-132 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, or" -> "7 and 9, or"
- WORLD-150 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, `payments`" -> "7 or 9, `payments`"
- WORLD-289 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, `world::mutate`" -> "7 or 9, `world::mutate`"
- WORLD-445 [ ]: "rules version 5 or" -> "rules version 5, 7 or"; "5 or 7, `world::mutate`" -> "7 or 9, `world::mutate`"
- WORLD-364 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 base" -> "7 or 9 base"
- WORLD-394 [x]: "version 4, 5 or" -> "version 4, 5, 7 or"; "5 or 7 base" -> "7 or 9 base"
- WORLD-447 [ ]: "rules version 5 or" -> "rules version 5, 7 or"; "5 or 7 base" -> "7 or 9 base"
- WORLD-191 [x]: "version is neither 5" -> "version is none of"; "is neither 5 nor" -> "is none of 5,"; "neither 5 nor 7" -> "none of 5, 7"; "nor 7 and" -> "5, 7 and 9 and"
- WORLD-194 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, `payments`" -> "7 or 9, `payments`"
- WORLD-469 [ ]: "version than 7, an" -> "version than 7 and 9, an"
- WORLD-470 [ ]: "version 7 have" -> "version 7 or 9 have"
- WORLD-471 [ ]: "version 7 have" -> "version 7 or 9 have"
- WORLD-472 [ ]: "version 7 whose" -> "version 7 or 9 whose"
- WORLD-503 [ ]: "version is 7, the" -> "version is 7 or 9, the"
- WORLD-504 [ ]: "version is 7, the" -> "version is 7 or 9, the"
- WORLD-506 [ ]: "`rules_version` is not 7" -> "`rules_version` is neither 7"; "not 7 has" -> "neither 7 nor 9 has"
- WORLD-507 [ ]: "is 7 lacks" -> "is 7 or 9 lacks"
- WORLD-508 [ ]: "version 7 has" -> "version 7 or 9 has"
- WORLD-510 [ ]: "version is 7, and" -> "version is 7 or 9, and"
- WORLD-517 [ ]: "version is 7, `world::check`" -> "version is 7 or 9, `world::check`"
- WORLD-518 [ ]: "version is 7, `world::check`" -> "version is 7 or 9, `world::check`"
- WORLD-519 [ ]: "version is 7, if" -> "version is 7 or 9, if"
- WORLD-520 [ ]: "version is 7, if" -> "version is 7 or 9, if"
- WORLD-521 [ ]: "version is not 7," -> "version is neither 7"; "is not 7, `world::check`" -> "is neither 7 nor 9, `world::check`"
- WORLD-524 [ ]: "rules version 7, `world::mutate`" -> "rules version 7 or 9, `world::mutate`"
- WORLD-526 [ ]: "version 7 base" -> "version 7 or 9 base"
- WORLD-527 [ ]: "rules version 7, `world::mutate`" -> "rules version 7 or 9, `world::mutate`"
