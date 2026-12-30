# Rules version 7, reversal and clearing in parts: for the inspector

Branch `cc/v7-text`, base `cc/v5` at `c73a4fde`, head `8836746e`, eight commits, not pushed. Worktree `/home/julian/Projects/nanocrick-v7-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/approval-parts/`. Source: `origin/claude/sk-approval-life` at `2d4b60e`.

Read in this order: `rules/approval-parts-design.md`, `rules/approval-parts-examples.md` (P1, P2, P5, P6, P9, P11, P14, P20; B4, B6, B7, B15; X2, X6), `rules/approval-parts-specs.md`, `decisions/approval-life.md`; then engine §11, world §15, proof §17.

## Where my reading of the manual differs from RULINGS-V7.md

I read the text copy of the edition of 9 June 2026. I did not open the PDF; its SHA-256 in `card-year-design.md` is taken from the rulings page.

1. **A reversal after clearings exists in the source.** The page says that reversals are spoken of before clearing only. 2.10.1.1, item 1, itself requires a reversal of the rest after partial clearings, when the last one was not final. 2.11 speaks of several partial reversals before the transaction is cleared. The ruling (it releases the rest, returns no money) still fits.
2. **That duty is for a preauthorized transaction only.** The page leaves the condition out.
3. **The time frame of 2.10.1.1 refers to 2.8 and to 3.15.1.** The page names 2.8 only. 3.15.1 (printed p. 141 and 142) counts from the *latest* approval of a preauthorization, 30 days, else seven, and has an issuer accept a later presentment when the account is in good standing or the purchase can otherwise be honoured and posted. This is the most direct support for posting late parts in full.
4. 2.8, footnote 3: a preauthorization for installment billing is protected without a limit in time. It is a second exception beside 2.9.
5. 2.7, item 2, has a final authorization presented for the amount authorized; 2.10.1.1 allows parts of a final authorization too. The manual does not say how the two combine, and the design says no more.
6. 2.10.1.1, item 4, *advises* the issuer to release on a partial or final clearing. 2.8 and 2.11.2 *require* the release.
7. "More may follow" is the page's gloss; the manual's text for 1403 is "partial amount, multi-clearing".
8. 2.11.2: the 60 minutes run from the *matching* of the reversal. 2.11.1: no reversal is needed for a lower final amount when the clearing follows within 24 hours.

No sentence says that a part or a reversal renews the period, which supports the first answer. The design states all this in §12 and lists the departures in §12.1.

**A tension inside the rulings.** L8 gives "one approval is one purchase, however it clears" as the reason, and "one step that posts several parts counts once" as the rule. An approval posted by two steps then counts twice. The bound 32 × 2,047 fits the rule, not the reason. The text follows the rule (fork 6).

## What was run

Python 3 in `gym/card-year/third-model/approval-parts/`, 30 December, no lock, beside other lanes' builds. No suspend after 11:06 (`journalctl -k`), before the first of these runs.

| Command | Result |
|---|---|
| `parts_check.py examples` | both models equal the hand-worked values on 47 of 47 examples, 2,789 values each. They did so at the first run; the values were written before either model saw them |
| `parts_check.py raised` | 1,523 numbers of the results raised by one, one at a time: 0 not noticed |
| `parts_check.py misreadings 120` | 46 of 46 planted misreadings show on the streams (150) and break an example each. The rarest shows on 5 streams. Eight pass every invariant; they are the table of design §9 |
| `parts_check.py compare 400` with first seed 1000, 1400 and 1800 | 1,500 streams, 479,952 records, 91,303 barriers, 33,062 restarts: 0 differences, 0 violated invariants. 118 pairs of versions 5 and 7 agree but for the marks of the clearing. Two pairs lie outside the premise of `LIFE-039` and are not compared (see below) |
| `parts_check.py planted` | 11 of 11 planted images give the invariant wanted and no other |
| `parts_check.py vectors` | 160 vectors, 68,592 records, 0 differences for both models. The first 46 are the examples with a run |
| `parts_prose.py` | every equation, number, date and example name in the sentences is right; 268 of them raised by one, 0 not noticed. It also holds the tables of design §9 and proof §17.4 to the models |
| `parts_world.py` | with parts and reversals switched off, the version 7 stream of `limits` equals the version 5 one. `parts`: 8,210 records, busiest account 157 of 256, every floor situation, the rarest twice; no W21 or W22 broken, no approval flagged |
| `parts_world.py attacks` | each of the 15 mutation kinds on 12 fixed targets of `parts`. The four kinds of repeats (54, 55, 61, 62) leave every table as it was; a second final part sets bit 4 of `legs`; 59, 60, 64, 67 and 68 give one dead letter each. W21 or W22 breaks where world §15.5 names it; W3, W5, W12 and W19 were not judged by this script |
| `parts_world.py year` | the busiest account of `year` makes 834 requests, so 1,024 is enough |
| `limit_check.py examples`, approval-life `check.py examples` | 49 of 49 and 34 of 34, on the unchanged models of versions 5 and 4 |
| `cargo test -p nc-gym-card --test proof-core --test proof-errors`, once, under the lock | **not run.** Built (exit 0), then queued for the lock behind five others, some for over an hour, and withdrawn. The two tests that read documents rest on a table of the proof design and on the ids of the world lines with "scale `release`"; by script both are as in the base |

By `out/v7/text/lines_check.py`, over all leaves: 2,762 lines, 249 new, ids unique, none lost; every new line is `[ ]`, has one "shall" and is cited by a design document; every cited id exists; **no marker of an old line changed**; no card network is named in a specs file. By `sections_check.py`: 264 section references in added text, all exist. In a script of mine, not kept: `limits` run by model A at versions 5 and 7 agrees at all 367 barriers but for the marks; and each mutant of proof §17.7 that has a planted counterpart shows at a barrier or in a sink of the example named, not only between barriers.

**A mistake of the checker, found by its own run.** An earlier long run reported 48 differences between versions 5 and 7. One mixed stream had a clearing with byte 80 or 81 set, which version 7 accepts and version 5 rejects, so it was outside what `LIFE-039` promises. The checker now tests that premise. No rule and no model was changed.

## Claims to check

1. **Versions 5 and 7 give one table** but for `parts` and bit 3 of `legs` when no reversal and only single final clearings come (`LIFE-039`).
2. **The five rules and their order** (design §7): Confirm, Post, Release, Over-clearing, Expire. A part in the last window is in time and the rest expires in the same step (P6).
3. **No renewal** (`LIFE-094`, V30; P4, P5, B11).
4. **No flag on a well-behaved approval** (`LIFE-112`). An argument; the models met its premise on 1,143 approvals of mixed streams.
5. **The sums fit**: 32 parts of 99,999,999 in a `u32` (X5), and 32 × 2,047 = 65,504 postings in the 16 bits of a statement's count.
6. **What no check can see** (design §9), above all that a repeated number with another amount or another `more` leaves no trace.
7. **What later areas need** (design §11): the amount a step added to `posted`, which only the post rule has; that the parts of one purchase can stand on two statements (P14, P15); the step of the first posting.
8. **Settlement's index** (engine §11.3): a reversal has to be noted, or its hold stays until the next full scan.
9. **The epochs of `P21-aimed`**, survivors 3, 4, 6, 7: counted by hand.

Julian's six answers, where they stand: no renewal `LIFE-094`, HR-L4; one term, no extension HR-L4, design §12.1; reversal as a total `LIFE-067` to `-069`, HR-L5; a part after the final one `LIFE-075` to `-083`, HR-L8, P2, P10; start of the term design §12.1, *Confirm* unchanged. All six are in the table of `decisions/approval-life.md`.

## Bytes left free

**APPROVAL bytes 32 to 35 and byte 51 are left free**, reserved and zero, as the coordinator asked. Bytes 1, 36 to 47 and bit 2 of `legs` are untouched too. Version 7 takes only 24 to 31. Design §11 says that the step of the first posting is known in the post rule.

**A clash to settle elsewhere:** `rules-design.md` §12 holds APPROVAL 32 to 39 for stand-in. If version 6 uses them as planned, it and the merchant refunds both claim 32 to 35. I changed nothing there.

## Changed against the source, and why

- It stands on version 5 as the tree has it: the request limit, late fee and owed payments are in its examples and invariants. The source called reversal "version 5" and used other bits.
- Files of their own (`approval-parts-*`) instead of longer files of version 4. Code and documents cite section numbers of the version 4 design, and step B merges less.
- Invariants VP1 to VP8 and new forms of V8, V9, V11, V18, V27, so that no number collides with version 6.
- The models are new on top of version 5's two. One tests message by message in the order of the step, the other works on a slot as numbers.
- Engine, world and proof text is new; the source had little.
- The manual is graded *read as text*. "Verified" is kept for sources opened as published.

## Numbers taken

`RULES-LIFE` 038 to 116; `ENGINE-OPS` 079 to 089; `ENGINE-TICK` 039 to 043; `ENGINE-SETTLE` 089 to 094; `ENGINE-RUN` 228 to 235; `WORLD` 465 to 553; `PROOF` 1318 to 1373. Record kind 8; `legs` bits 3, 4, 5; state 5 `REVERSED`; HR-L4 to HR-L10; world properties W21 and W22, draw concerns 14 and 15, stream rank 7, mutation kinds 54 to 68. **Version 6 is written on the same base, so ids, concerns, ranks, W numbers and mutation kinds can collide.**

## Forks taken, for Julian

The first two are the ones a payments specialist should see. In each, the reading taken is the one I recommend.

1. **A part that was sent before the final one and arrives after it is flagged like a late one.** The program cannot tell the two apart. A reader of the flag must not take it as proof of a merchant's error. Rests on: clearings travel in batches and can change places. Alternative: no flag at all, or an order number the merchant's side vouches for. To reverse: one rule, no layout change.
2. **A part number used twice counts once, even if the second record has another amount.** No trace stays in the account's data; only the message log shows it. Rests on: a repeat after a failure is common, two claims under one number are an error. Alternative: a mark on the approval. To reverse: a free bit of `legs`.
3. **A reversal for more than the approval is kept as it was named**, and the approval then stands at zero. The original request may still be on its way, so the amount cannot be judged on arrival. Alternative: refuse it. To reverse: moderate, since repeats depend on it.
4. **When nothing is left to clear, the approval is "cleared" if anything was charged and "reversed" if not**, whichever message came last. Alternative: name it after the last message. To reverse: one rule.
5. **A part that arrives before its approval ends that approval.** The amount is charged; the approval that comes later holds nothing. Version 1 does the same for a single clearing. Alternative: hold the rest. To reverse: one rule and two examples.
6. **A statement counts one purchase for each settlement step that charged an approval.** Two parcels charged on two days count as two, on one day in one hour as one. Alternative: one per approval, which the reason given with ruling L8 would suggest. No amount depends on it. To reverse: cheap, but it needs a way to know that an approval was counted.
7. **A statement's purchases are what was charged in its cycle**, so one order can be on two statements. The alternative would charge twice. I see no real choice, and disputes will have to name the posting.
8. **A second "final" part leaves a mark of its own** (bit 4 of `legs`), because two in one hour could not be seen otherwise.
9. **At most 2,047 approvals per account from version 7 on.** The large set `year` has 2,048 and must be given 1,024; nothing lowers it silently.
10. **Test world**: 10 % of purchases split, 2 % taken back, a fifth of the split ones never closed. These are invented defaults, not market figures.

## Shared text that step B must look at again

Bounds chosen without version 6 in the tree:

- "5 or lower" or "is 5", where version 6 is expected to change the line: `WIRE-110`, `LIMIT-006`, `LIMIT-037`; `OPS-021`, `OPS-077`, `TICK-038`, `OPS-081`, `OPS-087`, `TICK-042`, `RUN-230`; `OPS-080` and `OPS-086` ("as at `R` = 5"); `WORLD-056`, `-059` to `-063`, `-386`, `-432` to `-436`, `-440`; `PROOF-1323`, `-1345` to `-1347`.
- "6 or lower" or "4 to 6" / "3 to 6", where version 6 is expected to leave it: `AUTH-042`, `-046`, `SETTLE-031`, `-036` to `-038`, `-040`, `-046`, `-047`, `STMT-027`, `INV-008`, `INV-009`, `WIRE-023`, `-038`, `-082`, and thirteen `LIFE` lines from 007 to 037; `LIFE-116`.
- "is 7", which a later version must widen: `LIFE-051`, `-056`, `-070`, `TICK-040`; "7 or lower": `TICK-041` (byte 51).
- Every list "1, 2, 3, 4, 5 and 7", also `RULES_VERSIONS`; the refusal of 6 (`RUN-231`, X4, and X2 of version 4); kind 7 as unknown (`RUN-234`); "There is no version 6" in engine §11, world §15 and proof §17; the later-areas rows.
- Kind 7 and bit 2 of `legs` count as undefined in version 7. The pair of stand-in and parts is not written, as asked.

Shared design files: `card-year-design.md` (versions, area table, grade *read as text*, retrieval note), `rules-design.md` (38 small edits: lists, pointers, layout rows, the planned-areas table), `approval-life-design.md` (pointers, grades), `intake-and-settlement.md` (one grade), engine, world and proof designs (lists of versions in place, one new section each). `git diff c73a4fde` shows them. For the code lane: `src/run/inputs.rs:55` prints a range of versions, which a list with a gap breaks.

## Not verified

- No Rust test was run (see the table above). The run of `proof-core` and `proof-errors` that the brief allows is still to be made.
- No line is tested against the program, and the models were not compared with the Rust oracle.
- The mutation kinds were tried in Python with fixed picks, not with the Rust draws. That `hostile-parts` meets its floor (`PROOF-1329`, `-1330`) is expected, not shown.
- The second table of X6, the refusals of a changed version, is checked by no model.
- `parts` has no pinned digest; only the Python generator has made it.
- Both models, the judge, the examples and the text come from one author. Their agreement is weaker evidence than that of two strangers.
- Of sentences, the scripts check numbers and names only.
- The timing of 46 more streams at `fast` against the five-minute tier was not measured.
- The other lines of versions 1 to 5 were searched by script and by reading for what version 7 changes. I found no further contradiction; that is no proof.

## The changed lines of versions 1 to 5, before and after

130 lines, of which 102 are `[x]` and stay so. Only the changed words are shown, with their neighbours; `lines_check.py bounds` prints this list. Extending a list of versions leaves `[x]`, as version 5 did, because a version the program does not follow is not counted.

- ENGINE-OPS-021 [x]: "When `card.issuer`" -> "Where `R` is 5 or lower, when `card.issuer`"
- ENGINE-OPS-077 [ ]: "`R` is 5 or higher, `card.edge`" -> "`R` is 5, `card.edge`"
- ENGINE-TICK-038 [ ]: "`R` is 5 or higher, when" -> "`R` is 5, when"
- ENGINE-RUN-144 [x]: "2, 3, 4 or" -> "2, 3, 4, 5 or"; "4 or 5, `Options::apply_version`" -> "5 or 7, `Options::apply_version`"
- ENGINE-RUN-145 [x]: "2, 3, 4 and" -> "2, 3, 4, 5 and"; "4 and 5, then" -> "5 and 7, then"
- ENGINE-RUN-146 [x]: "2, 3, 4 and" -> "2, 3, 4, 5 and"; "4 and 5, then" -> "5 and 7, then"
- ENGINE-RUN-148 [x]: "2, 3, 4 and" -> "2, 3, 4, 5 and"; "4 and 5, then" -> "5 and 7, then"
- ENGINE-RUN-036 [x]: "2, 3, 4 and" -> "2, 3, 4, 5 and"; "4 and 5, then" -> "5 and 7, then"
- PROOF-575 [ ]: "2, 3, 4 or" -> "2, 3, 4, 5 or"; "4 or 5." -> "5 or 7."
- PROOF-577 [ ]: "2, 3, 4 and" -> "2, 3, 4, 5 and"; "4 and 5, then" -> "5 and 7, then"
- PROOF-646 [ ]: "2, 3, 4 or" -> "2, 3, 4, 5 or"; "4 or 5 and" -> "5 or 7 and"
- PROOF-666 [ ]: "2, 3, 4 and" -> "2, 3, 4, 5 and"; "4 and 5, also" -> "5 and 7, also"
- PROOF-597 [ ]: "2, 3, 4 and" -> "2, 3, 4, 5 and"; "4 and 5, then" -> "5 and 7, then"
- RULES-LIFE-007 [x]: "is 4 or higher," -> "is 4 to 6,"; "4 or higher, the" -> "4 to 6, the"
- RULES-LIFE-009 [x]: "is 4 or higher," -> "is 4 to 6,"; "4 or higher, when" -> "4 to 6, when"
- RULES-LIFE-010 [x]: "is 4 or higher," -> "is 4 to 6,"; "4 or higher, when" -> "4 to 6, when"
- RULES-LIFE-017 [x]: "is 4 or higher," -> "is 4 to 6,"; "4 or higher, when" -> "4 to 6, when"
- RULES-LIFE-021 [x]: "is 4 or higher," -> "is 4 to 6,"; "4 or higher, when" -> "4 to 6, when"
- RULES-LIFE-023 [x]: "is 4 or higher," -> "is 4 to 6,"; "4 or higher, when" -> "4 to 6, when"
- RULES-LIFE-025 [x]: "is 4 or higher," -> "is 4 to 6,"; "4 or higher, when" -> "4 to 6, when"
- RULES-LIFE-026 [x]: "is 4 or higher," -> "is 4 to 6,"; "4 or higher, when" -> "4 to 6, when"
- RULES-LIFE-027 [x]: "is 4 or higher," -> "is 4 to 6,"; "4 or higher, when" -> "4 to 6, when"
- RULES-LIFE-028 [x]: "is 4 or higher," -> "is 4 to 6,"; "4 or higher, when" -> "4 to 6, when"
- RULES-LIFE-030 [x]: "is 4 or higher," -> "is 4 to 6,"; "4 or higher, when" -> "4 to 6, when"
- RULES-LIFE-034 [ ]: "is 4 or higher," -> "is 4 to 6,"; "4 or higher, when" -> "4 to 6, when"
- RULES-LIFE-037 [x]: "is 4 or higher," -> "is 4 to 6,"; "4 or higher, where" -> "4 to 6, where"
- RULES-LIMIT-006 [ ]: "`R` is 5 or higher, if" -> "`R` is 5, if"
- RULES-LIMIT-037 [ ]: "`R` is 5 or higher, when" -> "`R` is 5, when"
- RULES-LIMIT-048 [ ]: "`LIFE-034` names, and" -> "`LIFE-034` names, in version 7 in the forms that `LIFE-113` gives them, and"
- RULES-WIRE-124 [x]: "2, 3, 4 and" -> "2, 3, 4, 5 and"; "4 and 5, then" -> "5 and 7, then"
- RULES-WIRE-013 [ ]: "2, 3, 4 or" -> "2, 3, 4, 5 or"; "4 or 5), in" -> "5 or 7), in"
- RULES-WIRE-023 [x]: "is 3 or" -> "is 3 to 6 (for 7 or"; "3 or higher." -> "7 or higher see `LIFE-059`)."
- RULES-WIRE-038 [x]: "The card" -> "Where the run parameter `R` is 6 or lower, the card"
- RULES-WIRE-040 [x]: "80 to 127)." -> "80 to 127), except that a `CLEARING` where the run parameter `R` is 7 or higher is read as `LIFE-044` says."
- RULES-WIRE-082 [x]: "3 or 4) with" -> "3 or 4; a `CLEARING` only where the run parameter `R` is 6 or lower) with"
- RULES-WIRE-083 [x]: "and 4), and" -> "and 4), for code 4 where the run parameter `R` is 7 or higher a `part` of at most 31 and a `more` of 0 or 1 (`LIFE-044`), and"
- RULES-WIRE-106 [x]: "24 to 47, `APPROVAL.state`" -> "24 to 47 (of which 24 to 31 are the fields of `LIFE-054` where the run parameter `R` is 7 or higher), `APPROVAL.state`"
- RULES-WIRE-110 [x]: "The card" -> "Where the run parameter `R` is 5 or lower, the card"
- RULES-AUTH-042 [x]: "When an" -> "Where the run parameter `R` is 6 or lower, when an"
- RULES-AUTH-046 [x]: "When an" -> "Where the run parameter `R` is 6 or lower, when an"
- RULES-SETTLE-031 [x]: "While an" -> "Where the run parameter `R` is 6 or lower, while an"
- RULES-SETTLE-036 [x]: "When the" -> "Where the run parameter `R` is 6 or lower, when the"
- RULES-SETTLE-037 [x]: "When the" -> "Where the run parameter `R` is 6 or lower, when the"
- RULES-SETTLE-038 [x]: "When the" -> "Where the run parameter `R` is 6 or lower, when the"
- RULES-SETTLE-040 [x]: "When the" -> "Where the run parameter `R` is 6 or lower, when the"
- RULES-SETTLE-046 [x]: "When the" -> "Where the run parameter `R` is 6 or lower, when the"
- RULES-SETTLE-047 [x]: "When the" -> "Where the run parameter `R` is 6 or lower, when the"
- RULES-STMT-027 [x]: "When a" -> "Where the run parameter `R` is 6 or lower, when a"
- RULES-INV-008 [x]: "When a" -> "Where the run parameter `R` is 6 or lower, when a"
- RULES-INV-009 [x]: "When a" -> "Where the run parameter `R` is 6 or lower, when a"
- RULES-INV-013 [ ]: "every APPROVAL slot; where" -> "every APPROVAL slot, its bytes 24 to 31 excepted where the run parameter `R` is 7 or higher; where"
- WORLD-005 [x]: "§2.4, §2.5, §2.6 or" -> "§2.4, §2.5, §2.6, §2.7 or"; "§2.6 or §2.7 the" -> "§2.7 or §15.1 the"
- WORLD-243 [x]: "2, 3, 4 and" -> "2, 3, 4, 5 and"; "4 and 5, then" -> "5 and 7, then"
- WORLD-244 [x]: "2, 3, 4 and" -> "2, 3, 4, 5 and"; "4 and 5, an" -> "5 and 7, an"
- WORLD-303 [x]: "2, 3, 4 or" -> "2, 3, 4, 5 or"; "4 or 5, and" -> "5 or 7, and"; "is 3, 4 or" -> "is 3, 4, 5 or"; "4 or 5, and" -> "5 or 7, and"; "version is 4 or" -> "version is 4, 5 or"; "4 or 5, and" -> "5 or 7, and"
- WORLD-304 [x]: "and for any" -> "and for 0, 6 and any"; "number above 5 and for 0 an" -> "number above 7 an"
- WORLD-305 [x]: "2, 3, 4 and" -> "2, 3, 4, 5 and"; "4 and 5, then" -> "5 and 7, then"
- WORLD-344 [x]: "than 3, 4 and" -> "than 3, 4, 5 and"; "4 and 5, an" -> "5 and 7, an"
- WORLD-345 [x]: "version 3, 4 or" -> "version 3, 4, 5 or"; "4 or 5 parameters" -> "5 or 7 parameters"
- WORLD-346 [x]: "version 3, 4 or" -> "version 3, 4, 5 or"; "4 or 5 parameters" -> "5 or 7 parameters"
- WORLD-374 [x]: "version than 4 and" -> "version than 4, 5 and"; "4 and 5, an" -> "5 and 7, an"
- WORLD-375 [x]: "rules version 4 or" -> "rules version 4, 5 or"; "4 or 5 parameters" -> "5 or 7 parameters"
- WORLD-376 [x]: "rules version 4 or" -> "rules version 4, 5 or"; "4 or 5 parameters" -> "5 or 7 parameters"
- WORLD-377 [x]: "rules version 4 or" -> "rules version 4, 5 or"; "4 or 5 parameters" -> "5 or 7 parameters"
- WORLD-409 [ ]: "version than 5, an" -> "version than 5 and 7, an"
- WORLD-410 [ ]: "version 5 have" -> "version 5 or 7 have"
- WORLD-411 [ ]: "version 5 have" -> "version 5 or 7 have"
- WORLD-412 [ ]: "version 5 whose" -> "version 5 or 7 whose"
- WORLD-056 [x]: "When the" -> "Where the rules version is 5 or lower, when the"
- WORLD-059 [x]: "`world::generate`" -> "Where the rules version is 5 or lower, `world::generate`"
- WORLD-060 [x]: "When the" -> "Where the rules version is 5 or lower, when the"
- WORLD-061 [x]: "When the" -> "Where the rules version is 5 or lower, when the"
- WORLD-062 [x]: "If the" -> "Where the rules version is 5 or lower, if the"
- WORLD-063 [x]: "`world::generate`" -> "Where the rules version is 5 or lower, `world::generate`"
- WORLD-085 [x]: "2, 3, 4 or" -> "2, 3, 4, 5 or"; "4 or 5), or" -> "5 or 7), or"
- WORLD-088 [x]: "2, 3, 4 or" -> "2, 3, 4, 5 or"; "4 or 5, and" -> "5 or 7, and"
- WORLD-091 [x]: "to 5 with" -> "to 5 and 7 with"
- WORLD-216 [x]: "§2.4, §2.5, §2.6 or" -> "§2.4, §2.5, §2.6, §2.7 or"; "§2.6 or §2.7, or" -> "§2.7 or §15.1, or"
- WORLD-273 [x]: "2, 3, 4 or" -> "2, 3, 4, 5 or"; "4 or 5, the" -> "5 or 7, the"
- WORLD-276 [x]: "2, 3, 4 or" -> "2, 3, 4, 5 or"; "4 or 5, the" -> "5 or 7, the"
- WORLD-278 [x]: "2, 3, 4 and" -> "2, 3, 4, 5 and"; "4 and 5 has" -> "5 and 7 has"
- WORLD-279 [x]: "2, 3, 4 or" -> "2, 3, 4, 5 or"; "4 or 5 lacks" -> "5 or 7 lacks"
- WORLD-358 [x]: "is 3, 4 or" -> "is 3, 4, 5 or"; "4 or 5, the" -> "5 or 7, the"
- WORLD-359 [x]: "of 3, 4 and" -> "of 3, 4, 5 and"; "4 and 5 has" -> "5 and 7 has"
- WORLD-360 [x]: "is 3, 4 or" -> "is 3, 4, 5 or"; "4 or 5 lacks" -> "5 or 7 lacks"
- WORLD-361 [x]: "version 3, 4 or" -> "version 3, 4, 5 or"; "4 or 5 manifest" -> "5 or 7 manifest"
- WORLD-381 [x]: "version is 4 or" -> "version is 4, 5 or"; "4 or 5, the" -> "5 or 7, the"
- WORLD-382 [x]: "version is 4 or" -> "version is 4, 5 or"; "4 or 5, the" -> "5 or 7, the"
- WORLD-383 [x]: "`rules_version` is neither 4" -> "`rules_version` is none of"; "is neither 4 nor" -> "is none of 4,"; "neither 4 nor 5" -> "none of 4, 5"; "nor 5 has" -> "4, 5 and 7 has"
- WORLD-384 [x]: "`rules_version` is 4 or" -> "`rules_version` is 4, 5 or"; "4 or 5 lacks" -> "5 or 7 lacks"
- WORLD-385 [x]: "rules version 4 or" -> "rules version 4, 5 or"; "4 or 5 manifest" -> "5 or 7 manifest"
- WORLD-386 [x]: "4 or higher, the" -> "4 or 5, the"
- WORLD-423 [ ]: "version is 5, the" -> "version is 5 or 7, the"
- WORLD-424 [ ]: "version is 5, the" -> "version is 5 or 7, the"
- WORLD-425 [ ]: "`rules_version` is not 5" -> "`rules_version` is neither 5"; "not 5 has" -> "neither 5 nor 7 has"
- WORLD-426 [ ]: "is 5 lacks" -> "is 5 or 7 lacks"
- WORLD-427 [ ]: "version 5 has" -> "version 5 or 7 has"
- WORLD-429 [ ]: "version is 5, and" -> "version is 5 or 7, and"
- WORLD-280 [x]: "2, 3, 4 and" -> "2, 3, 4, 5 and"; "4 and 5 and" -> "5 and 7 and"
- WORLD-313 [x]: "2, 3, 4 and" -> "2, 3, 4, 5 and"; "4 and 5." -> "5 and 7."
- WORLD-325 [x]: "2, 3, 4 or" -> "2, 3, 4, 5 or"; "4 or 5, then" -> "5 or 7, then"
- WORLD-109 [x]: "`world-design.md` §7, and W20" -> "`world-design.md` §7, W20"; "version is 5, that" -> "version is 5 or 7, and, in place of W14, W21 and W22 where it is 7, that"
- WORLD-113 [x]: "version is not 5," -> "version is neither 5"; "is not 5, if" -> "is neither 5 nor 7, if"
- WORLD-121 [x]: "version is not 5," -> "version is neither 5"; "is not 5, if" -> "is neither 5 nor 7, if"
- WORLD-127 [x]: "If the" -> "Where the manifest's rules version is not 7, if the"
- WORLD-128 [x]: "version is not 5," -> "version is neither 5"; "is not 5, if," -> "is neither 5 nor 7, if,"
- WORLD-223 [x]: "version is not 5," -> "version is neither 5"; "is not 5, `world::check`" -> "is neither 5 nor 7, `world::check`"
- WORLD-225 [x]: "version is not 5," -> "version is neither 5"; "is not 5, when" -> "is neither 5 nor 7, when"
- WORLD-281 [x]: "2, 3, 4 or" -> "2, 3, 4, 5 or"; "4 or 5 is" -> "5 or 7 is"
- WORLD-282 [x]: "2, 3, 4 or" -> "2, 3, 4, 5 or"; "4 or 5, the" -> "5 or 7, the"
- WORLD-283 [x]: "2, 3, 4 or" -> "2, 3, 4, 5 or"; "4 or 5, the" -> "5 or 7, the"
- WORLD-284 [x]: "2, 3, 4 or" -> "2, 3, 4, 5 or"; "4 or 5, a" -> "5 or 7, a"
- WORLD-285 [x]: "2, 3, 4 or" -> "2, 3, 4, 5 or"; "4 or 5, a" -> "5 or 7, a"
- WORLD-286 [x]: "2, 3, 4 and" -> "2, 3, 4, 5 and"; "4 and 5, `world::check`" -> "5 and 7, `world::check`"
- WORLD-388 [x]: "rules version 4 or" -> "rules version 4, 5 or"; "4 or 5, a" -> "5 or 7, a"
- WORLD-389 [x]: "version is neither 4" -> "version is none of"; "is neither 4 nor" -> "is none of 4,"; "neither 4 nor 5," -> "none of 4, 5"; "4 nor 5, where" -> "of 4, 5 and 7, where"
- WORLD-437 [ ]: "version is 5, if" -> "version is 5 or 7, if"
- WORLD-438 [ ]: "version is 5, if" -> "version is 5 or 7, if"
- WORLD-439 [ ]: "version is not 5," -> "version is neither 5"; "is not 5, `world::check`" -> "is neither 5 nor 7, `world::check`"
- WORLD-312 [x]: "2, 3, 4 and" -> "2, 3, 4, 5 and"; "4 and 5, `world::check`" -> "5 and 7, `world::check`"
- WORLD-132 [x]: "2, 3, 4 and" -> "2, 3, 4, 5 and"; "4 and 5, or" -> "5 and 7, or"
- WORLD-150 [x]: "2, 3, 4 or" -> "2, 3, 4, 5 or"; "4 or 5, `payments`" -> "5 or 7, `payments`"
- WORLD-289 [x]: "2, 3, 4 or" -> "2, 3, 4, 5 or"; "4 or 5, `world::mutate`" -> "5 or 7, `world::mutate`"
- WORLD-445 [ ]: "rules version 5, `world::mutate`" -> "rules version 5 or 7, `world::mutate`"
- WORLD-364 [x]: "version 3, 4 or" -> "version 3, 4, 5 or"; "4 or 5 base" -> "5 or 7 base"
- WORLD-394 [x]: "rules version 4 or" -> "rules version 4, 5 or"; "4 or 5 base" -> "5 or 7 base"
- WORLD-447 [ ]: "version 5 base" -> "version 5 or 7 base"
- WORLD-164 [x]: "at version 5) and" -> "at version 5, 9 at version 7) and"
- WORLD-191 [x]: "version is not 5" -> "version is neither 5"; "not 5 and" -> "neither 5 nor 7 and"
- WORLD-194 [x]: "2, 3, 4 or" -> "2, 3, 4, 5 or"; "4 or 5, `payments`" -> "5 or 7, `payments`"
