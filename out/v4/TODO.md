# Version 4: carried forward

From the closure check of the text (`text-inspect/INSPECT-2.md`), fit to build on at `929f68be`; `cc/v4-text` is at the commit after it, which gives ENGINE-TICK-031 the premise of TICK-005.

## For the pipeline lane of version 4

- ENGINE-SETTLE-087 applies "in a build without debug assertions"; `cargo test -p nc-gym-card` builds with them. The line needs a test run with `--release`, or it stays `[ ]`.
- Tests for an unknown rules version use 4 (commit `8dad35e3`); they move to 5.
- Settlement looks at all `N` approvals of every account at each step that closes a day (author's fork 6, ruling L6: no timer library first). Measure the cost on `year` and report it.

## For the world lane of version 4

- The set `expiry`, its floor, `hostile-expiry` and mutation kind 46 were never generated; their counts in the text are hand estimates. If a floor does not hold, the floor stays and the parameters change.
- `world-design.md` §8.3 cites step 4 of §8.1 for a refusal that is step 5.

## For later areas

- ENGINE-OPS-055, PROOF-1194 and PROOF-1196 say "4 or higher" of things the request limit (version 5) and stand-in (version 6) will change. The area that changes them bounds them.

## For the judge of the oracle

- `text-inspect/model/` holds the independent Python model at version 4. Its differential runner needs `HOLD_DAYS` first (its README).

## From the oracle lane (`oracle/NOTES.md`, head `68d47639`)

- `nc-gym-card` does not compile on `cc/v4-oracle`: at least 11 `Params` initializers in the pipeline's files lack `hold_days` (list in `oracle/NOTES.md`). The pipeline lane of version 4 repairs them; until then the oracle branch merges only together with it.
- The oracle cannot hold LIFE-003, 004, 034 to 036.

## For the proof lanes of version 4

- PROOF-1065 and PROOF-1205 still overlap other refusals of `Model::new`: at `R` = 4 with `run_tag` 0 and `hold_days` 0 the oracle names `RUN_TAG`, though PROOF-1205 applies to the letter. One sentence would end the family: the first bad parameter in the order of `rules-design.md` §2.1 is named. (Oracle lane, after judging.)

## From the inspection of the pipeline lane (`out/v4/pipe/INSPECT.md`), 29 Dec

- **ENGINE-SETTLE-087 is guarded only by a release run** (`cargo test --release -p nc-gym-card --test settle`); the gate's card-year leg runs debug. Working reading until Julian rules: the v4 proof lanes add a case to an attack suite (those run in release and have RESULTS rows), and the coordinator runs the release settle test before every merge of v4 work. For Julian: add that command to the card-year leg in `AGENTS.md`? (Recommended: yes; it is 202 tests, under a minute.)
- **Refusal order, oracle against pipeline.** With `HOLD_DAYS` and `RUN_TAG` both 0 the pipeline names `HOLD_DAYS` (as ENGINE-RUN-207 asks) and the oracle names `RUN_TAG`. One stream of 5,302 in the inspector's cross test. The comparison lane of v4 must settle it against rules-design §2.1 (the same item as PROOF-1065/1205 above); if the oracle is wrong by the text it is a break with a number.
- Markers: LIFE-027 to 033 are `[x]` on the pipeline's tables while the v3 lines of that kind (INV-030 and others) wait for the checker. The whole-diff inspection of v4 decides one rule for both.
- TICK-031 speaks of a `Settlement` made by `assemble`; until a manifest states the term the tests use the constructor directly. The joining step (run constants take the term from the manifest) adds the test through `assemble`.
- Joining step after both lanes merge: `run_constants` takes `HOLD_DAYS` from the manifest; the world names version 4 to `wire`; lines LIFE-003, 004, RUN-144, 147, 201, 205, 206, WIRE-013; first end-to-end run of `expiry` (run, compare where it exists).
- ~~An unobserved plant: a flush of standard error in `end_holds` (once per account) turns no test red.~~ Struck 1 January 2027: the inspection of step 3 found ENGINE-TICK-009 forbids it and `the_source_of_the_handler_names_no_clock_and_no_io` in `tests/settle.rs` goes red on it (`step3/INSPECT.md`, finding 1).

## Joining step of the two v4 lanes (from `out/v4/world/INSPECT.md` finding 1), 29 Dec

Order: merge `cc/v4-pipe` (after its fix round), then `cc/v4-world` (after its fix round) into `cc/v4`; `gym/card-year/README.md` conflicts in the item "Rules that do not exist yet". Then one lane on `cc/v4`:
- `src/world/check.rs:148`, `src/world/generate.rs:106`, `src/world/mutate/targets.rs:88` (lines of the merged tree): pass `params.rules.holds().map_or(0, |h| h.hold_days)` in place of `hold_days: 0`. Without it 137 world tests fail in the merged tree ("HOLD_DAYS must lie in 1 ..= 3660, got 0").
- Two tests of `tests/world-check/holds.rs` hand `check` terms no accepted manifest can have (`u32::MAX`, 0): take the values out or let `check` give `wire` a fixed accepted term.
- `src/run/constants.rs`: the term from the manifest AND the late fee amounts at version 4 (it reads them from `Rules::V3` alone; with only the term filled in, a version 4 run settles with both late fees 0 and nothing refuses it). A test must hold a late fee in a run of version 4 from a manifest.
- The four places where the world names version 3 to `wire` for 4: `src/world/check.rs:145`, `edited.rs:65`, `generate.rs:103`, `mutate/targets.rs:85`.
- Then the open lines LIFE-003, 004, RUN-144, 147, 201, 205, 206, WIRE-013, TICK-031 through `assemble`; first end-to-end run of `expiry`.

## After the pipeline fix round (`out/v4/pipe/FIXES.md`), 29 Dec

- **Break numbers follow the file, not the reservations.** `BREAKS.md` has a test that forbids gaps, so the pipeline's break is B-105 on `cc/v4` (the file ended at B-104). The reserved ranges in `L3.md`, `L4.md` and the briefs are void: each lane takes the next number on its branch, and the coordinator renumbers at the merge of `cc/v3` and `cc/v4` (one heading each).
- PROOF-429 covers "refuses before it removes" only because `check_inputs` now derives the run constants; step 4 of engine-design §5.4 does not list the run constants. A text lane states it.
- After the world merge the reader should refuse the test's manifest (version 4 without a term) before `run_constants` is reached; the guard test of B-105 must stay green and must still reach a refusal of the run constants by some other manifest (the joining step checks).
- Coordinator's own check of B-105 at `201321c4`: the reproduction commands give exit 65 from `compare` and `run --fresh` and 12 of 12 files unchanged.

## After the joining step (`out/v4/join/INSPECT.md`, MERGE), 29 Dec: `cc/v4` at `7c39fd22`

- **`BREAKS.md` B-105 needs one sentence** (first v4 proof lane): its guard test stays green with the fix removed, because at versions 1 to 4 no manifest the reader accepts is refused by `run_constants`; the fix is a second barrier no file reaches, and the guard proves only that nothing is removed before `check_inputs` refuses. `proof-design.md` §12.1 calls a guard "the test that fails without the fix".
- For the checker lane of v4: over correct runs of `expiry` and `hostile-expiry`, `check` reports 80 and 77 violations, all explained: V2 to V4 ignore payments and late fees (as at version 3 before its checker lane), V18 does not know EXPIRED. `run --check-invariants` over `expiry`: 174 V18, one per expiry.
- For the report lane: `run` and `report summary` print `?` for EXPIRED; the `flags` lines name neither `AFTER_END` nor its count; `report statements` leaves out payments and late fees; WIRE-013 (`src/proof/digest.rs:332` prints the line `rules` at version 2 only); LIFE-003 (no flag or named set makes a version 4 manifest).
- `expiry` end to end, release: 174 expiries of the 180 approvals never cleared; slots 2284, 2288, 3336, 3578, 5827, 6088 stay open because their terms end 12 to 14 March, after the last step. No line or floor claims 180. `hostile-expiry`: 223 expired, one posted late and flagged, 26 dead letters.
- Not yet run by anyone: any attack suite over version 4; the 17 ignored tests.

## For the checker lane of version 4 (from the inspection of the merge, `out/v4/v3-merge/INSPECT.md`), 30 Dec

- Lines to close, open only because the checker evaluates nothing at version 4: PROOF-175, 183, 184, 185, 186, 190, 191, 545, 1013, beside 174, 586 to 591, 644, 1056, 1171, 1174.
- Closed but empty at version 4 while nothing is evaluated; read them again: PROOF-187, 189, 192, 193, 559, 702, 1060, 1172, 1173.
- `attack invariants --case ID` has no floors, so a fixture of version 4 added before the checker follows it would pass there in silence (`judge_images` in `src/proof/check.rs`). Add the fixtures after the checker, or require at least one evaluated invariant per image.
- `EdgeStream` (`src/proof/compare/payments.rs`) has no term: `constants` passes `hold_days: 0`, which `RunConstants::new` refuses at version 4; `write` states the fee amounts at version 3 only; `report statements` is asked for where the version is exactly 3.
- When the checker follows version 4: raise `FOLLOWED` in `check.rs`, change the two tests of `tests/proof-check/version_4.rs`, the README sentence and the message `NOT_FOLLOWED`.
- Preamble of the specs files: "a version that the program does not follow yet" can be read per program or per command, and the README says version 4 is followed in part. Markers are now set by the program reading (a gap at version 4 opens the line). The inspector's sentence "a version counts for a line once the command it is about follows that version" would close about 20 of the opened lines again, so it needs a decision first.
- Test gap at version 3: a table difference named by the fields of version 2 in the failure message of `attack oracle` turns no test red (plant 27 of the inspection).

## Julian, 30 December: the release settlement test joins the card-year leg

Asked "Shall I add that line to `AGENTS.md` on the card-year line?", Julian answered "Yep go ahead". The requirement it guards (`ENGINE-SETTLE-087`) exists from version 4 on, so the line goes into `AGENTS.md` on the version 4 line (on `cc/v4-v3` once its fix round has handed back, before the fast-forward of `cc/v4`), and reaches the later lines by their merges. `tools-27-dec/gate.sh` runs it from now on as `7-card-settle-rel`.
