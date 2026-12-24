# Inspection of the failing tests: lane `oracle-intake`

Worktree `~/projects/nanocrick-cy-oracle-intake`, branch `cc/cy-oracle-intake`, tests uncommitted. No file there was changed.

## Counts
- Requirement lines in scope: 173 (WIRE and AUTH lines that bind the oracle, and the 12 of "Interface of the oracle").
  Cited by a test: 173. Cited only by ignored tests: 7. Cited ids that do not exist: 0.
- Tests: 57. Failing on `todo!()`: 47. Ignored, "needs lane oracle-settle": 8. Passing already: 2 (explained below). Compile errors: 0.
- BLOCKING: 0. NON-BLOCKING: 8 (N1 to N3 are worth fixing before the implementation starts). Forks: 2.

## How the expected values were checked
I wrote my own implementation of the rules, settlement included, from `rules-design.md` in
`~/projects/card-year-run/scratch/tests-oracle-intake/` and ran a copy of the tests against it.
All 57 pass, the 8 ignored ones included. So no expected value contradicts a second reading of the rules.
This does not rule out a misreading that the test authors and I share.

I then switched wrong behaviours into that implementation, one at a time:
- 58 wrong versions of parameters, CRC, checks, legs and decisions: each fails at least one test that is not ignored.
- 6 wrong versions of what `push` does with an accepted control record: 2 are caught by active tests, 3 only by
  ignored tests, 1 by none (N1).
- 5 wrong settlement layouts: caught by none (N2).

## BLOCKING
None.

## NON-BLOCKING

**N1. `lived_in()` in `tests/intake.rs` hides a CHECKPOINT that changes slots (WIRE-060).**
"When a CHECKPOINT is accepted, the card year shall leave every slot unchanged."
`lived_in()` pushes CHECKPOINT 5 after its legs, and both tests of WIRE-060 take their `before` table after that. An effect
that shows only the first time has already happened. Wrong implementation that passes all 57 tests: an accepted CHECKPOINT
sets every `decision_log` to 0. A repeated request would then be approved and emitted twice.
Smallest fix, tried and sufficient: in `lived_in()`, take `let before = model.slots();` ahead of CHECKPOINT 5 and
assert `differences(&before, &model.slots()) == []` after it.

**N2. WIRE-102 and WIRE-105 are cited, but some of their fields are never shown.**
The preamble of the spec says a line that names several fields "is met only when every one of them is right". These wrong
versions pass every test here, ignored ones included:
- `recon_breaks` never written, or written at byte 32 instead of 28 (it is 0 wherever WORLD is checked for it);
- `STATEMENT.purchases` and `new_balance` swapped (both are 30,000 in the worked example);
- `previous_balance` never written; `cycle_index` never written (both are 0 on every statement checked).

The settlement lane may cover them; I did not look. Smallest fix, values computed with my implementation:
- At the end of `a_troubled_stream_...`, WORLD holds `windows_settled` 4, `days_closed` 0, `ticks_ignored` 0, `recon_breaks` 1.
- A second statement on `SMALL`: open account 0 (limit 100,000, cycle day 9); CLEARING n = 0 of 300; TICK at start + 9 days;
  CLEARING n = 1 of 500; TICK at start + 40 days. Slot 8 then holds `previous_balance` 300, `purchases` 500,
  `new_balance` 800, `closing_day` 21,223, `cut_day` 21,224, `due_day` 21,247, `purchase_count` 1, `cycle_index` 1, `status` 1.

**N3. Ruling (1), "returns an error when the table cannot be allocated", has no test.**
The largest accepted sets are tried only on `Plan::derive`, which allocates nothing. Wrong implementation that passes:
`vec![0; n]` in `Model::new`. On this machine that aborts the whole process for the accepted set A = 464,773, N = 9,238
(274,877,906,816 bytes; exit 134), while `try_reserve_exact` returns an error.
Do not test this through `Model::new` with a huge accepted set: on a machine that grants such a reservation, filling it
could exhaust memory. Smallest fix: put the allocation in a private function that takes a byte count, and assert in
`state_tests.rs` that 2^62 bytes give `Err`. (Refused here, and beyond the address space of any 64-bit machine in use.)

**N4. The 8 ignored tests must be switched on at the merge.** They are the only tests of WIRE-019, 023, 102, 104, 105, 108
and 111. They are also the only ones that see what `push` does with an accepted TICK. Caught by them alone: passing
`sequence_id` instead of `timestamp_ns` to `apply_tick`; not calling it for a TICK that is not effective; returning
`checkpoint: true` for a TICK. Nothing in the files removes the `#[ignore]` lines, so somebody has to be told to.

**N5. `a_parameter_outside_its_range_...` asks for more than PROOF-207.** The line says "an error that names the parameter"; the
test also refuses a message that names any other parameter as a whole word. A correct message for `A = 0` that adds
"and N at least 1", or that uses the article "A" while reporting `N`, fails. Harmless, since the same team writes the
messages, but the implementer should know.

**N6. The hostile stream decides less than its name suggests** (`in_a_hostile_stream_...`, AUTH-024, WIRE-096).
Accounts 1 and 2 open with limits of 400 and 1,000 cents, and no logged decision precedes its account's opening. Of 1,440 records 3 are
emitted; the final logs hold 3 approvals, 1 decline for funds, 11 for the route and none for "not open". So "no approval is
emitted twice" compares three ids. Other tests cover the behaviour. Larger limits and later openings would make this one count.
Asserting that the emitted ids are exactly the log entries equal to 1 would make it a real test of WIRE-096.

**N7. The scan for foreign source files (PROOF-205) reads only two literal forms.** It misses
`#[cfg_attr(all(), path = "...")]`, `include!(concat!(env!("CARGO_MANIFEST_DIR"), "..."))`, an `include!` whose string is on the
next line, and a target `path = "../src/..."` in `Cargo.toml`. Enough against accident, not against intent.

**N8. The TICK part of WIRE-052 to WIRE-054 is tested on the private `judge` only** (`state_tests.rs`). The outcome that `push` returns for a TICK is again only in an ignored test (N4).

## Tests that pass before the implementation exists
- `the_oracle_package_depends_on_no_crate_at_all` (PROOF-204) and `the_oracle_package_includes_no_source_file_...` (PROOF-205).
  Both check the package as it stands, not a behaviour, and both first show on a sample that their reader can find
  something. Acceptable.

## Forks
- **F1, message of a failed allocation.** Ruling (2) says that for a table that is too large the refusal names `A` and `N`.
  Reading 1: that covers only `slot_count > 2^32 − 1`, and the message for memory is free. Reading 2: a table that does
  not fit in memory is too large as well, and its message names `A` and `N`. No test decides.
- **F2, several parameters out of range at once** (`A = 0` and `N = 0`). PROOF-207 speaks of "a parameter".
  Reading 1: name any one of them. Reading 2: name all. No test has two bad parameters; the engine side is not affected.

## Recomputed and found right
- **Known-answer record:** its 128 bytes built from the field values equal the printed ones. CRC `0x981BC068`, egress CRC
  `0x09C70499` with bytes `99 04 c7 09`, check value `0xCBF43926`. Computed with Python's zlib.
- **Months per range:** all 20 rows, with the dates in their comments, and `C` = 2 for the two other ranges used.
- **Slot bound:** 65,537 × 65,535 + 1 = 2^32; 464,773 × 9,241 + 1 = 4,294,967,294; the year rows at N = 4,280 and 4,281.
  The claim that no accepted width reaches 2^32 − 1 slots holds, because 2^31 − 1 is prime.
- **Host checks:** order 4; then 3, 1 or 2; then 5; then 10 before 9, or 6 / 7 before 8; then 11 with operator index 0. The
  two repair chains walk it in that order. Stale epochs are compared with the last accepted one, unsigned.
- **Dead letters:** only bytes 45 to 47 are rewritten, also when the input held values there; the CRC is kept.
- **Credit decision:** route before open before funds; equality approved; one cent more declined; negative
  open-to-buy; a debt whose low 32 bits look like credit.
- **Decision log:** nibbles for entries 0 to 15, gaps, reordering, repeats, the seventeenth request, requests below the window,
  and the window at 65,518, 65,519, 65,530 and 65,535.
- **Legs:** record and clearing legs in either order, repeated and orphaned, over every state, response and flag.
- **Settlement tests:** the worked example, the troubled stream, the 40 largest clearings, and the leap-day cycle closes.

## House rules
No floating point, clock, hash collection or brand name; no performance number. Tests share no state and do not depend on
their order. Two read the package's own sources, none the network or files outside the package.

## Where I looked hardest, and what I did not check
- Hardest: the decision table, the order of the checks, and effects that a shared fixture could hide.
- Not checked: the settlement lane's tests; the engine side; the SETTLE and STMT facets beyond the seven lines cited here; tables
  above about 17 MB, so a slot offset computed in 32 bits, which wraps from slot 67,108,864 on, would not be seen.
- By ruling (3), no finding is raised about values near `i64::MIN`.
