# Inspection A: the proof leaf's part of rules version 3 (late fee)

Delta `26409af..272c1fc`, `docs/intent/gym/card-year/proof`. The branch moved to `1999de9` while I read (rules, engine and world only; the proof files are unchanged). Upstream was read partly before and partly after that commit; where it matters I say so.

## Counts

- 47 new lines (1050 to 1096), 22 widened. Ids unique and in range.
- **Blocking: 2.** Non-blocking: 15. Forks: 3.
- Arithmetic: a day-by-day model of my own agrees with the fees and balances of F0, F2 and F3, with the whole table of `calendar-fees` (28 cycle days, accounts on time, late and short) and with the V24 image of 1062. The planted values of 1061 were checked by reading. All right.

## BLOCKING

**B1. `PROOF-666` was not widened and forbids version 3.** The line, still `[x]`: "If the manifest that `card-year run`, `card-year compare`, `card-year report` or `card-year check` reads ... has a `rules_version` other than 1 and 2 ... then the command shall exit 65 with the code name `CARD-E-MANIFEST`". Design §2 says "other than 1, 2 and 3", and 575, 582, 1052, 1055, 1056, 1068 and every suite line need version 3 to run. Its present tests may also use 3 as the unknown version. Fix: "other than 1, 2 and 3", marker `[ ]`; add to it, or to a line of its own, the design's new case that a reader stopping first at a fee amount line still gives this refusal.

**B2. 1070 cannot be met as written for the pipeline, and what it covers is open.** "it shall require of the pipeline and of the oracle, each by itself, every slot value that the section states for the example". The section states values at moments without a barrier (F9: after the TICK of 25 January 01:00), where the pipeline has no image. The rule that settles it stands only in design §9.4 ("read from the oracle directly after the TICK named, and from the pipeline at the next barrier unless a later record has changed it by then"). The extent is open too: §10.3 also states values in general sentences (`open_to_buy` "after every step", `cut_day`, `purchases` 0 on later statements). 1072 changes only values that the attack already lists, so a value left out of the constants is never missed. Fix: put the reading moment into 1070, and say whether the general bullets of §10.3 and `open_to_buy` belong to the values.

## NON-BLOCKING (NB1 to NB5 before tests are written)

**NB1. A wrong late fee that every check of this leaf lets through** (question 1). Take the cap from the low 16 bits of `minimum_due` (`min(amount, minimum_due as u16)`; the fee fields are `u16`). It is wrong only for a minimum of 65,536 cents or more. The greatest in the fee cases is about 10,200, in `calendar-fees` 5,126, and in `fees` it stays near 1% of a limit of at most 4,000,000. With one purchase of 6,553,600, under a limit that allows it, and no payment the rule charges 3,000 and then 4,100; the wrong program charges nothing. If only the pipeline has the error, no stream shows it to the oracle, V24 or V25; no mutant names it. `ENGINE-TICK-027` as of `1999de9` tests it on a hand-built table (its earlier value 4,294,967,295 could not: its low 16 bits are 65,535). The oracle has no such line that I found. The same holds for an amount read as a signed 16-bit number: no stream of this leaf has an amount above 4,100. Fix: one case with a purchase of 6,553,600 and one with an amount of 65,535, or a row in §13.2 like the one on the upper bound of the minimum.

**NB2. 1089 does not test the slot that the mutant leaves.** It gives the check `cycle_late_fee` 3,000 and `posted_balance` 610,100. The handler with a memory (1095) forgets at each restart, charges 3,000 on 25 January and again on 25 February, then 4,100 on 25 March: its last slot has `cycle_late_fee` **4,100**, which is right, and 610,100. A check that reads `cycle_late_fee` alone passes 1089 and misses that mutant; only the comparison of 1087 or with the reference would catch it. Fix: two subjects, each with one field wrong, one of them (4,100, 610,100).

**NB3. A year-to-date total summed over all accounts passes.** 1074 checks totals only where §10.3 states one, and F16, the only case with two open accounts, states none. §13.2 admits the gap in general, not this defect. Fix: a total for both accounts of F16 (S1: 3,000 and 0) and a mutant.

**NB4. Nothing shows that the text of a version 2 run is unchanged** (question 2). I found no widened line that demands another text at version 2: 004, 579, 580, 582 to 584 and 586 to 591 reduce to their old wording there, and 1057 to 1059 keep bytes 58 to 59 and 42 to 43 reserved. But the guard is only 1054 and 1057, "names no late fee", and 757, which pins the digest of `payments`. A changed separator, order or label at version 2 fails no test; 639 forbids a committed text; §13.2 has a row for texts of version 1 and none for version 2. 1054 also omits `report decisions`. Fix: a row in §13.2, or an exact text of one version 2 statement line and of the lines `rules`, `payments`, `minimums` held in a test.

**NB5. No floor says that `hostile-fees` touches a fee.** §13.1 names it as an attack on the late fee claim. `hostile-payments` has 635 and 636; `hostile-fees` has nothing, and each kind is applied once among 48 accounts. All mutations can miss every payment that decides a due test, and the suite passes. Fix: a line that at least one `late_fee` differs between the exports of `fees` and `hostile-fees`, or strike it from §13.1.

**NB6. Counts** (question 4). `PROOF-458` and 142 take floors from what the suite has to make, which covers 1063, 1069, 1083 and 1090. But the number of fee streams is written nowhere: a case left out of the list lowers the floor with it. I count 23 streams (F0 with F1 one; F7, F9 and F10 two each). Fix: the literal in 1069.

**NB7. Assertions with no line that shows them able to fail:** 1073 (no violation in a fee case; 1064 is about the suite `invariants`); 1087 (the comparison of the killed run with the oracle, since 1088 or the comparison with the reference may fail first on the mutant). 1082 does not say that each of pipeline and oracle must be shown to fail, as 1072 does.

**NB8. Not attacked at version 3** (question 3). The row "`sim`, `power`, `barriers`, `engine` and `external` run no version-3 stream" is in §13.2 in plain words, and so are seeded kills, the full-size year and the wrong mark with its fee. Missing: at `fast`, the merge gate, `matrix` and `determinism` run no version 3 stream either. That stands only in the table of §3 and under Decisions. Add it to the row.

**NB9. Design text without a line.** (a) `--rules-version 3` without an amount: 1051 speaks of `generate` only, §2 of a run too. (b) `report summary` prints the line `fees` (§4); 1055 covers `run` only. (c) The fixed plans over the stream of F0 (§3) rest on 459, "each of its streams", and no line makes F0 one of them. (d) "Whoever writes the oracle works from the text ... alone" (§9.1) is a rule for people; fine without a line.

**NB10. The kill report and version 3.** 724 prints counts "for the streams of that version alone", marked `rules version 2:`. §1.1 says that what is said of version 2 holds for version 3. Whether kills over F0 appear on those lines, on lines of their own or nowhere is open (fork 2).

**NB11. 1071** ("shall be constants of the attack, taken neither from the oracle nor from the code of the pipeline") has no test that fails when it is broken, except a scan of the source. 1072 covers part of it. Name the scan or move the sentence to the design.

**NB12. Compound lines a test could half pass:** 1069 (sinks, slots, every variant), 1078, 1081 (two comparisons, two programs), 1060. 1081 gives no fee amounts for F8 at version 3; say "with those of §10.3".

**NB13. Context-free reading.** 1052 to 1055 lean on forms in §2 and §4, as older lines do. 1058, 1061 and 1062: only 1058 says that the image is judged without an earlier one; say it in all three. The table of planted fees gives days without a year.

**NB14. Fresh-author test.** §8: "The same holds between versions 2 and 3" stands after a paragraph on clean barriers, so "the same" has lost its referent; move it under **Rules version 1**. Decisions: "The two sides of a charge are what is new" should read "are what the late fee adds".

**NB15. Outside the delta.** The parent's §5 still says of the statement "no interest and no fees", and `gym/card-year/README.md` lists fees among rules that do not exist.

## FORKS

1. **1070, extent.** Reading A: only the tables and the values each case names. Reading B: the general bullets of §10.3 as well. They differ for a pipeline and an oracle that share an error in `open_to_buy` after a fee in F4: A passes, B fails.
2. **724 over F0.** Reading A: version 3 kills count under `rules version 2:` (§1.1). Reading B: they do not ("of that version alone"). They differ on any run of `attack kills`: the class `tick` has two more landed kills under A.
3. **1050 on a directory that exists.** `card-year run --dir D --late-fee-first 2000`, where D holds a version 3 stream and no `--rules-version` is given. Reading A: "the parameters" are those the flags name, `slice` at version 1, so 64. Reading B: those of the manifest, so the flags are compared with it and the result is 65. 654 has the same doubt for payment settings.

## Where I looked hardest, and what I did not check

Hardest: which wrong fees pass (each mutant of §11.2 was traced by hand through the case named for it, and each does fail there); the epochs, survivors and end state of `F0-aimed`; the planted images; older lines that name versions.

Not checked: that every mutation kind finds a target in `fees`; that `fees` meets its floor (world leaf, inspected elsewhere); running times; the code, beyond a few searches. The claim in NB1 about `fees` rests on its limits and sparse purchases, not on a generated stream.
