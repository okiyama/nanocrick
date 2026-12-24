# Inspection: lane sim-v2, documents at b1d9685

Delta: `proof-design.md` (§3 table, §6, §6.4 to §6.6, §13, §14, §15, Decisions) and `proof-specs.md` (20 new lines 870 to 889; reworded 514, 772, 776, 845).
Short ids below mean `NC-GYM-CARD-PROOF-…`. Documents only; no code read, nothing run.

**Counts:** 7 blocking, 13 non-blocking, 5 forks. Ids: all in range, unique, house form kept; no real party named.

## Blocking

**B1. No requirement line makes anyone show that the new assertions can fail.**
§6.6 *Shown able to fail* ("Tests run the version-2 cases with a defective restart … Both suites must fail and name the assertion and the case") has no line in 870 to 889. Nothing, in design or lines, asks for a defective subject for:
- the second cut: 883 (epoch of the third run), 884 (landing), 885 (count), 886 (what the recovery found);
- the counts and floors 876, 877, 878, 879;
- the skipped-invariant failure 889. The Decisions table itself names the defect it is for ("a judge that is no longer handed the earlier image or the notes").

Fix: one line for each of the two defective restarts, giving the bytes changed (32 to 39 and 48 to 56, or 32 to 37), the suites and the assertion that must be named. One line for a second-cut defect; the natural one is an engine whose first commit after a restart does not sync the DLQ (`BREAKS.md` B-042). One line each for a sweep without its version-2 streams and for a judge handed no earlier image or no ingress notes.

**B2. The partition of a run that is cut a second time is contradictory, and at `long` undefined.**
- 845 (reworded) and §6.4: the run is made "in the partition with number `k mod 4`"; for the second cut, "in the partition with the number of the second call modulo 4".
- 270 (older, binding on both suites): "When [they] restart a run after a fault, they shall use another partition than the run before the fault."

The run cut second is itself a restart after the first cut. With first cut `k` and second cut `j`, whenever `k ≡ j (mod 4)`, a quarter of all pairs, the two lines cannot both hold.
At `long`, 845 does not apply and 887 speaks only of cutting "once", so no line gives the partition of either cut run. §13.2 states a partition for the second; no line carries it.
Fix: one line that gives the partitions of the first, second and third run of a twice-cut case at every scale, for example second = `j mod 4`, first = the next one after it, third = another than the second.

**B3. A second cut need not lose anything, and no count would show it.**
776 counts losses of "its sweep", and 514 sets the second cuts apart from the sweep. 886 asks only what the recovery *found*, that is, what the first cut did. 884 asks only that the same calls were made.
Defect that passes: the model rebuilt for the recovery treats every effect as durable at once. Then every second cut is a plain crash, and 880 to 886 are all met. 775 does not help: "nothing kept" leaves what was durable, which is everything.
The dead letters are the case that matters, and they can be absent. 886 accepts "a sink", so egress alone satisfies it. Over `short-payments` at `fast` the first cuts are in epochs 2 and 25; the only dead letter lies in the interval of epoch 11. So no recovery there cuts or writes one, and the reason §6.4 gives for the stream ("which have dead letters") does not hold at that scale.
Fix: a line that prints, and fails at 0, for each rules version, the second cuts that lost image content, that lost the cutting of a sink's tail, and that lost an egress record and a DLQ record the recovery pushed. Ask 886 for each sink. At `fast`, add the commit at position 3 (id 11) as a first cut for `short-payments`, or say in §13.2 that dead letters are not at stake there.

**B4. The plan of the second cuts is checked only against itself.**
885 compares the cases with "the sum, over the first cuts, of the number of calls …". Nothing checks which first cuts were made, nor that the noted recovery is complete.
Defects that pass: the first cuts leave out the middle epoch, or stop after the DLQ sync; the end of the "first commit" is recognised at its first write, so every recovery is short. Plan and count shrink together. §6.5 says why this matters ("cases planned from a shortened one would agree with it"), and 849/850 guard only the uncut runs of 349.
Fix: a line that fails unless the first cuts are exactly the calls 881 names times the subsets 882 names, computed from the uncut run; and one that fails unless each noted recovery that commits holds one complete commit, ending in its closing `sync_dir` or `sync_data`.

**B5. 877 fails a correct suite or misses a fault kind, depending on what "a kind of fault" is.**
"the landed count of a kind of fault is 0 or differs from the planned count". The older 299 lists its kinds and excepts traceless tears ("a tear of PROOF-847 being counted in neither"); 847 calls those tears "a fault of a kind of its own". 877 lists nothing and excepts nothing.
- Read literally, planned and landed torn writes differ at version 2 by the traceless ones, and the suite fails on a correct engine.
- 773 asks for real-directory flips once per suite, not per version. If they are not a "kind", those over `short-payments` (871) can vanish unseen.
- The same doubt holds for each pair of region and row, for torn headers, and for first and second power cuts.

Fix: list the kinds in 877 as 299 does, add real-directory flips and second cuts, and repeat the exception for 847.

**B6. 878 does not say whether crashes and torn writes are counted together.**
"print, and fail if one of them is 0, how many landed crashes and torn writes, or landed power cuts, fell on a call inside a commit …". One sum for `sim` is met by crashes alone; two numbers fail when no tear lands there. Two implementers build different suites (F1).
Fix: "for landed crashes, for landed torn writes and for landed power cuts each".

**B7. Over `short-payments` a torn or lost slot page almost never shows, and no claim says so.** (Derived from the documents' write pattern; not run.)
The table has 1,209 slots on 19 pages, but the records reach only slots 0 to 10: 704 bytes, all in the first page. Everything after is zero in every image.
- A commit in place writes the slots in two writes, then trailer, then header (§5.3). Tears fall at 1 byte, at half and one byte short. At 1 byte only the first byte of `WORLD.run_tag` is new, and it is equal in old and new. At half or more, all 704 bytes are already written. The second slot write is all zeros.
- So **no torn slot write of a commit in place shows, the one with the uncredited payment included**. About one tear in twelve shows there, in the trailer. All in all about 13 of 102 show, against the eighth that 848 demands (F2).
- In `power` only the first slot page can be lost with effect. No cut can keep a payment and lose the statement or balance that goes with it.

At `fast`, the merge gate, this is the only version-2 stream of both suites; in `power` it is at every scale. §13.2 now says "The crashes, torn writes, bit flips and lost writes of §6 do", and its limits speak of accounts, not of this.
Fix: spread the content (more accounts, or an `A` that puts LEDGER, STATEMENT and used APPROVAL slots on different pages), or state in §13.2 that all payment state lies in one page and that no torn slot write of that commit shows.

## Non-blocking

- **N1. 883, no commit left.** §6.4 and 880 cut such a recovery "up to its last call"; 883 defines its cases only by "the first commit of that run". Add: `s` when that run makes no commit. It occurs at `long`, after a first cut behind the last commit.
- **N2. 880/881, "each call".** The set is defined in 349 and 770 for "the runs of PROOF-349" only. The restore calls of §5.3 include source calls. Name the set: storage calls, sink syncs, pushes of at least one record, truncations. 885 depends on it.
- **N3. 880 against 882.** "cut the power a second time, once after each call", yet 882 makes two to five cases for each call. Say "for each subset of PROOF-882".
- **N4. A single version-2 stream can vanish.** At `release` and `long`, if `hostile-payments` or `payments` drops out, `short-payments` still meets 876 (floors "at least 1") and 877. X13 covers only the loss of all. Require at least one landed case per stream that 871 to 874 name.
- **N5. Table of §6.6 without lines.** The values at the nine epochs, "two Merkle chunks and the slot region a zero tail", and "the stream's one dead letter" have no line; 878, 879 and 776 enforce parts of it.
- **N6. 870.** The added payment's `account_slot` is not given (1, as in the rejected cases of §9.3). "Payment case P2" lacks "of `proof-design.md` §9.3"; P2 is also a measurement (390). That the manifest is of kind `edited` is not said.
- **N7. "every stream they run over ends in a clean barrier" (§6.5)** depends on the mutation seed. Kinds 6, 9 and 41 may touch the last TICK's window, and only the last CHECKPOINT is protected. If one does, 889 fails on a correct engine. No line checks it. The claim that `hostile-payments` commits no uncredited payment depends on the seed in the same way: kind 41 at a midnight TICK makes one. Add a test line for each.
- **N8. The reason for no larger version-2 stream in `power`** stands only in the Decisions table. §13.2 gives the fact ("`power` cuts no stream of version 2 with many accounts") without the reason or a pointer. It also does not say that at `fast` `sim` has no such stream either. "The effect of a lost page does not depend on the number of accounts" is an argument, not a result, and B7 speaks against it.
- **N9. §13.1, row "R2, in part"** says "loses them again during the recovery" without its bounds (up to the end of the first commit; first cut in an uninterrupted run, at `fast` and `release` in chosen commits). §13.2 has them; add "as limited in §13.2".
- **N10. Older texts the delta makes stale.** §13.2, "Every known defect that a suite should catch has a mutant": "Two have none: a restart that sets `LEDGER.payments_window` to 0". It still has no mutant, but §6.6 now tests that defect; say so. `gym/card-year/README.md` line 156 lists payment fields under `sim` and `power` as not attacked; §13 forbids other documents to disagree, so it must change with the code.
- **N11. §6.6, defective image.** "a Merkle root and a header CRC that fit the change": the stored leaf must fit too, or validation rejects the image and the test shows nothing.
- **N12. Compound lines:** 878 (three counts, print and fail), 886 (two conditions), 882 (six values), 776. Split 878 and 886 at least, so that a test cannot half pass.
- **N13. 881, "epochs 1, 2 and 3"** are positions by the head of the specs file; over `short-payments` position 3 has id 11. 870 uses ids. Add "(positions in the barrier list)"; a reader who takes ids finds no epoch 3 and loses the only dead-letter case at `release`.

Fresh-author test: no narration of change found in the delta. No measured number in a requirement line.

## Forks

- **F1 (878).** One number for crashes and torn writes, or one for each. Differs when every tear inside the commit of epoch 25 is traceless: passes under the first, fails under the second.
- **F2 (848 beside 877).** The shares "an eighth" and "a third" over the whole suite, or for each rules version. §6.5 settles only "the floors of the table of scale constants", which these are not. Differs at `fast`, where version 2 alone lies at about the limit (B7).
- **F3 (887).** "cuts the power once in a run": a case with a single cut, or any process cut once. Under the second, a twice-cut case also runs in all four partitions, and 885 no longer fits.
- **F4 (878).** "a statement cut by the epoch before": cut at or before that epoch, or in exactly that commit. Epoch 25 of `short-payments` (statement cut in epoch 2, epoch before is 24) counts under the first only. §6.6 intends the first.
- **F5 (845, 887).** Whether the two controls run in all four partitions at `long`. 845 covered "a run" at every scale before; 887 can be read for them, while §6.4 and 772 speak of the sweep.

## The three questions of the dispatch

1. **Middle epoch of `short-payments`: correct.** Ids 1, 2, 11, 24, 25, 26, 33, 56, 61 give `E = 9`, middle position 5, id 25, the barrier of 25 January. Its TICK closes 24 January, the due day of statement 0, with `cycle_payments` 0 < 2,500, so `past_due` 1 (rules §6.5). The payment stands after that TICK and before the CHECKPOINT; number 0 >= `payment_next` 0, so it is taken: `payments_window` 2,500, `payment_next` 1 (§5.6). It is credited by the TICK of 01:00. Epochs 2, 26, 33, 56 and 61, `slot_count` 1,209 (two chunks, not a multiple of 64) and the rejection of number 65,535 with reason 11 agree as well.
2. **Second cut.** Which cuts are combined is stated (table of §6.4; 880 to 882). What must survive is stated by 883 with 353 and 487, except for N1. What is left out is in §13.2 and is accurate. The gaps are partitions (B2), effect (B3) and plan (B4).
3. **Cost of larger streams in `power`:** the fact is where a reader of the claims looks, the reason is not (N8).

## Looked hardest at / not checked

Hardest: 870 to 889 against 270, 299, 349, 770, 772, 775, 845 to 850; the stream recomputed from rules §2.4, §5.6, §6.4, §6.5 and §10; what tears and page losses can show on it.
Not checked: the code, the fixtures' actual contents (N7, the dead letters of `hostile-short` by epoch), run time at any scale, whether the engine accepts the jumps in epoch ids of `short-payments` (hostile streams have gaps of their own), and the other leaves' lines beyond those cited.
