# Inspection A: `cc/m-barriers-v2` at `f28244b` (exhaustive barrier kills at rules version 2 and in every partition)

**Counts.** 10 new lines (`PROOF-890`..`899`), 4 reworded (`155`, `156`, `157`, `781`), changes in `proof-design.md` §3, §5.5, §5.6, §9.3, §13.1, §13.2, §14, §15 and Decisions. **5 blocking, 13 non-blocking, 3 forks.**
Short ids: `PROOF-n` = `NC-GYM-CARD-PROOF-n`. No code was read and no program of the repository was run.

## The two decisions the dispatch asks about

**1. P2 epoch 25 and P21 epoch 12 do hold an uncredited payment. Confirmed.** Recomputed by a small model of `rules-design.md` §6.1, §6.4, §6.5 over the case definitions of §9.3 (60 days from 2028-01-01; epoch `d` is the barrier of `d` January; 61 epochs):

| Stream | Uncredited | Failed due test | Passed due test |
|---|---|---|---|
| P2 | **25 only** (`payments_window` 2,500, `cycle_payments` 0) | 25 and 56; the last is 56 | none |
| P21 | **12 only** (`payments_window` 2,500, `cycle_payments` 0) | 56 | 25 |

- Both lie above 2 and below 61. The credit comes in epoch 26 and epoch 13, so a recovery from the image has a commit that shows it.
- The rows of P2 and P21 in the second table of §5.6 are right. So is the Decisions sentence that each has an epoch with only one of the two marks: P2 at 56, P21 at 25.
- In `calendar` the last epoch with a failed test and the last with a passed one are the same: epoch 120 of 123 (due day 28 March).
- "No image of `payments` or `calendar` holds one" follows from the definitions: every CHECKPOINT stands directly after an effective TICK. For `hostile-payments` it does **not** follow (N1).

**2. Are the left-out situations stated plainly? Only in part.** §13.2 says that one epoch per situation and stream is attacked, and that large tables with an uncredited payment are not. But the sentence about what covers the rest is false (B4), and a reader is not told that these are left out:
- at `fast`, nine of the fifteen pairs of stream and situation. The row says "at every scale";
- creation commits (epochs 1 and 2) and the last epoch of every version-2 stream;
- any epoch chosen for another state: a statement cut with `PAST_DUE` on it, a minimum that is the whole balance, two payments of one account in one window, a repeated or overtaken payment, a step that closes several days.

## BLOCKING

**B1. No requirement line makes anyone show that the new assertions can fail.** §14 X13 says "Tests hand the suite a recovery that loses the payment bytes of a LEDGER slot and one that credits an uncredited payment twice, and it must fail for both". No line in `proof-specs.md` says so, and the range 890 to 899 is used up. Assertions with neither a line nor a sentence in the design: `892` (missing situation), `893` (no recovery from the attacked image), `899` (floors), `781` as reworded (a lost partition or a lost version-2 epoch), `897` (partition of the three lives).
*Fix:* one line for the two defective recoveries, naming the case (P2, epoch 25) and the assertion that must fail; one line for a doctored plan or result for each of 781, 892, 893, 897 and 899. This needs more ids, or a merge: `894` with `895`, and `899` could go (B3).

**B2. Nothing observes the partition a life ran in, so the whole partition attack can be empty.** `897` says the lives "shall run … in the partition that the end of the case id names". `781` compares partitions with the plan. Output does not depend on the partition (R3), and neither the `life` and `epoch` lines of `epochs.tsv` (§2.1) nor the evidence file (§5.2) holds one. A suite that drops the partition argument runs everything in `3` and passes every check. `matrix` has a line against exactly this (`PROOF-812`: the topology "its run noted … is the topology the case names"); `barriers` has none.
*Fix:* a line that the suite fails unless the partition noted when each of the three lives was assembled is that of the case. State where a killed life leaves that note, since it prints no report.

**B3. `899` has a floor that may be 0.** "below the floor that the suite has for that version or partition at the scale". `PROOF-142` and `143` (at least 1) speak of "the table of scale constants"; §15 puts these floors in "the module of the suite" instead, so no line bounds them. Two implementers will choose different numbers, and a floor of 0 satisfies the line.
*Fix:* "the floor … shall be at least 1 at every scale", or better the number of cases that 153 to 157, 890, 891 and 894 to 896 give. With 463 (landed equals planned) and a sound 781, `899` catches little else.

**B4. A row of §13.2 is false.** "`attack barriers` attacks one epoch for each payment situation of §5.6 and stream, at every scale. The other epochs meet the seeded kills only."
- By §3 and `PROOF-620`, `621` the seeded kills run over `hostile-payments`, and over `payments` from `release` on. They never run over `calendar`, P2 or P21. P2 has fixed plans and one aimed kill; `calendar` and P21 have no other kill at all.
- "at every scale": at `fast` only six of the fifteen pairs of the table are attacked.

*Fix:* "at `release` and `long`; at `fast` those of the first column. The other epochs of `payments` and `hostile-payments` meet the seeded kills, those of P2 its explicit plans, those of `calendar` and P21 none." Add the left-out situations listed above.

**B5. §9.3 claims kills at every call of the restore from an image with an uncredited payment. No line asks for it, and the plan cannot deliver it.** "`barriers` kills at every call of that commit and of the restore that follows, and at those of epoch 12 of P21". The old row of §13.2 that said no kill is aimed "in the restore from one" is gone.
- `159` asks for coverage of the restore calls over the whole suite, not for each epoch or image.
- Most kills in the commit of `g` leave `g-1`, so the restore that follows does not load the payment. In partition `3` the survivor is `g` only for: the whole header write, the `sync_data` after it, `after`, and the header cuts 128, 2,048 and 4,095. That is 6 for each of the two lives, so at most 12, against 17 calls of a restore that finds two images (§5.3).

*Fix:* either say "at a call of the restore that rotates (§5.6)" and put the restore back into §13.2, or add a line: for P2 epoch 25 and P21 epoch 12, every call of the restore from the image of that epoch is killed.

## NON-BLOCKING

- **N1. The sentence on `hostile-payments` is a fact about one draw, stated as a property.** §5.6: "in no image of `payments`, `hostile-payments` or `calendar`, where an effective TICK follows every accepted payment before the next CHECKPOINT". World §8.3 has kinds that break this when their target is a TICK at 00:00 or a payment before one: 41 `payment_after_tick` ("directly after the next TICK, before any CHECKPOINT there"), 9 `corrupt_tick`, 30 `control_nonzero`. It may hold under mutation seed 1; I could not check it from the documents. No test is asked to hold it. *Fix:* "under its seed", and a test.
- **N2. The Decisions row on streams leaves out the obvious alternative.** "A further mutation kind that removes TICKs" is rejected, but kinds 41 and 9 exist. `hostile-payments-payment_after_tick` applies 41 three times over a table of many pages, which would also close the row on large tables if one application lands at midnight. Say why it is not used.
- **N3. In the other partitions no torn header is a mixture after a commit from the cache.** The header write is 4,096 bytes, so the cuts of `896` are 1, 2,048 and 4,095. The last two leave the whole header. The cut at 1 writes the `N` of the magic over the same `N`, so the file keeps its old header unchanged. `786` still passes. The Decisions row ("cover a recovery that rewrites a damaged file with several stages") holds for slot and trailer tears; §13.2 ("tears a header at three lengths") promises more than it gives. One cut inside the 128 bytes, such as 64, would repair it.
- **N4. The stated reason for the partitions is hardly attacked.** §5.6 names "the stages' dirty pages are merged first". A handled TICK marks the whole table (§13.2, older row), so a merge that loses a stage's pages is hidden in every attacked epoch but P21 epoch 12. That one is not among the three epochs of `fast` in the other partitions, and its table is one page. Say so, or put P21 into `894`.
- **N5. `893` covers the partition `3` only.** Nothing counts recoveries from the attacked image in `2,1`, `1,2` and `1,1,1`, though the design gives recovery in several stages as a reason for them.
- **N6. Markers.** `156` and `781` stay `[x]`, but as reworded they need version-2 streams and partitions the suite does not have yet (`781` cites four `[ ]` lines). By `ears-syntax.md` they are `[ ]`. `155` and `157` hold for what exists; `157` gains partitions.
- **N7. Coverage, design without a line:** the form of the case id (`…-partition2,1`; `897` only says "the end of the case id"); the preparing lives run in partition `3`; default batch size and ring capacity; the suite writes P2, P21 and `calendar` itself.
- **N8. `830` does not name `896`.** The tears in other partitions are held through `154`, which is enough, but "at no other" in `896` has no check.
- **N9. R8 in §13.1 reads wider than the attack.** "Killed at every call of a commit and torn in every write": it is one commit per situation and stream, fewer at `fast`. "A minimum … recovered … once and only once" says nothing for a minimum or a mark; that wording fits a payment.
- **N10. `barriers` does not compare its version-2 reference run with the oracle.** A defect common to the reference and the killed run passes here. `attack oracle` covers these streams; one sentence should say so, as §5.5 does for `kills`.
- **N11. `890` and `891` need a table of the design to be read.** The situations are defined only in §5.6, and `890` is five attacks in one line, which a test could half pass. `781` and `892` limit the harm. One line per situation would be cleaner.
- **N12. `X13` is also taken by `cc/m-alloc` and `cc/m-sim-v2`.** One of them has to be renumbered at the merge.
- **N13. Wording.** No history, dates, measured numbers or real names found in the delta. "A stream that lacks a situation of its row fails the suite" should say "that the scale asks for", as `892` does: at `fast` the row holds more than is attacked.

## What each assertion would not notice (check 6)

| Assertion | A defect it passes | Floor |
|---|---|---|
| `164` over version 2 | one the uninterrupted run shares (N10) | number of cases (`458`) |
| `781` | partition argument ignored (B2) | exact set |
| `892` | a situation present for a trivial reason, such as an account that never opened | none needed |
| `893` | recovery in several stages never loads the image (N5) | 1, in partition `3` |
| `897` | everything, as nothing observes it (B2) | none |
| `898` | it only prints | none |
| `899` | a floor of 0 (B3) | unbounded |

A recovery that loses the payment bytes, or credits twice, does change the `state_root` of epoch 26 (P2) and 13 (P21), so `164` can see both. What is missing is the line that makes someone show it (B1).

## FORKS

- **F1. `898`, "for each rules version and for each partition".** (a) Two separate groupings, 2 + 4 lines per kind. (b) Each combination of version and partition. They differ on P2 in `2,1`: under (a) it appears once under version 2 and once under `2,1`; under (b) once, under both together. `899` ("or") suggests (a).
- **F2. `898`, "kills of each kind".** (a) Whole, torn, torn header, during restore. (b) The commit kinds of §5.3: creation, rewrite, from the cache. The lines of this suite define no "kind of kill". They differ on any whole kill in a creation commit.
- **F3. `899`, "cases whose planned kills all landed … in one partition".** (a) The partition the case names. (b) The partition its lives were seen to run in. They differ exactly when the defect of B2 is present.

## Where I looked hardest, and what I did not check

Hardest: the epochs of P2, P21 and `calendar`; which kills leave the attacked image; what records a life's partition; the rows moved in §13.
Checked and found sound: ids unique and in range; `155` and `156` do not overlap; the header has no field that depends on the rules version (`state-design.md` §4).
Not checked: that `payments` and `hostile-payments` have an epoch above 2 and below the last for each situation of their rows (it depends on the generator's draws; `892` would show it); that seed 1 leaves no uncredited payment in `hostile-payments`; running times; "several times the cases of `release`".
