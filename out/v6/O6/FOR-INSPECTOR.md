# O6 for the inspector: rules version 6 in the oracle

Branch `cc/v6-oracle`, worktree `~/projects/nanocrick-v6-oracle`. The head, the counts of the last run
and the plants are in `STATE.md` and `MARKS.txt`; this page says what to read and what to doubt.

## What to know first

1. The oracle was written from `stand-in-design.md`, `stand-in-specs.md`, `stand-in-examples.md`, the
   `rules-*.md` pages and proof-design §9.1. All 69 stream examples were green at the first run of the
   rules (`logs/green-0-three-test-mistakes.log`: 471 passed, 3 failed, the three being mistakes of my
   tests, corrected in `d3ff90b7`). No rule was changed after a test went red.
2. Three things reached me that the brief forbids me to open, all by accident, none with a rule of
   version 6 in it: see "Seen by accident".
3. The examples page is typed by `gen_standin.py` and counted by `count_page.py` (a second reading,
   token by token): 72 examples, 69 streams, 535 records, 2,282 hourly TICKs the page does not list,
   697 cells, 113 requests in "egress so far", 2 resumptions. `the_page_is_run_whole` pins these.
4. STANDIN-076 to 085 (the invariants at barriers in their version-6 forms) have no test here and stay
   open. I stopped before them: see "Not verified".
5. **I stopped for context before the work list of `LINES-BY-LANE.md`**, which came late: 170 lines
   of versions 1 to 5 to show on the oracle at `R` = 6 with a plant each (LIMIT 36, SETTLE 34, WIRE 27,
   LIFE 26, STMT 25, AUTH 12, INV 10), the held lines PROOF-1065, 1067, 1205 and 206, and PROOF-207
   to prove again. None is begun. The oracle's 378 tests of versions 1 to 5 pass at the head, which
   says those versions kept their outputs, not that the lines hold at `R` = 6.

## Lines, tests and plants

`MARKS.txt`: 87 rows for 77 lines (STANDIN-001 to 005, 008 to 024, 026 to 075; PROOF-597, 1353, 1354,
1355, 1377), columns id, program (oracle), proved again (no in every row), reds, tests, first message,
plant. 74 plants (`plants.sh`, diffs in `logs/plant-diffs/`), 74 red, none silent
(`logs/plants.txt`, head `9df4fb09`). Plants seen by one test only: PROOF-1354 and PROOF-597 (their
own test), STANDIN-011 (an answer time late in its high bytes alone), STANDIN-037 and 038 with sums
that wrap (`the_network_answers_from_the_record_its_parameters_and_its_own_bytes`), STANDIN-066.
Shared plants: 019 with 022, 020 with 021, 016 with 017, 027 with 054, 043 with 045, 047 with 053,
055 with 056 and 057; 073, 074 and 075 (VS1 to VS3) borrow the plants of 042, 040 and 068.
Whole suite at the head: 474 tests, 0 failed, in a slot (`logs/green.log`) and with the machine alone
from a clean build (`logs/final-exclusive.log`, exit 0, clock log `back 0`); new 96 (84 + 12), old 378.

## What exists, by file

| File | What |
|---|---|
| `oracle/src/plan.rs` | versions 1 to 6; `StandIn` (timer and three limits), judged at 6 alone, after `HOLD_DAYS` |
| `oracle/src/record.rs` | `answer_ms` at byte 80 on kinds 2 and 3, zero from 84; kind 7 `ADVICE`, zero from 80 |
| `oracle/src/legs.rs` | `Network::answer` (the network's part of a request), `advice` (bit 2) |
| `oracle/src/settle.rs` | confirm for response 6 (advised or waiting), `reset_the_network` |
| `oracle/src/lib.rs` | four `Params` fields, `Model::from_table` |
| `oracle/tests/standin.rs` | S01 to S72 (69 tests by name, S44, S45, S66), run parameters, drawn streams, `from_table` |
| `oracle/tests/standin_cases/{mod,examples}.rs` | the runner of a page row; the page as typed |
| `oracle/tests/standin_lines.rs` | bytes of records, addressing of an advice, rules on tables made by `from_table` |
| `NOTES/out/v6/O6/` | `gen_standin.py`, `count_page.py`, `plants.sh`, `run-built.sh`, `gen_marks.sh`, `logs/` |

## Commits (on `cc/v6` `a3964d8f`)

`8996f5bb` interface alone · `dcf7bdc1` merge of `cc/v6` · `29191cc1` the tests alone (red:
`logs/red-tests-alone.log`, 92 of 96 fail, 83 panics name "rules_version is 6, none of 1, 2, 3, 4 and
5"; green before any rule: S43, `a_rules_version_above_6_is_refused_by_name`, the two tests of
versions below 6) · `d3ff90b7` three test corrections · `deae5b55` plan · `9505555d` record and legs ·
`dc91864c` settle · `f7f317d8` `from_table` · `9df4fb09` the drawn streams take a new request number
with one record in five (before it every stream used its forty numbers on the first day: 99 stand-in
approvals in twelve streams, none after a reset). The three commits between `d3ff90b7` and
`f7f317d8` were not built one by one.

## Old tests that changed

Names unchanged. Every `Params` literal of versions 1 to 5 names the four new fields with 0 (22
literals, 17 files). Five places took 6 as "the version no program knows" and take 25, which is what
row X2 of `approval-life-examples.md` says: `tests/approval_life.rs` (`x2_run_parameters_at_their_bounds`,
`an_unknown_rules_version_is_named_before_a_bad_amount_and_a_bad_term`), `tests/late_fee.rs`,
`tests/payments.rs` (their lists of unknown versions), `src/state_tests.rs` (the refused plan).

## Unclear lines, with the reading built

1. **Order in which the four parameters are refused.** proof-design §9.1 says the model judges "in the
   order of the table" of rules-design §2.1; the four are in `stand-in-design.md` §2, not in that
   table. Reading A (built): after `HOLD_DAYS`, in the order timer, amount, sum, count, slots last.
   Reading B: anywhere, any order. Smallest case: `HOLD_DAYS = 0` with `STANDIN_DAY_COUNT = 256` names
   `HOLD_DAYS`. No cent depends on it. A is one loop in `plan.rs`; either is cheap to reverse.
2. **`Model::from_table` with a table of another length, or with parameters `new` refuses.** No line.
   Built: `Err`. The signature returns `Result`, so a refusal is the only reading that uses it; the
   test `a_model_is_not_made_from_a_table_of_another_size_…` has no `@spec`. Candidate for PROOF-1380;
   not written, because the sentence belongs in proof-design §9.1, which is not my page.
3. **STANDIN-019 cannot be broken alone.** A `domain_id` that is no APPROVAL slot either differs from
   `approval_slot` (022) or equals an `approval_slot` that is no APPROVAL slot (021). One plant serves
   019 and 022. A `domain_id` past the table is refused by a host check (reason 8) before 019.
4. **STANDIN-051 before the network's part.** From an empty table the order cannot be seen (VS1 keeps
   `network_next` at `window_next`). The test takes drawn tables with `network_next` below
   `window_next` through `from_table`.
5. **PROOF-597** lists versions up to 21 in its text; this oracle accepts 1 to 6 and the test refuses
   7, 19, 25 and others by name.

## For the owner

No question about money. The rules text has a value for every case I met; RULINGS-V6.md and the text
agree wherever I compared them (kind 7, codes 6 and 7, the limit before the network, stand-in and
expiry, the order of decline tests).

## Breaks

- **O-1** (examples page, S64, no seed: a worked example). The sentence after the resumption says
  request 1 "needs `standin_sum`". Request 1 is 30,001 cents, above `STANDIN_MAX_AMOUNT` 20,000, and
  is declined whatever `standin_sum` holds; with one approval of 20,000 before it no amount within
  the limit can pass the day's sum of 50,000 either. A resumption that loses `standin_sum` shows in
  the cells of the state row, not in an outcome. Smallest case that does need the sum: S41 (40,000 +
  10,001 > 50,000). The table of S64 is right; the sentence is not. The test
  `a_resumption_that_loses_the_counters_the_log_or_the_limit_ends_otherwise` takes S64 for the request
  limit (bytes 40 to 45) instead.

No break in the existing oracle and none in the rules text.

## Seen by accident

- `pgrep -af light.sh` printed other lanes' command lines: a fragment of a third-model check of
  another version, and names of paths under `src/`.
- `git show 2af7f04b` (to see how the branch names an unknown version) printed one changed line of
  `gym/card-year/src/proof/compare/payments/tests/expiry.rs`, a list of version and term pairs.
- The stat of the merge of `cc/v6` named `gym/card-year/third-model/stand-in/standin_docs.py`.

## Not verified

- The work list of `LINES-BY-LANE.md` (item 5 above).
- STANDIN-076 to 085: no test. 025: the printed bytes and CRCs are compared (`s45_known_bytes`), no
  plant. 006, 007, 086 to 091 are the manifest's and the checker's.
- `cargo test -p nc-gym-card` against this oracle: not mine to run; its `Params` literals need the
  four fields.
- The three source commits between the test corrections and the head were not built one by one.
- Small inline `python3` edits of my own files ran outside `light.sh`.
