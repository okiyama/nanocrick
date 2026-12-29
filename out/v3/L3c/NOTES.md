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
