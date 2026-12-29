MERGE

# Inspection of lane L3a, the oracle at rules version 3: `cc/v3-oracle` at 16b76b08

Nothing blocks. Everything below was run or read by the inspector unless it says otherwise. The Python model was written from the rules text alone; `gym/card-year/src/**` was not opened.

## 1. The model on the corrected text

No change was needed. Of the changed lines only RULES-SETTLE-092 binds the model, and SETTLE-063 still asks for what 092 no longer says. The row for `R = 3` in design §1 is reworded and means what §5.6 always said. ENGINE-OPS-030 and PROOF-1176 are not the rules leaf's. `stated.py` on the docs of 16b76b08: 2,956 of 2,956.

## 2. Differential run

Harness: `/home/julian/Projects/nanocrick-notes/out/v3/L2-inspect/model/differential/` (README there). After every record it compares the outcome (egress, dead letter with reason and operator, checkpoint), the record's CRC, every byte of every slot, and `last_statement` of every account.

| `R` | Worked | Edge | Random (seeds 1 and 2) | Records | LEDGER and STATEMENT field values | Streams that differ |
|---|---|---|---|---|---|---|
| 3 | 79 | 813 | 3,000 + 1,500 | 1,565,648 | 246,525,080 | 0 |
| 2 | 79 | 813 | 800 + 300 | 566,919 | 74,400,800 | 0 |
| 1 | 79 | 813 | 800 + 300 | 569,308 | 75,670,823 | 0 |

**9,376 streams, 2,701,875 records, no difference**, so there is no stream to show and no side to choose. The same fixed streams run at all three versions. Fifteen parameter sets, twelve of them out of range, and `R` 0 and 4 are accepted or refused alike.

- Worked: §10.1, §10.2, every stream of §10.3 and §10.4 and of their requirement lines, the payment cases P0 to P21 and the 14 rejected cases of proof-design §9.3.
- What the random and fixed streams of seed 1 met at version 3, in number of streams: taken out of turn 1 to 5 below 1,943, 1,868, 1,673, 1,583, 1,393; lost 6 below 1,100, further 631; taken after a later step 2,517, after a later cycle close 1,379, after a year's end 539, while marked past due with a fee 180, with a fee of 0 40; repeats of the highest 2,186, of one up to five below 1,733; first fee 829, repeat fee 502, repeat because of a fee of the year before 105, mark with a fee of 0 302. Twelve kinds of fee pairs: 0, equal, either one greater, up to 65,535. A quarter of the streams have damaged, moved or repeated records; dead letters of all reasons 1 to 11 occurred at version 3.
- The run can fail: see the last column of the plants.

## 3. The lane

**Do the tests assert their lines?** Yes, for all that were read: `tests/overtaken.rs`, `tests/invariants.rs`, `src/settle/tests/overtaken.rs`, the version 3 part of `state_tests.rs`, F21, F22 and the changed tests of `late_fee.rs`. Expectations for intake come from the list of numbers sent, not from the slot. The checker for V19 to V25 says what INV-030 to 034, 036 and 037 say; V23 looks at neighbouring barriers only, which is enough within a cycle. No cited id is unknown. The rules lines on version 3 without an oracle test (INV-021, STMT-063, 075, 101, 103, 106 to 108, WIRE-143) are about texts, the checker or recorded versions and do not bind the oracle.

**Red for the stated reason?** By the author's `red.log`: 207 passed, 31 failed. Thirty at assertions on owed numbers or on overtaken payments; the 31st is the version 2 run of the invariants, which missed its own count, as the notes say. F21, F22 and the tests for PROOF-1065 to 1067 were green before the code, as their commit says, because the late fee was there already. The red run was not repeated.

**Green.** My build of 16b76b08, debug: 238 passed, 0 failed. Release not repeated.

**Plants.** The author's 16 were written anew from their descriptions, since the patches are not in the notes; so some counts differ from his. Eight are mine. Every build differed from the clean one. All 24 turn tests red.

| Plant | Tests failed | Random streams that differ from the model |
|---|---|---|
| none | 0 of 238 | 0 of 560 |
| 01 reach four | 14 | 315 |
| 02 six below taken | 9 | 173 |
| 03 bit stays set | 23 | 313 |
| 04 step clears the owed numbers | 17 | 328 |
| 05 bits credited as money | 17 | 328 |
| 06 lost payment credited | 19 | 389 |
| 07 late credit takes back the fee | 4 | 27 |
| 08 late credit moves `payment_next` | 23 | 313 |
| 09 older owed numbers forgotten | 10 | 309 |
| 10 the highest until now is owed | 17 | 350 |
| 11 version 2 as well | 11 | 69, all at version 2 |
| 12 numbers below 0 owed | 27 | 290 |
| 13 fifth bit is money | 11 | 298 |
| 14 look back stops at the year | 4, F21 among them | 32 of 2,100 |
| 15 second amount named first | 1 | 0: the harness does not compare messages |
| 16 `last_statement` without the fee | 2 | 139 |
| I1 a jump over six or more numbers marks nothing | 10 | 246 |
| I2 the sum of the window runs into the bits at 2^43 | 1 | 0 of 2,100: no stream reaches it |
| I3 a step with an empty window clears the bits | 16 | 306 |
| I4 a cycle close clears the bits | 11 | 262 |
| I5 nothing taken out of turn while past due | 4 | 27 |
| I6 a step clears the bits of an account that is not open | 5 | 106 |
| I7 only the low byte of a number decides its bit | 3 | 253 of 2,100 |
| I8 a window with owed numbers wraps at 32 bits | 3 | 0 of 2,100: random streams have no such sum |

My first form of plant 14 cut the year in May and not in January; the table has the corrected one. I7 went unseen by the first random streams, which had no numbers near 256; the generator has them since, and seed 2 was run with them.

**Versions 1 and 2.** Unchanged. In the code: below version 3 the sum has 48 bits, the owed part is 0 and no number is ever owed, which leaves the old function. By run: the oracle of 01bd6217 and that of 16b76b08 gave byte for byte the same answers after every record of 3,414 streams (961,408 records) at versions 1 and 2. Both also agree with the Python model there.

## The author's findings against the text

1. **The wrap at 43 bits: not a silence.** WIRE-021 wraps every sum "at the width of the field it is stored in", and design §4.4 and WIRE-148 make the field bits 0 to 42. ENGINE-OPS-030 and 053, which the author could not read, say 43 bits outright. The reading is right. No stream can show it.
2. **T12 and P11: not a silence.** §10.4 states T12 whole, with its version 2 outcome. P11 stands in proof-design §9.3: at version 2, `cycle_payments` 2,500 and `payment_next` 6 at the barrier of 11 January. I ran P11: the oracle gives these, and 4,500, owed 28 and 6 at version 3, the values of T12. All 137 values of P0 to P21 and the rejected cases hold (`p_cases.py` on the model, and the oracle equals the model after every record of these streams).
3. **T8's stop and resume.** The oracle has no restart, and apart from the parameters it keeps only the table, the last epoch and the end flag. So the defect that T8 is for, a second copy of the owed numbers in memory, cannot be in the oracle, and the oracle's tests cannot show its absence elsewhere. The oracle can say what table the pipeline must have at each barrier, after a resume as well. The stop and the resume have to be made by the suite (PROOF-1184), and until that has run the resume at version 3 is unproven.

## Other findings, none blocking

- `tests/invariants.rs`: the oracle has the table that V22 judges, but a defect that oracle and checker share would pass, since one author wrote both. The differential run now covers this from outside.
- `src/settle/tests/late_fee.rs`, comment of `random_table`: one line runs past the width of the others. Cosmetic.
- `ad8cd5da` was committed with a test that then failed; `16b76b08` corrects the test, rightly by INV-019: the last TICK may be ignored, and then the barrier is not clean. The code did not change.

## Not verified

- The release build's tests, the red run, the author's own 16 patches and his 800-stream comparison with 17de83e3.
- The pipeline, any comparison with it, stop and resume, and the tests of `nc-gym-card`.
- Balances near the 64-bit limit and tables of more than 3 accounts in the differential run.
- The text of refusal messages, but for the author's test of it.
