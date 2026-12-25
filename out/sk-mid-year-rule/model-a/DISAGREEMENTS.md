# DISAGREEMENTS: model A against `mid-year-rule-examples.md`

`python3 score.py` (output in `score.log`): 40 of 40 examples equal, 163 values compared, among them the 12 distinct
table hashes. `python3 selftest.py`: 36 own cases pass, 40 random streams pass. `python3 base_examples.py`: the 62
worked examples of `rules-specs.md` that state slot fields are equal, also with `R = 4` in place of 3.

**Blindness.** `model.py` and `FORKS.md` have file times before `score.py`, the first file that uses the examples. One
change to `model.py` came after the examples were open: D4. `FORKS.md` is unchanged since. Whoever finished the
scoring did not write the draft, and read both the specs and the examples in one go; the forks are therefore the draft's.

## Entries

| # | Where | Verdict | What |
|---|---|---|---|
| D1 | W6 (repeated leg), W15 | gap in the examples | Equal egress holds only under a `sequence_id` rule that the file does not state |
| D2 | `AUTH-059` below `window_base` | hole in the examples | A model that does not count such a request passes all 40 |
| D3 | `STMT-104`, `SWITCH-010`, `SWITCH-011` | hole in the examples | Three forks have no example |
| D4 | W14, epoch 62 | my error, corrected | Refused, but for the wrong line |

**D1.** Egress carries the input's `sequence_id` (`WIRE-092`). Section 1 gives that field for CHECKPOINTs only. If data
records are numbered in stream order, one record more or less moves every later number:

- W6: leg 3 repeated at 9 Feb 09:10 stands before request 5, whose id becomes 1 higher. Egress record 4 (counted from
  0) differs from W1's; all tables are equal. "Everything is as in W1" is then false for egress.
- W15: without the `LIMIT_SET`, requests 2 to 5 have ids 1 lower. Egress records 2, 3, 4 and 5 differ.

Both hold if the other records keep their ids, as "`Y` with" and "`Y` without" can be read, and as `WIRE-150` ("differ only
in that") requires. The score uses that reading. One sentence in section 1 would close it. The table hashes do not depend on it.

**D2.** Changed on purpose so that a request below `window_base` skips the limit test, the model still scores 40 of 40.
Input that tells them apart: request 0; TICK; `LIMIT_SET` 1; leg 0 again; request 1. By `AUTH-059` and `AUTH-062` the leg
finds `limit_next = 0`, so `cycle_requests` goes to 1 and request 1 gets 5. Without the test there, request 1 gets 1.
L10 has this case only inside one window (log entry taken); in L14 `limit_next` is already past the number.
For comparison, not counting beyond the log fails L11 and L12, not counting a taken entry fails L10, and leaving
`limit_next` alone when the count is full fails 15 examples.

**D3.** Not shown by any example:

- L13: a record whose timestamp lies after the closing midnight but which stands before that TICK. Section 1 puts every
  record in timestamp order, so counting by timestamp and by position agree everywhere. Input in `FORKS.md`.
- L1: a kind 6 record that fails a host check, before `E` (`SWITCH-011`). W8's is well-formed and fails an application check.
- L3: a CHECKPOINT after END_OF_STREAM (`SWITCH-010`).

**D4.** For epoch 62 `changed_run` named `SWITCH-011`, because it met the `LIMIT_SET` before it had looked for the epoch.
No CHECKPOINT 62 exists, so `SWITCH-010` is the line that applies. The draft's scorer had hidden this by accepting any
refusal. The epoch is now looked up first, two expectations of the self-test changed with it (epoch 0, and an epoch
after END_OF_STREAM), and the scorer compares the lines. The outcome, a refusal, was right throughout.

## Not scored

- W14, "changes no file": the model has no files.
- W11 without a kill: nothing to run, it is W1.
- N1 to N5 of `SWITCH-017`: defined only in the design file, which this model may not read (`FORKS.md` L19).
- The pipeline's own output was not compared.
