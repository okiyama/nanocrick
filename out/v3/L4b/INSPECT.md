MERGE

# Inspection of `cc/v3-compare` at `cf200291`

Object: the nine commits of the lane itself (`8aaba397` to `cf200291` without the merged world lane). I built and ran in clones of my own; the worktree was only read. Scratch: `/tmp/claude-1000/s/932045526554/scratchpad/L4b-insp-qAHh` (`check1.py`, `check2.py`, `floors.py`, `plants.py`, `hplants.py`, `last.py`, logs in `base/`, `runs/`, `pins/`, `old/`).

## Blocking

None that I hold against this lane. One result needs the coordinator's eye, because it meets the wording "the same defect in both that the suite passes": finding 1.

## Other findings, by weight

1. **A payment seven or more numbers behind, credited by both programs, passes the whole suite** (plant `seven-credited-both`: 96 of 96 cases pass). In one program alone `hostile-fees` catches it. Exactly six behind is caught in all three forms (T2, T3b, T11). The cause is the text and not the transcription: §10.4 has no payment further behind than six, so there is no stated value to miss, and PROOF-1181 asks for stated values only. The far payments of `hostile-fees` are six and seven behind, but there the suite only compares the two programs. By its definition V22 of the checker should see it (PROOF-1063, open); I could not try that, the checker does not follow version 3 here. In the same way no case of §10.4 takes a number exactly three behind (it has 1, 2, 4 and 5). Remedy outside this lane: one more example in §10.4, or make sure the joined step plants this against V22.
2. **Nothing holds the module to be complete.** Today it is (below). But I took out three groups of stated values, one at a time, and no test of `proof::compare` went red: the fee of 25 January in F2 and F3; `past_due` of F20 for February to August; `open_to_buy` of account 1 in the cases with two accounts. The second list in `tests/worked.rs` covers the tables and most sentences, not these. PROOF-1070 says "every slot value".
3. **The check of `calendar-fees` can lose its fourth statement unnoticed.** With `(0..4)` made `(0..3)` in `fee_failures`, no test goes red. That statement shows the third fee, 4,100. The fee is still judged in the ledger before the cut, and the oracle comparison covers the slot. PROOF-1080 as worded is met; a changed fee on statement 3 in its test would close the gap.
4. **PROOF-1083 does not wait for the checker lane.** It asks only that every barrier of `fees` and `hostile-fees` is compared, at every scale. That is built, tested and ran here (366 and 364 barriers). `L4.md` puts it in the joined row, so `[ ]` follows the division, but the reason "needs the checker" is not true of it. For 1073 to 1075, 1179 and 1183 it is: on a correct run of `fees`, `check` reports 542 violations, and `report statements` prints no payments, minimum, late fee or total.
5. **README line 179 is false once this is merged**, in two sentences. The lane did not write them and reported the first. True text for the later lane:
   "`generate` and `run` make a version 3 stream only by the fixtures `fees` and `hostile-fees` (`--fixture`); `--world` and `--rules-version` know none. Of the attack suites only `oracle` runs streams of version 3."
6. **One line of the report of `attack oracle` for versions 1 and 2 was reworded**: "…runs alike under both rules versions" is now "…under the rules versions 1 and 2". The new wording is right and nothing pins the old one. Every other old line is there unchanged, but for the case counts (48 to 96). `compare` prints the same bytes as before.

## The stated values

- `stated.rs` compiled alone with `rustc`, without the crate, so it does depend on nothing. It has 43 examples, 1,673 values and 118 relations.
- **Right:** all 1,673 values and 118 relations, at every barrier of their span (87,697 points), against the earlier inspector's Python model: **0 wrong**. The 41 streams of §10.3 and §10.4 give the same tables after every TICK as that inspector's own transcription of them; the two wide cases I built from proof §9.4.
- **Complete:** 975 stated values, enumerated from that inspector's list and the tables of §10.4, looked up in the module: none missing. Per example: F0 49, F2 52, F3 15, F4 32, F5 32, F6 30, F7 34 (both forms), F8 30, F9 33 and 24, F10 19 and 19, F11 26, F12 9, F13 11, F14 15, F15 14, F16 19, F17 20, F18 17, F19 18, F20 36, F21 24, F22 12 and 10, T1 22, T2 22, T3a 22, T3b 22, T4 34, T5 22, T6a 30, T6b 36, T7 30, T8 25, T9a to T12 22 each. The lookup reported five misses; all five were in my script or in the model's list, not in the module (F7 without payment and F16 account 1 filed under the wrong place; `past_due` of F16 account 1 on 25 January, which the text does not state).
- T8, F2, F16 and F17 I also read whole beside the text: every value there, none wrong.
- Not in the module, rightly: values for `R = 2` in T1 and T12, year-to-date totals, and what exists only between two barriers.

## Plants in the programs

Whole suite, `attack oracle --scale fast`, one binary per plant. P = pipeline alone, O = oracle alone, B = the same in both. A number is the cases that failed.

| Defect | P | O | B | B fails in |
|---|---|---|---|---|
| fee one cent less | 40 | 40 | 38 | F, T, `calendar-fees` |
| fee not capped by the minimum | 10 | 10 | 8 | F4 to F6, F9 (both), F15, T12, `calendar-fees` |
| cap uses the low 16 bits | 2 | 2 | 2 | the two wide cases |
| look back stops at the year's end | 3 | 3 | 1 | F21 |
| look back over five cycles | 4 | 4 | 2 | F2, F20 |
| look back over seven | 4 | 4 | 2 | F3, F20 |
| payment within five taken but not credited | 14 | 14 | 13 | T cases |
| payment six behind credited | 4 | 4 | 3 | T2, T3b, T11 |
| payment seven or more behind credited | 1 | 1 | **0** | nothing (finding 1) |
| owed mark lost at a settlement step | 10 | 10 | 9 | T cases |
| owed numbers decided from memory, still written to the slot | 4 | – | – | the oracle has no restart |

In every B run the failed assertions are "the pipeline gives the values stated" and "the oracle gives the values stated", and not the comparison of the two.

## Stop and restart

The stop is real: `card-year life --stop-at-epoch 11` is one process, `card-year run` a second one, and the harness requires from `epochs.tsv` that the second began at epoch 11. All 15 streams, epoch 11 = 11 January 00:00. The plant that decides from memory fails T6a, T6b, T7 and T8, each only in "a run stopped among the overtaken payments goes on as the uninterrupted one", and nothing else in the 96 cases. In the other eleven streams no payment after epoch 11 takes a number owed at the stop, as the design says. T8's bytes at epoch 11 are those of the text, in the run, the oracle and the image the stop left.

## Floors, recounted

`floors.py` reads `ingress.bin` and the manifest (rules §3.3, §3.4, V22) and the images as raw bytes.

| | seed 3 | seed 1 |
|---|---|---|
| PAYMENTs / accepted | 503 / 499 | 504 / 499 |
| one to five behind | 4 | 5 |
| further behind | 2 | **0** |
| LEDGER slots with owed numbers | 629 in 364 images, 5 accounts | not run |

`fees`: 0 and 0, no owed number in 366 images. Late fees that differ between the exports: 36. All as the author says. Seeds 2, 4 and 10 have none further behind either, so 3 is the first that holds. Seed 1 put back turns `hostile_fees_has_a_payment_that_comes_more_than_five_numbers_late` red, and the test of PROOF-1085. The floor test is written from V22 and the acceptance rules, reads the records alone, and is checked against the oracle's verdict on every PAYMENT. The seed stands in proof §3 (twice) and PROOF-1085, and they agree; the world leaf and the README name no seed for this fixture.

@@REST@@
