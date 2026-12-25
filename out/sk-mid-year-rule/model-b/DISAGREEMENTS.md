# Model B against `mid-year-rule-examples.md`

## Score

`python3 examples.py` gives 270 equal, 0 not equal: every value stated for L1 to L25 and W1 to W15, all table
SHA-256 values included. `python3 examples_extra.py` adds 11 checks of statements the first script does not
assert, all equal, with V26 to V30 holding at every barrier of the streams Y, Y with the extra CHECKPOINT, W7 and W8.
No mismatch is a misreading of mine, a fork in the text or a wrong value. What follows is what the scoring
did find, in order of weight.

## 1. No example notices AUTH-059 for a request below `window_base` (gap in the examples)

A model that makes the limit test only for `n >= window_base` passes all 270 checks. AUTH-059 names that case.
L14 repeats leg 0 in later windows, but `n < limit_next` there, so both models write nothing.

Input that separates them (`python3 gap_below_window.py`): request 0; TICK; `LIMIT_SET` 1; leg 0 again;
request 1.

| Model | Claimed | Request 1 | Egress records |
|---|---|---|---|
| text (AUTH-059, -062) | 1, 1, 2 | 5 | 1 |
| below-window request not tested | 1, 1, 2 | 1 | 2 |

The claimed bytes agree, so a check of those bytes alone would miss it: after the leg the text has 1, 1, 1 and
the other model 1, 0, 0, and request 1 brings both to 1, 1, 2. A worked example for it: L10 with the TICK moved
between request 0 and the repeated leg.

## 2. W7, last sentence (error in the example's prose)

"A program that refuses everything after a restart fails here and passes W6." It does not pass W6. W6 is Y
resumed after epoch 40, and Y's request 5 (12 Feb, after the close of 11 Feb) is approved in W1.
`python3 w7_claim.py`: W1 emits requests 0, 1, 2, 3, 5; the refusing program emits 0, 1, 2, 3 and gives
request 5 code 5. The sentence is true of a program that refuses until the cycle closes, or of W6 judged on
request 4 alone. No value in the file is affected.

## 3. SWITCH-006 against W10 (fork in the specs text; W10 decides it)

FORKS K2. If "the first accepted `LIMIT_SET`" meant accepted in that run, W10 (version 3 up to epoch 39, the
`LIMIT_SET` applied under it) would fall under SWITCH-006, which would then promise the tables of W1. W10 says
they differ, as the model finds. Wording that closes it: "the first `LIMIT_SET` record that is accepted with
`R = 4`".

## Forks the examples leave open

K1 (INV-043 on a table from a late change), K3 (SWITCH-011 and a `LIMIT_SET` that fails a host check; W8 uses
one that passes them), K4, K5 (crafted tables only) and K6 (SWITCH-016, one account or two; every Y example has
one account).

## Mutants

`python3 mutants.py` changes the model one way at a time and lists the examples that then differ
(`mutants.log`, `mutants-rerun.log`). Not noticed:

| Mutant | Why |
|---|---|
| below-window request not tested | entry 1 above |
| reset only with a limit | no difference on any stream: without a limit the count is never raised |
| close reset also when all `C` statements are written | no difference on any stream: `C` months hold at most `C` cycle days (FORKS K4) |

Only one example notices each of: a request with a taken log entry not tested (L10), a later `LIMIT_SET`
replacing the value (L15).
