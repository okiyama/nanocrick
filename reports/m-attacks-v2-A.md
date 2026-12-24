# Inspection of the delta of lane `attacks-v2` (`cc/m-attacks-v2`, `74d46be`)

Counts: 13 requirement lines read (10 new, 3 reworded). **7 BLOCKING, 14 NON-BLOCKING, 3 FORKS.** Ids and form: in range, unique, house form, no brand; no finding.
`P-nnn` is `NC-GYM-CARD-PROOF-nnn`. "Design" is `proof-design.md`. "Model" is a simulation I wrote (last section): it is no measurement of the program.

## BLOCKING

**B1. No line requires that any new assertion be shown able to fail (check 6).** `proof-specs.md`, P-915 to P-924. The specs file has such lines for other parts ("a test shall change one field ... and require the invariant checker to report that invariant", P-201); this delta has none. Without them:

| Assertion | A defect it does not notice as specified | Floor when nothing ran | Line that makes someone show it can fail |
|---|---|---|---|
| 915/916 restore cut short | every such kill lands before the binary has opened a file | 916 | none |
| 917 same epoch after it | the cut restore destroys the *older* image, or alters a sink (the finishing digest sees the second, nothing sees the first) | design only (N5) | none |
| 918 nothing skipped | the "what happened" count is raised in the same branch as the check, so both miss the same life | is itself the floor | none |
| 919 shares | planned kills that check little, made up by the `-restore` runs (B5) | is itself the floor | none |
| 920 `n13-skip` | a guard that lets it pass is held by 653, but no line says 653 is evaluated on this image | general, P-458 | none |
| 921 `n13-repeat` | as 920 | P-458 | none |
| 922 `n1-payment` | ledgers wrong in any way at all: "differ" is enough (N7) | P-458 | none |
| 923 `n8-payment` | an export that lacks more than this payment (330 with the oracle would see it, if made here) | P-458 | none |

Fix: lines of the form "When [doctored run / engine double / guard double], a test shall require that `attack external` / `attack engine` fails and names the assertion", one each for 917, each part of 918 and of 919, 920 to 923, and for the guard (304, 653) on a version-2 image; and that 916's failure names the run.

**B2. P-916 contradicts P-362 on when a restore run gives up.** Design: the run "plans a single thing", its kills are "not planned ones, except for the one that cuts the restore short", and "The run fails after 100 draws". P-362, unchanged and about every "run of `card-year attack external`": "has drawn ten times its planned number of kills without landing the planned number, then the suite shall fail", which is 10 draws for one planned kill. P-916: 100. In the model sound restore runs need up to 29 draws, so the reading of 362 fails sound suites. P-367 ("When the planned kills of a run ... have landed") has the same doubt. Fix: limit 362 and 366 to "a run with 10 planned kills"; say in 367 or in a line of its own that the restore run also ends with a finishing life and the reference digest.

**B3. P-922 contradicts the older P-497.** P-497: "When a savepoint was resumed in a raw run over an edited stream that differs from the first only in amounts, `card-year attack engine` shall require outputs that differ from those of either stream alone." Its condition holds for `n1-payment`; P-922 there requires "both sinks to equal those of the edited stream alone". The present code reads "outputs" as the two sinks (`engine_attacks/cases.rs`, `wrong_stream`), so one of the two must fail. Fix: 497 gets "in the amounts of authorizations and clearings", or "egress, DLQ and slots taken together".

**B4. The halving of the delays has no line, and the suite depends on it.** Design §5.7: "each draw against a life that starts from an image has half the bound of the one before", "the next draws have the whole bound again until there is an image; the halving then goes on where it was". P-915 says only "goes on killing lives until"; P-360 asks for any delay below the uninterrupted duration. An implementer who draws over the whole length meets 915, 916 and 360, and his suite can fail on a slow disk for no reason, which is what the design wants to prevent. Fix: one line for the halving, one for the return to the whole bound and where the halving resumes.

**B5. P-919 does not say which checks count, and one reading defeats the floor.** "compared, over its streams of one rules version, fewer resume points than a quarter of the kills planned for its two runs of 10 kills". Design: kills of the `-restore` runs "add nothing to these shares. The checks made in them do count." So the target is taken from the planned runs and the count from all runs. On a slow disk the restore runs need many halvings and make a check after each: in the model, with a restore of 0.1% of the run, they reach the resume floor alone in over 99% of passes, and the first-epoch floor in 82% (version 1) and 70% (version 2). The floor then says nothing about the 40 or 60 planned kills, in exactly the case rule 2 is for. Fix: count only the runs with planned kills, and say so in 919.

**B6. The first-epoch share of version 2 (15 of 60) can fail a sound suite on a fast machine; the design says no floor depends on speed.** Design: "only the build and so the speed differ, and no floor rests on either", against its own Decisions row "Where kills land depends on the machine". A life killed before its `life` line, or after its last commit (export and digest), gives no first epoch. In the model (S = share of a run before the `life` line, E = share after the last commit):

| S, E | sound pass below the version-2 first-epoch floor | version-1 first-epoch floor |
|---|---|---|
| 0.2, 0.2 and less | 0% | 0% |
| 0.3, 0.3 | 0.6% | 0% |
| 0.4, 0.3 | 7% | 0.2% |
| 0.5, 0.3 | 39% | 1% |
| 0.6, 0.3 | 92% | 9% |

The resume floor never failed; the header floor failed in at most 1.3%. A slow machine is safe. Whether S + E gets that large (small streams, no-cost syncs, a debug build) is **not known to me**; the design names the effect only for the resume point ("In a short run over a fast disk that part of a life is large"). Fix: state the S and E up to which the floors hold and measure them once, or make the first-epoch share relative to the lives that could commit (survivor below the last epoch and restore complete). Delete "no floor rests on either".

**B7. P-920 to P-923 do not name the stream and the image, and P-920 is false for most.** "over a version-2 stream ... moved to directly after the next PAYMENT ... and the account's next statement marked past due" holds only where that payment alone meets the minimum of a due test still to come: P1 with the image of epoch 24. On `payments`, or on P1 with a later image, it is false. P-924 gives "P1 and P2" as bases and does not say which case takes which; the five cases, their ids (`n1-payment` ...), the further payments and the epochs (24, 25) stand in the design only, so nothing requires that the five cases exist. Fix: name case, stream and epoch in each of 920 to 923, and add a line that lists the five cases.

## The two questions of the dispatch, and the reasons for cases not made

**"A kill in a restore".** The line says it plainly: P-915 to P-917 say "before that life recorded the end of its restore", not "in the restore". §5.7 and the §13.2 row state what is not known ("which part of that life it met is open"). Two gaps: N3 and N4.

**Reasons "from reading only"**, held against `crates/nanocrick-core` and `start`:

| Row | Sound? |
|---|---|
| N3 | The decision, yes. But after a forged CHECKPOINT in the middle, later payments reach no image and no sink; the reason is silent on that. It is the effect of `n8-payment` |
| **N4** | **No, for (b).** "without images the engine starts from an empty table, whatever the lost one held" is true and beside the point. With the ingress before the cursor gone, P-317 sees the loss in egress; if only payments were lost, both sinks would be right and the table alone wrong. That is the section's own test for making a row again |
| N5, N7, N8(b), N10, N12 | Yes. N10 also loses payments unseen by the sinks; `RecordsRead` does not depend on that |
| N6 | Conclusion yes, words no: "before a slot is read" is wrong. Restore hashes every slot of both images to validate them and compares the size afterwards (`savepoint.rs`, `open_migrating_with`) |
| N9 | Yes for (a). For (b) the reason stops short: a payment waiting at the ignored TICK is credited one step later. P8 and P21 cover that and should be named |
| N11 | Incomplete: "two bare processes damage the sinks" is not shown to be all they damage. Both also write `sp.a` and `sp.b`. `BREAKS.md` B-001 records "the state is correct"; cite it |

## NON-BLOCKING

- **N1. N4(b)**: make it again on a stream whose prefix holds payments only, or give the true reason (the guard reads `epochs.tsv` and no slot; `n13-skip` shows the same unseen loss).
- **N2. N13(a) on a version-2 table** is neither made nor in the list "Not made again". The §13.2 row "N3 to N7 and N9 to N12" also leaves out N8(b), N13(a) and the two halves of N2 that §10.1 lists.
- **N3. X13 claims more than §5.7**: "until a kill has cut a restore short" as prevention of "all meet lives that are past their restore". By §5.7 the kill may precede any restore call. Add "or the start before it", and point to §13.2.
- **N4.** The §13.2 row says the kill "came before the end of a restore"; add that it may have come before the program opened a file, and that the report cannot say how many did.
- **N5. No line for the unconditional floors** of the restore runs ("a restore cut short and its survivor unchanged, once for each run `<stream>-restore`; the reference digest, once for each run of either kind"), for the case id `<stream>-restore`, or for "the sum over both rules versions" in `scale.rs` (§15). P-458 covers the first only in general.
- **N6. P-918 and P-919 each hold three requirements**; a test of one part passes for the line. Split them, or require a test for each part (B1).
- **N7. P-922 is weaker than its design row** ("with what the oracle predicts for the first stream up to the cursor continued by the second"). P-305 covers that if it is evaluated here; say so.
- **N8. P-495 leaves altered payment streams without a line**: narrowed to "every altered stream of a fixture", while §10.1 says those of P1 and P2 are "edits of an empty stream, with the counts of the file".
- **N9. "a further run" (P-916) cannot be read alone.** Say "the run `<stream>-restore`, which plans one kill that ...". P-919's "these streams", "these kills" and "those planned" need the same care.
- **N10. Claims row R8**: "`card-year run` refuses an image that would lose, repeat or import a payment". By `n13-repeat` the raw engine repeats nothing ("it has no effect the second time"). Also, both moved images are refused for epoch 0 alone; the row should say that the moved offset is not what is noticed.
- **N11. `n8-payment`**: "here nothing the run leaves shows that a record was lost" is too strong: the export's ingress offset is below the length of the stream. Say "neither sink shows".
- **N12. Rule 1's scope**: design "both for each rules version by itself"; P-918 "a run". The line is stricter and implies the design, but the texts should agree.
- **N13. X14**: "the sinks, in which a payment never stands" is false for a dead-lettered payment, the subject of `n2-payment`, which reads the DLQ and no ledger. Say "an accepted payment".
- **N14. Budget**: the suite grows from 4 to 15 runs and from 40 to 100 planned kills, one life at a time. §15 keeps 2 hours for `long` and does not mention it.

Fresh-author test: no narration of change found. No measured number in a requirement line.

## FORKS

- **F1. P-919, whose checks count.** (a) all runs over the version's streams, `-restore` included; (b) only the two runs with 10 planned kills. Differ on: 9 resume points from planned runs and 6 from restore runs over version 2: (a) passes, (b) fails.
- **F2. P-919, first epochs over `dense`.** (a) `dense` is left out of the target only, and its first epochs count; (b) it is left out of both ("it is not counted on"). Differ on: 3 from `hostile` and 2 from `dense`: (a) passes, (b) fails.
- **F3. P-918 with `--case`.** (a) It is a check of the run and applies; (b) it stands under "Floors", and P-524 applies "no floor" with `--case`. Differ on: `attack external --case payments-1` with one resume check left out: (a) exit 1, (b) exit 0.

## Where I looked hardest, and what I did not check

Hardest: the floors, the interplay of 359 to 369 with 915 to 919, 304/305/497 against 922, and the reasons in §10.1 (read against `restore.rs`, `savepoint.rs` and the engine leaf's §5.4). I went beyond the documents into the code for those reasons, for 497 and for how `external.rs` counts.

The model: `/tmp/claude-1000/s/284837932927/scratchpad/sim.py`, 4,000 passes for each setting; 31 epochs for `hostile`, 4 for `dense`, 91 for each payment world and 122 for `calendar` (31, 91 and 122 are my estimates); commits evenly spaced, no load, no jitter. Its percentages show a direction, not a rate to expect.

Not checked: nothing of the program was built or run, so S and E are not measured; the hand values of `n1-payment` and `n13-skip` only against the text of P0 to P2; the raw outcome of `n13-repeat` only by reading; whether `mutants` should gain an entry; `rules-specs.md` beyond the payment intake rule.
