# Inspection of the tests of payments lane `run`

Worktree `~/projects/nanocrick-pay-run`, working tree against `29dc0dd`. Three test files changed, no source file.

## Counts
- Lines in scope 13 (RUN-143 to 149; RUN-004, 011, 016, 019, 036; OPS-048). Without any test: 0. With ignored tests only: 2 (RUN-147, OPS-048).
- BLOCKING 1. NON-BLOCKING 5. Forks 0.
- Wrong variants: 25 against the skeleton, 21 killed, **4 survive** (1 is a gap in the tests; 3 are caught only by tests that are ignored today).
  With version 2 filled in by me and the 8 ignored tests switched on: 12 variants, 12 killed.
- No active test fails. The author's claim is right: the skeleton already carries the behaviour out.

## BLOCKING
**B1. `start` may judge an unknown rules version after the stream, and no test notices** (variant a20).
- Lines: RUN-036 "If the rules version in `ingress.manifest` is neither 1 nor 2, then `start` shall refuse with `CARD-E-MANIFEST`"; RUN-045 puts "manifest content" before "length of `ingress.bin`".
- Variant: in `check_inputs`, `check_stream` moved before `check_lines`. A version 3 manifest beside a stream of the wrong length then gives `CARD-E-INGRESS-MISMATCH`. All three targets pass.
- Cause: the only order test, `a_bad_manifest_is_reported_before_a_stream_of_the_wrong_length` (run-start), edits `format`, which the reader refuses. It never reaches the check of the rules version. The gap is older than this lane.
- Smallest fix: in that test, loop over two edits: `format = 1` to `2`, and `rules_version = 1` to `3`.
- The skeleton's code has the right order; only the test is missing.

## Variants that survive only because their tests are ignored
These are not gaps in what was written, but **until the 8 tests are switched on, nothing guards them**:

| Variant | Killed, once switched on, by |
|---|---|
| a14 `run_constants` gives `R = 1` for a version 2 manifest | 5 tests |
| a15 a version 2 run gets version 1's operators | 3 tests |
| a16 a version 2 run gets version 1's `Settlement` | `the_tick_function_is_called_once_with_a_settlement_under_version_2`, and no other |

They cannot be active now: `run_constants` hashes the manifest text, and `to_bytes` is a `todo!` at version 2. The merge must remove all 8 `#[ignore]` lines.

## The skeleton's code against the lines (read by me)
- **143**: `run_constants` takes `manifest.rules_version()`; `assemble` hands the same constants to `chain` and to `Settlement::new`. Right.
- **144**: `check_lines` accepts `RULES_VERSIONS` = `1..=2`; `start` hands the parsed manifest to `assemble`. Right.
- **145**: `run_constants(manifest)?` is the first statement of `assemble`, before `wrap_tick` and the builder. Right.
- **146, 149**: `RunConstants::new` refuses; every refusal is mapped to `CARD-E-MANIFEST`, exit 65. Right.
- **148**: `run_constants(manifest)?` is the first statement of `check_images`, before any `Storage` call. Right.
- **147**: the tag is the hash of the text, which holds `rules_version`; `judge` compares it last and answers `CARD-E-IMAGE-FOREIGN`. Right, once `to_bytes` writes version 2.
- **004, 011, 016, 019, 036**: right. In `check_inputs` the version check comes before the stream checks.
- **A version 1 run**: same chain, builder calls and tag as before; the two version 1 payment tests and the unchanged pinned run tag hold it.

## Variants against the skeleton (active tests)
Killed (number of failing tests):
version 3 accepted (5); version 0 accepted (5); no version check in `check_lines` (2); `check_lines` refuses 2 (1);
refusal with exit 64 (3); refusal as `NC-E-USAGE` (3); unknown version run as 1 (3); partition checked first (1);
all options checked first (2); tick function called before the refusal (1); images looked up before the refusal (1);
no refusal when no image exists (1); refusal only when no image exists (1); refusal as `CARD-E-IMAGE-FOREIGN` (1);
version 1 run with version 2's `Settlement` (1); version 1 run with version 2's operators (2);
`DAYS` clamped (1); `N` clamped (1); `START_DAY` clamped (1); `slot_count` limit doubled (1);
`assemble` refuses wrong derived lines (6).
Survive: a14, a15, a16, a20.

## The 8 ignored tests, really run
I did more than read them. In my copy I filled in the stubs they need (payment settings, manifest text and reader, code 5, the 48-bit field, `card.edge` and `card.network` for `PAYMENT`) from the design text. **All 8 pass**, and each fails under at least one of these variants:
a14, a15, a16; `Settlement` always version 2; operators always version 2; `start` runs a version 2 stream under version 1;
run tag blind to the version; `check_images` using version 1's tag; foreign tag reported as untagged; options checked early at version 2;
a payment's page not marked dirty (OPS-048); version 3 accepted.
My fill is one reading of the design. The settings' accepted values were not filled in (`validate` accepts all); by reading, the tests' values lie inside `world-design.md` §2.4.

Recomputed and right:
- OPS-048: `A = 200`, LEDGER slots 201 and 400 lie on pages 3 and 6; account 0: 700 + 25 = 725, next 10 (number 3 is overtaken); account 199: 99,999,999, next 1, then 100,000,000, next 2. Epochs 1 and 2 fill both files, so epochs 3 and 4 write changed pages only.
- RUN-143: LEDGER slot 6 = 1 + 3 + 2. RUN-144: LEDGER slot 4 = 1 + 2 + 1, number 6 gives next 7.
- RUN-147: the ten added lines and their three places equal `world-design.md` §6.1.
- RUN-149: 1 + 66,000 x 65,538 = 4,325,508,001 is above 2^32 - 1; 1 + 65,000 x 65,538 = 4,259,970,001 is below.

## Version 1 keeps every byte: changed existing tests
All allowed, and each keeps what it tested at version 1:
- run-start `a_manifest_of_another_rules_version_or_with_a_wrong_derived_line_is_refused`: 2 became 0 and 3 (named in `tests-affected.md`, RUN-036 reworded). The new check of the message bites: it is what separates `check_lines` from later refusals.
- run-assemble `parameters_the_rules_refuse_give_the_manifest_error`: widened; the old case `A = 0` is still there.
- run-assemble `the_tick_function_is_called_once...`: body moved to a helper; same assertions at version 1.
- run-assemble `what_start_would_refuse_is_still_assembled`: the value 99 went in the skeleton commit (named in `tests-affected.md`). The author's judgement holds: the test still bites (variant "refuses wrong derived lines"), and RUN-145 covers 99.
No pinned digest or golden changed.

Both sides of the switch: 143, 144, 016, 019 and 147 have both (147 in both directions). OPS-048 has its version 1 side in `under_version_1_the_operators_know_no_payment`.

## NON-BLOCKING
1. RUN-148: the test also demands that the storage is not touched. The line says only "whether or not a savepoint image file exists"; the order stands in the lane's dispatch, not in the design. One word in the line would settle it.
2. RUN-149: the `slot_count` limit is tried about 0.7 % above and 0.8 % below, not at 2^32 - 1. An off-by-one there is left to the tests of module `wire`, which I did not read.
3. RUN-149 is tested at version 1 only. The path is the same at version 2.
4. RUN-004 is a comparison of source text. It holds the line, and fails on any harmless reformatting too.
5. No source function cites RUN-143 to 149 yet. Add them at `run_constants`, `assemble`, `check_images` and `start` in the code step.

## Where I looked hardest, and what I did not check
- Hardest: the order of refusals in `assemble`, `check_images` and `check_inputs`; the later assertions of the ignored tests.
- Independence and house rules: scratch directories lie under `target/`; no clock, network, floating point or hash map in the new tests.
- Not checked: `--test proof-matrix` (not in my dispatch); the ignored tests against the other lanes' real code, which does not exist yet; a variant against RUN-004 (judged by reading).
- I ran everything in my copy, `~/projects/card-year-run/scratch/insp-pay-run`, and nothing in the lane's worktree. The copy's `target/` is deleted; **its sources still hold my version 2 fill, so do not take code from it**.
