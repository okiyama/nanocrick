# For an inspector without context: the repaired engine on the card-year line

Branch `cc/b072-followup`, worktree `/home/julian/Projects/nanocrick-b072-followup`, from the card-year line `40f5ece7`.
Head and results: at the end of this page. Rules of the house: `../../RULES-28-dec.md`, `AGENTS.md`.

## The question the work answers

The engine now replaces a savepoint image of unknown content through a temporary file and a rename (merged from
`cc/first-commit` `280f8f03`). The suite `card-year attack errors` had three cases that passed only while the older engine
lost both images (break B-072). What each must require now:

| Case `hostile-short:unsynced-image:` | Requires | Assertion |
|---|---|---|
| `failed-sync`, `kill` | nothing is lost at any cut | `survives-the-cut` (new) |
| `failed-directory-sync` | both images are lost after exactly two calls of the second run's third commit | `loses-both-images` |

The third stays because the suite's files forget the names of a failed directory sync for good, where the engine assumes
that a later directory sync covers it. The maintainer ruled that the stricter model stays (rulings list, 1.2 (a)).

## Commits

`git log --oneline 40f5ece7..HEAD --first-parent`: the merge; design; requirement lines; tests (red); code; BREAKS and
README. The red log is `red.log` beside this page.

## Where the claims are

- Design: `docs/intent/gym/card-year/proof/proof-design.md` 6.6 (from "An image that a restart finds and the disk does not
  have"), the table *The suite must be able to fail*, 13.1 (R2, in part), 13.2, *Decisions*, 16 request 4.
- Lines: `proof-specs.md`, `NC-GYM-CARD-PROOF-946`, `1118`, `1119`, `1154` (new number).
- Code: `gym/card-year/src/proof/errors/unsynced.rs`, `judge.rs`, `scale.rs`.
- Tests: `gym/card-year/tests/proof-errors/unsynced.rs`, `tests/proof-errors.rs`.
- `gym/card-year/BREAKS.md` B-072, `gym/card-year/README.md` (lines on B-072, the third image, what the rows are of).

## What to attack

1. Can `failed-sync` or `kill` pass while something is lost? `attack` in `unsynced.rs`, `judged`, the range of the cuts.
2. Is `OverwritesInPlace` (tests) really what the older engine did: slots and trailer, sync, header, sync, no rename?
3. Is the loss of the third case where the text says, and for the reason the text gives? Is the model unchanged
   (`git diff 40f5ece7 HEAD -- gym/card-year/src/proof/errors/files.rs` is empty)?
4. Plants: put the two cases' requirement back to a loss, let `losing_commit` be `Some(0)`, let the judge skip a cut, let
   it ignore `others`, let the third accept a subset. Which test turns red for each?
5. Does any text still say that the first commit after a restart overwrites in place, or that B-072 is fixed?
6. Floors and counts in `scale.rs` against the logs `errors-fast.log` and `errors-release.log` beside this page.
7. `git diff 280f8f03 HEAD -- crates conformance` must be empty.

## Commands

    export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=6
    cargo test -p nc-gym-card --test proof-errors --no-run
    flock /home/julian/Projects/machine.lock cargo test -p nc-gym-card --test proof-errors
    cargo build --release -p nc-gym-card --bin card-year
    flock /home/julian/Projects/machine.lock target/release/card-year attack errors --case hostile-short:unsynced-image:kill
