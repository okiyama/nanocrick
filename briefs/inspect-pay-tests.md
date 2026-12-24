# Addendum: inspecting a payments lane's failing tests (rules version 2)

Read `~/projects/card-year-run/briefs/inspect-tests.md` first, completely; it binds you. This page adds what is
particular to the payments wave. Your dispatch names the lane.

## What the wave is

The card year (`gym/card-year` in the Rust repository nanocrick: a seeded year of credit card accounts run through
one stream pipeline) is implemented, tested and attacked at **rules version 1**: purchases are approved or
declined, cleared, posted and billed on statements, and nobody ever pays. This wave adds **rules version 2**: a
fifth record kind `PAYMENT`, a minimum payment on every statement, a due test and a past-due mark. The rules
version `R` of a run is the value of the manifest's line `rules_version`. Twelve lanes build it in parallel, each
in its own worktree, tests first. The designs and requirement lines of version 2 are finished and inspected:
`docs/intent/gym/card-year/` in the lane's worktree (parent `card-year-design.md`; leaves `rules/`, `engine/`,
`world/`, `proof/`, each with a `*-design.md` and a `*-specs.md`; ids are written `NC-GYM-CARD-<id>`).

- The rules every lane was given: `~/projects/card-year-run/briefs/pay-lane.md` and
  `~/projects/card-year-run/briefs/pay/skeleton-notes.md`.
- The lane's own dispatch (its requirement lines, its files, what is particular to it):
  `~/projects/card-year-run/briefs/pay/<lane>.md`.
- Existing tests the wave is expected to touch: `~/projects/card-year-run/briefs/pay/tests-affected.md`.
- Every lane's worktree started at commit `29dc0dd`: the skeleton of version 2 (signatures only), with version 1
  behaving as before. `git -C <worktree> diff 29dc0dd --stat` and `git -C <worktree> diff 29dc0dd -- <file>` show
  exactly what the lane wrote (read-only git commands are allowed; the lane may not have committed, so diff the
  working tree).

## Three checks in addition to the brief's eight

9. **Version 1 keeps every byte.** This is the first law of the wave: a run at `R = 1` must behave in a program
   that also knows version 2 exactly as the program did before. Read the lane's diff of existing test files. An
   existing test, pinned digest, golden or expected text that was changed, weakened, re-pinned, ignored or deleted
   is **BLOCKING**, unless (a) the lane's dispatch or `tests-affected.md` names it, or its own requirement line was
   reworded by the delta, or it no longer compiled because a signature changed, **and** (b) the change is the
   smallest that keeps what the test tested at version 1. Judge (b) yourself for each one and list them.
10. **Both sides of the switch.** A line that begins "Where the rules version is 2" needs a test that fails when
    the behaviour is missing at `R = 2` **and** something that fails when the behaviour also happens at `R = 1`
    (the same input at `R = 1` leaves the bytes, the verdict or the text as today). A new behaviour tested at
    `R = 2` alone lets an implementation ignore `R`. Name each line that lacks its version-1 side, unless an
    existing version-1 test already pins exactly that (say which).
11. **Where the expected values come from.** Two implementations of these rules exist and are compared with each
    other: the pipeline (`gym/card-year/src/`) and the oracle crate (`gym/card-year/oracle/`). A test of one that
    takes its expected value from the other, or from the function under test, proves nothing. Expected values must
    be stated in the test and follow from the rules text; recompute those you can (minimum payments, sums, dates,
    slot ids, byte offsets, dead-letter reasons and their order).

## Machine

The machine is saturated tonight. Run only the lane's own test targets, in the lane's worktree, with
`export CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0;` first, one cargo command at a time, and at most twice.
Build nothing else. If the build would take more than about ten minutes, judge check 4 from the lane's reply and
say that you did so.

## Report and reply

As the brief says: the report file your dispatch names (at most about 150 lines), and a reply of at most 150
words: counts first, each BLOCKING finding in one line, each fork in one line, the report path.
