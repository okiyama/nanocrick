# Inspection A: lane `oracle-year`, `cc/m-oracle-year` at `af3a82e`

Delta: `proof-design.md` §3 (table), §9.2, §13.1, §13.2, §14, Decisions, §16; `proof-specs.md` `NC-GYM-CARD-PROOF-925` to `934`.

**Counts.** 10 new lines, 0 reworded. BLOCKING 6. NON-BLOCKING 13. FORKS 5.
`NC-GYM-CARD-PROOF-234` (last barrier of `slice` at `release`) is consistent with the delta: the new `slice` cases at that scale have other seeds, and 235 covers the set's own seed at `long`.
367 and 32 are right: `D + 1` CHECKPOINTs (world §5) for 366 and 31 days.

## BLOCKING

**B1. No line makes the suite compare the two outputs, or the header with the oracle.** 925 to 928 say only "shall compare every barrier of". 931 mentions "the run whose sinks it compares" as if a line required that comparison. The lines that do require it (219 sinks, 739 offsets, 736 barrier timestamp) all have `card-year compare` as their subject; for the suite, the sinks are named only for the payment cases and `calendar` (607, 612). The design does want it ("the run whose outputs are compared").
- Passes while broken: a suite that compares slots only and never opens egress or DLQ meets 925 to 934. A pipeline that writes a wrong egress record goes unseen.
- Fix: one line: "When `card-year attack oracle` compares every barrier of a stream made with the parameters of `year` or `slice`, it shall also compare both sinks of the first run with the oracle's over their whole length, and at each barrier the three offsets and the barrier timestamp in the image's header with the oracle's, and fail the case at a difference" (better as two lines).

**B2. Only one of the attack's assertions has a line that shows it can fail.** 934 does this for the slots. None does for:
- the sinks (477 is about `card-year compare` on files, not the suite);
- the header check of 931;
- the count of savepoints of 932;
- offsets and timestamp (see B1).

The design names a defective subject only for the slots ("A defect that passes"). For 932 a subject is not even obvious: a stream "made with the parameters of `slice`" always has 32 savepoints, so the condition cannot be met through the command.
- Fix: three lines in the style of 230 and 477, "When a test gives the suite ...": (a) a pipeline that changes one egress record, and one that changes one DLQ record; (b) a pipeline whose second run commits a different header at one epoch; (c) a case with the set's required number and a stream one day shorter. Each must fail, naming the place or both numbers.

**B3. 930 does not bound memory, which is its purpose.** "at most one savepoint image that the pipeline has committed shall wait to be compared." The design's reason is that the images of a year fit in no memory. 930 counts only *waiting* images. These pass it:
- a first run that keeps all 367 images, since none waits to be compared (the design says it "keeps the header of each commit", but no line does);
- a second run that keeps every image *after* comparing it.
- Fix: count what is held: "a case shall hold in memory at most K savepoint images at any time, those of the pipeline's own savepoint pair included", with K stated. See fork F1 for K.

**B4. 932 contradicts the older line 524, and the design uses "floor" in both senses.**
- 524: "Where `--case ID` is given, `card-year attack` shall run only the case with that id and apply no floor and no landed count of other cases." §2 agrees: "`--case` runs one case of one suite, without floors".
- 932: "... then it shall fail the case and name both numbers, also where `--case` is given." The design calls this number "a floor of its own", and X13 "a floor of savepoints".
- Someone who reads 524 alone builds `--case year` without the check.
- Fix: call it "the required number of savepoints" in §9.2 and X13, never a floor. Add to 524 "; the number of savepoints that 932 requires still holds".

**B5. 929 cannot be met as written; it contradicts older lines.** "it shall write no file but the ingress and the manifest of that stream."
- `NC-GYM-CARD-WORLD-079` and `-081` require the generator to write `ingress.bin.tmp` and `ingress.manifest.tmp` first.
- 748 requires `target/tmp/attack-oracle.lock`. 607 runs `card-year run`, which writes files, in the same suite and on the same pool. `--record` writes `RESULTS.md`.
- The subject is the whole suite, not the case. A test that watches writes fails a correct program; one that lists the directory at the end misses a scratch file that was made and removed (the thing the line is meant to forbid).
- Fix: "a case ... shall create in its scratch directory no file other than `ingress.bin`, `ingress.manifest` and their temporary files, and its pipeline runs shall use storage and sinks in memory".

**B6. The defect described in "A defect that passes" is, as written, usually invisible.** "changes one byte of a cut statement at one TICK in the middle of the stream and puts it back at the next ... The case has to fail".
- `year` and `slice` settle hourly and have a CHECKPOINT only after the TICK of 00:00 UTC (world §5; rules §9). A change made at any of the other 23 TICKs of a day is gone before a commit, no image holds it, and the suite rightly passes. The sentence is true only for the TICK of 00:00 UTC.
- 934 itself is worded correctly ("at one barrier"); the design contradicts it.
- Fix: "at the TICK of one 00:00 UTC in the middle of the stream, directly before the CHECKPOINT, and puts it back at the next TICK". Add the consequence to §13.2 (N1).

## NON-BLOCKING

- **N1. Claims, not covered and not said (check 7).**
  - State *between* savepoints: 23 of 24 settlement steps of a day are followed by no comparison, so a slot error that is repaired before midnight and touches no output passes. No row says so.
  - The topology: the text does not say which partition, batch and ring the two runs use, nor that the year is compared in one topology only.
- **N2. A wrong `state_root` that both runs share is not noticed.** 931 compares run 2 with run 1, and the slots are compared with the oracle; nothing recomputes the root or the CRCs of an image handed over in memory. An engine that commits right slots under a wrong root, the same way twice, passes. Either require a valid image before the slots are compared, or say that this suite does not judge it.
- **N3. Row "Engine and oracle agree for every seed".** "All of them draw from the same parameters" is false across sets (`year`, `slice`, `golden` and `payments` differ); meant is "within a set". The row does not say that most of these seeds run at `long` only. "the seeds of §3": §3 gives counts and no seeds.
- **N4. Row "The invariants hold at every barrier of `year`".** "reaches every one of them" can be read as every invariant. Say "every one of these barriers".
- **N5. §9.2 gives one reason for both sets.** "so large ... that no run can keep all its images" holds for `year`. For `slice` (259,001 slots, 32 images, about 530 MB) it does not. Say that `slice` takes the same path so that it is exercised at `release`, if that is the reason.
- **N6. Coverage, design without a line:** the fixed seeds; the case id that ends in the seed (`year-seed-9001`); a refused seed is a failed case (738 covers it only by inference); cases of `year` are handed out first (order only, no observable result; it can stay without a line); the second run waits until its image is taken.
- **N7. 926 and 927, "other seeds".** Not said that they differ from each other as well as from the set's own. Add "and from each other". Same wording in the older 236 and 606.
- **N8. 925 to 927 do not name the rules version.** 622 does ("at rules version 2"). The version decides which bytes are reserved and whether payments are tested.
- **N9. 932 fails on fewer savepoints only.** 368, or one epoch counted twice, passes. "Other than 367 distinct epoch ids" is stricter at no cost. The seeds of `payments` and `golden` have no such number, so a stream there that came out short stays unseen.
- **N10. 934, "the field".** For a reserved byte there is none; 565 has the rule for `card-year compare`. Cite it, or say "the field, or the byte where it is reserved".
- **N11. Compound lines.** 931 joins the source of the images with the header check; a test can pass one half. 932 joins the failure with the message.
- **N12. Where the tests run.** `year` and `slice` at every barrier exist at `release` and `long` only, so 929 to 934 have no subject at `fast`, in the gate `cargo test`. The delta does not say whether the self-tests use a short stream through the same path or stand under `scale_release`. See F4.
- **N13. `gym/card-year/README.md` line 154** (outside `docs`) says of `kills` that it compares the year "with the oracle at its last savepoint only". Still true of `kills`, but a reader will take it for the whole suite.

Fresh-author test: no narration of change, no reference to a session, no measured number in a line, no requirement that stands only in the design apart from N6. Form and ids: in range, unique, house form. No real bank or brand.

## FORKS

- **F1. How many images may exist (930).** (a) One besides the savepoint pair, the one being compared included: the pipeline stands still until the comparison is done. (b) One being compared and one more waiting: "waits until the image is taken" lets the run go on once the first is handed over. They differ at every barrier whose comparison takes longer than a day of the stream: one image of 132 MB more per case.
- **F2. Which cases print their count (933).** The line: "each case over a fixture or a world parameter set". The design: "for every case". They differ for P0 to P21, the rejected cases and `calendar`; and it is open whether `golden-seed-9001` or `year-seed-9001` is "over" a fixture or set.
- **F3. A case that stops at its first difference (932 with 225).** (a) The count check applies too, and the report also says "compared 180 of 367". (b) It applies only to a case that found no difference. They differ in the report of every failing case, that of 934 included.
- **F4. Subject of the test for 934.** (a) A pipeline over the whole of `slice` or `year`, in the release tier. (b) A short stream through the same function, in the fast tier. They differ in whether the merge gate notices that the comparison lost this ability.
- **F5. An epoch that only one of the two runs committed (931).** (a) A header difference: the case fails and names the epoch. (b) Left to the count of 932, which names two numbers and no epoch. Input: a first run that commits 366 epochs and a second that commits 367; under (b) 367 are compared and the case passes.

## Where I looked hardest, and what I did not check

Hardest: which defects each assertion would miss (B1 to B3, B6, N2), and the older lines about `--case`, files and `compare`.
I read §1 to §4, §5.5, §9.2, the start of §9.3, §12 to §15 (some long rows of §13.2 cut short), and the lines about the oracle, scales, floors and scratch. I searched the world and rules leaves for the terms involved and did not read them whole. I did not read §6 to §8, §10, §11.1 and §11.2, nor most of the Decisions table beyond the delta.
A search for seeds also printed some lines of `compare.rs` and its tests; no finding rests on them. I ran nothing. Whether the chosen seeds generate, and whether three years fit the memory and the two hours of the long tier, is not checked.
