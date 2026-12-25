# sk-mid-year-rule: findings folded into the text

Branch `claude/sk-mid-year-rule`, worktree `/home/claude/nc/wt/sk-mid-year-rule`. The report of the first text is `REPORT-STOP-A.md`. Logs: `fold/`.
Models and tools: `gym/card-year/third-model/mid-year-rule/` on the branch.

## Blocking findings of INSPECT-A

| Finding | Closed by |
|---|---|
| B1, X4 and HR-44 against SWITCH-011 | New word "offered barrier" (no record of kind 6 before it, by its raw bytes). The rules hold at every early barrier; a program offers the change only at offered ones. X4, HR-44, §8.3, SWITCH-011 and W8 use it |
| B2, version 3 need not have run | SWITCH-018 (a record per life, version read from the rules applied), -028 and -041 (what counts as a changed run, each life begins with the last table committed), -029 (N4's first part must dead-letter the first accepted LIMIT_SET, and all lives are of the same program and arguments). R4 now says that the manifest names version 4 |
| B3, N1 to N5 only in the design, vacuous pass | SWITCH-030 to -034 define them, -017 requires all five over every stream, -035 says where each must differ: in a decision, not in a dead letter alone |
| B4, floors without a line | One line for each of the nine: SWITCH-014, -015, -016, -019 to -024. Which E: -025. Kills: -026, with -014 and -021. Back and forth: -027. Results passed, failed, incomplete: -036. When "a year" may be claimed: -042 |
| B5, prose on repeated legs | §4.4 and the Decisions row corrected; AUTH-074 and example L27 added. The rule itself is unchanged |

## Not blocking

Closed: 1 (SWITCH-013), 2, 3, 4 (words, -036), 5 (WIRE-013 row, -039), 6 (INV-046), 7 (INV-043 ties the value), 8, 9, 10 (setup sentence), 11 (§5.3 of the examples), 12, 13, 14 (AUTH-070 split into -070 to -073), 15 (-006), 16 in part (-037, -038, tables outside the rules), 17, 18 (§8.4, stream Z), 19 (STMT-104), 20, 21 (INV-044, INV-047), 22 (§9).
Left: from 16, how a refusal shows (exit code, message) and an encoder given a bad LIMIT_SET; from 14, WIRE-152 has no test of its own and SWITCH-005 restates -003 and -004; 23, line ids may collide with other `sk` branches.

## Forks of the readers and models

Every fork that INSPECT-A does not list as well: model A L1, model B K3 (raw bytes; W14), L3 (CHECKPOINT after END_OF_STREAM; -010, W14), L4 (-037), L13 (position, not timestamp; L28), L14 and K5 (outside the rules), K1 (INV-043), K2 (-006), K6 (-016 and -019 are separate cases, any account), W7's last sentence corrected.
K4 and L15 to L17 have no visible effect on any stream and got no line.
New examples: L26 (the limit test below `window_base`), L27, L28, L29, L30, more of W14, W16 (stream Z, which has every case) and W17 (comparisons that must not pass).

## What was run

All commands from the third-model folder, with `python3 -B`.

| Command | Result |
|---|---|
| `score_a.py`, `score_b.py` | 40 of 40 examples (163 values), 270 of 270 checks |
| `new_examples.py` | L26 to L30, W14, Z: equal on both models and as in the text |
| `compare.py run 0 2500` | 2,500 random streams, 0 with a difference; 9,042 changed runs equal their throughout run in both models, 289 of them at a barrier inside a window; 1,221 responses of code 5 |
| `compare.py misread 400` | 20 misreadings planted in model B, 20 exposed. Fewest streams: 2 of 400 (a request beyond the log, or one with a taken entry, not tested) |
| `compare.py vectors 240 vectors.json` | 240 vectors, checked on both models |
| `judge.py` | 37 comparisons, all as wanted: the complete one passes, 36 others do not |

`judge.py` is the comparison written from the SWITCH lines, with model A as the pipeline and model B as the oracle. It passes the complete comparison over Z and passes none of the others: version 3 replaced by 4 (admitted or hidden), second part from record 0, a missing N run, kill, E or case, state lost at the change, the count kept in memory, limits used up after a restart, no reset, history counted, the limit on all accounts.
Two errors of the harness were found and corrected on the way: the case "the last barrier is not tried" passed, because the runs with kills change there too (it now leaves out epoch 20); and the planted losses of state showed in the hash of the life records, so they failed without a comparison of bytes. The faults now act after the record is made, and SWITCH-040 finds each.

No model disagreed with the other, and no example value of the first text was wrong. Model changes: V30 ties the limit's value, the refusals of -037 and -038.

## Not verified

- Nothing ran on nanocrick, and no cargo command was run. R4 is not shown for the pipeline.
- The judge, the lines it implements and the stream Z have one author. Its passing is no independent reading of the new SWITCH lines: they need a zero-context inspection.
- Both models take versions 1 to 3 from the same base text; the streams compare them there, but the base is not re-examined.
- The judge does not implement -042 (what a report says) and knows program arguments only as a name.
- No year-long stream was made, so -025 for more than 92 days has run on nothing.

## Provisional answers added (design §11)

6. A leg from before the limit, repeated after it, uses up the limit. 7. A program refuses a change after any record of kind 6, also a harmless one. 8. "Passed" needs every floor, every kill and all five N runs over each stream.

## For whoever builds the pipeline

- Record the version of a life where the operators are built, from what was built, not from the option.
- Z needs a barrier inside a window, so it is a stream made by hand; the year's generator cannot supply it.
- For the claim about a year, limits must be set after some barrier in July; a year then takes at least T0, three changed runs and N1 to N5.
- The kill that finds most is the one at a barrier where the count is above 0 and below the limit (Z, epoch 54).
- `vectors.json` leaves out zeros at the end of each record's hex. A stream there may have R of 1 to 3.
- Response code 5 is also claimed by the stand-in draft, version 4 by interest.

## Breaks

None.
