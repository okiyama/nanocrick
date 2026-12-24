# Inspection A of rules version 3 in engine and world: `cc/m-a6-ew` at `02a7685`

Inspected: `7b18cc4..02a7685 -- docs`, against the rules leaf at `26409af`. Scripts: `m-a6-ew-A-work/` (`fees_world.py`, `extra.py`).

## Counts

- New lines: 42 (engine 17: OPS-050, TICK-024 to 027, SETTLE-080 to 086, RUN-200 to 204; world 25: 340 to 364). Reworded: 86. No id used twice, none removed.
- **Blocking: 3** (B2 only when the `identity` lane is merged). Non-blocking: 11. Forks: 1.
- The world `fees` was modelled from the two design texts alone. The model's purchases reproduce the pinned 30,131 requests of `slice`. **All eight situations of the fee floor occur in `fees` as specified.**

| Situation (line) | Hits | | Situation (line) | Hits |
|---|---|---|---|---|
| first in full (350) | 49 | | six apart (354) | 4 |
| first capped (351) | 3 | | seven apart (355) | 2 |
| repeat in full (352) | 100 | | one cent short (356) | 37 |
| repeat capped (353) | 54 | | two years (357) | 32 accounts |

## BLOCKING

**B1. WORLD-360 contradicts RULES-WIRE-143 (upstream, binding).**
- WIRE-143: "Where the run parameter `R` is 3, if a run is given no value for `LATE_FEE_FIRST` or for `LATE_FEE_REPEAT`, then the card year shall run with 3,000 cents for a missing `LATE_FEE_FIRST` …". `rules-design.md` §2.1: such a run "uses that amount's default and is not refused", and the amounts "reach it through the manifest of its stream".
- WORLD-360: "If a manifest whose `rules_version` is 3 lacks the line `late_fee_first` or `late_fee_repeat`, then the manifest reader shall refuse it with exit code 65." Engine §5.1: "no default is applied here".
- Input that differs: a version 3 manifest without `late_fee_first`. One line runs it with 3,000, the other exits 65.
- The world's choice is needed for one canonical text. Smallest fix, in the rules leaf: say that the default applies where the parameters of a stream are made (`set_rules_version`, WORLD-341), and that a version 3 manifest without a fee line is the world leaf's to refuse.

**B2. RUN-201 and WORLD-362 can never be met once every manifest ends in `identity = …`** (`cc/m-fix-manifest`, `8acfdd6`).
- RUN-201: a manifest that "differs from the given one only in the line `late_fee_first` or `late_fee_repeat`". WORLD-362: "two manifests that differ only in `rules_version` … and in the late fee lines". With the other lane, the line `identity` always differs too.
- RUN-147 is reworded by both lanes, differently.
- Fix: add "and the line `identity`" to all three when the lanes meet. The rest of the join is under "The manifest" below.

**B3. TICK-027 passes with the defect it should catch, and nothing else in reach catches it.**
- The line uses `minimum_due` 4,294,967,295 and both amounts 65,535, and expects 65,535.
- A program that cuts the minimum to 16 bits before taking the lesser gets min(65,535, 65,535) = 65,535. One that casts it to `i32` gets −1, stored as 65,535. Both pass.
- The error is real money: with a minimum of 65,536 and an amount of 3,000 the 16-bit program charges 0 in place of 3,000. Minima above 65,535 need a balance above 6,553,600, which the accepted limits allow.
- No committed case reaches it. The greatest minimum is 10,212 in the worked examples and 7,905 in `fees`. TICK-001 and RULES-SETTLE-069/070 forbid it only in general.
- Fix: add to TICK-027, or as a line of its own, `minimum_due` 65,536 with `LATE_FEE_FIRST` 3,000 and no earlier fee: `cycle_late_fee` 3,000.

## NON-BLOCKING

**NB-1. No floor for a met minimum.** The fee floor (§2.5, 350 to 357) names only statements with a fee. Nothing fails if no due test in `fees` finds exactly the minimum, or if no account pays in time. The model finds 126 statements whose `payments` equal the minimum before them, with no fee. The boundary itself is held elsewhere (rules F13; proof P15, P17). Add a row and a line: a `late_fee` of 0 and `payments` equal to a `minimum_due` above 0 on the statement before. Useful beside it: a fee although `payments` reach that minimum, i.e. paid late (48 hits).

**NB-2. `over` has weight 1 in `fees`, and no account draws it** (full 15, minimum 14, stop 8, late 5, short 4, part 2). So the set has no overpaying account. WORLD-309 guards this for `year` only. Either say so in §2.5 or change the weights.

**NB-3. SETTLE-080 is empty for `v <= 6`.** A test at `v` = 3 passes with any look back. State "with `v` of at least 7", and put the changed fee on statement `v − 7`.

**NB-4. SETTLE-085 can pass with a handler that remembers fees in its own memory.** It does so when both amounts are capped to one minimum, or the later test is seven or more cycles on. Name the case: the later test within six cycles, and a minimum above both amounts, which are unequal. (The proof lane's F0 kill run does this; this line does not ask for it.)

**NB-5. RUN-200 does not ask for unequal amounts.** Swapped amounts pass a test with equal ones. Add "also when the two differ".

**NB-6. RUN-147, "the lines that the higher of the two versions adds".** For versions 1 and 3 the manifests differ in twelve lines, but §6.1 of the world lists two under "Version 3 additions". Read that way, the condition never holds for this pair. Fix: "the lines that only one of the two versions has". The same phrase stands in engine §5.1.

**NB-7. WORLD-363, "equal parameters except that one has rules version 2 and the other rules version 3".** Version 3 parameters also hold two fee amounts. Add "and the late fee amounts". Name the pair that gives equal streams: both amounts 0 (RULES-WIRE-146).

**NB-8. Engine §4.1 claims more than its lines hold.** "The bound on the slots a charge reads is held by what it depends on (SETTLE-080 to 083)". A program that reads every statement and ignores most passes all four. Say that the *influence* is bounded; the count of reads has no line.

**NB-9. Status marks.** WORLD-235 (order of refusals, which now includes the two fee lines) stays `[x]`, while 313, 216 and RUN-149, widened in the same way through a section reference, went to `[ ]`. By the file's own rule 235 is `[ ]` as well.

**NB-10. Wording.** World §1.1: "`rules_version` 1, 2 or higher, 3" is hard to parse; write "1; 2 or higher; 3". World Decisions, "in this world every pair of fees seven cycles apart has such a minimum": true (two pairs, both 2,500), but it is a measurement of one set of values and goes stale when they change.

**NB-11. Outside the delta.** The oracle's fields are `late_fee_first` in rules §2.1 and `late_fee_first_cents` in the proof lane (`9e41b97`). The world's adapter (§4.5, WORLD-349) needs one name.

## FORKS

**F1. "The six statements before it", when fewer than six exist** (350, 351; table in §2.5).
- A: none of those that exist, up to six, has a fee. B: six statements must exist.
- They differ on `fees` itself: all three capped first fees stand on `c` = 2 or 3. Under B, WORLD-351 fails on the specified set; under A it passes. For 350 both pass.
- Wording for A: "on none of the up to six statements before it".

## The four questions

**1. Versions 1 and 2 keep every byte.** Yes, as far as the text goes.
- I found no reworded line that asks something else of version 1 or 2. TICK-010, 018 and 019 stay narrow, and rightly so. TICK-025 is the missing counterpart for version 2 (019 covers version 1, bytes `28..64`).
- No line that must hold for version 3 was left at "2". No widened line is wrong at 3; TICK-022 and 023 still hold there, with the fee beside the mark.
- One intended change: a text with `rules_version = 3` and the lines of version 1 parsed before and is refused by 360 (280 now speaks of 4).

**2. Agreement with the rules leaf.** Agrees.
- Order: credit, then per closed day the due tests each with its fee, then the closes, then open-to-buy. Same in rules §6.1 and engine §4.1.
- Look back: `j` from `max(0, v − 6)` to `v − 1`, only `late_fee` read. Slot bytes: LEDGER `58..60`, STATEMENT `42..44`. Reset at each close, not at the end of the step.
- Statement slots are never reused: each belongs to one account and cycle, and every `j < v` is cut in any table a stream makes. In a made-up table with an uncut slot below `v` the rules read `late_fee` whatever `status` says. A handler that skips slots with `status` 0 breaks TICK-001 there, but no line names the case.
- `max(0, …)` is held by SETTLE-081 and rules F16.

**3. The manifest.**
- Place (358), refusal at versions 1 and 2 (359, whatever the value), range (361), defaults (341, 304) and the absence of the lines below version 3 (303) each have a line. Version 1 text is held by 213, version 2 text by 247.
- **With the `identity` lane:** the two fit in substance. The fee lines are parameter lines in the middle and `identity` is last. That identity is the hash of the bytes before it, so the pinned identities and every `RUN_TAG` of versions 1 and 2 are the same in either merge order. The id ranges do not meet. Manifests of versions 1 and 2 do gain that one line, by the other lane and not by this one.
- To do at the join: B2; WORLD-325 ("rules version 1 or 2") must include 3; WORLD-339 must also list 359, 360 and 361; both lanes edit the grammar and `format` paragraphs of §6.1, step 2 of §8.1 and link 2 of engine §5.2. A trial merge conflicts in all four documents.

**4. The world `fees`.**
- Each of 350 to 357 fails if its kind of fee disappears, because each asks for one statement of that kind in the oracle's final table. All are met today by the model above.
- The set tells wrong look backs apart: five cycles changes 4 accounts, seven changes 2. With the default amounts, seven changes none, as the design says.
- Thin spots: seven apart rests on 2 statements, first capped on 3. A loss is loud, so this is no defect.
- Not held: the met minimum (NB-1).
- Largest account: 87 requests, below the 128 slots.

## Wrong implementations that tests from these lines may miss

| Behaviour | Wrong implementation | Seen by |
|---|---|---|
| Cap | minimum cut to 16 bits | nothing (B3) |
| Look back | seven cycles | rules F3, WORLD-355; SETTLE-080 only at `v >= 7` (NB-3) |
| Look back | reads the account before | SETTLE-081, F16 |
| Resume | repeat decided from memory | SETTLE-085 only in the right case (NB-4) |
| Order | fee after the close | TICK-026 |
| Amounts | first and repeat swapped | RUN-200 only with unequal amounts (NB-5) |
| Version 2 | version 3 bytes read or written | TICK-018, TICK-025 |

## Looked hardest at, and not checked

- Hardest: the widened lines one by one, the fee floor (by model), the cap, and the join with `cc/m-fix-manifest`.
- The model covers `fees` without declines: it assumes every request is approved, which the limits (at least 2,000,000 against a greatest balance of 500,597) and the sparse purchases support. It was checked against a pinned number for purchases only, not for payments.
- Not checked: any code; the proof lane beyond a search for the fee lines; the regulation's text; the byte sizes and hashes of the pinned streams.
- One slip: I ran `git merge-tree --write-tree` for the trial merge. It moved no branch and touched no worktree, but it wrote unreferenced objects into the repository's object store, which the brief does not allow.
