# sk-mid-year-rule: second inspection folded in

Branch `claude/sk-mid-year-rule` at `5835ebf`. The first fold is `REPORT.md`; its statements about the judge (37 comparisons, -042 not implemented, no year stream) are superseded here. Logs: `fold-b/`.

## The six blocking findings

| Finding | Closed by |
|---|---|
| B2-1, no line needs the oracle | SWITCH-044 (a pass needs the comparison with the oracle); SWITCH-013 (the throughout run is one life) |
| B2-2, a kill is a label | SWITCH-045 (signal seen by the starter; phase and position the life wrote before it), -046 (failed when the word, that evidence and the next restore disagree), "cut short" in the words, -026 restated by phase |
| B2-3, the report cannot be checked | SWITCH-042 (SHA-256 of every table, output and stream, per run), -047 (the comparison starts every life itself; other runs count as not made). The sentence about the year is now -050 |
| B2-4, a program is a name | SWITCH-018 and -029 (SHA-256 of the executable file); design 7.1 and 8.5 say that the version is attested, not observed |
| B2-5, -033 against -029 | SWITCH-043: one argument switches off the refusals of -009 and -011; every life of a comparison gets it, so -029 stands without an exception. N1 needed it too, which no line said |
| B2-6, a year without history | SWITCH-048: a stream over 92 days has an open hold and a late fee of the running cycle at its E in July |

B2-7: the judge's head says what it judges; it now checks the chain of N2 and N3, arguments, and makes the report. B2-8: SWITCH-049. B2-9 left: asking for a data record would make -028 contradict -025 on a stream that begins with a CHECKPOINT.

The question the inspector left open, answered from `NCSVPT.cpy`: the savepoint header holds no version, program or argument.

## The attacks (the inspector's scripts, unchanged, against the new judge)

| Attack | Before | Now | Kind |
|---|---|---|---|
| J1, version-4-only executable of the same name (case 1a) | passed | failed, -029 | line and judge |
| Case 1b, one executable that looks where it is told to stop and records 3 | not run | **passes** (judge case "FORGED: a program that looks") | named as outside: breaks -018, no observation shows it |
| J2, both faults | failed | failed, -013 and -040 | line and judge |
| J2b, honest program, throughout run of two lives | passed | failed, -013 | line and judge; deliberate |
| J3, Z and a year without history | passed | incomplete, -048 | line and judge |
| J4, no kill, three relabelled records | passed | failed, -046 | line and judge |
| J4b, kills elsewhere than their labels | passed | failed, -046 | line and judge |
| J5, written from the oracle, no program run | passed | incomplete, -047 (61 of 61 runs not started by the comparison) | line and judge |
| J5 with evidence and journal forged as well | - | **passes** (judge case "FORGED: records") | named as forgery (design 8.5) |
| J6 (case 2a), count in memory, all runs killed at K | failed by the oracle alone | failed, -013 twice over: two lives, oracle differs | line and judge |
| J6 without the oracle | passed by the lines | with a throughout run of one life: failed, -040; without the oracle nothing passes, -044 | line and judge |

J4 is caught by -046 also when the words stood in the record from the start (judge case "lives that stopped in order are called killed").

## What was run

- `judge.py`: 52 comparisons, 52 as wanted, two of them the forgeries that pass. New positive case: a year with history beside Z passes and claims the year.
- `attack.py`, `attack_year.py`, `attack_memory.py`: verdicts above.
- `compare.py check vectors.json`: 240 vectors, 0 wrong. The models were not edited.

## Decisions for Julian

- Design 11, question 9: a long stream without history blocks the pass, not only the sentence about the year.
- Design 11, question 10: the refusals are off in every run of a comparison, so the changed runs are not made quite as a user makes them. W14 tests the refusals apart.
- A throughout run that was restarted fails the comparison even when the program is correct.

## Not verified

- Nothing ran on nanocrick. The judge's kills, savepoints and executables are Python stand-ins.
- The new lines and the judge have one author again; no zero-context reader has seen them.
- That a report can be repeated by a second party was not tried; the judge makes the report and has no program that repeats one.
- Question 10's argument is not in the models: they apply a plan without any refusal; `offer()` in model A holds the refusals and does not know the argument.

## For whoever builds the pipeline

- The proof leaf's probe already writes phase, epoch and position before the signal (`life-<j>.tsv`) and the resume point (`epochs.tsv`). Missing: the executable's hash, the version applied and the arguments of each life, and the hash of the table it began with.
- A seeded kill run draws topology and batch size for each life. SWITCH-029 allows no such difference, so the comparison needs planned kills with fixed arguments.
- A kill in a commit after the installing call leaves E on disk. It fits -046 but does not count for -026.
- The tails a kill run appends to the outputs mean that bytes cut back prove no kill; the position does.

## Breaks

None in the engine.
