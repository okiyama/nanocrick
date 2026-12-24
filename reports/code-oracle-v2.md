Lines: 73 in scope; 69 as written, 0 differ, 0 not found, 4 not checkable in this crate (WIRE-011, WIRE-013, WIRE-135 do not bind the oracle; PROOF-602 binds `card-year compare`, whose source I may not open). BLOCKING 0, NON-BLOCKING 2, FORK 0. Shown: 0 defects; suspected: 1 (NB-1).

# Code inspection: `oracle-v2`, crate `nc-gym-card-oracle`, commit `84e508b`

Ids are short: `STMT-045` is `NC-GYM-CARD-RULES-STMT-045`, `PROOF-598` is `NC-GYM-CARD-PROOF-598`.

## The two questions

**1. Is version 2 right? Yes: I found no case where code and rules text differ.** Shown three ways, all in a debug build with overflow checks and again in a release build without them.

- `probe/harness/tests/hand.rs`, 11 tests with values worked out by hand from the rules text:
  - the worked example of §10.2, hour by hour;
  - amounts 1, 99,999,999, 0, −1, 100,000,000, `i64::MIN` and `i64::MAX`;
  - payment numbers below, at and above the highest taken, at 255/256 and at 65,533 to 65,535;
  - a payment directly before and directly after the TICK that closes a cycle;
  - the due test with 2,499, 2,500 and 2,501 on the last day, and any amount directly after it;
  - new balances −99,999,999, −1, 0, 1, 2,499 to 2,501, 249,999, 250,000, 250,099, 250,100, 250,199, 250,200, 9,999,999,899, 9,999,999,900, 9,999,999,999 and 10,000,000,000;
  - 43 greatest payments in one window (above 2^32), and all 65,535 of them, the most a stream can reach;
  - window sums at 2^48 − 1 and across 2^48, in a table set by hand;
  - due test and close in one late step, on different days, and on the same day in a table set by hand;
  - a statement cut late, whose due day is never tested;
  - account slots 1, 255, 256, 257, 65,535, 65,536, 65,537 and 70,000;
  - every rejected address, payload byte, timestamp and kind of §3.4 for a payment.
- `probe/harness/src/lib.rs` is a third implementation of the rules that I wrote from the text: literal order of §6.1, day by day over the whole table, 128-bit arithmetic. `tests/fuzz.rs::crate_equals_third_reading` holds the crate against it, comparing outcome, whole table and `last_statement` after every record: 1,500 random runs of 700 records (one in five at `R = 1`), 132,423 accepted payments, 96,283 of them taken, 4,981 statements, 444 with `PAST_DUE`, 1,411 with a minimum above 2,500, 2,172 with a credit balance, 118,679 dead letters. No difference.
- `tests/calendar.rs`: daily TICKs over every day a range can hold (1970 to 2144), all 28 cycle days, a debt never paid: 60,607 statements with closing day, due day, minimum and mark equal to mine. `C` equal to mine for every start day.

**2. Does version 1 keep every byte? Yes.** The crate at `7025488` and the crate at `84e508b` with `rules_version` 1 were driven with the same records.

- `tests/slice.rs`: a generated version 1 slice (81,955 records, 1,000 accounts, 259,001 slots). Every outcome is equal, the addressed slot after every leg, the whole table after every control record. 20,734 egress records, 745 TICKs, 32 CHECKPOINTs, 1,000 statements. LEDGER bytes 28 to 63 and STATEMENT bytes 41 to 63 are zero at the end. The table also equals my own implementation's.
- `tests/fuzz.rs::version_1_equals_the_crate_before`: 1,500 random runs, 1,050,000 records, 214,551 of them with `category_code` 5; outcome and whole table equal after every record, the new bytes zero after every record.
- `versions_differ_in_three_fields` (WIRE-125): 1,500 streams without payments under `R` 1 and 2. Outcomes equal; at the end of each run the tables are equal but for `STATEMENT.flags`, `STATEMENT.minimum_due` and `LEDGER.past_due`; 1,135 runs did differ there.

The tests can fail: four changes made to a copy of the crate were each caught (`<=` in the due test; due test after the close; version 2 steps at version 1; `<=` for the payment number). The due test after the close is caught only by the tables set by hand or at random, as the rules text says it must be.

Commands, in `~/projects/card-year-run/scratch/code-oracle-v2/probe`: `cargo test --offline -p harness --test hand --test slice --test calendar`, `RUNS=1500 cargo test --offline -p harness --test fuzz -- --nocapture`, and the same with `--release`. `probe/new` and `probe/old` are the `src/` trees of the two commits; the only change is a pair of table accessors at the end of `lib.rs`. The crate's own tests pass too.

## BLOCKING

None.

## NON-BLOCKING

**NB-1 (suspected). An accepted parameter set can end the process instead of giving an error.** `src/lib.rs`, `zeroed`; PROOF-206, WIRE-008. Not new in this commit. The table is reserved with `try_reserve_exact` and then filled by `resize`, which writes every page. Where the system grants a reservation larger than the memory that is free, `new` would be killed while filling, not return the error its comment promises. Not shown: it would take filling this machine's memory. Smallest fix: narrow the comment to "a table the allocator refuses is an error".

**NB-2. Annotation below the entry point.** PROOF-598 to PROOF-601 are cited at `settle::last_statement` (`src/settle.rs:98`); the entry point is `Model::last_statement` (`src/lib.rs`), which names them only in prose. Smallest fix: move the `@spec` line there.

## What the brief and the dispatch asked to look for

- **Overflow.** Every sum the rules call wrapping uses `wrapping_*`. The other arithmetic on data-dependent values, and its bounds:
  - `payment` (`legs.rs`): a 48-bit value plus at most 99,999,999, in 64 bits, stored in six bytes; `number + 1` with `number <= 65,534` from the acceptance check;
  - `credit_payments`: the negated value is below 2^48; both additions wrap;
  - `minimum_due`: the balance is above 0 before the division, and the result is at most 99,999,999 before the cast;
  - `apply_tick`: times are bounded by `START_DAY <= 60,000` and `DAYS <= 3,660`, and the subtraction runs only for an effective TICK;
  - `cut_day + 21` and the search for the due day: the due day of the month is 1 to 28 for every accepted cycle day; for 29 to 31, which only a foreign table can hold, it is 24 to 26, so the search ends;
  - slot ids are computed in `u64` from parameters that `Plan::derive` has checked.
- **Panics.** `random_tables`: 30,000 tables of random bytes, 24,104 accounts with `cycles_closed` above `C`, then random records and TICKs, with `last_statement` called throughout. No panic. In the 15,000 tables kept nearer the rules (approval state 0 or 1, `past_due` 0 or 1), the results equal my implementation's as well. `last_statement` is `None` for each of those accounts.
- **State between calls.** `Model` holds the parameters, the plan, the table, the last CHECKPOINT and the end mark. No statics, no environment, no clock.
- **Cost of `last_statement`.** By reading: constant arithmetic on the parameters, one read in the LEDGER slot and five in one STATEMENT slot; no loop over slots.
- **Behaviour at version 2 that no line states.** None found beyond the two cases the dispatch lists as known.
- **House rules.** No `unsafe`, clock, hash map, floating point, file or environment access or printing in `src/`. Every id cited in the crate exists in the specs.

## Where I looked hardest, and what I did not check

Hardest: the order inside one settlement step, the due test against late steps, the acceptance of a payment's address, and the version switch, which is held twice (`Plan.payments` in `plan.rs`, `Plan.version_2` in `settle.rs`); both derive from `rules_version == 2`.

Not checked: PROOF-602 (needs the forbidden source); the version 1 lines outside the dispatch, except as the comparisons above cover them; whether the crate's own tests would catch the four changes above; the largest accepted tables. My implementation and the crate read the same text, so a mistake in the text itself would not show here.
