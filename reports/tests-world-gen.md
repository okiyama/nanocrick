# Inspection of the failing tests: lane `world-gen`

Worktree `~/projects/nanocrick-cy-world-gen` (branch `cc/cy-world-gen`, tests uncommitted).

## Counts

- Requirement lines in scope: 69 (WORLD-013 to 075, 202 to 207). With at least one citing test: 69. With no test: 0.
- Lines whose only tests are ignored: 16 (listed under "Coverage").
- Tests: 65 (43 in `gen_tests.rs`, 2 in `request.rs`, 2 in `model_tests.rs`, 18 in `tests/world-gen.rs`).
  Run today: 42 fail, all on `todo!()`; 1 passes; 22 ignored. No compile error.
- **BLOCKING: 1. NON-BLOCKING: 8. New forks: 1** (the two reported forks are ruled on and the tests agree with the rulings).
- Known answers recomputed by a third, independent model: all agree, both `ingress_sha256` included.

## BLOCKING

**B1. `no_source_file_of_the_module_reads_a_clock_floats_hashes_into_a_map_or_starts_a_thread`** (`gen_tests.rs:1041`; WORLD-022, WORLD-204)
- It asserts `path.extension() == Some("rs")` for every entry of `src/world/`, with the message "the module is flat".
- The lines say only that "the source files of the `world` module shall contain no wall-clock read, no floating-point type or literal, and no hash map or hash set" and "shall start no thread". Neither forbids a subdirectory.
- Two sibling lanes already have subdirectories there: `world-params` has `params/tests.rs` and `files/tests.rs`; `world-mutate` has `mutate/fixture.rs`, `mutate/tests.rs` and `edited/tests.rs`. A directory has no extension, so the test panics as soon as either lane is merged. It passes in this worktree only because those files are absent.
- Dropping the assertion alone is not enough: the files in the subdirectories would then go unscanned.
- Smallest fix: walk `src/world/` recursively, scan every `.rs` file, and remove the "flat" assertion. A grep of the five sibling files found none of the forbidden identifiers or literals, so the recursive scan should pass.

## NON-BLOCKING

- **N1. The ignore reasons name too few lanes.** Tests marked only `needs lane oracle-intake` need more than that:
  - `the_generators_oracle_is_built_…` pushes a TICK and reads `WORLD.run_tag` (settlement, `oracle-settle`) and needs `WorldParams::days` (`world-params`).
  - `parameters_the_oracle_refuses_…` needs `WorldParams::days` too.
  - `generate_is_generate_with_…`, `the_default_world_…` and `the_reference_stream_…` (both) also need `wire`, `world-params` and `oracle-settle`.
  Whoever un-ignores by lane name will see failures that are not this lane's.
- **N2. WORLD-206 has no digest.** `MUTATED_REFERENCE_STREAM` is empty, so the test can only fail, as the line demands when "the repository holds none". The digest will be copied from the first output of `mutate`; from then on the test guards against change, not against a wrong `mutate`. No test of lane `world-mutate` cites WORLD-206 (searched its two test files), so someone must be told to enter the value.
- **N3. Nothing in this lane shows that `generate_with` calls the pre-pass.** `largest_count` and `refusal` are tested as functions only. A `generate_with` that never calls them passes every test here. WORLD-009 to 011 belong to `world-params`, whose tests do cover it end to end, but those are ignored for `world-gen`. They must be un-ignored at the merge.
- **N4. The refusal exists twice.** This lane has `purchases::refusal(params, largest)`; `world-params` has added `WorldParams::check_approvals(largest)`, with its own tests of the same three lines. Both sets of tests expect the same words and bounds, so they do not contradict each other. The coordinator should have one call the other.
- **N5. Everything about encoded bytes is unproven until the merge.** WORLD-045 to 051, 054, 055, 074 and 075 have no test that runs today. I checked their expectations by hand and by model (below), but the Rust has never executed against real `wire` and `files` code.
- **N6. One tie is never exercised:** a request stamped exactly 00:00 UTC against that instant's CHECKPOINT (WORLD-065, 071). `events_never_step_back_…` requires the ties TICK/request, request/clearing, TICK/CHECKPOINT, CHECKPOINT/clearing and CHECKPOINT/END, not CHECKPOINT/request. A generator that sorts by the rank table cannot get only this one wrong; one with a special case for midnight could.
- **N7. All worlds lie between 2028-01-01 and mid-February 2028.** No test generates at 2000-01-01, up to 2099-12-31, over 29 February or over a year's end. The ids and times are plain day arithmetic, so the risk is small; one tiny world ending 2099-12-31 would close it.
- **N8. The source scan's literal stripper does not know raw strings.** After `r"…\"` it loses its place and can skip real code. No file of this lane has a raw string, and the package-wide scan of lane `proof-matrix` handles them.

## Forks

- **F1 (new, small). WORLD-055, target directory that did not exist before a dead letter.** The line names only files. Reading 1: the directory that `generate_with` created may stay, empty. Reading 2: it is removed as well, as WORLD-209 wants for refusals. `a_dead_letter_of_the_model_…` always creates the directory first, so either passes; the choice will be made silently by the implementation.
- Ruling 1 (exit 70 before a refusal for the target): no test asserts an order, so none contradicts it. `a_model_that_cannot_be_built_…` checks 70, no file changed, and 64 first for parameters wrong in themselves.
- Ruling 2 ("no accepted value suffices"): `too_few_approvals_…` requires exactly these words when no value suffices and their absence otherwise.

## Coverage

- Lines with only ignored tests, and what they wait for:
  - `wire` and `world-params`: 045, 046, 047, 048, 049, 050, 051, 054, 055, 074, 075, 205.
  - the oracle: 023, 052; 206 (also `world-mutate`); 207 (one test for `world-params`, one for the oracle).
- 048 and 049 are partly covered today without being cited: `every_decision_of_the_world_…` compares amount and time of every request event.
- 205: the half `GENERATOR_VERSION == 1` could run today; it sits inside an ignored test.
- The one test that passes today is the source scan of B1. That is legitimate for a scan, and it proves on planted samples that it can fail.

## Recomputed and found right

Python model written from the design text alone, in `~/projects/card-year-run/scratch/tests-world-gen/` (`world.py`, `known.py`, `mutants.py`), with the approval rules of `rules-design.md` §5 and §6.
- Default world: 81,955 records; 1,000 / 30,131 / 30,131 / 19,915 / 745 / 32 / 1 by kind; 20,734 approved; 819 beyond the range; 10,490,240 bytes; `ingress_sha256` `d55d6368…97b2`. Reference stream: 1,358 records, `261be291…c147`. Both digests as printed. The busiest default account has 148 requests, the busiest reference account 58 of 64.
- First control records of the default world: TICK 1 and CHECKPOINT 1 at 1,830,297,600 s, TICK 2 at +3,600 s, TICK 3 at +7,200 s. Last: TICK 745, CHECKPOINT 32, END_OF_STREAM 0, all at 1,832,976,000 s.
- `splitmix64_once(0)`; the 12 raw draws of the four known keys; limit, cycle day and rate of accounts 0, 1, 2, 3, 999; category, range and submission second of merchants 0, 1, 2, 499.
- The known-answer record: the 64 envelope bytes in the test, CRC `0x981BC068`.
- By hand: `22 + 300a + n` as `approval(a, n)` for A = 7, C = 1, N = 300; slot count and first approval slot in the oracle test (C = 2); the six rows of `too_few_approvals_…`, among them 2^32 − 65,535 and 2^32 + 1; the zero byte ranges 45..64, 16..22, 23..40.
- Thresholds of byte tests that have never run: the small world has 572 records of all seven kinds, 114 clearings, 143 approvals, 29 beyond the range; the tie world has 79 request ties (more than 50 needed) and 20,159 clearing ties (more than 10,000 needed), and needs exactly its N = 720.

## Which wrong generator would still pass?

I ran 16 wrong generators in the model against the worlds the tests compare in full.
- Caught by `every_decision_of_the_world_…` today (14): days keyed by offset; millisecond drawn before hour; a gap drawn before the burst's merchant; one amount draw used twice; the discarded burst draw left out; a fresh stream for the lag; basket or clearing keyed by the timestamp day; lag counted from the key day; bursts cut at midnight; bursts from the day before the range; prompt clearings not cut at the end; messages numbered from 0; clearings of one instant in order of approval.
- Five of these leave the first world of that test (`small`) unchanged and show only in its second, `unlike_the_defaults`: the two timestamp-day keys, the lag from the key day, the cut at midnight, and uncut prompt clearings. For the last one it is the only test that runs today (14 of its prompt clearings fall beyond the end), so that world must not be simplified away.
- The other two, an attempt exactly at the end kept and a clearing exactly at the end written, change none of these worlds. By reading, each is caught by its own test (`an_attempt_at_or_after_the_end_…`, `a_clearing_drawn_exactly_at_the_end_…`), which looks for that very instant.
- Different order of equal timestamps: `requests_of_one_instant_…` demands that account, key day and candidate each decide at least once.

## Where I looked hardest, and what I did not check

- Hardest: draw order, ties, the end of the range, the dead-letter test (it covers every kind of record, the last CHECKPOINT and END_OF_STREAM, and dead-letters three in a row so that only the first position is right).
- Independence: every directory is under `target/`, with a name of its own per test; no clock, network or order dependence.
- Not checked: the seeds that `seed_where` finds and the running time of those searches; the team's stand-in; the oracle beyond its public signatures; the digest of WORLD-206, which nobody has yet; whether the ignored tests pass, which nothing here can show.
