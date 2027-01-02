# O6 for the inspector: rules version 6 in the oracle

Branch `cc/v6-oracle`, worktree `~/projects/nanocrick-v6-oracle`, head `eddd4645`. Two agents wrote this
lane: the first up to `9df4fb09` (the rules of version 6 and their tests), the second the three commits
after it (the work list, STANDIN-076 to 085, this page's late sections). Counts are in `STATE.md` and
`MARKS.txt`; this page says what to read and what to doubt.

## What to know first

1. The oracle was written from `stand-in-design.md`, `stand-in-specs.md`, `stand-in-examples.md`, the
   `rules-*.md` pages and proof-design §9.1. All 69 stream examples were green at the first run of the
   rules (`logs/green-0-three-test-mistakes.log`: 471 passed, 3 failed, the three being mistakes of the
   tests, corrected in `d3ff90b7`). No rule was changed after a test went red.
2. **The second agent changed no rule.** `git diff 9df4fb09 eddd4645 -- gym/card-year/oracle/src` touches
   `lib.rs` by two lines (`#[cfg(test)] mod at_six;`), the new test-only `at_six.rs` and the unit test
   files. `plan.rs`, `record.rs`, `legs.rs` and `settle.rs` are as the first agent left them.
3. Things that reached the two agents though the brief forbids opening them, all by accident, none with a
   rule of version 6 in it: see "Seen by accident".
4. The examples page is typed by `gen_standin.py` and counted by `count_page.py` (a second reading,
   token by token): 72 examples, 69 streams, 535 records, 2,282 hourly TICKs the page does not list,
   697 cells, 113 requests in "egress so far", 2 resumptions. `the_page_is_run_whole` pins these.
5. Three lines of the work list ask nothing at version 6 (SETTLE-009, 057, 058): see below. Their
   classification in `LINES-BY-LANE.md` is wrong, and the marker lane should know before it closes them.

## The work list: how a line of versions 1 to 5 is held at version 6

**The device.** Every old test of the oracle that cites a line of the list was written at the version that
brought its rule. `at_version_6(test)` (`oracle/src/at_six.rs` for the unit tests, `oracle/tests/at_six/mod.rs`
for the others) runs such a test once more on its own thread with every `Params` of versions 1 to 5 read as
version 6: the same stream, the same assertions, the fees 0 where the test is of version 1 or 2, `HOLD_DAYS`
3,660 where it is below 4, the four stand-in parameters at their defaults. The old tests make their models
through `new_model` (unit tests also `at_6` for a step and a plan), which is `Model::new` outside
`at_version_6`: their names and their results at versions 1 to 5 are what they were. Each run at 6 is a test
of its own (a "twin") in a module `version_6` at the end of the file of its original, with the `@spec` of the
original.

**That the twins are at 6 throughout.** Plants `canary-plan` and `canary-settle` make a plan and a step panic
for versions 1 to 5. Under each, every twin passes (`logs/late/plants/canary-*.log`): no twin makes a model
or a step below 6.

**Twins left out.** 265 old tests cite a line of the list or a held line (`late/candidates.tsv`). 228 have a
twin. 37 fail at 6 and have none; `late/exclude.tsv` has each with its reason, by the first assertion that
fails (`logs/late/wave1/baseline.log`). The reasons are six: G1 (9) the test pins the table of version 1, or
the difference between versions 1 and 2; G2 (3) it pins the list of bytes a step changes at version 1, 2 or
3, and a step of version 6 also resets AUTH bytes 32 to 35 and 38; G3 (11) it pins a whole AUTH slot or a
digest of the table, and a request of version 6 sets `network_next`; G4 (11) it pins the payments of version
2, where version 3 keeps owed numbers; G5 (2) its half of version 4 has no count of requests; G6 (1) it takes
code 6 for a decline. **Doubt this:** I classified them by their first failing assertion and did not follow
each to its last byte. A defect of version 6 that shows only in one of these 37 tests, behind the byte I
named, would be hidden.

**Three places where an old test knows that it runs at 6** (`runs_at_6()`; nothing changes below 6):
`mark_reserved` of `src/settle/tests/approval_life.rs` leaves AUTH bytes 32 to 38 unmarked, because they are
fields at 6; the loop of `the_minimum_payment_adds_the_fee_to_the_one_percent_and_to_nothing_else` skips its
half of version 2; `may_change` of `tests/request_limit_streams.rs` lets a request change bytes 36 and 37.
With them three more twins pass: the version-4 test of the bytes a step writes (LIFE-026), the table of
minimum payments (STMT-060) and the drawn streams of the request limit (VL1 to VL5, LIMIT-043 to 047).

**One plant per line.** `late/plants-late.sh`: 169 plants (2 canaries, 14 for STANDIN-025 and 076 to 085,
153 for the list and the held lines), each a one-place defect in `oracle/src` (one in the test's encoder,
for STANDIN-025), built apart at the head and run against the tests that cite the line
(`late/build-wave.sh`, logs `logs/late/plants/`). A row of `MARKS.txt` counts a red test only if that test
cites the line of the row. Some plants serve two or three lines that one statement implements; the rows say
so by naming the same plant.

**The 170 owed lines, by evidence** (`MARKS.txt`, column 8):

- 165: an old test that cites the line, run at 6, red under the line's plant.
- 2: a test of version 6 that holds the line there and now cites it: SETTLE-049 (a step leaves bytes 0 to
  47 of an APPROVAL) and LIMIT-015 (no count and no limit outside AUTH), both in
  `each_record_changes_its_own_bytes_and_the_counters_stay_within_their_limits`, whose list of bytes is
  that of STANDIN-072. The only old test of SETTLE-049 is among the
  37; the old tests of LIMIT-015 run at 6 as twins, but none of them sees the plant (the count written into
  a byte of a STATEMENT), so the row names the test that does.
- 3: not lines of version 6 (next section). Not the oracle's to prove at 6; they go to J6a.
- None is held by reading alone, and none by an example of the page alone.

Three cites were added to twins whose original did not cite the line, because the line's plant shows that
the test sees it (`late/added-cites.tsv`): STMT-005 on
`a_cycle_closes_for_an_account_that_is_open_at_the_step_and_for_no_other`, STMT-015 on
`the_expiry_stands_beside_the_payments_the_late_fee_and_the_cycle_close_of_its_step`, STMT-020 on
`one_step_posts_and_credits_then_cuts_the_statement_then_derives_open_to_buy`. The cites are on the twins,
not on the originals.

WIRE-124 (the list of versions) has its lower side from a twin (plant: version 0 accepted) and its upper
side from the first agent's test of PROOF-597 (`a_rules_version_above_6_is_refused_by_name`).

**The held lines.** PROOF-206: six twins make a model at 6 with accepted parameters and compare the table
before the first record; plant: the default timer refused. PROOF-1065 and PROOF-1205: the twins of the tests
of the late fee amounts and of the term; plants: the two amounts judged in the other order, a term of 0 or
3,661 accepted. PROOF-1067: the twins of `at_version_3/4/5_the_last_statement_asks_for_the_late_fee_as_well`;
plant: `last_statement` without the fee. **PROOF-207 proved again: yes.** Seven old tests cite it and run at 6 as twins; five go red under the plant (the message names no
parameter), and for the four parameters of version 6 the
first agent's `a_stand_in_parameter_outside_its_range_is_named` (PROOF-1354) stands.

## Three lines of the work list that ask nothing at version 6

`RULES-SETTLE-009` ("Where `R` is 3 or lower"), `RULES-SETTLE-057` ("4 or lower") and `RULES-SETTLE-058` ("3 or
lower") stand in `LINES-BY-LANE.md` §4 and in `T6/reopened.txt` as open-ended from 6 ("no end"). Their words end
below 6. Each has an inner clause "where `R` is 2 or higher" or "3 or higher", which is probably what the
classifier read. At `R` = 6 their forms are `RULES-LIFE-009` (the order of a step, "4 to 6"),
`RULES-STANDIN-072` (the bytes a step may change, "6 to 11", which cites `SETTLE-057` for `R = 4`) and
`RULES-LIFE-026` (a LEDGER that a step leaves as it is, "4 to 6"). The oracle owes nothing for the three at 6;
its tests of them at versions 1 to 3 (4) are unchanged and pass. They are open in the specs file, so whoever
holds the marker (J6a) closes them on the evidence of version 3 (4), or the classification is corrected.

## STANDIN-076 to 085 and STANDIN-025

**All ten are the oracle's to hold by itself**: each is a relation on the table at a barrier and on the
stream before it, and the test has both. `oracle/tests/standin_cases/barriers.rs` walks a stream, keeps
beside the table what a relation needs (the slots of the records written to egress, which requests were
late, number and sum of the network's approvals since the last step that closed a day, whether an accepted
data record stands after the last effective TICK) and evaluates at every accepted CHECKPOINT:

- `the_barriers_of_any_stream_hold_the_relations_of_version_6`: 24 drawn streams with a CHECKPOINT added
  behind every third TICK. V8 (079), V10 (080), V11 (081), V28 (084), V16 at clean barriers (082), V17
  (083), VS6 (078). It met 2,922 barriers, 2,056 of them clean; 666 open approvals of the network, 1,849
  waiting for their advice, 129,916 declined, 2,973 over-cleared, 5,545 expired (1,307 of the network), 114
  accounts with a late request beyond the log, 21,373 egress slots; the test asks for about half of each.
- `the_barriers_of_a_stream_that_meets_the_conditions_hold_vs4_vs5_and_the_flags_as_well`: 16 streams of
  five days that meet what 076, 077 and 085 ask of a stream (a TICK at every hour, each request once with
  legs that agree, a clearing only for an emitted request, at most its amount, within a day). VS4 (076), VS5
  (077), the flags (085), and the seven above except V11. It met 308 barriers, 1,741 days of an account
  with two or more approvals of the network, 8,843 late and 8,708 timely requests judged by VS5, 1,819
  approvals of the network cleared before their advice.

The behaviour stood before the tests, so each has plants instead of a red first run: 12 plants, all red
(`MARKS.txt`). **Doubt this:** the plants of 077 (`>=` for `>` on the timer) and the first of 076 (the reset
at every step) are caught by the assertion of VS6, which the walk makes first, not by VS5's and VS4's own.
For 076 two more plants (one amount too many in the sum; an amount of one cent above the limit) are caught
by VS4's own assertion. I found no plant that VS5's assertion catches and VS6's does not: any change of
who is late changes what the network gave.

**STANDIN-025** binds the encoder ("Who is bound" of `stand-in-specs.md`). The oracle has no encoder of its
own; its tests have one (`standin_cases/mod.rs`), and the oracle computes the CRC (`record_crc`). Two plants,
both red in `s45_known_bytes`: the CRC covers one byte less; the test's encoder writes issuer 0 on an advice.
The line itself goes to the world lane (G6), whose generator is the encoder of a year.

## Lines, tests and plants

`MARKS.txt` has two parts. First part (first agent, head `9df4fb09`): 87 rows for 77 lines (STANDIN-001 to
005, 008 to 024, 026 to 075; PROOF-597, 1353, 1354, 1355, 1377); 74 plants (`plants.sh`, diffs in
`logs/plant-diffs/`), 74 red, none silent (`logs/plants.txt`). Plants seen by one test only: PROOF-1354 and
PROOF-597 (their own test), STANDIN-011 (an answer time late in its high bytes alone), STANDIN-037 and 038
with sums that wrap (`the_network_answers_from_the_record_its_parameters_and_its_own_bytes`), STANDIN-066.
Shared plants: 019 with 022, 020 with 021, 016 with 017, 027 with 054, 043 with 045, 047 with 053, 055 with
056 and 057; 073, 074 and 075 (VS1 to VS3) borrow the plants of 042, 040 and 068. Second part (second agent,
head `eddd4645`): 209 rows for the 170 owed lines, the five held lines and STANDIN-025 and 076 to 085;
167 plants beside the two canaries, 167 red, none silent. The first part's plants were not run
again at `eddd4645`; no rule changed after them.

Whole suite at `eddd4645`: 704 tests (378 old, 96 of version 6 by the first agent, 2 at barriers, 228
twins), 0 failed, in a slot (`logs/late/baseline.log`) and with the machine alone from a clean build
(`logs/final-exclusive-2.log`: 704 passed, 0 failed, 18 programs with the doc-tests, exit 0, alone from 03:34:56 to 03:35:34 on 2 January, clock log `back 0` before and after).

## What exists, by file

| File | What |
|---|---|
| `oracle/src/plan.rs` | versions 1 to 6; `StandIn` (timer and three limits), judged at 6 alone, after `HOLD_DAYS` |
| `oracle/src/record.rs` | `answer_ms` at byte 80 on kinds 2 and 3, zero from 84; kind 7 `ADVICE`, zero from 80 |
| `oracle/src/legs.rs` | `Network::answer` (the network's part of a request), `advice` (bit 2) |
| `oracle/src/settle.rs` | confirm for response 6 (advised or waiting), `reset_the_network` |
| `oracle/src/lib.rs` | four `Params` fields, `Model::from_table` |
| `oracle/src/at_six.rs`, `oracle/tests/at_six/mod.rs` | `at_version_6`, `at_6`, `new_model`, `runs_at_6` (tests only) |
| `oracle/tests/standin.rs` | S01 to S72 (69 tests by name, S44, S45, S66), run parameters, drawn streams, `from_table` |
| `oracle/tests/standin_cases/{mod,examples}.rs` | the runner of a page row; the page as typed |
| `oracle/tests/standin_cases/barriers.rs` | STANDIN-076 to 085 |
| `oracle/tests/standin_lines.rs` | bytes of records, addressing of an advice, rules on tables made by `from_table` |
| every old test file | `new_model` for `Model::new`; a module `version_6` at its end |
| `NOTES/out/v6/O6/` | first agent: `gen_standin.py`, `count_page.py`, `plants.sh`, `run-built.sh`, `gen_marks.sh`, `logs/` |
| `NOTES/out/v6/O6/late/` | second agent: lists (`owed`, `wanted`, `candidates`, `exclude`, `added-cites`, `extra`, `by-hand`, `lines`), `gen_at6.pl`, `plants-late.sh`, `plant-lib.sh`, `build-wave.sh`, `mk-runs.pl`, `run-plants2.sh`, `gen_marks2.pl`, `commits.sh`, `final-run2.sh` |

## Commits (on `cc/v6` `a3964d8f`)

`8996f5bb` interface alone · `dcf7bdc1` merge of `cc/v6` · `29191cc1` the tests alone (red:
`logs/red-tests-alone.log`, 92 of 96 fail, 83 panics name "rules_version is 6, none of 1, 2, 3, 4 and
5"; green before any rule: S43, `a_rules_version_above_6_is_refused_by_name`, the two tests of
versions below 6) · `d3ff90b7` three test corrections · `deae5b55` plan · `9505555d` record and legs ·
`dc91864c` settle · `f7f317d8` `from_table` · `9df4fb09` the drawn streams take a new request number
with one record in five · `d07ba746` the unit tests run again at 6 · `bc5cd27c` the tests through the
interface run again at 6 · `eddd4645` the relations at a barrier.

**The three commits that were not built one by one** were built and run since, each in a scratch clone with
an empty target (`late/commits.sh`, `logs/commits/`). All three build. At each, the 15 programs of versions
1 to 5 and the unit tests pass whole (378 tests), and the only failures are tests of version 6 whose rule
comes with a later commit: `deae5b55` 388 passed, 86 failed; `9505555d` 424 passed, 50 failed; `dc91864c`
460 passed, 14 failed (all in `--test standin` and `--test standin_lines`; by their names and two messages
I read, 13 need `from_table`, which `f7f317d8` brings, and the fourteenth,
`each_record_changes_its_own_bytes_and_the_counters_stay_within_their_limits`, asks for more approvals of
the network than the drawn streams gave before `9df4fb09`: "99 approvals, 54 resets"). That is what tests written before their code give; nothing was rewritten.
The two commits below the head were checked the same way (`logs/commits/summary.txt`; the first three are in `summary-first-three.txt`): `d07ba746` 545 passed, 0 failed; `bc5cd27c` 702 passed, 0 failed.

## Old tests that changed

Names unchanged. First agent: every `Params` literal of versions 1 to 5 names the four new fields with 0
(22 literals, 17 files). Five places took 6 as "the version no program knows" and take 25, which is what
row X2 of `approval-life-examples.md` says: `tests/approval_life.rs` (`x2_run_parameters_at_their_bounds`,
`an_unknown_rules_version_is_named_before_a_bad_amount_and_a_bad_term`), `tests/late_fee.rs`,
`tests/payments.rs` (their lists of unknown versions), `src/state_tests.rs` (the refused plan).
Second agent: `Model::new(` became `new_model(` in the old test files (and `Plan::derive`, `apply_tick`,
`last_statement` take `at_6(params)` in the unit tests); the three places with `runs_at_6()` named above; a
module `version_6` at the end of each file. Outside `at_version_6` each of these is what it was: the 378
old tests pass at the head.

## Unclear lines, each with both readings

### U-1. The order in which the four stand-in parameters are refused

- **Text.** `proof-design.md` §9.1: "The model judges the rules version first, then the others in the order of the
  table there, and the number of slots last", the table being that of `rules-design.md` §2.1. The four parameters
  of version 6 are not rows of that table. §2.1 names them in a sentence below it, and their table is
  `stand-in-design.md` §2. `NC-GYM-CARD-PROOF-1354` asks only that the error names the parameter.
- **Reading A (built).** They are judged where the version that brings them stands among the versions: after
  `HOLD_DAYS`, in the order of the table of `stand-in-design.md` §2 (timer, amount, sum, count), the number of
  slots last.
- **Reading B.** No order is stated for them: any place after the rules version is right, and a test may not ask
  for one.
- **Smallest case.** `R = 6`, `HOLD_DAYS = 0`, `STANDIN_DAY_COUNT = 256`, everything else accepted. A names
  `HOLD_DAYS`; B allows either name. Second case: `STANDIN_TIMER_MS = 4,294,967,295` with
  `STANDIN_DAY_COUNT = 256`: A names `STANDIN_TIMER_MS`.
- **What depends on it.** No cent and no byte of a table: one word of an error message, and whether the model and
  the pipeline name the same parameter when two are bad (§9.1 already lets them differ for `RUN_TAG`).
- **Cheaper to reverse.** A. It is one loop in `oracle/src/plan.rs` and one test
  (`a_stand_in_parameter_outside_its_range_is_named`, whose plant `PROOF-1354` reverses the loop and is seen by that
  test alone). Going from A to B deletes an assertion; going from B to A later would need the order written down
  first. The sentence that would settle it belongs in proof-design §9.1: "…in the order of the table there, then
  the four of `stand-in-design.md` §2 in the order of its table, and the number of slots last."

### U-2. What `Model::from_table` refuses

- **Text.** proof-design §9.1 gives the signature `from_table(params, slots, epoch) -> Result<Model, String>` and
  says that it "goes on from the bytes that `slots` gave after an accepted CHECKPOINT with the `sequence_id`
  `epoch`" (`NC-GYM-CARD-PROOF-1377`). Neither the section nor a line says when the `Err` is returned.
- **Reading A (built).** `Err` for parameters that `new` refuses (with `new`'s message) and for a number of bytes
  other than `slot_count × 64`. Every other input gives a model; `epoch` is not judged.
- **Reading B.** The function is defined only for what the sentence names (the bytes `slots` gave, the parameters
  of that model). Anything else is outside its contract, and a panic or an `Err` are equally right.
- **Smallest case.** `from_table(&params, &[0; 63], 1)` for accepted parameters of one account: A returns `Err`;
  B leaves it open. `from_table(&{HOLD_DAYS: 0, R: 6, ..}, &table, 1)`: A returns the message of `new`.
- **Does the section support a line?** Not by a sentence. It supports it by two facts only: the return type is a
  `Result`, and a `Model` cannot exist for parameters `new` refuses. That is an inference, so **`PROOF-1380` and
  `PROOF-1381` are not written**; the block stays free and no commit touches the proof leaf. The test
  `a_model_is_not_made_from_a_table_of_another_size_or_with_parameters_that_are_refused` holds A without a `@spec`.
- **Proposed text**, if the owner of the proof leaf takes A. In §9.1, after the sentence on `from_table`: "It
  refuses parameters that `new` refuses, with the same message, and a table whose length is not `slot_count × 64`
  bytes; it does not judge `epoch`." Lines: "**PROOF-1380** — If `Model::from_table` of `nc-gym-card-oracle` is
  given parameters that `Model::new` refuses, then it shall return the error that `Model::new` returns for them."
  "**PROOF-1381** — If `Model::from_table` of `nc-gym-card-oracle` is given accepted parameters and a table whose
  length is not `slot_count × 64` bytes, then it shall return an error and no model."
- **Cheaper to reverse.** Leaving the question open: the code and its test stand either way, and writing the two
  lines later is one commit in the proof leaf.

### Three smaller ones (first agent)

3. **STANDIN-019 cannot be broken alone.** A `domain_id` that is no APPROVAL slot either differs from
   `approval_slot` (022) or equals an `approval_slot` that is no APPROVAL slot (021). One plant serves
   019 and 022. A `domain_id` past the table is refused by a host check (reason 8) before 019.
4. **STANDIN-051 before the network's part.** From an empty table the order cannot be seen (VS1 keeps
   `network_next` at `window_next`). The test takes drawn tables with `network_next` below
   `window_next` through `from_table`.
5. **PROOF-597** lists versions up to 21 in its text; this oracle accepts 1 to 6 and the test refuses
   7, 19, 25 and others by name.

## For the owner

No question about money. The rules text has a value for every case met; RULINGS-V6.md and the text
agree wherever the first agent compared them (kind 7, codes 6 and 7, the limit before the network, stand-in
and expiry, the order of decline tests). Running the old tests at 6 raised none either: every twin that
fails does so on a byte that a later version's rule names.

## Breaks

One, in the rules text. Not entered in `gym/card-year/BREAKS.md`: the number is the joining lane's to give
(the highest on this branch is B-111), and the fix is in the rules leaf, which is not this lane's to edit.

```
## B-… The sentence of example S64 names a request that does not need `standin_sum`

- Class: rules text
- Status: open
- Claim: each record of a worked example of `stand-in-examples.md` shows what its sentence says it shows; S64: "After the
  resumption request 1 needs `standin_sum`, request 2 the request limit and payment 0 the mark in the LEDGER"
- Found by: writing the oracle's test of a resumption that loses part of the image
  (`a_resumption_that_loses_the_counters_the_log_or_the_limit_ends_otherwise` of
  `gym/card-year/oracle/tests/standin.rs`), at `29191cc1`; a worked example, no seed
- Reproduce: `cargo test -p nc-gym-card-oracle --test standin s64`, then the same stream from the image of the
  CHECKPOINT with `standin_sum` and `standin_count` of AUTH 1 set to 0 (`Model::from_table`): every outcome after the
  resumption is the same
- What happened: expected, an outcome after the resumption that differs when the image loses `standin_sum`. Observed:
  request 1 is for 30,001 cents, above `STANDIN_MAX_AMOUNT` 20,000, and is declined with code 7 whatever the sum holds;
  and with one approval of 20,000 in the image no amount within `STANDIN_MAX_AMOUNT` could pass `STANDIN_DAY_SUM` 50,000
  after a lost sum and fail it after a kept one unless it is above 30,000. A lost `standin_sum` shows only in the cells
  `standin_sum` 20,000 and `standin_count` 1 of the last state row. The table of S64 is right
- Root cause: the sentence was written for an amount within `STANDIN_MAX_AMOUNT`; the table has 30,001
- Fix: none yet. Proposed, the sentence alone: "After the resumption request 2 needs the request limit and payment 0
  the mark in the LEDGER; what the network has given today stays in the state row, and request 1, which is above
  `STANDIN_MAX_AMOUNT`, is declined whatever it holds. For a request whose answer needs `standin_sum` after a
  resumption see S41."
- Guard: none for the sentence. The oracle's test named above takes S64 for the request limit (bytes 40 to 45) and S41
  for the counters
```

No break in the oracle: no old line failed at version 6 for a reason other than a later version's rule, and
no relation of STANDIN-076 to 085 failed at any of 3,230 barriers.

## Seen by accident

First agent:
- `pgrep -af light.sh` printed other lanes' command lines: a fragment of a third-model check of
  another version, and names of paths under `src/`.
- `git show 2af7f04b` (to see how the branch names an unknown version) printed one changed line of
  `gym/card-year/src/proof/compare/payments/tests/expiry.rs`, a list of version and term pairs.
- The stat of the merge of `cc/v6` named `gym/card-year/third-model/stand-in/standin_docs.py`.

Second agent:
- `pgrep -af slot.sh` and `pgrep -af flock` (to see why my runs waited) printed other lanes' command lines:
  two names of tests of `nc-gym-card`, `card-year run --world expiry`, `cargo test -p nc-gym-card --lib proof::`
  and paths of other lanes' scratch directories. No rule and no source line.

## Not verified

- The 37 old tests that have no twin: classified by their first failing assertion only (above).
- The first agent's 74 plants at `eddd4645`: not run again.
- VS5's own assertion: no plant reaches it before VS6's.
- 006, 007, 086 to 091 are the manifest's and the checker's; 025 is the encoder's.
- `cargo test -p nc-gym-card` against this oracle: not mine to run; its `Params` literals need the
  four fields. No whole card-year leg was run.
- `cargo fmt --check` reports differences in this crate's test files, old ones included; I reformatted
  nothing.
- Small inline `python3` edits of the first agent's own files ran outside `light.sh`. The second agent ran
  no Python.
