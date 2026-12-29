# L2: text of the two fold-ins of rules version 3

Worktree /home/julian/Projects/nanocrick-v3-text, branch cc/v3-text from b5b6ad75. Scratch: /tmp/claude-1000/s/932045526554/scratchpad/l2-text.kTD8

## Model
`model.py` (written from rules-design.md, not from the program or the oracle) and `lines.py` (reads the worked-example
requirement lines, builds each stream from the words of the line, compares every stated value). On the text of b5b6ad75:
51 version 3 lines, 1,046 values, 0 differences.

## A. Inspection findings
Taken:
- B1: the general sentence of §10.3 now holds for the ordinary days alone; a table gives the days of S0 and S1 for F10, F11, F17, F18, F19 and F21 (the inspector's wording pointed to the lines instead; the table keeps the rules text complete in itself). PROOF-1070 may stay as it is.
- N1: STMT-088 says "directly after the TICK and the CHECKPOINT at".
- N7: SETTLE-091 in the inspector's words. N8: SETTLE-072 and 074 stay and name F6 and F0. N9: clause dropped.
- N10: §12.2 says that `measure` runs `slice` or `year` and no version 3 stream. PROOF-642 is right as it stands.
- N11: §10.3 says that END_OF_STREAM changes no value.
- "Left unsaid" item 1: one sentence in engine-design.md §5.4 on images without a tag.
- INSPECT-ORACLE N1: case F21, line STMT-102. INSPECT-ORACLE N2: PROOF-1065 names the run parameters as oracle/src/plan.rs prints them.
With the phrase of fold-in 2: N2.
Already in the text at b5b6ad75, checked by reading, nothing to do: N3 (§6.4, dates of credits), N4 (§13, "safe harbor"), N5 (§15, cut-off).
N6 (1026.10(c)): the clause was named already; its sentence is rewritten with fold-in 1.
No finding was refused. INSPECT-ORACLE N3 (missing @spec citations in oracle tests) is code and for a later lane.

## B. Overtaken payments: choices made in the text
- Words: "taken" keeps its meaning (added to the window's sum) and gets a second way, "taken out of turn". "Credited late" is not used: §6.5 says that no credited payment is credited late in the sense of Regulation Z, and one word for two things would mislead.
- The rules give the meaning of the five bits (one bit per number, set exactly when the account has had no accepted PAYMENT with that number) and what follows from it, no formula. engine-design.md §3.2 has the shift; the oracle's author must not be given that section (§9.1 of the proof design already keeps the engine leaf from them).
- A slot whose owed bit stands for a number below 0 is outside the rules (like past_due 2); V22 judges it.
- V22 defines "taken" from the stream alone; no new invariant id.
- At R = 2 the five bits belong to payments_window (48 bits), so no sentence about version 2 changed.
- Interface (engine-design §5.1): `payments_window(rules_version)` and `set_payments_window(value, rules_version)` take the version, so the compiler shows every place that reads the field; `payments_owed()`, `set_payments_owed()`; `Field` gets `bits`. For the engine lane: callers today are src/ops/network.rs, src/settle/settlement.rs, src/proof/digest.rs, src/proof/check.rs, and tests.
- compare names a difference in the six bytes: `payments_window` when the low 43 bits differ, else `payments_owed`; `bytes 32..38` both times.

## C. The phrase on a statement
- Clause and comment 7(b)(11)-4 read in the registered files (s7.xml, supI.xml; SHA-256 equal to those of card-year-design.md §8.2): "the highest fee and an indication that the fee imposed could be lower"; "up to $8" complies.
- FORK 1, place: after `fees this year <cents>`, before ` PAST_DUE`. Recommended: the first `late fee` on the line stays the charged one. Other reading: directly after the minimum. Cheap to change (one format string, the lines of the worked examples).
- FORK 2, form of the amount: plain cents like every other amount; `late fee up to 0` when both amounts are 0.
- The text says that the place beside the due date asked for by 1026.7(b)(13) is not claimed.

## D. Worked examples
- F22 (greater first amount; both amounts 0) for the phrase, and 15 streams T1 to T12 (T3, T6 and T9 have two each) in rules-design.md §10.4. How the values were computed: EXAMPLES.md.
- proof-design.md §9.4 counts 28 fee streams (26 from F0 to F22, two wide ones) and the 15 streams apart from them. 14 mutants in §11.2.

## E. Requirement lines
- LINES-DONE.md lists them. In step E no marker changed. No line that was `[x]` became false because of the program: RULES-WIRE-138 needed narrowing to version 2 and keeps `[x]`; ENGINE-OPS-030 did too until section H.
- ENGINE-OPS-050 was not in LINES.md and was false with fold-in 1 (it named PAYMENT among the records treated alike at versions 2 and 3). It now excepts a payment that finds `payment_next` below its number, or the six bytes at 2^43 or above.
- PROOF ids start at 1170; 1154 to 1169 are reserved for others.
- No new break was found.

## F. "Not yet" sentences
- decisions/regulation-z-gaps.md, card-year-design.md (two rows), README.md: version 3 holds the repairs, and is specified and not built. README line 179 ("the pipeline, the generator and the commands do not follow it yet") is still true and stays.

## Forks (reading taken, each stated in the text)
1. Place of the phrase: after `fees this year`, before ` PAST_DUE`.
2. Form of the amount: plain cents; `late fee up to 0` when both amounts are 0.
3. RULES-WIRE-145/146 (versions 2 and 3 equal): the condition is that no accepted PAYMENT has a number above `payment_next` when it is applied. Repeats are allowed, which is wider than LINES.md proposed and still true.
4. Lines narrowed to `R = 2` that were `[ ]` (AUTH-051) stay `[ ]`.
5. Floor of `hostile-fees` (PROOF-1186, 1187): at least one payment taken out of turn, one lost, one image with an owed number. Not checked: it needs the version 3 fixture. PROOF-1085 fixes mutation seed 1. Recommended if it misses: change the parameters or the seed, never the floor.
6. No new invariant id: the owed bits belong to V22. compare names one field for the six bytes.
7. The rules define the bits by meaning alone. The shift is in engine-design.md §3.2, which the oracle's author must not be given.
8. A slot whose owed bit stands for a number below 0 is outside the rules; V22 reports it.
9. Words: "taken out of turn", "overtaken", "owed", "lost". Case names T1 to T12.

## For later lanes (code; not touched)
- These read or write all 48 bits: src/ops/network.rs:43, src/settle/settlement.rs:278, src/proof/digest.rs:93, src/proof/check.rs:266 and 434.
- These tests rest on the old wording of WIRE-145/146: oracle/src/settle/tests/late_fee.rs:884, oracle/tests/late_fee.rs:1240 and 1268, tests/settle/fees.rs:862 and 869 (random payment numbers at versions 2 and 3). oracle/tests/late_fee.rs:1068 cites AUTH-051/053 at version 3.
- PROOF-1176 (a planted lost payment that only V22 sees) needs an image before any due test has read the amount.
- PROOF-1175 needs, for each of the five bits, an image of hostile-fees in which turning it leaves V1 to V21 true; the owed bits are read by V22 alone, so any image will do.
- `model/` in this directory and PLAN.md §3.1 describe how the owed bits move. Do not give them to the oracle's author or to the inspector.

## G. Findings of L1/INSPECT.md (commit 17de83e3, the last on the branch: the branch was not rewritten to place it after A)
Taken: 22 of 23 (2 to 23), of which 12 and 14 in part:
- 2 to 7, 9 to 11, 13, 15 to 23: corrected where they stand. 9: the R11 row names `fees`, F11, F19 and F21. 21: "makes two due tests".
- 8: all seven lines set to `[ ]`. Narrowing them would have dropped a requirement on version 3.
- 12: the sentence is added to the legend. The lines it lists as complete by reading are not set to `[x]`: nobody has tested them, and this lane marks nothing `[x]`.
- 14: the row now speaks of any other rules version. "for versions 1 and 2" is left out: the line it cites (ENGINE-RUN-147, open) is for any two versions, and the words would be wrong as soon as it is met.
Finding 1 is about the program and not counted as taken. What the text says of it:
- What a version 3 manifest must hold: world-design.md §6.1, WORLD-303, WORLD-273, WORLD-276.
- The reader refuses one that lacks the payment lines: WORLD-279 (65); the fee lines: WORLD-360 (65); with a right `identity` line: WORLD-339. `start`: ENGINE-RUN-035 (`CARD-E-MANIFEST`, 65).
- No line said it of the commands `run` and `compare`, so WORLD-368 is new: the case of the inspector, for run, compare, report, check and check-stream. L3c can write its failing test against it.
Beside the 23: the row of engine-design.md with three cells has four now. The markers of PROOF-935 to 954 and 1110 to 1119 are left `[ ]`: whoever has the recorded passes should set them.
Not checked by me: that no other `[x]` line is untrue at version 3 (the inspector did not check all either).

## Checks at 17de83e3
- Ids: 2,090, none twice; every id cited in the card-year documents exists. Only .md files differ from b5b6ad75; the diff over gym/card-year/src, oracle, tests, crates and conformance is empty.
- Values: EXAMPLES.md.
- Tests that read the documents, under the machine lock: proof-matrix `a_run_of_slice_and_of_payments_prints_the_digests_the_readme_shows` and proof-core `every_line_of_the_world_leaf_at_scale_release_…` passed on the final README and world-specs.md. proof-errors `the_design_names_a_defective_subject_for_every_assertion` passed at 868b9fe8; it was not run again at 17de83e3 (the lock was held by a gate), but the 15 table rows it reads are the same there, by script.
- No other test was run.

## H. Findings of L2-inspect/INSPECT.md (all ten taken; its model/ not opened)
- 1: one legend, word for word the same in the four files. A line that names no version covers every version. It is `[x]` when it holds at every version the program follows and no gap at another is known. Which versions those are stands in one place, the README (*Rules that do not exist yet*), which has to change anyway when version 3 lands. So the legends need no later edit, and the lines OPS-007, PROOF-174, 188 and WORLD-052, 109, 199, 232 stay open rightly: their gap is known. The inspector's sentence ("covers every version the program accepts today") would have closed them again, or have been false of them. The rules leaf lost its statement that an open line covering R 1 or 2 holds there; the common sentence says "may already hold".
- 2: OPS-030 names both widths. It names version 3 now, so it is `[ ]`.
- 3: PROOF-1176 as corrected. 5, 7, 8, 9 as corrected ("every version, as it is" in 9).
- 4: also in card-year-design.md, proof-design.md (floor of `hostile-fees`) and the decision, which had the same looseness.
- 6: as corrected. 10: dropped from SETTLE-092, kept in SETTLE-063, which covers version 2 as well.
- Checks at 01bd6217: ids 2,090, none twice; only .md files differ; `lines.py` 72 lines, 1,609 values and `final.py` 532 values, 0 differences; the results of the three document-reading tests are in target/l2-doc-tests3.log of the worktree.
