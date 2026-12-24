Lines: 274 as written / 1 differs (WIRE-008, see FORK-1) / 0 not found, of 275 that bind the oracle (292 in the file, 17 excluded by its "Who is bound"). BLOCKING 0, NON-BLOCKING 4, FORK 2. Shown 3 (FORK-1, NB-1, NB-2), suspected 1 (NB-3); NB-4 and FORK-2 are from reading.

# Inspection of the oracle, commit 980cbd5

Scratch copy: `/home/julian/projects/card-year-run/scratch/code-oracle`. Paths below are relative to `gym/card-year/oracle/`. The forbidden paths were not opened.

## BLOCKING

None.

## FORK

**FORK-1. WIRE-008: does "accept" depend on the machine's memory?** `src/lib.rs:79`, `:150-157`.
- Reading A: every set in the ranges with `slot_count <= 2^32 - 1` is accepted; `Model::new` may not refuse it.
- Reading B: the ranges are checked, and a table that cannot be allocated is a further error.
- The code took B. Its doc comment and the test `a_table_that_cannot_be_allocated_is_an_error...` say so; no rules or proof line does.
- Shown, with a 4 GB address-space limit: `(ulimit -v 4000000; inspect_drive 1000000 21184 366 4280 4 1 FILE)` gives `Err("A and N ask for a table of 274816000064 bytes, which cannot be allocated")`. That set is within WIRE-008 (4,294,000,001 slots).
- Smallest fix: one sentence in `proof-design.md` §9.1.

**FORK-2. Table contents no stream produces.** The rules are silent or contradict themselves, and the code chose. No stream reaches these through `push`; they matter only for `apply_tick` or a leg on a hand-made table.
- `window_next > N` (`settle.rs:146`). SETTLE-012 to -014 read literally write `approval(a, n)` for every `n < window_next`, so into another account or past the table. The code skips `n >= N`. Only the log-entry side of this is specified (SETTLE-059).
- `AUTH.status` above 1. `legs.rs:97` treats it as already open, `legs.rs:153` and `settle.rs:228` as not open.
- `APPROVAL.state` above 3, or 2 with `posted = 0`: posted as if `PENDING` (`settle.rs:208-213`).
- Smallest fix: say in `rules-design.md` §4 that such tables have no defined outcome, or define the first case beside SETTLE-059.

## NON-BLOCKING

**NB-1. A refused `slot_count` names A and N, never DAYS** (`src/plan.rs:61`, PROOF-207). `C` comes from `DAYS`. Shown: `A = 1,000,000, N = 4,280` is within the bound at `DAYS = 366`; at `DAYS = 397` the answer is "A and N give 4295000001 slots". Only DAYS changed and it is not named. Fix: name A, N and DAYS.

**NB-2. Lines without a citation.** Shown by comparing the ids.
- SETTLE-059 is carried out (`settle.rs:156`) and tested (`settle/tests.rs`, `the_sum_runs_over_all_sixteen_entries...`), but cited nowhere in the package.
- INV-001 to -018, -022 to -026 and -029 bind the oracle by the specs' own introduction, and no oracle code or test cites them. My runs found them holding (below), but the package has no test of V1 to V18. Fix: cite SETTLE-059; add one invariant test over a hostile stream, or exclude the INV lines in "Who is bound".

**NB-3 (suspected). A table larger than free memory but not refused by the allocator ends in a kill, not an error** (`src/lib.rs:154-155`). `try_reserve_exact` only reserves; `resize` then touches every page. Under Linux's default overcommit a size between free and total memory passes the first and can be killed in the second. Not run, because it could take down the shared machine. Harmless at slice size.

**NB-4. `// @spec` on helpers.** `plan.rs` `stored_second`, `issuer`, `account_of_auth`; `record.rs` `crc_present`; `settle.rs` `civil` and `Table`. The project rule is entry points only. All cited ids exist.

## The dispatch's questions

**(a) Arithmetic.** Every stored sum uses `wrapping_*`. Every other `+ - * <<` and narrowing `as` has a bound I could derive: slot ids below 2^49, days at most 63,660 plus the due-date search, `END_NS` below 5.6e18, stored seconds at most 316,310,400, the holds sum below 2^36, request + 1 at most 65,535. The credit comparison is in `i128`. `recon_breaks` cannot wrap: each break needs an approved request, so there are at most `A x N`.

**(b) Any input.** No panic, and debug and release gave the same hash of all resulting tables:
- `push_any_bytes`: 900,000 records over 3,000 parameter sets (hash `976c197db0f00d5f` in both builds);
- `apply_tick_on_any_table_and_any_time`: 60,000 random, all-ones and small-value tables, 16,295 of the TICKs effective (hash `d3643005ff1a8e69` in both).
- By reading: record-derived slot ids are checked in `judge` before use, and `cycles_closed` is checked against `C` before it is an index.

**(c) Dates.**
- The oracle has two calendars: `month_number` (plan) and `civil` (settlement). If they gave different `C`, settlement would write to wrong slots. `both_statement_counts_agree` compares them for all 60,000 start days with 17 range lengths each: equal.
- Statements and due days were compared with Python's `datetime` for cycle days 1 to 28 over 2028 (steps of 1, 7 and 45 days), ranges around 29 February 2028, the turn of 2028/29, February 2100, and 3,660 days from day 60,000: equal.
- Cycle and due days lie in 1 to 28, so none is missing from a month.

**(d) Worked examples.** Recomputed from the text; every number I checked in the oracle's tests equals mine.
- §3.6: CRC `0x981BC068`, egress CRC `0x09C70499` (computed with zlib).
- §10: log `0x21`; `settled_s` 34 h = 122,400 and 40 h = 144,000; open-to-buy 20,000; cut 21,185 + 21 = 23 January, so due 24 January = 21,207; 25 windows.
- The 17 hand-worked rows of the due-date test are also right.

**(e) Simplicity.** Yes: one record, one flat table, no batching, no index of pending work; a step visits every approval. What is clever:
1. `civil` (`settle.rs:314`), the closed-form calendar. It needs a test to be believed; `plan.rs` has a plain loop that does the same.
2. One pass per account (`settle.rs:119-126`) instead of the sub-step order of §6.1. It is right because accounts share only WORLD, which is added to (§8 allows it), but the reader has to make that argument.
3. The id plan exists twice (`plan.rs`, `settle.rs:331`), as does `DAY_NS`. Equal today; one `Plan` would remove the risk checked in (c).
4. The compile-time CRC table.

**(f)** See the two FORKs.

## How it was checked

- The package's own tests pass in the scratch copy.
- `inspect/model.py` is a third model in Python, with the sub-steps in the order of §6.1. It compares the outcome and a CRC of the whole table after **every record**, and checks the invariants at every barrier (V14 to V16 at clean ones; V13 through the equality of tables). Commands, from the copy's root: `python3 inspect/model.py target/release/examples/inspect_drive 1 1500` and `python3 inspect/model.py target/debug/examples/inspect_drive 2 500`. Result: 548,280 records of 2,000 hostile streams, 17,696 barriers, no difference. All dead-letter reasons (1 to 11), all response codes, all states and flags, full statement sets and several closes in one step occurred.
- `inspect/edges.py` covers `N = 65,535` at the top of the request numbers, and the dates of (c): no difference in either build.
- **Limit of this evidence:** I wrote the Python model after reading the oracle. It is strong against slips, weaker against a misreading I might share with the oracle.

Added to the scratch copy: `inspect/`, `examples/inspect_drive.rs`, `src/inspect_tests.rs`, one `mod` line in `lib.rs`, and `inspect_cycles` at the end of `settle.rs`. `target/` is deleted, so the driver must be built again (`cargo build --example inspect_drive`, with and without `--release`).

## Looked hardest at / did not check

Hardest: the order and bounds of acceptance, window close, confirm and post, several closed days in one step, and the two calendars.

Not checked: agreement with the pipeline (forbidden); whether the oracle's tests would catch planted mistakes; tables of slice size or larger under load, and running time; the house-rule scan itself (a grep of the five source files for `unsafe`, hash maps, floats, clock, environment and file access found nothing).
