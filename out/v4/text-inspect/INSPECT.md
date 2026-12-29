NOT FIT

Text of rules version 4, `cc/v4-text` at `1b6ad50c` against `0df5b169`. One contradiction between a line that stands and the new lines makes it NOT FIT by the measure given. It takes one phrase to repair. No stated value is wrong, no byte or bit is claimed twice, and no changed line alters versions 1 to 3. Paths are below `docs/intent/gym/card-year/`.

## Blocking

**B1. `SETTLE-057` forbids what the expiry lines demand.** `rules/rules-specs.md`, `NC-GYM-CARD-RULES-SETTLE-057`, `[x]`, no version bound: at an effective TICK the card year "shall change no bytes of any slot other than bytes ... 48 to 50 and 52 to 63 of APPROVAL slots ..., **and these only as a SETTLE or STMT line states**". `LIFE-011` to `LIFE-014` change `state`, `hold`, `settled_s` and `confirmed_holds`, and `LIFE-022` and `LIFE-023` write the late clearing's state and flags. None of them is a SETTLE or STMT line. The header of `approval-life-specs.md` keeps the old line in force: "Every line of that file which does not end at `R` 3 holds beside the lines here." The byte ranges are right; the last clause is not. The line is not among the 108 changed ones.
Correction: "... and these only as a SETTLE or STMT line or, where `R` is 4 or higher, a LIFE line states."

I searched the unbounded lines of the rules file for exclusive wording ("only", "no other", "unchanged", "never", "other than") and read those that touch what expiry writes. I found no second case.

## Should be repaired before the oracle and the pipeline are written

**M1. A wrong expiry that every example and every invariant lets pass.** The rule compares `now - settled_s` with the term, `now` being the second of the step (`approval-life-design.md` §5, `LIFE` header). A program that compares the end of the last closed day instead (the `D` of V26) differs only when a step closes a day at another time than midnight.
- 0 of the 32 examples notice it. No invariant does, in 300 random streams of which it changed 9. 22 of the 240 vectors notice it, but no line in the tree names those vectors. Otherwise only `hostile-expiry` could find it, if its one damaged TICK happens to stand at a midnight that matters.
- Two sentences invite it. HR-L2: "to the first step that closes a day at or after its end". `proof/proof-design.md` row R7: "by the first step that closes a day at or after the end of the term". Is the step at or after the end, or the day that it closes? §5 decides for the step.
- Differing stream, worked with the model: `HOLD_DAYS` 7, cycle day 28, no TICK after 8 Jan 23:00 and before 9 Jan 12:00; on 2 Jan 09:30 `AUTH_DECIDE` and `AUTH_RECORD` for slot 7 (30,000) and slot 8 (10,000).

| After the TICK of 9 Jan 12:00 | slot 7 | slot 8 | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|
| by §5 | `EXPIRED`, 0, `settled_s` 820,800 | `EXPIRED`, 0, 820,800 | 0 | 50,000 |
| by the day's end | `OPEN`, 30,000, 208,800 | `OPEN`, 10,000, 208,800 | 40,000 | 10,000 |

Correction: add this stream as an example (with a CHECKPOINT after that TICK) and raise the counts in `PROOF-1207`; add the mutant "The term is compared with the end of the closed day" to `proof-design.md` §11.2 and to the list in `approval-life-design.md` §6; reword HR-L2 to "to the first step at or after its end that closes a day", and R7 alike.

**M2. No example has two holds of one account ending in one step.** A program that ends at most one hold per account and step passes all 32 examples. V26 finds it in 28 of the 33 random streams it changed, and not at a step off midnight. None of the floor lines `WORLD-397` to `WORLD-402` asks for such a pair in `expiry`. The two slots of the example above close this too.

**M3. The list of what the invariants do not show is short.** `approval-life-design.md` §6 names five wrong programs. My runs confirm that all five pass every invariant. Three more do:
- M1's program;
- a late clearing that is not counted in `cycle_purchase_count` (93 of 300 streams changed, no violation; the examples find it);
- `settled_s` of the expiry set to midnight instead of the step's second (15 changed, V29 speaks in 5; L10 alone among the examples finds it).

The section says "Some wrong programs", so it is incomplete and not false. Correction: add the three, each with the example that states the value.

**M4. An approval that nobody noted, with a clearing and a term that is over.** `engine/engine-design.md` §4.1: the look "applies the expiry rule to those that are `OPEN` and at their end", and also "an approval that the confirm or the post rule would change and that nobody has noted stays as it is". For an open approval with an unposted clearing and a term that is over, the first sentence expires it and the second does not. `SETTLE-087` forbids only confirming and posting. Only a defect of the index leads there, and a debug build panics first; but the test of `SETTLE-087` has to pick a side.
Correction: "the look skips an approval to which the confirm or the post rule applies", and in `SETTLE-087` "shall neither confirm, post nor expire it".

**M5. "is 4" where the ruling asks for "or higher".** RULINGS-V4 wants "4 or higher" for what must hold at every later version. The LIFE lines follow it. These 16 new lines do not: `ENGINE-OPS-055`, `-TICK-031` to `-033`, `-SETTLE-087`, `-088`, `-RUN-205`, `-207`, `-209`, `PROOF-1194`, `-1196` to `-1198`, `-1200`, `-1205`, `-1234`; and the new clause in the changed line `PROOF-206`. Version 5 would have to touch each. (`LIFE-002` and `LIFE-006` name 4 rightly. The world lines list versions one by one by their own older convention.)

## Small

- `PROOF-1217` is the one new line whose id no design document cites; `proof-design.md` describes the fixture without it. `WORLD-398` to `-401` are cited by a range.
- `world/world-design.md` §8.3, kind 46, lists W4, W5 and W19 as broken. By reasoning W6 is always broken too: the clearing lands between a midnight TICK and its CHECKPOINT.
- `rules/rules-design.md` §12 holds APPROVAL byte 51 for reversal and parts; `approval-life-design.md` §7 calls it free in the row *Disputes*. Version 4 does not use it. One place should say who may have it.
- `engine-design.md` §4.1: the look "adds less than what the day costs already". Nothing measured says so, and `proof-design.md` §13.2 lists the cost as not measured. Say "is expected to add less".
- All four specs headers take the versions "the program follows" from `gym/card-year/README.md`. That README still says versions 1 and 2, while `src/wire/consts.rs` accepts 1 to 3. Older than this branch, but fork 2 now rests on it.
- `world-design.md` §8.3 sends a reader to step 4 of §8.1 for exit 64; it is step 5. Older than this branch.

## 1. Model and silences

The version 3 model was extended from the text alone, and version 1 to 3 values still agree (2,956 of 2,956). No guess was needed for a stream that the program accepts. The two places where the wording leaves two readings are M1 (settled by §5) and M4 (only after a defect).

| Point | What the text says | Where |
|---|---|---|
| Day of expiry | inclusive, `now - settled_s >= term`, whole seconds of the step; only at a step that closes a day; several closed days count as one look | §5, `LIFE-016`, `-017` |
| Clearing in the last window | in time, no flag | §5, L4 |
| Clearing after | in full; `AFTER_END`, with `OVER_CLEARED` when above; the hold is not released again; a purchase of the step's cycle, so in the next balance, minimum and possible late fee | §5, `LIFE-021` to `-024`, L28 |
| Second clearing | no effect | §5 |
| Never confirmed or declined | no term, no expiry | `LIFE-019` |
| Restart | the table alone decides | L26 |
| Term 1 and 3,660, others refused | stated | `LIFE-001`, `-002`, X2 |
| Versions 1 to 3 | do not read the parameter, never write state 4 or flag bit 2 | `LIFE-005`, `ENGINE-TICK-034` |

Claims at version 3: state value 4 and `flags` bit 2 are free in the tables of `rules-design.md` §4 and §12. No byte, record kind, response code or `legs` bit is added.

## 2. Examples

32 of 32 agree: 1,121 values, 0 differ. Also worked by hand: L1 to L3, L19, L22, L23, and all six added by the author, L25 to L30. L26 was resumed in a new model from the table bytes alone.

## 3. Vectors and random streams

- 240 of 240 vectors agree, 30,514 records, no invariant violated.
- 2,000 random streams (seeds 1000 to 2999), 69,326 barriers: 3,543 approvals expired, 1,264 late clearings, 649 of them above the approval. V1 to V30 hold at every barrier. A run resumed up to four times from the table alone ends equal. Version 3 equals version 4 with a term of 3,660 days, and ignores `HOLD_DAYS`.
- 31 planted misreadings, 300 streams each. **Eight pass every invariant or nearly so**: a hold ends at any step; expiry before posting; a late clearing keeps `settled_s`; a late clearing without `OVER_CLEARED`; `settled_s` is the end of the term (these five are in the text's own list); the end of the closed day (M1); a late clearing not counted; and `settled_s` is midnight (noticed in 5 of 15). Of the eight, only M1's passes all examples as well.
- The other 23 are reported by an invariant.

## 4. The lines

- 130 new and 108 changed, counted by script. Ids are unique, no line vanished, no marker changed. Each new line has exactly one "shall"; none has "should", "may" or "might".
- Of the 108, all but seven change a version bound alone. The seven are those the author names: `WORLD-005`, `-109`, `-239`, `-242`, `-303`, `ENGINE-RUN-004`, `PROOF-206`. None changes what versions 1 to 3 do.
- Fork 2 stands in all four headers, so no `[x]` line claims version 4. The header also promises that unbounded lines "are checked" before a further version is followed. B1 is what that check finds.
- I found no rule of `approval-life-design.md` §3 to §6 without a line.

## 5. Proof lines

| Wrong program | Caught by |
|---|---|
| Expiry only at a restart, or only for addressed approvals | L1, uninterrupted |
| Ends of terms kept in memory | `L26-aimed` only; it passes every uninterrupted run |
| `AFTER_END` without posting | L5, V27, V16 |
| Hold released twice | L1, V1 |
| Term compared with the end of the closed day | **nothing that is certain to run (M1)** |
| One hold per account and step | V26, or the comparison over `expiry` if it holds such a pair (M2) |
| A bounded in-memory list that drops what does not fit | by reasoning, nothing: `expiry` has 24 x 256 approvals, and no version 4 stream is larger |

The cheapest wrong program that passes is the fifth. The table of planted images (§9.5) was run: all eight report exactly the invariant named. Both cases of `PROOF-1233` pass unnoticed by the invariants, as the line says.

**Fork 6** commits the builder to reading `state` and `settled_s` of all `A x N` approvals once per closed day, with no index and no memory. At 1,000 accounts and 2,048 approvals, the size of `year`, that is 2,048,000 slots or 131 MB a day (arithmetic, not a measurement). The rules do not fix the method, so an index can replace it later without a new version. I recommend keeping it and measuring it once at that size.

**Fork 11** commits the builder to 3 seeds with 25 kills each over `expiry`, at the scales `release` and `long` only. In the merge gate the four aimed kills of L26 and the fixed plans over that stream stand alone. That is enough for a timer in memory. I recommend keeping it.

## 6. The decision document

`decisions/approval-life.md` records the rulings for both halves as RULINGS-LIST 2.1, 2.6 and 5 recommend them: expiry first as version 4; reversal and parts as version 7 behind the request limit and stand-in; the Mastercard text to be read first; a part leaves the term alone; one purchase per step; 32 parts; 2,047 approvals; `year` at 1,024; refunds before disputes; no timer library. It adds options and reasons but no ruling I could not find. Outside it, reversal and parts appear in the tree only as a later area or a held byte. No rule needs them to be read.

## Not verified

- No Rust was built or run; neither the oracle nor the pipeline knows version 4.
- The world `expiry` was not generated: the floor lines `WORLD-397` to `-404`, the lag argument and what `hostile-expiry` contains were checked by reasoning only.
- The kill lines, `matrix`, `determinism` and the fault suites were read, not run.
- `model_a.py`, `model_b.py`, `invariants.py` and `check.py` were not opened, so their agreement with the vectors is the author's claim.
- No published source was opened.
- `rules-design.md` §10, §13 and §15 were read only as far as this branch changes them.

Model and harness: `out/v4/text-inspect/model/` (README there).
