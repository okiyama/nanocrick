# sk-mid-year-rule, second inspection (B): can a comparison pass without showing the claim?

Inspected: branch `claude/sk-mid-year-rule` at `fb7cc94`, 25 December 2026, 13:07 to 13:25 UTC. Read: `mid-year-rule-specs.md` (all), `mid-year-rule-design.md` §7 and §8, `judge.py` (all), `stream_z.py`. Sections 1 to 6 below were written before `INSPECT-A.md`, the fold report and the lane's `REPORT.md` were opened. The worktree was not edited.

## Answer

Yes. For four of the five attempts (1, 3, 4 and 5) a comparison can be built that meets every requirement line and does not show the claim, and `judge.py` reports each of the four as `passed`. Attempt 2 is rejected as stated; a neighbouring fault passes the lines and is stopped only by the judge's comparison with the oracle, which no line requires for a pass.

| # | Attempt | The lines | `judge.py` |
|---|---|---|---|
| 1 | Never ran version 3 | reject the plain form; **admit** two disguised forms | **passed** (J1) |
| 2 | Refuses everything after a restart | reject (`SWITCH-021`); a neighbouring fault, the count kept in memory, is **admitted** | failed (J2); for the neighbouring fault failed by the oracle alone (J6) |
| 3 | Changes only where 3 and 4 cannot differ | reject for a short stream; **admit** it for the year | **passed** (J3) |
| 4 | Skips a kill | **admit**: a kill is one word in a record | **passed** (J4, J4b) |
| 5 | Report true, runs not made | **admit**: nothing in a report can be checked against bytes | **passed** (J5) |

One fact stands above the table. No Rust file on the branch knows version 4 (`grep -rl "request_limit\|LIMIT_SET\|DECLINED_LIMIT" --include=*.rs .` finds nothing). `judge.py` builds every run itself from the Python model A: its savepoint is a copied `bytearray`, its kill is a loop that stops early. A `passed` from it says that the lines tell some faulty Python models from a correct one. It says nothing yet about a nanocrick savepoint, a process that was killed, or a commit that was interrupted. The claim of the area is not shown for the engine by anything on this branch.

## 1. A program that never ran version 3

**Plain form, rejected.** A program with no version 3 writes "3" in its life records. `SWITCH-029` asks that the first part of N4 dead-letter the first `LIMIT_SET`; this program accepts it. If N4 is left out, `SWITCH-017` is not met. The judge rejects both (its own cases "the first part applies version 4 and records 3" and "N4 is not made").

**Case 1a, admitted by the lines and by the judge.** Two builds carry the same program name. The honest one makes T0 and N1 to N5. The other has no version 3 and writes the version it was asked for; it makes every changed run and the run of `SWITCH-027`. `SWITCH-018` asks that a record "names the program"; `SWITCH-029` compares that name. A name is not a binary. Judge: `J1 ... passed` (the judge's own case uses the name `q` for the sham and is caught by the name alone).

**Case 1b, admitted by the lines.** One program applies version 3 only when the barrier it is asked to stop at is not offered, and version 4 otherwise. `SWITCH-029` allows lives to differ in "the epochs at which it resumes and stops", so the witness (N4, which stops at a barrier that is not offered) and the changed runs (which stop at offered ones) are the same program with the allowed difference in arguments. The program must already know whether a barrier is offered, to make the refusal of `SWITCH-011`. In the judge this is the same objects as J1.

**Why this cannot be closed by a comparison of table bytes, and what could close it.** Design §7.1 says it: before an offered barrier the two versions are the same function. What can differ is how the savepoint at `E` was written. The lines compare "every byte of the table" (`SWITCH-012`) and nothing of the savepoint file around it. If the engine's savepoint header records the pipeline or the bytes it claims, that header at `E` is the one byte-level witness of which version committed it, and no line asks for it. I did not check what the header holds.

**A contradiction beside it.** `SWITCH-033` says N4 "is made without the refusal of `SWITCH-011`". `SWITCH-029` fails the comparison when any life "has other arguments but for the version, the epochs ... and the kill". Either the refusal is switched off by an argument (then N4's first part, the witness, has an argument no changed run has, and the comparison fails by `SWITCH-029`), or by another entry point (then it "is of another program"). Read strictly, no comparison that makes N4 can pass. The judge does not look at arguments at all, so it does not notice.

## 2. A program that refuses everything after a restart

**As stated, rejected.** After any resumption with version 4 the program refuses every request of a limited account until the cycle closes. `SWITCH-021` asks for a response code 1 in the life after the kill, and the changed runs differ from T0 (`SWITCH-040`). Judge's own case "every limit is used up after a restart": not passed. With T0 killed as well: `J2 ... failed 013 the oracle differs; 040 ...`.

**Case 2a, the neighbouring fault, admitted by the lines.** The program keeps `cycle_requests` in memory and loses it at every resumption (falsifier X6 of design §7.3). Build the comparison so that every run, **the throughout run included**, is killed just after the same barrier K, where the count is 2 of 3:

- `SWITCH-013` lets the throughout run have several lives: it fails only for "a life with a version other than 4" or one that "does not begin at position 0".
- All 56 changed runs and the run back and forth equal that throughout run byte for byte (run: `attack_memory.py`).
- `SWITCH-014` and `SWITCH-021` are met by the program's own wrong behaviour: the life after the kill resumes from a table with count 2, approves requests 5, 6 and 7 (the last "brought `cycle_requests` to `request_limit`" in its memory) and refuses 8. A correct program refuses 6.
- N2 differs when it is killed at another barrier than K (argued from the text, not run).
- What rejects it is the oracle (`SWITCH-013`). But `SWITCH-013` is a "failed" line. No line that begins "When the result of a comparison is reported as passed" asks that the comparison with the oracle was made, and `SWITCH-036` counts a run that was not made only against those lines. A comparison without an oracle run is therefore `passed` by the lines.

Judge: `failed 013 the oracle differs`, and nothing else. The judge is stricter than the lines here, because it always holds oracle facts and reads the floors off them. That one check is all that stands between this program and `passed`.

## 3. A change only where versions 3 and 4 cannot differ

Every admissible `E` is such a point by construction (`SWITCH-001`), and the design says so. What the lines add is that state at `E` must matter afterwards (`SWITCH-015`, `-016`, `-019`, `-020`) and that each stream must refuse a request at the limit (`SWITCH-035`). For one short stream this holds: every offered barrier must be tried, and the floors force history before one of them. A stream without `LIMIT_SET`, or with all of them dead-lettered, fails at N1.

**Case 3a, admitted by the lines and by the judge: the year.** The floors "may stand in any stream of the comparison". Take the stream Z (91 days, all floors) and a second stream Y of 365 days with two open accounts and no request, payment or clearing before 2 July; then one `LIMIT_SET` and five requests. Y's table at its July `E` has 0 non-zero bytes in APPROVAL slots, and its LEDGER slots differ from those at the first barrier in 2 bytes: with no request before it there is no balance, hold or fee that a change could lose. Y has an offered barrier in July, its first and last offered barriers are tried, and N1 to N5 differ in a decision. By `SWITCH-042` the report then says the claim "is shown for a year". Judge: `Y alone incomplete` (015, 016, 019, 020, 022, 023, 024 missing), `Z and Y passed`. `judge.py` has no code for `SWITCH-042`; it would hand "passed" to whoever writes that sentence.

**Also unsaid.** A reader of "passed, shown for a year" learns nowhere in the report that the change was only tried before the first record of kind 6, and that a change after a limit exists is required to give a different result (N4, N5). `SWITCH-042` does not ask the report to state it.

## 4. A comparison that skips a kill

**Admitted by the lines.** `SWITCH-018` records "whether it stopped at a barrier, was killed or read the stream to its end". Nothing ties the word to an event: no exit status, no count of records applied beyond the last commit, no length of egress before the resumption cut it back. For two of the three places of `SWITCH-026` the record has no field at all: "after it read the CHECKPOINT `E` and before the commit of that table was complete" and "after it had begun to read the table committed at `E`" cannot be told from the fields of `SWITCH-018`. A life that was never started, written down as "version 4, resumed from `E`, 0 records, killed", meets the third.

**Judge: `passed`, twice.**

- J4: no life is killed. One changed run has five lives that all stop in order, four at a barrier and the last at the end of the stream; afterwards three of its records are relabelled `("kill", "before")`, `("kill", "commit")`, `("kill", "restore")`. All of `026`, `014` and `021` count as met. Control without that run: incomplete, those five missing.
- J4b: real kills at other places than their labels, one run. Passed.

The judge takes the place of a kill from `stop[1]`, a string the caller chose. Its own passing baseline has no life that died inside a commit: the plan called "commit" stops before the CHECKPOINT `E` is read (`f.pos[last]`), which is the case "before" under another name. For "restore" it tests `j >= k`, any version 4 life, not the first one with no record applied. The model has no commit that takes time, so it cannot hold this case.

## 5. A report that is true while the runs were not made

**Admitted by the lines.** `SWITCH-042` asks the report to name streams, each `E` and the life records. No hash of a table, of egress or of the dead letters of any run goes into it, and no line says who computes equality from which files. A second party cannot recompute one comparison from the report. "A run that was not made" (`SWITCH-036`) is known only to the one who reports.

**Judge: `passed` (J5).** No program is run. T0, one changed run for each of the 53 offered barriers, a run with three lives marked as killed and the run back and forth are objects whose bytes are copies of the oracle's and whose life records are written by hand to chain. N1 to N5 are the oracle's last table with one response byte changed, and N4's dead letters are the oracle's with one record appended. The judge's input is a description of runs, and it cannot tell one from a run.

## 6. Findings on version 2

BLOCKING means: a comparison can be reported as passed and not show the claim.

| Id | Where | Finding | Smallest fix |
|---|---|---|---|
| B2-1 BLOCKING | `SWITCH-013`, `-036` | No "passed" line requires the comparison with the oracle to have been made. With case 2a a program that keeps the count in memory passes | A line "When ... passed, the throughout run of every stream shall have been compared with the oracle"; say in `SWITCH-013` that the throughout run is one life from position 0 to the end |
| B2-2 BLOCKING | `SWITCH-018`, `-026`, `-014`, `-021` | A kill is asserted, never evidenced; two places of `SWITCH-026` are in no field of the record | Record for a killed life the signal or injected fault and its place, and what the next life found: bytes of egress and dead letters cut back, the epoch restored. Fail when "killed" has nothing cut back and the kill was not at a named fault point |
| B2-3 BLOCKING | `SWITCH-042`, `-036` | A report cannot be checked: no digests, and equality is by assertion | The report carries SHA-256 of every table at every barrier, of egress and of the dead letters, per run, and the comparison is made by a program that reads the files |
| B2-4 BLOCKING | `SWITCH-029`, `-018` | "Program" is a name; the witness N4 can be evaded by a second binary of that name (1a) or by a program that looks at where it is told to stop (1b) | Record the SHA-256 of the executable in each life; say what in the savepoint at `E` shows the version that wrote it, or say plainly in `SWITCH-042` that this is attested and not observed |
| B2-5 BLOCKING | `SWITCH-033`, `-034` against `-029` | N4 and N5 are "made without the refusal"; `SWITCH-029` forbids another argument or program. Strictly, nothing can pass | Name the one argument that switches the refusal off and except it in `SWITCH-029`; then say why the witness still binds runs made without it |
| B2-6 BLOCKING for the year only | `SWITCH-042`, "Words for a comparison" | The year claim is earned by a year stream with nothing at stake at its July `E` (3a) | For the year sentence, ask `SWITCH-016` and `SWITCH-019` at a July `E` of the stream with `DAYS >= 365` |
| B2-7 | `judge.py` | It judges model A, never a file. No line of it reads a run it did not make. `SWITCH-029` arguments, `SWITCH-042` and the chain of N2 and N3 (`k in (1, 4, 5)`) are not judged | Say so at its head; a judge for the pipeline reads paths |
| B2-8 | `SWITCH-042` | The report need not say that the change was tried only before the first record of kind 6 | Add the sentence to the report |
| B2-9 | `SWITCH-028` | "Together applied at least one record" is met by a CHECKPOINT at position 0 over an empty table | Harmless beside the floors; say "a data record" if meant |

## 7. The five blocking findings of the first inspection

Written after sections 1 to 6, from `INSPECT-A.md` (its "Blocking" section) and the lane's `REPORT.md`. As findings against the first text, four are closed and one is closed only in form. None of the new holes above is one of the five reopened as written; they stand beside the new lines.

| A's finding | Closed? | Why |
|---|---|---|
| B1, falsifier X4 and HR-44 against `SWITCH-011` | **Closed** | "Offered barrier" is defined in the specs; X4 now reads "refused at an offered barrier", §7.3 says a refusal at an early barrier that is not offered is no observation, HR-44 names both words, `SWITCH-011` ends "although the barrier may be early" |
| B2, no line makes a pass depend on version 3 having run, or on the second part starting from the table of `E` | **Second half closed, first half closed in form only** | A second part from record 0 fails `SWITCH-041`, and the judge rejects it. For version 3 the lines now exist (`SWITCH-018`, `-028`, `-029`), and the plain sham is rejected. The fix A asked for, "the path used for the first part is the path run N4 uses", is carried by a program name and an equality of arguments: cases 1a and 1b pass, and `SWITCH-033` contradicts `SWITCH-029` (B2-4, B2-5) |
| B3, `SWITCH-017` passes when no N run is made; N1 to N5 only in the design | **Closed** | `SWITCH-030` to `-034` define the runs, `-017` asks for all five over every stream, `-035` asks for a difference in a decision and says a dead letter alone is not enough, `-031` gives N2 its kill. Judge: each missing N run gives incomplete |
| B4, five floors, the choice of `E`, the kills and T3 without a line | **Closed as written** | Each floor has a line (`-014`, `-015`, `-016`, `-019` to `-024`), with `-025`, `-026`, `-027`. A's program that takes every limit as used up after a restart is now rejected. What the new lines leave open is new: kills are not evidenced (B2-2), the floors may stand outside the year stream (B2-6), and `-014` and `-021` are met by the tested program's own behaviour when no oracle was run (B2-1) |
| B5, design §4.4 and the Decisions row against `AUTH-062` and `INV-043` | **Closed** | §4.4 now says each repeated leg not below `limit_next` uses up one request and gives the example of legs 1, 2, 3; the Decisions row says "up to the whole limit of one cycle"; `AUTH-074` states it. I did not recompute example L27 |

The lane's `REPORT.md` already says three things this inspection found for itself: nothing ran on nanocrick, the judge knows arguments only as a name, and it does not implement `SWITCH-042`. It says no year-long stream was made; `attack_year.py` now runs one (1,111 records, 184 offered barriers) through the judge's branch for `DAYS > 92`, which gave the verdicts in case 3a without error.

## 8. What I ran, and what I did not check

Scripts and logs: `/home/claude/nc/scratch/sk-mid-year-rule-inspect-b/` (`attack.py`, `attack_year.py`, `attack_memory.py`, each with its `.log`). They import the worktree's `judge.py` unchanged.

```
cd /home/claude/nc/scratch/sk-mid-year-rule-inspect-b
nice -n 15 python3 -B attack.py          # J1, J2, J2b, J4, J4-control, J4b, J5
nice -n 15 python3 -B attack_year.py     # J3
nice -n 15 python3 -B attack_memory.py   # J6 (case 2a)
nice -n 15 python3 -B /home/claude/nc/wt/sk-mid-year-rule/gym/card-year/third-model/mid-year-rule/judge.py "nothing missing"   # baseline: passed
```

Output, verbatim verdicts: J1 passed; J2 (both faults) failed `013`, `040`; J2b (honest program, throughout run of two lives) passed; J4 passed; J4-control incomplete; J4b passed; J5 passed; J3 `Y alone` incomplete, `Z and Y` passed; J6 failed `013` only, with 56 of 56 changed runs equal to the throughout run.

`judge.py` run whole (`judge-all.log`): 37 comparisons, 37 as wanted, exit status 0, 3 minutes 21 seconds. The worktree is unchanged (`git status --short` empty).

Not checked: the examples file; the WIRE, AUTH, SETTLE, STMT and INV lines as rules; Regulation Z; models A and B against each other; what a nanocrick savepoint header records. Case 1b and the lines-only verdicts of cases 2a, 4 and 5 are arguments from the text, since the judge is the only executable form of the lines.
