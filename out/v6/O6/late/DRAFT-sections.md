Superseded by `../FOR-INSPECTOR.md`, which has these sections with their numbers. Kept as the draft it was.

## Unclear lines, each with both readings

### U-1. The order in which the four stand-in parameters are refused

- **Text.** `proof-design.md` §9.1: "The model judges the rules version first, then the others in the order of the
  table there, and the number of slots last", the table being that of `rules-design.md` §2.1. The four parameters
  of version 6 are not rows of that table. §2.1 names them in a sentence below it ("Version 6 has four, the timer
  and the three limits of the network (`stand-in-design.md` §2); they reach a run as `HOLD_DAYS` does"), and their
  table is `stand-in-design.md` §2. `NC-GYM-CARD-PROOF-1354` asks only that the error names the parameter.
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
- **Not settled in code beyond A**; no marker depends on it.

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
  `PROOF-1381` are not written**; the block stays free. The test
  `a_model_is_not_made_from_a_table_of_another_size_or_with_parameters_that_are_refused` holds A without a `@spec`.
- **Proposed text**, if the owner of the proof leaf takes A. In §9.1, after the sentence on `from_table`: "It
  refuses parameters that `new` refuses, with the same message, and a table whose length is not `slot_count × 64`
  bytes; it does not judge `epoch`." Lines: "**PROOF-1380** — If `Model::from_table` of `nc-gym-card-oracle` is
  given parameters that `Model::new` refuses, then it shall return the error that `Model::new` returns for them."
  "**PROOF-1381** — If `Model::from_table` of `nc-gym-card-oracle` is given accepted parameters and a table whose
  length is not `slot_count × 64` bytes, then it shall return an error and no model."
- **Cheaper to reverse.** Leaving the question open: the code and its test stand either way, and writing the two
  lines later is one commit in the proof leaf.

## Break O-1, as an entry of `gym/card-year/BREAKS.md` (proof-design §12.1)

Not entered in `BREAKS.md`: the number is the joining lane's to give, and the fix is in the rules leaf, which is
not this lane's to edit.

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

## Three lines of the work list that ask nothing at version 6

`RULES-SETTLE-009` ("Where `R` is 3 or lower"), `RULES-SETTLE-057` ("4 or lower") and `RULES-SETTLE-058` ("3 or
lower") stand in `LINES-BY-LANE.md` §4 and in `T6/reopened.txt` as open-ended from 6 ("no end"). Their words end
below 6. Each has an inner clause "where `R` is 2 or higher" or "3 or higher", which is probably what the
classifier read. At `R` = 6 their forms are `RULES-LIFE-009` (the order of a step, "4 to 6"),
`RULES-STANDIN-072` (the bytes a step may change, "6 to 11", which cites `SETTLE-057` for `R = 4`) and
`RULES-LIFE-026` (a LEDGER that a step leaves as it is, "4 to 6"). The oracle owes nothing for the three at 6;
its tests of them at versions 1 to 3 (4) are unchanged and pass. They are open in the specs file, so whoever
holds the marker (J6a) closes them on the evidence of version 3 (4), or the classification is corrected.

## The work list: how a line of versions 1 to 5 is held at version 6

**The device.** Every old test of the oracle that cites a line of the list was written at the version that
brought its rule. `at_version_6(test)` (`oracle/src/at_six.rs` for the unit tests, `oracle/tests/at_six/mod.rs`
for the others) runs such a test once more on its own thread with every `Params` of versions 1 to 5 read as
version 6: the same stream, the same assertions, the fees 0 where the test is of version 1 or 2, `HOLD_DAYS`
3,660 where it is below 4, the four stand-in parameters at their defaults. No record of an old test has an
answer time, so the network never answers. The old tests make their models through `new_model` (unit tests
also `at_6` for a step and a plan), which is `Model::new` outside `at_version_6`: their names and their
results at versions 1 to 5 are what they were. Each run at 6 is a test of its own in a module `version_6` at
the end of the file of its original, with the `@spec` of the original.

**That the twins are at 6 throughout.** Plants `canary-plan` and `canary-settle` make a plan and a step panic
for versions 1 to 5. Under each, every twin has the result it has without the plant
(`logs/late/plants/canary-*.log`): no twin makes a model below 6.

**Twins left out.** CANDIDATES twins were generated (`late/candidates.tsv`: every old test that cites a line
of the list or a held line). EXCLUDED of them fail at 6 and are not in the code; `late/exclude.tsv` has each
with its reason, by the first assertion that fails (`logs/late/wave1/baseline.log`). The reasons are six:
G1 (9) the test pins the table of version 1, or the difference between versions 1 and 2; G2 (3) it pins the
list of bytes a step changes at version 1, 2 or 3, and a step of version 6 also resets AUTH bytes 32 to 35
and 38; G3 (11) it pins a whole AUTH slot or a digest of the table, and a request of version 6 sets
`network_next`; G4 (11) it pins the payments of version 2, where version 3 keeps owed numbers; G5 (2) its
half of version 4 has no count of requests; G6 (1) it takes code 6 for a decline. I classified them by
their first failing assertion and did not follow each to its last byte.

**Three places where an old test knows that it runs at 6** (`runs_at_6()`; nothing changes below 6):
`mark_reserved` of `src/settle/tests/approval_life.rs` leaves AUTH bytes 32 to 38 unmarked, because they are
fields at 6; the loop of `the_minimum_payment_adds_the_fee_to_the_one_percent_and_to_nothing_else` skips its
half of version 2; `may_change` of `tests/request_limit_streams.rs` lets a request change bytes 36 and 37.
With them three more twins pass: the version-4 test of the bytes a step writes (LIFE-026), the table of
minimum payments (STMT-060) and the drawn streams of the request limit (VL1 to VL5, LIMIT-043 to 047).

**One plant per line.** `late/plants-late.sh`: PLANTS plants, each a one-place defect in `oracle/src`, built
apart and run against the twins that cite the line (`target/plants2`, logs `logs/late/plants/`). A row of
`MARKS.txt` counts a red test only if it cites the line of the row.
