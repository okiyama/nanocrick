# Inspection A of `sk-mid-year-rule` (rules version 4, provisional)

Inspected: branch `claude/sk-mid-year-rule` at `9c153bb`, files `mid-year-rule-design.md`, `mid-year-rule-specs.md`, `mid-year-rule-examples.md`, against `rules-design.md`, `rules-specs.md`, `decisions/mid-year-rule.md`, `AGENTS.md`. Read 25 December 2026, 12:07 to 12:25 UTC. The requirement lines were judged before the examples file was opened, and my findings were fixed before I read the two blind readings. I did not open `model-a/`, `model-b/` or `evidence/`.

**Counts: 5 blocking, 23 not blocking. 40 of 40 examples recomputed; 39 follow from the lines, 1 (W15) needs a condition the setup does not state. Blind readers: all of A's and B's items confirmed, B's divergence 6 only in part.**

The per-record rule (WIRE-148 to 161, AUTH-055 to 070, SETTLE-092 to 095, STMT-102 to 105, INV-039 to 043) has one reading. Every blocking finding is in the claim, its falsifiers and the SWITCH lines.

## Blocking

**B1. The falsifier X4 and house rule HR-44 contradict SWITCH-011.** Design §7.3: "Any one of these, on any stream, with `E` early ... X4: The change is refused". HR-44: the version may change "at a barrier before the first accepted `LIMIT_SET`". SWITCH-011 makes the program refuse at a barrier after any record of kind 6, "accepted or not".
- Input: stream `Y` with a `LIMIT_SET` of value 0 on 20 January (example W8). Epoch 38 is early. Reading 1 (X4, HR-44, SWITCH-003): the change is made and equals the throughout run; a refusal refutes R4. Reading 2 (SWITCH-011, W8's last sentence): the program must refuse. A conforming program therefore produces the observation that the design lists as a refutation.
- Smallest fix: X4 excepts the refusal of §8.3, and R4 or HR-44 says for which `E` a program offers the change; or SWITCH-011 judges acceptance. SWITCH-011 cites HR-44, which does not support it.

**B2. No line makes a pass depend on the first part having applied version 3, or on the second part having started from the table of `E`.** By SWITCH-001 the two versions give the same bytes up to every early barrier, so no byte of any table or output can show which version a first part ran. SWITCH-003 to 005 follow from SWITCH-001 and INV-028 at `R = 4`: the comparison can fail only where version 3 and 4 differ before any limit, where kill and resume fail under version 4, or in the plumbing of the switch. What makes it a statement about a change of rules is a fact about the program, and the only line on it is SWITCH-018, "the report shall name".
- Design §8.2 says the version, the epoch and the first record of each life are "recorded where they are handed over, and checked", and that "a run that began again at record 0, or never used version 3, gives the right digest too". The draft §5 lists this empty pass. Neither the recording at the hand-over nor the check has a line, and X1 to X6 have no observation for it.
- Missing case: a "changed run" whose first part ran with `R = 4`, or whose second part began at record 0. It meets SWITCH-003 to 017 and reports itself truthfully under SWITCH-018.
- Smallest fix: one line that a comparison is reported as passed only when each changed run has a life with version 3 that applied at least one record, and its next life resumed from epoch `E` at the record after that CHECKPOINT; and one that the path used for the first part is the path run N4 uses, so that N4's dead letter shows it is version 3.
- Related wording: R4 says "a savepoint committed under version 3". The image at `E` carries the `RUN_TAG` of a manifest that names version 4. A savepoint of a run whose manifest says 3 has another tag and is refused. §7.2 and §11 row 3 say so; R4's sentence does not.

**B3. SWITCH-017 passes when no N run is made, and N1 to N5 are defined in the design only.** "If one of the runs N1 to N5 ... equals the throughout run, then ... failed."
- Reading 1: all five must be made. Reading 2: a run that was not made equals nothing, so the comparison passes. "Equals" is not said to mean tables, egress and dead letters together.
- N2 ("`cycle_requests` is set to 0 in every image that is resumed") names no kill schedule; without a kill at a barrier with a count above 0 it equals T0 (W11's two notes). N1, N3 and N4 differ on any stream with one accepted `LIMIT_SET` (W9, W10, W13 differ by the dead letter or the lost opening), so they show nothing about the limit mattering.
- Smallest fix: a line that a passed comparison made each of N1 to N5, with N2 under the kill schedule of T2, and compared them as SWITCH-012 says.

**B4. Five of the nine floors of design §8.2, and §8.1's choice of `E`, kills and T3, have no line.** SWITCH-014 to 016 carry floors 1, 2 (without "whose statement is cut after `E`"), 4 and 5. Without a line: a late fee on a statement cut before `E` that makes a later fee a repeat; a request approved after the restart as the last one within the limit; an account refused and approved again after its cycle close; a `LIMIT_SET` in a cycle that already has requests; an account without a limit that exceeds some limit. Also without a line: which `E` (§8.1, "the first barrier, one in July, the last early barrier"), the four kill places of T2, and T3.
- Shown with my model (`mutant.log`): a program that takes the limit as used up after every restart equals the throughout run on `Y` changed at 38 and killed after epoch 40, and on `Y` with the CHECKPOINT of W5 changed at 31. Those two runs supply what SWITCH-014 to 016 ask, and W9 to W13 differ, so SWITCH-017 is met. The program fails only on W7, which no line asks for. The examples file says the same under W7.
- Smallest fix: one line for each floor, in the form of SWITCH-014 to 016.

**B5. Design §4.4 and the Decisions row "A request decided before the limit and repeated after it" contradict AUTH-062 and INV-043.** §4.4: "A repeated leg has no second effect. The test refuses it" and "One exception, at the start ... The first leg after that counts". Decisions: "The exception costs one request".
- Input: requests 0 to 3, `LIMIT_SET` 3, legs 1, 2 and 3 repeated in ascending order, then request 4. Lines (and §4.2's table, and V30): each repeat has `n >= limit_next` and counts; claimed 3, 3, 5; request 4, the account's first new request, gets code 5 (computed). §4.4's prose: only the first repeat counts and request 4 is approved.
- The lines are consistent with each other. The prose and the cost stated for the decision are wrong: replays of requests decided before the limit can use up the whole limit. Fix the prose, or change the rule if that cost is not wanted.

## Not blocking

1. **SWITCH-013** names barriers only; design T0 also compares egress and dead letters with the oracle.
2. **SWITCH-014**: "killed" or an orderly stop at the barrier; and which code 5 counts. A code 5 by AUTH-061 (overtaken) does not depend on `cycle_requests`. This needs a barrier inside a window: after a window close an overtaken request is `UNLOGGED`, not 5 (computed: limit 100, request 5, a day later request 4, response 15).
3. **SWITCH-016**: the hold and the mark at one `E` or at two; on one account or two; "later clearing" by position or by settlement.
4. **SWITCH-014 to 016** do not say what is reported when the stream cannot supply the case (failed, incomplete, or passed), nor whether the cases are pooled over several streams. SWITCH-017 says "over that stream".
5. **Where the version of a part is kept.** WIRE-013 at `R = 4` records "the rules version that the run follows". §11 row 3 implies the manifest says 4; no line says where version 3 of a first part is recorded, or who supplies it when SWITCH-007 resumes "with the version of that part".
6. **The checker's version at barriers of a first part.** Judged with `R = 4`, a table at `E` with byte 40 of an AUTH slot set to 1 violates none of V26 to V28; judged with `R = 3` it violates V13. SWITCH-002 forbids the byte, but no INV line says which version a checker uses there.
7. **V30 (INV-043)** takes `request_limit` from the table it judges. No invariant ties it to the `primary_value` of the account's first accepted `LIMIT_SET`.
8. **Design §1.1** says the second part continues "the count of CHECKPOINTs"; the specs say "its last accepted epoch". By WIRE-048 and WIRE-055 the epoch is a `sequence_id` that may rise by any step, so the two differ. The specs are right.
9. **Wrong references to examples in the design.** §8.1: the places where N1 to N5 first differ are in W9 to W13, not "W5 to W9". §7.2: going back to version 3 is W12, not W9.
10. **W15** says "the outputs are equal". That holds only when the records the two streams share keep their `sequence_id` and CRC. Setup §1 gives no `sequence_id` for data records; numbered by position, the egress records of requests 2 to 5 differ in bytes 0 to 7 and 40 to 43 (computed both ways).
11. **W10, W12, W13** are runs the design calls outside the rules, while the file's header says every value follows from the lines. W12's "claimed 2, 2, 4" follows only from AUTH-048 and SETTLE-057 applied at `R = 3` to a table that version 3 holds to be impossible. A version 3 program that writes its reserved bytes as zero would give 0, 0, 0 there, and breaks AUTH-048 only on a table no version 3 run can hold (reasoned, not run). Say which lines the three examples rest on.
12. **`../decisions/stand-in.md`**, cited in design §9 for the clash over code 5, is not on this branch (it is in commit `658499a` elsewhere).
13. **Citations that do not support their line.** WIRE-149 cites HR-38; its subject is HR-43 and HR-44. SWITCH-012 to 018 cite HR-44, which says where a version may change and nothing about a comparison.
14. **Lines without a basis in the design, or without a test of their own.** WIRE-158 (no known-answer section in the design). WIRE-152 (nothing fails without it that WIRE-155 does not catch). AUTH-070 holds four behaviours. SWITCH-005 restates SWITCH-003 and 004.
15. **SWITCH-006** is wider than T3: it does not ask that the run end with version 4, and "each time at a barrier" does not say that the table is committed and resumed there.
16. **Cases without a line**: an `R = 4` stream applied with `R` 1 or 2, or an `R = 3` stream continued with 4; a stop barrier the run has already passed; `cycle_requests > request_limit` in a table a model is started from; how a refusal shows (exit, message, a directory that does not exist yet); the encoder on a `LIMIT_SET` with value 0 or with `R = 3`.
17. **SWITCH-018**: the index from 0 or 1, position or `sequence_id`; the epoch of a first life; whether a "life" is a process or a part.
18. **SWITCH-015** needs a CHECKPOINT inside a window. No well-formed stream has one (§8.4, base §9), and the world leaf is untouched: nobody is named who makes that stream.
19. **STMT-104** read alone counts every request, also before the limit; AUTH-060 and V30 settle it. "A record that the limit test counts" would close it.
20. **SWITCH-011**: "a data record ... accepted or not" by raw bytes, or only when the host checks pass. §8.3 ("needs no judgement of the record") points to raw bytes; the line does not say it.
21. **V26 to V30** name no slot a violation is reported at, and INV-044 does not say whether V29 and V30 are named as skipped when their input is missing (INV-035 and INV-038 make naming observable).
22. **Base documents that now read otherwise, with no table for them**: `rules-design.md` §12 plans interest as version 4, §5.3 says codes 5 to 14 are reserved, §4.1 and §4.3 show bytes 40 to 47 as slack. Its open question 6 (LEDGER `40..48`) is left to interest by WIRE-161 and §9 without being named. §9 and §11 row 5 cover the version number.
23. **Placement.** SWITCH-012 to 018 bind a comparing program and stand under the rules prefix; ids continue the leaf's numbers and may collide with other `sk` branches (FOR-INSPECTOR says so).

## The table "Lines of `rules-specs.md` at `R = 4`"

I searched all base lines for lists of versions, kinds and codes and for the AUTH byte ranges 32 to 63 and 40 to 47, and read the AUTH lines, WIRE-030 to 089 and 102 to 113 and the INV lines (the long ones in their first 500 characters). I found no line missing. INV-021 is supplemented by INV-044 instead of being listed, which is enough.

## Examples

`python3 /home/claude/nc/scratch/sk-mid-year-rule-inspect/ex.py` (log `ex.log`): 251 values held, 2 differed, both W15 (finding 10). `fz.py` (log `fz.log`; the scripts, `v4.py` and the logs are in that folder): W15 with sequence ids kept; the input of B5; 300 hostile streams on which V26 to V30 held at every barrier, with 55 responses of code 5.

- Recomputed: L1 to L25 in every stated value; W1 to W13 and W15 in every stated value, the twelve SHA-256 included; W2 to W4 as changed runs at each of the epochs 1 to 38 and back and forth; W5 at the barrier inside a window; the note under W11 on a kill at epoch 42, and W7's remark on the program that refuses everything. L25 and WIRE-158: bytes, CRC `0x51D7F7C9` (also with `zlib.crc32`), timestamp.
- Not recomputed: W14, which describes a program that does not exist. W6's kill is modelled as the table of epoch 40, which is what it reduces to in a model.
- Limit of this check: my version 4 code is written from the lines alone, but it stands on the earlier sessions' Python model A for versions 1 to 3 (`run-notes/pyoracle-a/oracle.py`), as the author's evidence does by its own report. Agreement of the hashes is independent for the limit rule and the stream builder, not for the base.

## Provisional answers

All five questions of the draft's §6 have a row in design §11, each with the draft's recommended option. I found nothing else of Julian's decided without a row. The forks the author settled are in the Decisions table; B5 shows that one of those rows states its cost wrongly. All three files begin with the provisional line.

## 12 CFR 1026.2(a)(4)

Opened at eCFR on 25 December 2026. It defines the billing cycle as the interval between the days or dates of regular periodic statements. That supports STMT-102's use of "cycle" and no more; no number in this area depends on it. Whether such a limit needs a notice to the cardholder was not examined by the design and not by me.

## Blind readers

Confirmed from A: F1 (B3 here), F2, F3 (B1), F4, F5, F6, F7 (B4), F8, F9, F10, F11, F12; uncovered cases 1 to 6; the five terms. Confirmed from B: 1 (B1), 2, 3, 4, 5, 7, 8, 9, 10; the three uncovered cases; the terms. B's 6 in part: an overtaken request gets code 5 only when no window close stands between it and the request that overtook it, so the case needs a barrier inside a window (finding 2). B calls SWITCH-017 unbuildable from the lines; with the design it can be built, but passes when no N run is made (B3).

In neither reading, which had neither the design nor the examples: B2, B4, B5 and findings 8 to 15, 18 and 22.

## Where I looked hardest, and what I did not check

Hardest: R4, X1 to X6, SWITCH-001 to 018 against design §7 and §8 and the draft's §5; the limit test against V26 to V30.
Not checked: the engine, proof and world leaves; whether a pipeline can do any of this (nothing ran on nanocrick, no cargo command); the base lines of the late fee worked examples one by one; the stand-in draft's text.
