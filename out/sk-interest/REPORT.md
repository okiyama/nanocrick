# sk-interest: findings folded into the rules text

Branch `claude/sk-interest`, head `2893348` (text `d916952`, models `2893348`), on `c81e1c9`. Not pushed. No engine file, no Rust and no `BREAKS.md` changed; no cargo command was run.

## Blocking findings

| Finding | Closed by |
|---|---|
| B1, V30 | `INV-048` defines the day of receipt (a payment stamped 23:30 counts for that day) and of posting, and takes the day count of `SETTLE-098`. `INV-052` names three inputs (table with run parameters, accepted `PAYMENT` records, statement that the stream is well formed) and makes a checker evaluate V30 when it has them. `INV-051`: otherwise it is named as skipped. Examples E48, E52 |
| B2, `STMT-121` and E47 | The date is shown only with `NO_GRACE` 0, a balance above 0 and a rate above 0. `STMT-122`: with `NO_GRACE` the text says that paying by the due day does not avoid interest. `STMT-123`: with nothing owed or a rate of 0, neither. E47 corrected, E51 added. 1026.7(b)(8) is cited for `STMT-121` only |
| B3, `WIRE-083` | In the table of lines that give way, read with `rate <= 10,000`. E40 has the refused opening of an open slot |

**1026.53.** Design §1, §5 and §12 now say that it is *not exercised*: there is one rate, so no run can show the rule kept or broken.

**Wrong source claim (rules-cite-fixes).** The decision draft said a statement that loses grace after a part payment "would owe a sentence of explanation". Corrected in `decisions/interest.md` from 1026.60(g). Found besides: 1026.7(b)(5) asks for an explanation of the balance, or the method's name with a telephone number, and version 4 shows neither. Design §1 and §12 say so.

## Other findings and forks

| Finding | Closed by |
|---|---|
| N1 `confirmed_holds` | bound restored in `WIRE-162` |
| N2, N3 | `STMT-102` "before this close"; `STMT-111` zeroes after both reads, in a free cycle too |
| N4, F3, F8, K4 | `u` sums what this step posted; `SETTLE-107` to `109` (value of `grace`, days after a close, payments). E50, E28 |
| F7 | `SETTLE-110`, E49 |
| N5, F6, K1 to K3 | with V30; "well formed" states the midnight TICK |
| N6, N7 | terms defined in "Words"; clause restored in `SETTLE-105` |
| N8 | `STMT-118` label, `STMT-124` whole cents, cent-days, year-month-day |
| N9 | design §8 rows 4, 7, 8 |
| N10 | the 64-bit form is in design §3 |
| N11 | V31 added (`INV-054` to `056`), E53: without it no invariant sees bit 1 of `grace` cleared by a late payment. `INV-045` was **not** split; it has the form of `INV-031` |
| slot of a violation | `INV-053` |

## The two models

- Examples: 53 of 53 in both (`score_a.py`, `score_b.py`; `evidence/score-53.log`).
- `python3 -B compare.py 1000 3000`: 3,000 streams, 1,153,655 records, 24,690 statements, 4,852 with interest above 0; **0 differences**. Tables byte for byte at every midnight, dead letters, emitted records, statement text, and both checkers (V30 on the 1,526 well-formed streams). Of these, 2,802 streams run at `R = 4`.
- One difference arose on the way, V30 on 2 of the first 60 streams: a bug of the generator, which put clearings behind their TICK in streams it called well formed. No fork and no model bug was found by the random streams. The models were changed only for the new lines.
- `WIRE-151` (version 3 against 4 at a rate of 0): 374 streams, 0 differences.
- Misreadings: 29 planted in model A. 27 exposed on 149 streams (`misreadings.py 5000 160`). The other two (`SETTLE-110`, `STMT-120`) are rare there; streams 1365 and 1031 of the comparison range expose them, and E49 also exposes the first. No example exposes the second.

**Limit of this evidence.** I edited both models after reading both, so they are no longer independent on the lines added here. The agreement on the lines of `c81e1c9` still rests on two separate authors.

## Provisional answers

Design §8. Rows 1 to 6 answer the draft's questions; row 4 now says that interest in the minimum also raises the late-fee cap (3,784 against 2,834 in E25). New rows:
- 7: a purchase posted by a step after midnight is owed on none of the days it closes. This departs from the draft.
- 8: unpaid interest and late fees bear interest.
- 9: a statement without grace says that there is no date.

## For the builder of the pipeline

- `gym/card-year/third-model/interest/`: `model_a.py`, `model_b.py`, `inv_b.py`, `streams.py`, `compare.py`, `misreadings.py`, `vectors.py`, `score_*.py`, and `vectors.json` with 240 streams at `R = 4`. Each has its ingress hash, every non-zero slot in hex, the table hash and the positions dead-lettered and emitted. `vectors.py check vectors.json`: 0 wrong.
- The vectors have 66 statements with interest above 0 and only 3 that regain grace. For more, use `streams.make(seed)`.
- V30 judges cut statements only. The LEDGER sum after an account's last close is seen by a replay only.
- `card-year report` prints payments and minimum at version 2 only; the statement text lines need new code.

## Not verified

- The corrected text has had no zero-context inspection.
- Host checks (CRC, layout, status flags) are in model A only.
- Ids and bits still collide with sibling areas: `INV-052` up and V31 are new here.

## Breaks

None in existing code; none was run.
