# Lane L3c: the world at rules version 3

Worktree `/home/julian/Projects/nanocrick-v3-world`, branch `cc/v3-world`, base `17de83e3`.

## Order of work

1. B-104: `b104.sh` (in my scratch directory, text below) makes the stream of a fixture, sets `rules_version = 3`,
   recomputes `identity` and runs the commands. `git diff b5b6ad75 17de83e3 -- gym/card-year/src crates` is empty, so
   the source at the base is the source at `b5b6ad75`; I built both.
2. Tests of the break, then tests of the parameters and the manifest at version 3, then the repair.
3. Tests of the generator, the checker, `mutate` and the set `fees`, then the code.

## Design decisions in the code

- `Rules::of(3)` is `V3` with both default groups. The reader asks for the lines of `params.fields()`, so the repair of
  B-104 lies in the manifest reader (parameters and manifest of the world) alone. No engine file is touched.
- `Rules::version_of_kinds()` (inside `world` only) gives 2 where the rules have payments and 1 elsewhere. The checker,
  the generator's counts, `mutate` and `manifest_for_edited` ask `wire::classify` and `RecordKind::from_code` with this
  number. `wire` knows the kind `PAYMENT` at version 2 only at this base; the helper is right before and after lane L3b
  teaches it version 3.
- `LATE_FEE_SETTINGS` is exported beside `PAYMENT_SETTINGS`: the command line (another lane) builds its flags from
  `PAYMENT_SETTINGS` and will need the two names.

## How versions 2 and 3 are tested together

Three harnesses repeat every version 2 world, stream or base at version 3 and require the same outcome, so an older test
of version 2 holds at both: `hear` in `src/world/pay_tests.rs`, `check_bytes` in `tests/world-check.rs`, `mutated` in
`src/world/mutate/tests.rs`.

## Runs

- Red A (3 tests of B-104, base source): 3 of 3 red, because the manifest is accepted (exit 0 instead of 65).
- Red B (all version 3 tests, base source): unit 50, params 33, gen 14, check 27, mutate 3 red. Reasons: `todo!()`,
  `set_rules_version(3)` refused, version 3 judged by the kinds of version 1, late fee lines unknown.
- Green 1 (with the code): 4 red, one missing pin and three wrong expectations of mine (see `FOR-INSPECTOR.md`).
- Green 2: unit 207, params 115 (3 ignored), gen 36, check 82, mutate 10, none red.

## The set `fees` (stream 7,301 records, 48 accounts, 576 statements)

208 late fees. First fee in full 49, first capped 3, repeat in full 100, repeat capped 54, six cycles apart 4, seven
apart 2, one cent short 37, minimum met exactly without a fee 126, paid too late 48, accounts with fees in both years 32.
No parameter of world-design 2.5 had to be changed.

## Needed outside this lane

- `src/proof/cli.rs`: `--world fees`, `--rules-version 3`, flags for `LATE_FEE_SETTINGS`.
- `src/wire`: payments at version 3 in `classify` and `RecordKind::from_code`; `RunConstants::late_fees()`.
- `src/run/constants.rs`: hand the manifest's late fee amounts on instead of 0.
- `gym/card-year/README.md`, "Rules that do not exist yet": says that the generator does not follow version 3.

## The whole leg at `76515547` (once, under the lock, 06:19 to 06:32, no suspend in the kernel log)

2,654 tests: 2,568 green, 17 ignored, 69 red. Base: 2,617, of which 2,531 green, 17 ignored, 69 red. The 69 red ones are
the same by name (58 `settle`, 11 `wire`); none changed state, none is new. 21 names are gone, each renamed to say
"2 or 3" or the like; 58 names are new, so 37 tests more. `leg-comparison.txt` has the names.
World targets in that leg: gen 36, check 82, mutate 10, params 115 (3 ignored); unit tests of the package 813 (2 ignored),
of which 207 under `world::` (counted in green 2).
B-104 at the head: all five commands exit 65 on both fixtures (`target/l3c-b104-final.log`).
- Red C: the three corrected tests at `18786f6e`, all red for the stated reasons.
