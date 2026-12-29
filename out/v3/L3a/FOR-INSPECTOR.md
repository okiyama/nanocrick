# For the inspector of lane L3a (the oracle)

Branch `cc/v3-oracle`, base `17de83e3` (`cc/v3` at `01bd6217` merged in), worktree `/home/julian/Projects/nanocrick-v3-oracle`. Only `gym/card-year/oracle/**` differs.

## What changed

- Code: `src/legs.rs` (`payment`, `Owed`), `src/settle.rs` (`credit_payments`), `src/plan.rs` (one flag).
- New tests: `tests/overtaken.rs`, `tests/invariants.rs`, `src/settle/tests/overtaken.rs`, the version 3 part of `src/state_tests.rs`, F21 and F22 in `tests/late_fee.rs`.
- Existing tests that changed, and the sentence for each: `NOTES.md`, step C.

## What to attack

- Write your own expectation of §4.4, §5.6 and §6.5 from the text before you open the code.
- The first payments of an account, where numbers below 0 do not exist, and the last ones, up to 65,534.
- Jumps of one to seven numbers while older numbers are still owed.
- The order TICK, payment, CHECKPOINT; an ignored TICK; a payment in the same instant as a TICK.
- A late credit after a past-due mark and a late fee, in the same cycle and in the next.
- Versions 1 and 2: the payment function is shared, so a change of theirs would be in `payment` or `credit_payments`.
- The checker in `tests/invariants.rs` was written by the author of the code. Whether it says what V19 to V25 say deserves a reading of its own.
- `tests/overtaken.rs`, `CASES`, was transcribed from §10.4 by a script; compare rows with the text.
- The readings listed first in `NOTES.md`.

## Commands

    export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
    cargo test -p nc-gym-card-oracle --no-run
    flock /home/julian/Projects/machine.lock cargo test -p nc-gym-card-oracle
    cargo test --release -p nc-gym-card-oracle --no-run
    flock /home/julian/Projects/machine.lock cargo test --release -p nc-gym-card-oracle
