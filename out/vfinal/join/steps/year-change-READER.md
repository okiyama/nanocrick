# Fresh reader: the step "year change" (`cc/line` at `d176f22a`)

**The step holds.** Nothing has to change before step 7. The renumbering and the merge lost nothing and changed nothing but numbers. I found one sentence on the line that is now untrue (finding 1) and a trap for step 7 that no plan page names (finding 2). The rest is small.

I read documents and ran Python on a clone at `d176f22a`. No Rust was run. "Year change" is the text on a year in two parts with two manifests; "version 6" is the text on stand-in, where the card network answers for a silent issuer; "version 7" is the text on clearing in parts and reversals.

## Findings, by weight

**1. "One exception is defined" is no longer true.** `rules/rules-design.md` line 25: "A run follows one version of these rules … One exception is defined: a run whose `R` is 5 may apply version 4 up to a barrier and version 5 after it, with the same outcome."

- *What is wrong.* The year change adds a second exception. `mid-year-rule-specs.md` line 169 calls a changed year "a run with a successor manifest", and SWITCH-058 and -059 apply two versions to it. From 5 to 6 the outcome is not always the same either. This is the paragraph that defines what a version is, so a reader meets it first.
- *How I know.* The line is the same, byte for byte, at `0228d4dd` and at `d176f22a`. The author's list of outdated sentences does not have it, and `joined_check.py` cannot see it, because the sentence names no list of versions. `cc/v7-text` has the same line unchanged, so step 7 will not raise it.
- *Smallest change.* "Two exceptions are defined", and at the end: "; and a year with two manifests applies the older version up to a barrier and the next one after it (`year-change-design.md`)".
- It is not a fault of the merge: the year change left it so on its own branch.

**2. For step 7: version 6 has lines "6 or higher" that version 7 makes untrue, and git will not show them.** See *What step 7 will meet*. The plan and the inspection of version 7 list what becomes untrue in version 7's lines, not in version 6's.

**3. SWITCH-093 binds nobody.** It refuses a second change after a run that has already changed under one manifest. The paragraph *Who is bound* in `mid-year-rule-specs.md` gives SWITCH-076 to -082 to the program that offers a change and -083 to -092 to the one that compares. SWITCH-093 is in neither, and it stands under the heading on comparison. SWITCH-054 also stops its list at -092. *Smallest change:* "SWITCH-076 to -082 and -093 bind the program that offers". Came with the author's text.

**4. No line says that `card-year run` predicts a changed year with both versions.** For a stream that is not well-formed, PROOF-052 and -053 take the expected last epoch and output counts from the reference program (the oracle). Only `compare` is told to give the oracle the first part's version, tag and epoch (PROOF-1407). An edited changed year, as the worked examples are, could then be judged by `run` against the numbers of a whole year. The design (proof §9.1) makes the intent clear. *Smallest change:* let PROOF-1407 say `run` and `compare`. Came with the author's text.

**5. The table of claims has no row for a changed year.** Proof §13.1, row R4, still claims only the change from 4 to 5 under one manifest, tested in §9.7. The limits of the new claim are in §13.2, but the claim itself, tested in §9.9, is missing. *Smallest change:* one row. Came with the author's text.

**6. The step page is slightly too strong in one sentence.** "Models, streams, checks and vectors are byte for byte the authors' files" holds for the models, streams, examples, `change_check.py` and the vectors. Two more files differ by an id in a comment or docstring (`change_dirs.py`, `change_world.py`), and `change_outcomes.txt` by its ids. That is what renumbering should do.

## 1. The renumbering

Compared: `79daa218` with `de28a4d6`, by my own script, not `renumber.py`.

| What | Result |
|---|---|
| Files | 655 in both, the same names |
| Text with every number blanked, in `docs/` and `gym/card-year/` | equal in every text file |
| Numbers that changed | 336, each by the offset of the plan (5 for `TICK` and `RUN`, 15 for `WORLD` and `PROOF`); the page's count is right |
| Ids written in full (`NC-GYM-CARD-…`), mapped by the plan | 13,112 before and after, equal one by one in order |
| Lines of the year change | 135; 95 ids moved, the 40 of `SWITCH` stay |
| Numbers in the old ranges that did not move, on lines the text added or changed | I read each: amounts, times, byte positions, slot numbers and hashes. No id among them |
| Full ids on the line that no line defines | none in documents or Python. One old one in a Rust test, `ENGINE-SETTLE-07` in `tests/settle/index.rs`, which this step did not touch |
| Section references on new and changed lines | 180; all lead to a heading (one is flagged by my script because the document is named in the sentence before) |

Mutation kinds, draw concerns and ranks: the text adds none. World property W22, row X20 and section 11 of `proof-specs.md` stay as planned and occur once.

## 2. The merge

| What | Result |
|---|---|
| Requirement lines on the line | 2,912 of the card year: 2,777 of `0228d4dd` and 135 new. None missing, none extra, none twice (3,501 in all specs files, ids unique) |
| Markers | none changed: 2,015 `[x]`, 897 `[ ]` |
| Lines whose words differ from **both** parents | **none** |
| Old lines with other words than `0228d4dd` | 45, each word for word the year change's |
| Old line changed by `0228d4dd` alone | PROOF-1346, kept |
| Old lines changed by both sides since the common base | none |
| Rust, engine, conformance files | none differ from `0228d4dd` |

The page says that it changed no sentence of the documents. That agrees with my list.

## 3. Do the two texts agree?

Yes, apart from finding 1. What I compared:

- **Which versions.** Version 6 is in the table of rules §3: 5 to 6 yes, 4 to 6 no, above 6 not until that text offers it. By the five conditions the answer is right. Version 6 adds no slot. Its new fields are true at 0, except the network's request number, which has a rule of its own (levelling). No old value changes its meaning. It gives an outcome to all that version 5 leaves.
- **A run's version.** Version 6 says "a version for a whole run". The line now says that every process *under that manifest* applies it, and that a run with *one* manifest changes only from 4 to 5. Both fit two manifests.
- **`--apply-rules` and exit codes.** ENGINE-RUN-216 to -221, -233, -234 and PROOF-1325 (older) and ENGINE-RUN-242 (year change) all refuse with `CARD-E-VERSION`, 64. The new one is stricter for version 4 under a second manifest of version 5; the older lines permit nothing there, they only do not refuse. No code has two meanings.
- **Manifests.** WORLD-088, -091, -212, -214 and -222 now speak of ordinary manifests, and WORLD-554 to -558 and -571 of the second kind. No overlap.
- **`compare`.** PROOF-221 (ordinary) and -1436 (changed year) divide `--epochs all` cleanly; 0 is possible for a changed year.
- **The savepoint at the change** (the page's first question). PROOF-1342, -1343 and -1346 do not name it as an exception, but the paragraph at the head of `proof-specs.md` covers what is "evaluated in an image or printed of it", so it is judged as version 5: V13, no VS. PROOF-1348 and -1349 then fit. It would be clearer if -1341, -1344 and -1345 relied on the paragraph too, or all six said it; not needed.
- **The later change of version 6** (VS6 needs the output file). It fits: the second directory holds the outputs from the first record on.
- **Rows R4 and R6 of proof §13.2.** They do not contradict each other.
- **Lists of versions.** I read the 19 lists and 7 sentences that `joined_check.py` prints. None is wrong. My own search for "five versions", "1 to 5", "4 and 5" found none that is outdated.
- **Old lines ended by both texts.** Only WORLD-088 and -091 were changed by both at all. The year change was written on version 6's wording, and both changes stand.

## 4. The authors' checks on the joined tree

Run by me on the clone:

| Command | Result | As on the page |
|---|---|---|
| `change_docs.py lines` | 2,912 lines, 135, ok | yes |
| `change_docs.py bounded 0228d4dd` | 2,777, 45, ok | yes |
| `change_docs.py facts` | 131 places, 321, ok | yes |
| `change_docs.py planted` | 321 changed, 0 not noticed | yes |
| `change_check.py examples` | 33 of 33 in both models, 1,161 values | yes |
| `standin_docs.py lines` | 2,912 lines, 264, ok | yes |
| `standin_docs.py facts` | 428 places, 1,139, ok | yes |
| `standin_docs.py planted` | 1,139 changed, 0 not noticed | yes |
| `standin_check.py examples` | 72 of 72 in both models, 2,006 values | yes |
| `joined_check.py --landed 1,2,3,4,5,6 --read` | no errors, 19 and 7 | yes |

**What the added line `KEPT` hides.** Before, each script complained of any id above its own last one. Now it complains only up to the end of its block. The change was needed: the old test of version 6 reports 95 ids of the year change. I added stray lines to a copy, without a verb and marked `[x]`:

| Stray line | Version 6's check | The year change's check |
|---|---|---|
| PROOF-1380 (version 6's block) | noticed | not its own |
| PROOF-1447, SWITCH-094 (the year change's block) | not its own | noticed |
| PROOF-1451, PROOF-1993, WORLD-600, SWITCH-111, ENGINE-OPS-120 | **ok** | **ok** |
| STANDIN-092 | **ok** (complained before) | **ok** |

So the checks do not pass because they read less of their own text. "Twice", "cited and not there", "missing" and the names of networks are still tested over the whole tree. But **a line in a block whose text has not landed is seen by nobody**: no form test, no owner. `joined_check.py` does not look for it either. Today there is none, as my count shows (2,777 + 135 = 2,912). *Smallest change, once for all steps:* let `joined_check.py --landed` report every id that lies in no landed block of `id-plan.json`.

`change_docs.py bounded` tests the whole tree against one fixed list. It is right today and will fail from step 7 on, for every line that version 7 adds or rewords. Run it against the commits of this step only.

## 5. What step 7 will meet that its row does not name

From ten minutes with `cc/v7-text` at `de7851bc`.

1. **Lines of version 6 that say "6 or higher" and are false at 7.** Version 7 never saw them, so there is no conflict mark. Each has to end at 6, or make room for version 7:

   | Line of version 6 | Says | Version 7 says |
   |---|---|---|
   | STANDIN-016, -017 | bytes 80 to 127 of a clearing are zero, else it is rejected | bytes 80 and 81 carry the part and "more to come" (LIFE-044 to -046) |
   | STANDIN-018 | any kind but 1 to 7 is rejected | kind 8 is a reversal (LIFE-041, -050) |
   | STANDIN-027 | bits 3 to 7 of `legs` are zero | bits 3, 4 and 5 are used (LIFE-055) |
   | STANDIN-057 | a clearing writes bytes 0 and 16 to 23 | also 24 to 27, and a reversal 0 and 28 to 31 (LIFE-070) |
   | STANDIN-079 (V8), -081 (V11), and -086, PROOF-1345, which ask for these forms | an open hold is the whole requested amount; over-cleared means above that amount | a hold is what is left after parts and reversals; the measure is what the approval stands at (LIFE-099, -101) |
   | ENGINE-OPS-096 | the first operator judges every record but an advice and an answer time as at version 5 | not a clearing with a part, nor a reversal (OPS-079 there) |
   | ENGINE-TICK-039, -045 | settlement does what the texts up to version 6 prescribe; without stand-in, what it does at version 5 | five rules in place of two (TICK-039 there) |

   STANDIN-065, -066 and -085 need a look for the same reason: "posted in full", the new state `REVERSED`, and flags. The list is by reading and may not be complete. There are 85 lines "6 or higher" in `stand-in-specs.md`, and more in the engine and proof leaves.
2. **The check of version 6 forbids the repair of item 1.** `standin_docs.py lines` demands "6 or higher" in nearly every STANDIN line and complains of "`R` is 6" alone. I ended STANDIN-018 at 6 in a copy: it fails twice. Its table `OTHER` and that test have to change in the same commit.
3. **The head of `approval-parts-specs.md`** says that every line of three older specs files holds beside it. `stand-in-specs.md` is not among them and has to be.
4. **WORLD-088 and -091** are the only old lines that the year change and version 7 both reworded. The result needs "an ordinary" from the year change and the 7 from version 7. Losing "ordinary" would bring back the contradiction that the year change's inspection called blocking.
5. **Rules design line 25** (finding 1) is the same on version 7's branch.
6. **`decisions/year-change.md`, *Later areas***, speaks of reversal as planned. The answer "no" agrees with version 7's text. After the step the reason can cite the text. And since version 7 will stand on 6, the pair to refuse is 6 to 7; the lines of the year change already refuse it.

## Not verified

- No Rust test was run or read for results.
- Stream comparisons, `misreadings`, `raised`, `every`, `tables`, `vectors` and the two generators (`change_world.py`, `standin_world.py`) were not run on their own; the page's results for them are the joining agent's. `facts` uses the generators.
- I read in full the rules design of the year change and every line and passage that it added or changed in the shared files. Of version 6 I read the lines on versions, refusals, manifests, settlement and invariants, and sections 9 to 17 of its design. I did not read all worked examples, nor judge again whether the rules are good; two inspections did.
- The list for step 7 comes from reading and not from a trial merge.
