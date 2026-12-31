# Inspection of the text of rules version 7: reversal, and clearing in parts

Branch `cc/v7-text`, commits `c73a4fde..8836746e`, read on 30 December 2026 by an inspector who had not seen the work before. "Page" means the author's `FOR-INSPECTOR.md`.

## Verdict: DO NOT MERGE

One requirement was lost, and one new line restores it (finding 1). The rules themselves are sound: two models by the author and one of mine give the same tables on everything that was run. Once that line is there, no second inspection of the rules is needed; a run of `lines_check.py` and a look at the line will do.

The renumbering against version 6 (last part of this page) is a condition for merging the two versions with each other. It is no defect of this text.

## Blocking

**1. No requirement line says any more when the term of an approval starts.**

- Place: `rules/rules-specs.md`, `SETTLE-047`; `rules/approval-parts-specs.md`, `LIFE-072` to `LIFE-095`.
- What is wrong: `SETTLE-047` says that the confirm rule *and* the post rule set `settled_s` to the second of the step. It was valid at every version. It is now bounded as a whole to "`R` is 6 or lower", but version 7 replaces only the post half. `LIFE-074`, the new line for the confirm rule, speaks of `hold` and `confirmed_holds` alone. `LIFE-083`, `-088` and `LIFE-014` set `settled_s` for a posting, an ending and an expiry. `LIFE-095` lists the steps that leave it unchanged and excepts a confirming step, without saying what that step does. The *Words* of the page define the confirm rule as `SETTLE-023` to `-030`, which do not contain it either.
- Why it matters: this second is the start of the term, which is Julian's sixth answer. The expiry rule and the invariants V26, V29 and V30 count from it. The design states it (§5, and "the same" in §7) and the examples show it (P1: 122,400), so a builder would probably get it right. But no requirement could be cited by the test or by the code. A declined request loses its line as well.
- How known: I searched every line of the rules leaf that names `settled_s`, and read each.
- Smallest change: one new line, for example: "Where the run parameter `R` is 7 or higher, when the confirm rule moves an approval to `APPROVAL.state` 1 (`OPEN`) or 3 (`DECLINED`), the card year shall set its `APPROVAL.settled_s` (`u32` at byte 60) to `now`." Or leave `SETTLE-047` unbounded for the confirm rule and bound only its post half.

## Not blocking

**2. An old line can be read against the new count of purchases.** `STMT-025` is marked as implemented and has no bound. It says that a statement includes "every clearing that the step posts" in `purchase_count`. At version 7 a part is a clearing, and `LIFE-078` and `LIFE-098` count two parts posted by one step once. A builder who follows `STMT-025` counts two. Change: bound it to 6 or lower for the count, or write "every posting of the step".

**3. No example, vector or stream has a part or a reversal stamped outside the range of the run.** Two errors that I planted in the author's model went unnoticed for this reason: "the timestamp of a reversal is not judged" and "the last second of the range is accepted on a part". They passed 47 examples, the 114 vectors that are streams and 75 random streams. The rule is in the text. Until the Rust fixtures of mutation kinds 22 and 68 exist, nothing tests it. Change: two rows in example X1, a `REVERSAL` and a `CLEARING` stamped at `END_NS`, both dead-lettered with reason 11.

**4. A sentence of the world design is false at version 7.** World design §7.2: "In every manifest `generate` writes, `requests_expected_approved = clearings + clearings_beyond_range`, and in versions 4 and 5 `+ approvals_never_cleared`". With parts there are more clearings than approvals. §15.3 says that the equation holds only up to version 5; §7.2 has to say so too.

**5. The table of wrong programs that pass every invariant is not complete.** Design §9 lists eight and refers to the version 4 design for the rest. Three more pass every invariant, as shown on 20 streams each:

- a posting to an approval that is still `PENDING` leaves `settled_s` (example P12 shows it);
- a posting to a `DECLINED` one leaves `settled_s` (P17);
- a posting to a declined request is not counted as a purchase (P17).

Each is caught by an example and by the vectors, so nothing is unprotected. Change: add the rows, or begin the table with "among them".

**6. Two sentences of the rules design are not true at version 7.** §6.3 says that `flags` is written once, by the step that posts, and that no later step changes it. It also says that `settled_s` becomes the second of the step whenever a rule applied. The section says earlier that the version 7 rules replace the post rule "and what this section says of it", which covers both, but the two sentences stand 17 lines later without a bound. Change: "up to version 6" in both.

**7. The page and the notes give a wrong range.** They say `WORLD` 465 to 553. The highest id is 548, which makes 84 lines. The total of 249 new lines is right.

**8. Smaller matters of wording.**

- `WIRE-084`, `WIRE-085`, `WIRE-115` and the *Words* of `rules-specs.md` list the kinds of record without `REVERSAL`.
- The list in world design §7.1 of properties that pass over an unknown kind lacks W21 and W22; `WORLD-515` has them.
- World design §15.4 says for W22 "with the reversal's payload", and for W21 the clearing's payload "but for `part` and `more`"; `WORLD-519` and `-520` compare payload bytes 0 to 15 only. Read by the design, mutation kind 67 (a reversal with a payload byte set) breaks W22 as well as W3; read by the line, W3 alone, as the table of §15.5 has it. The line should win: write "with the first 16 bytes of its payload" in both.
- Missing commas make three sentences hard to read: world design "the set `expiry` a version 4 world the set `limits`" and "at 4 on to `uncleared_permille` at 5", and rules design §6.3 "in version 4 `mid-year-rule-design.md` §6 in version 5".
- Example P5 says that six days lie between its two parts. It is five days and 18 hours.

**9. Small omissions in the account of the source** (design §12, §12.1). Rule 2.11.1 names a third event that calls for a reversal, a request sent in error, in force from 1 July 2026. Fuel dispensers are exempt from the duty. Rule 2.11 has a further case, a reversal for suspected fraud within 72 hours (2.11.3). Rule 2.7 on the presented amount is written for dual message transactions. None contradicts the design.

## What I ran, with my numbers

**My own model**, written from the text before I opened the author's models:

| Run | Result |
|---|---|
| The 47 worked examples, also with a restart at every barrier | 47 of 47; 2,000 values, state names, reasons and outcomes included; 0 differences; no invariant violated |
| The two known records (`LIFE-052`, `-053`) | both checksums right |
| 2,500 random streams of my own generator, seeds 100 to 2599, against both of the author's models | 466,692 records, 71,052 barriers: 0 differences, 0 violated invariants. Restarts at every barrier and at three single ones change nothing |
| The change from version 4 to 5 in the middle of those streams, over parts and reversals that both versions reject | 2,500 streams, each equal to version 5 throughout |
| 600 streams with no reversal and only single final clearings, at versions 5 and 7 | 90,768 records, 16,754 barriers: equal but for `parts` and bit 3 of `legs` |
| The 11 planted images of proof §17.4 under my invariants | each row violates the invariant it names |
| The generated set `parts` through my model | 8,210 records, 71 barriers, no violation, no dead letter, no flagged approval, the same floors |
| Each of the mutation kinds 54 to 68 on 8 targets of `parts`, my model against the author's first | equal tables at every barrier in all 120 streams; the four kinds of repeats leave every table as it was; 59, 60, 64, 67 and 68 give one dead letter each, reason 11. (This run was stopped by its own time limit after kind 59 and continued from kind 60) |

The generator aims 23 kinds of story at the places named in my task: the last window of the term, parts over two cycles, 32 parts, a number used twice, two final parts, a part before its request, reversals before, after, beyond, repeated and exchanged, the request limit, late fees.

**By hand** I worked P2, P4, P5, P6, P8, P9, P12 to P16, P18 to P20, P22, P23, B4, B6 to B8, B12, B15, B18, X1, X2, X5 and X6: 27 of the 47. All are right. The arithmetic under the tables is real: it gives the step from one row to the next, with the operands of the example, and is not a list of results.

**The author's commands**, run again in a copy:

| Command | Page | Mine |
|---|---|---|
| `parts_check.py examples` | 47 of 47, 2,789 values each | the same |
| `parts_check.py raised` | 1,523, 0 not noticed | the same |
| `parts_check.py planted` | 11 of 11 | the same |
| `parts_check.py vectors` | 160, 0 differences | the same |
| `parts_check.py compare 400`, first seed 1000 | one of three runs, 0 differences | 0 differences in 159,878 records, 30,077 barriers, 11,028 restarts; I did not repeat the seeds 1400 and 1800 |
| `parts_check.py misreadings 120` | 46 of 46, eight silent | the same, and the same eight |
| `parts_prose.py` | right; 268 raised, 0 not noticed | the same |
| `parts_world.py` | 8,210 records, all floors | the same, `ingress.bin` with SHA-256 `492107d1…3d7fbb` |
| `parts_world.py attacks`, `year` | 15 kinds; busiest account 834 | the same: the four kinds of repeats leave every table as it was, 59, 60, 64, 67 and 68 give one dead letter each, a second final part sets bit 4; busiest account 834 |
| `limit_check.py examples`, `check.py examples` | 49 and 34 | 49 of 49, 2,258 values, and 34 of 34, 1,342 values, for both models of each |
| `lines_check.py`, `sections_check.py` | 2,762 lines, 249 new; 264 references | the same |

**The lines, by a script of my own:** 249 new ids, each `[ ]`, each with one "shall"; none lost, none twice; 130 old lines changed, 102 of them `[x]`, no marker changed. The page's list of the 130 is the diff.

**Errors that I planted: 51.**

- *28 in the author's first model*, of other kinds than the author's 46. Examples, vectors or streams notice 25. Two are finding 3. One turned out to be no error: a reversal is at least 1 cent, so the first one always raises the total.
- *23 in the pages*: 13 in the examples, 5 in the design, 5 in requirement lines. The author's two scripts notice 5: a changed time, two changed inputs and one changed outcome of an example, and one value in the table of §9.

What nothing notices in the pages, and only a reader can hold:

- every sentence without a number. "Carries no flag" can become "carries a flag" (P6), "rises by 1" can become "rises by 2" (P3), and in X6 the two versions can change places;
- the reason code of a dead letter, and the word of a state beside its number. My own reader of the examples compares both, and they are right;
- the legend at the head of the examples, where `flags` 2 and 4 can change places;
- the rules in the design, apart from the tables of §9 and proof §17.4;
- **every requirement line.** "Unchanged" can become "set to `now`" in `LIFE-086`, which would renew the term. No script holds a line to a model.

This is not special to version 7, but the page's sentence that "every equation, number, date and example name in the sentences is right" must not be taken for more. I compared the lines of the rules leaf with my model by reading.

**How independent are the author's two models?** The page's claim holds: they are written in two different ways. The first applies the five rules one after the other. The second computes the slot after the step from totals, and judges a record through a twin. They still share an author, the reader of the examples, the builder of records, the checksum, the stream generator, the judge and the invariants, and each stands on one of the two models of version 5. A misreading by the author would be in both. That is what my model was for, and it found none.

**The Rust tests that read documents:** `cargo test -p nc-gym-card --lib --test proof-core --test proof-errors` in a clone at `8836746e`, under the machine lock from 17:53:58 to 18:00:49 on 30 December. The result is 826 passed and 2 ignored in the library, 234 passed in `proof-core`, 74 passed and 2 ignored in `proof-errors`, 0 failed. Both tests that read a design document are among those that passed. The machine was suspended from 14:14:53 to 15:12:46. This run began after that, so no Rust run had to be repeated. No Python run of mine was open across the suspend.

## Silent or double places

- What a reversal or a part does to an approval that the network gave for a late issuer. The text says only that a reversal waits and that a part does not. No example can exist before the merge.
- `LIFE-078` against `STMT-025` (finding 2).
- The start of the term (finding 1).
- The payload that W21 and W22 compare (finding 8).

In the rules themselves I found no other place that left my model a choice.

## Statements about outside sources

I read rules 2.5 to 2.12 and 3.15.1 with the additions for the United States in the text copy of the edition of 9 June 2026.

- **Confirmed:** every row of design §12 and §12.1 on 2.7, 2.8 with its third footnote, 2.9, 2.10.1.1, 2.11, 2.11.1, 2.11.2 and 3.15.1. The design claims no more than the words carry. The additions for the United States contradict nothing.
- **Confirmed: all eight places where the page corrects the rulings page.** The two that matter: a reversal after partial clearings exists in the source (2.10.1.1, item 1), and an issuer must accept a late presentment when the account is in good standing (3.15.1).
- **Confirmed** in Regulation Z, read at eCFR as of 22 December 2026: comment 56(b)(2)-1, 1026.7(b)(2) and 1026.12(e)(2).
- **Silent:** Regulation Z says nothing about several shipments of one purchase or about how a statement counts purchases (forks 6 and 7). The manual names no part and no reversal among the ways to extend a term, which supports the first answer without stating it.
- **Contradicted:** nothing.

## The six answers and the allotment

| Answer | Applied in |
|---|---|
| No renewal by a part or a partial reversal | `LIFE-086`, `LIFE-094`, HR-L4; P4, P5, B11 |
| One term for every approval | HR-L4, design §12.1 |
| No extending request | HR-L4, design §12.1 |
| A reversal carries the total so far | `LIFE-067` to `-069`, HR-L5; B3, B17 |
| A part after the final one is posted in full and flagged | `LIFE-075` to `-083`, HR-L8; P2, P10 |
| The start of the term as in version 4 | design §5, §7, §12.1; P1. **No requirement line (finding 1)** |

APPROVAL bytes 32 to 47 and 51, bit 2 of `legs` and record kind 7 are free: `LIFE-054`, `LIFE-056`, `TICK-041` and V13 keep them zero. No text of a later area is written. No specs file names a card network. The decision document reads cold and does not tell its own history. The edits to shared files are lists of versions, bounds and pointers, and each is needed.

## The ten forks

1. **A part overtaken by the final one is flagged as late.** Follows the ruling. The flag then means "arrived after the end", not "the merchant broke a rule". A specialist will accept it if nobody uses it as proof. Cheap to reverse.
2. **A part number used twice counts once, also when the second record has another amount.** This is the one a specialist will object to. A merchant that numbers two shipments alike loses the second amount, and the account shows no trace. Dropping it follows from the rule for repeats; dropping it *silently* does not. One free bit of the slot, or a dead letter when the amounts differ, would show it. It is cheap now and dearer once streams are fixed.
3. **A reversal above the approved amount is kept as named.** Right, because the request can still be on its way.
4. **"Cleared" if anything was charged, else "reversed".** Clear, and it does not depend on which message came last.
5. **A part before its approval ends the approval.** Consistent with version 1. A builder will be tempted to hold the rest.
6. **One purchase for each step that charged the approval.** The rule of ruling L8 and the reason given with it do not agree: "one approval is one purchase, however it clears" would count an approval once, whatever the number of steps. The text follows the rule, and the limit of 2,047 approvals rests on it. A specialist would rather say that every presentment is a line of its own on a statement, which is neither. No amount and no past-due mark depends on it. Ask Julian to confirm the rule, not the reason.
7. **A statement shows what its cycle charged.** No real alternative.
8. **A mark for a second final part.** Useful; nothing else shows two in one window.
9. **2,047 approvals per account.** Ruled. `32 × 2,047 = 65,504` fits 16 bits, and 2,048 would not.
10. **Shares of split and reversed purchases in the test world.** Invented, and the text says so.

Where money or a past-due mark is decided I worked both sides by hand. P14 and P15: one purchase in two cycles; when the first minimum is missed, the fee is computed from the statement that has the first part alone. P9: under the alternative of fork 2 the second amount would be on the balance.

## Merging with version 6 (`cc/v6-text` at `11759274`)

Version 6 is itself under inspection, so these numbers can move. A trial merge gives 97 conflicts in 11 files; 95 old lines were changed by both.

**154 requirement ids were taken twice.** Version 6 keeps its numbers, version 7 moves:

| Prefix | Version 6 has | Version 7 has | Move version 7 to | Add |
|---|---|---|---|---|
| `ENGINE-OPS` | 079–099 | 079–089 | 100–110 | 21 |
| `ENGINE-TICK` | 039–045 | 039–043 | 046–050 | 7 |
| `ENGINE-SETTLE` | 089–092 | 089–094 | 093–098 | 4 |
| `ENGINE-RUN` | 228–234 | 228–235 | 235–242 | 7 |
| `WORLD` | 465–535 | 465–548 | 536–619 | 71 |
| `PROOF` | 1318–1375 | 1318–1373 | 1376–1431 | 58 |
| `RULES-LIFE` | none new | 038–116 | stays | 0 |

| Other numbers | Version 6 | Version 7 now | Version 7 after |
|---|---|---|---|
| Mutation kinds | 54–64 | 54–68 | 65–79 |
| Draw concerns | 14, 15, 16 | 14 `PARTS`, 15 `REVERSAL` | 17, 18 |
| World properties | W21 | W21, W22 | W22, W23 |
| Stream rank | 7 `ADVICE` | 7 `REVERSAL` | 8 |
| Section of `proof-specs.md` | 10 | 10 | 11 |

No collision: invariants (VS1 to VS6 and VP1 to VP8), house rules (HR-S and HR-L), record kinds, response codes, bits of `legs`. The new sections engine §11, world §15 and proof §17 are free in version 6. Version 6 uses no byte of APPROVAL, so the clash over bytes 32 to 35 that the page fears is gone; the row "Stand-in processing" in `rules-design.md` §12, which claims `32..40`, falls away with version 6's own text of that document.

**What becomes untrue once version 6 exists:**

- *There is no version 6*: rules design §1, parts design §1, engine §11, world §15, proof §17, `ENGINE-RUN-231`, the row `R = 6` of X4, and every list "1, 2, 3, 4, 5 and 7": `WIRE-013`, `-124`, `ENGINE-RUN-036`, `-144` to `-148`, `PROOF-575`, `-577`, `-597`, `-646`, `-666`, `WORLD-304`, and the lists in the engine, world and proof designs.
- *Kind 7 is unknown*: `LIFE-051`, `ENGINE-RUN-234`, `WORLD-511`, `-513`, `-514`, `-515`; "the six kinds of version 5 and `Reversal`" in engine §11.4.
- *Bit 2 of `legs` is zero*: `LIFE-056`, design §5 and §11.
- *Version 7 is version 5 with parts*: `LIFE-039`, `ENGINE-OPS-080`, `-086`, `ENGINE-RUN-235`, `PROOF-1324`, `-1350`, `-1362`, `-1363`, `WORLD-482`, `-488`, `-522`, `-523`, `-525`, and "A version 7 world is a version 5 world". The comparison that holds is then with version 6. `LIFE-039` in particular fails for any stream with a late request, which version 7 will answer through the network and version 5 does not.
- *"5 or lower" must become "6 or lower"*: `WIRE-110`, `LIMIT-006`, `-037`, `ENGINE-OPS-021`, `-077`, `-081`, `-087`, `ENGINE-TICK-038`, `-042`, `ENGINE-RUN-230`, `PROOF-1323`, `-1345` to `-1347`, `WORLD-056`, `-059` to `-063`, `-386`, `-432` to `-436`, `-440`, and "in a run with `R <= 5`" in design §8.
- *An open approval has the response `APPROVED`*: V8, V11 and VP2 (`LIFE-099`, `-101`, `-105`). Version 6 adds the response `STANDIN_APPROVED`, whose holds open too.
- *A well-formed stream has no flag*: `LIFE-112`, `WORLD-486` and design §8. At version 6 a stand-in approval that was never advised is cleared with `NO_APPROVAL` in a well-formed stream.
- *The manifest has 22 lines of versions 2 to 5 and eight more*: world §15.3. The four `STANDIN_*` parameters and the counts of version 6 come between.
- *Lines bounded "6 or lower" that version 6 changes itself*: `INV-008`, `LIFE-027`, `-034`, `-037`, `WIRE-082`. Take version 6's words and add version 7's bound.

One rule is missing from both texts and has to be written at the merge: a reversal, and a part, for a stand-in approval that was not advised yet.

## For the code lanes: places in the Rust code

Only two tests read a design document while they run: `gym/card-year/tests/proof-errors.rs:164` (the table of assertions in the proof design) and `gym/card-year/tests/proof-core/versions.rs:606` (the world lines with "scale `release`"). Both parts are as in the base.

The page names one place, `src/run/inputs.rs:55`, which prints the versions as a range. A list with a gap also breaks (all under `gym/card-year/`):

- `src/wire/consts.rs:6`, `RULES_VERSIONS` as a range, `1..=4` in this base; its users `src/run/inputs.rs:49` and `:72`; `src/wire/plan.rs:245`, whose refusal prints "must lie in {start} ..= {end}";
- `src/world/params.rs:297`, `:536`, `:547`, `:613`; `oracle/src/plan.rs:47` and `:49`, `1..=5` and "none of 1, 2, 3, 4 and 5";
- `src/wire/plan.rs`, where the bound of `N` is one constant and now depends on `R`;
- `src/wire/record.rs:30` to `:55`, the kinds by version; `src/wire/layout.rs:597` and `:625`, the one layout of APPROVAL and the one payload layout that `CLEARING` shares with the authorization legs;
- `src/settle/settlement.rs:449`, the states by version;
- `src/world/mutate/edit.rs:245`, the list of kinds that `unknown_kind` draws from; `src/world/mutate/tests.rs:225`, the number of its offers; `tests/world-mutate.rs:99`, the count of kinds;
- tests that take 5 or 6 for an unknown version: `tests/wire.rs:348`, `:349`, `:385`, `tests/run-start.rs:1022`, `:1040`, `:1354`, `src/run/inputs/tests.rs:200`, `tests/proof-core/versions.rs:365`, `oracle/tests/payments.rs:154`, `oracle/tests/late_fee.rs:1165`. Version 5 changes most of them first; none of them takes 7 for unknown;
- `tests/proof-matrix.rs:334`, the hash over the fixtures of the kinds of version 1, must *not* change.

## Not verified

- No line of version 7 was tested against a program, because none exists. None of the models was compared with the Rust oracle at version 7.
- Whether `hostile-parts` meets its floors with the Rust draws (`PROOF-1329`, `-1330`). The page says so too.
- The hash of the PDF of the manual. I read the text copy.
- The compare runs of the author with first seeds 1400 and 1800.
- Version 6 beyond what the merge needs: I read its stand-in design, its lines and its world tables, and did not judge them.
- The epochs of `P21-aimed`: I read the count and did not run a kill.
- The four Rust tests marked as ignored, which need a release build or a long run.

---

# Second look, 31 December 2026: `cc/v7-text` at `de7851bc`

## Verdict: MERGE

The one blocking finding is closed. Nothing on the joined line has to change because of my first look. The verdict covers the text of version 7 at `de7851bc`, and on the joined line `cc/line` (read at `19c16cfe`) only the rule for a part or a reversal that overtakes the advice.

## 1. The blocking finding

**Closed: the start of an approval's term.** The new line `LIFE-117` says that at version 7 or higher the confirm rule sets `settled_s` to the second of the step, for an approval that becomes `OPEN` and for one that becomes `DECLINED`. The *Words* now count it to the confirm rule, `LIFE-095` excepts every use of that rule, and the index in design §14 names it. `SETTLE-047` keeps its bound, so the two lines together cover every version. The joined line has `LIFE-117` with the same words.

I worked the case again with my model. A program whose confirm rule leaves `settled_s` alone fails 29 examples, P1 first: 122,400 is right, 0 is wrong. One that forgets only the declined request fails four: P17, P20, B13 and B14. On 75 streams of version 7 the first breaks V26. No invariant sees the second, and design §9 now says so.

The stamps outside the range were finding 3, which did not block. They are closed as well, see below.

## 2. The findings that did not block

| Finding | At `de7851bc` |
|---|---|
| 2. `STMT-025` against the count of purchases | Taken. It now says one for each approval the step posts to |
| 3. No stamp outside the range | Taken, and more than I asked for. X1 has a part and a reversal stamped one step too late and one second too early, which are refused, and one of each at the last accepted edge. Five wrong programs, my two among them, now fail X1 and only X1 |
| 4. False sentence in world design §7.2 | Taken |
| 5. Wrong programs that pass every invariant | Taken. The table has my three and a fourth, the declined request; twelve in all |
| 6. Two sentences of rules design §6.3 | Taken |
| 7. The page says `WORLD` 465 to 553 | **Left**, on the author's page and in the notes. The highest id is 548. It concerns no builder |
| 8. Wording | Taken, all of it |
| 9. Omissions about the source | Taken. I compared the new rows on 2.7, 2.11.1 and 2.11.3 with the manual: right, the exempt trades and the 72 hours included |

The scripts check more than before. A wrong reason code, and a legend with two flags exchanged, went unnoticed the first time and are noticed now. What a requirement line or a sentence says in words is still held by no script: "to `now`" changed to "to 0" in `LIFE-117` passes both. The heading of `parts_prose.py` now says so itself. That matters to a builder in one way: the lines have to be read, and a green script is no proof of them.

## 3. What I ran at `de7851bc`

| Run | Result |
|---|---|
| My model over the examples, also with a restart at every barrier | 47 of 47, 2,027 values, 0 differences, no invariant violated |
| My model over the vectors | 170 of 170, 71,475 records, no invariant violated. They lack stand-in, as is known |
| My model against both of the author's, 150 new streams, first seed 91000 | 29,230 records, 4,872 barriers, 0 differences; the change from version 4 to 5 in each |
| The author's `parts_check.py examples`, `vectors`, `planted`; `parts_prose.py` | 47 of 47 with 2,928 values each; 170, 0 differences; the last rows of the planted images right; 631 numbers raised, 0 not noticed |
| The author's `lines_check.py`, `sections_check.py` | 250 new lines, none lost or double; 134 old ones changed, no marker changed; 265 references, all exist |

My reader of the examples had to learn the word "stamped". The rules in my model did not change.

I made no Rust run. The fix changes `proof-design.md` and `world-design.md`. The one table of the proof design that a Rust test reads is the same byte for byte, and `world-specs.md`, which the other test reads, is not touched.

## 4. A part or a reversal that overtakes the advice

My first look said that this rule was missing from both texts and had to be written at the merge. **It is written, and it answers what I asked.** `LIFE-118` rules on the part: it is posted, ends the approval with `NO_APPROVAL`, and no hold is created later, whatever the advice says. `LIFE-119` rules on the reversal: it waits, and the step that finds the approval advised creates the whole hold and releases the reversed part. This is reading A of the ruling for both. It is also what each text already said about its own nearest case: a clearing before its advice in version 6, and a part or a reversal before its request in version 7.

I added stand-in to my model from `stand-in-design.md` §2 to §6. **With reading A it gives every value of both cases:** P24 with 81 values, B19 with 72, 0 differences. The other readings fail:

| Reading | P24 | B19 |
|---|---|---|
| A, as ruled | right | right |
| B, the first part counts as the news | 18 values differ; the request for 38,000 is refused | not concerned |
| C, the approval goes on waiting | 16 values differ; the same request is refused | not concerned |
| The reversal ends the approval at once | not concerned | 5 values differ |

I knew the stated values when I ran this. B19 takes back the whole amount, so a partial reversal before the advice has a requirement line and no example. The fresh reader's page `7-READER.md` found that before me, with the streams that are missing; I did not repeat it.

Reading A is still the coordinator's ruling and not Julian's. The question for a specialist stands: does an issuer place a hold for the rest when the advice comes after the first part?

## 5. Not verified in the second look

- The rest of the joined line, and version 7 against any program.
- The invariants on P24 and B19: I compared values only.
- My stand-in addition on random streams. It was made for these two cases.
- The author's long runs (`compare`, `misreadings`, `raised`, `attacks`) at `de7851bc`.
