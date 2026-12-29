MERGE

Inspection of the Rust reference model at rules version 4: branch `cc/v4-oracle`, `68d47639`, base `21849968`. Nothing blocks. Everything below marked "ran" I ran in clones of my own; I changed nothing in the worktree.

## 1. Differential run

Ran: the same records to the oracle through `Model::new`, `push`, `slots` and `last_statement`, and to my Python model, compared after **every record**: outcome (egress, dead letter with reason and operator, checkpoint), record CRC, every byte of every slot, `last_statement` of every account.

**7,502 streams, 1,833,937 records, 0 differences.**

| Group | R = 4 | R = 1, 2, 3 |
|---|---|---|
| 33 examples L1 to L32 and X1 (at their own R and at all others); X2 and other parameters, accepted and refused | 71 | 41 each |
| the 240 vectors | 197 | 43 (all R = 3) |
| fixed streams of version 3 (payments, fees, rejected records), run at version 4 | 892 | |
| edges by hand: 1 ns and 1 s around the end of a term, steps at noon, steps that close 2 to 29 days, terms 1 and 3,660 over 3,660 days, year's end, N = 65,535 | 81 | |
| streams that separate the 34 misreadings planted in my model | 271 | |
| random | 4,000 | 600 each, any `HOLD_DAYS` |

24 further rows give R = 0, 5 and 6; both sides refuse them.

What the version 4 streams met: 8,404 expiries, 4,117 of them at the exact second; 1,192 by a step that stands after midnight; 1,359 in a step that closes several days; 648 times several of one account in one step; 428 together with a cycle close; 15 together with a late fee; 55 in the step that closes a year. 4,942 clearings in time in the step that would have ended the hold. 3,455 late clearings, 1,506 of them above the approval. 13,177 times a term was over and the step closed no day.

The comparison can fail: of 27 wrong oracles (section 3) these streams tell 24 from the right one. The other three differ only on tables that no stream makes.

## 2. Tests

- Ran: 295 passed, 0 failed.
- Ran the two red commits: `eff2071e` 87 failed, `9e7b1e9f` 36 failed, the same test names as in the author's logs. At `9e7b1e9f` they fail on the values asserted, not on a refusal.
- Compared by script: all 102 table rows (1,326 values) and, by reading the pairs, all records of L1 to L32 and X1 in `tests/approval_life.rs` equal the text. The typed statements (L16, L17, L28), TICK patterns and parameters are right too.
- The stream test does not take its expectation from the oracle: it derives each approval from its history. Its checker is itself shown to fail on damaged tables.

## 3. Wrong oracles

Ran 27 plus an unchanged control (green). 26 turn a test red.

- **Eight of the author's** (02, 08, 11, 14, 16, 22, 31, 32): all red, with his counts for 14, 31 and 32 (1, 2, 2).
- **Nine misreadings of my model that are not on his list** (a day early, a day late, day numbers, seven always, becomes DECLINED, released twice, one per step in the whole table, late clearing not posted, never): all red, by 5 to 35 tests. Most of my others are on his list; I did not rerun those beyond the eight. "Real nanoseconds" and "renew once" need state that the oracle does not keep, so I did not build them.
- **Ten of my own**: nine red. One green, below.
- A difference that stops at 0 instead of going negative stays green, rightly: it is the same rule.

**Plant 14: one test is enough.** The negative age is reached by no stream (0 of 7,502 differ). The one test sets the state by hand with three values of `settled_s` (one second, one week, the largest `u32`) and asserts the whole table. It also caught a second form of the fault, the difference without its sign.

**The green one:** the release subtracts `request_amount` where LIFE-012 says `hold`. The helper of the hand-built tables always makes the two equal. Not blocking: V8 makes them equal at every barrier for an open approval, and no stream here told the two apart. One hand-built table with `hold` unlike `request_amount` would hold LIFE-010 and LIFE-012 to the letter.

**Two thin places, neither blocking:**
- The stream test cites LIFE-028 but checks only its half about states. The half about cut statements is held elsewhere: a late clearing or an expiry that changes a cut statement turns L28 and one hand-built table red.
- `invariants.rs` "at version 4" sends no request, so no hold ends there. It holds the payment invariants, not their meeting with an expiry; L28, one hand-built table and the streams above do that.

## 4. Versions 1 to 3

Unchanged. Ran the oracle of `21849968` and the new one on 1,966 streams (519,909 records) at versions 1 to 3 with arbitrary `HOLD_DAYS`: the full output is equal byte for byte. Read the diff with the same question: the post rule is rewritten as a `match`, with the same result for states 0 to 3; the expiry is behind `rules_version >= 4`.

## 5. The two readings on refusals

They are not silences but **lines that overlap**. No table depends on them, and X2 has no such row.

1. `R = 4`, `late_fee_first = 65,536`, `hold_days = 0`: PROOF-1065 wants `LATE_FEE_FIRST` named and PROOF-1205 wants `HOLD_DAYS` named, each without condition. The oracle names the first.
2. `R = 5`, `hold_days = 0`: PROOF-597 wants `rules_version`, PROOF-1205 ("4 or higher") `HOLD_DAYS`. The oracle names `rules_version`. PROOF-1065 has had the same overlap since version 3.

To the letter the oracle misses PROOF-1205 in both. Two ways out: name every bad parameter, or let the text say that the first in the order of `rules-design.md` §2.1 is named, `rules_version` before all. I recommend the second, one sentence in the proof leaf. The author's reading is also the cheaper one to reverse: only the words of a message change. It need not hold up this merge.

## 6. What this oracle cannot judge

LIFE-003, 004 and 034 to 036, as *Who is bound* in `approval-life-specs.md` says. The author's list is right. It follows that comparing with the oracle never shows:

- a manifest made without `HOLD_DAYS` that does not state 7, or one without the line that is accepted (003, 004): the oracle is always handed a number;
- a checker that leaves out V26 to V28, names them at version 3, or reports V29 or V30 without an earlier table (034 to 036).

Those need tests of the pipeline and of the checker.

## 7. Not verified

- The pipeline (`gym/card-year/src`), and that `nc-gym-card` compiles with the new field. The author says it does not on this branch; whoever merges must add `hold_days` there first or in the same step.
- 26 of the author's 34 plants, his 20,000 streams and his 68,604 accepted parameter sets: read, not rerun.
- That my model is right where the text is wrong: both were written from the same text.
- I ran the stream feeder (not the tests) without the machine lock, so timings of other lanes at that time may be off by it.

`HANDOFF.md` says that a late clearing keeps `settled_s`. The text says that it takes the second of its step (SETTLE-047, L5: 781,200). The oracle follows the text.

Harness: `/home/julian/Projects/nanocrick-notes/out/v4/text-inspect/model/differential/` (`README`, `gen_v4.py`, `compare.py`, `plants_v4.py`; results in `compare_68d47639.log` and `plants_v4.log`).
