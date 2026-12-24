# Inspection of lane kills-v2 (A): `NC-GYM-CARD-PROOF-900` to `913`, `700` reworded; commit 5220880

**Counts:** 15 lines read (14 new, 1 reworded). 4 BLOCKING, 14 NON-BLOCKING, 5 FORKS.
Ids are in range and unique; no brand, no measured number in a line. "D" = `proof-design.md`, line numbers of the worktree.

## BLOCKING

**B1. No line requires any new assertion to be shown able to fail.** (900, 906, 907, 908, 909, 910, 913, and 700 for `year`)
Neither the specs nor D §5.5 or the mutant table of D §11.2 names a defective subject for this delta. `PROOF-378` to `381` and
`640` list the mutants; none is one of these. The lane was asked for three such subjects and none is written down: all
version-2 kills in commits; a resumed run that credits twice; one that never credits. A suite whose 907 reads the wrong slot
or whose 910 loop is empty would satisfy the tests that can be derived from the lines.
*Smallest fix:* one line per assertion (914 is the only id left in the lane's range, so more ids or one table in D §5.5
cited by one line), "a test shall give … and require the failure named …":
- 900: a version-2 tally with every kill in `commit` fails and names version 2 and each of the five other phases;
- 906: evidence with one commit call missing, with one restore call missing, and with an `after` that counts one call more;
- 907/908: a resumed life that credits twice, and one that never credits, each fails the aimed case by the field's name;
- 909: one changed byte in a sink and in a slot of the last barrier;
- 910: one changed root, one changed offset, a missing `epoch` line, a wrong second (`restored`) line, each not at the last barrier;
- 911: the leaf's own root against a literal for a table of more than 1,024 slots (see N3);
- 913 and 700: a run that skips the comparison; a `year` reference that differs from the oracle.

**B2. The floor's value is not required, and what it is half of is not settled.** (901; D §5.5 *A floor for each rules version*)
D: "half of what its constant plans land there, rounded down, and at least 1". 901 requires only "a floor of at least 1". An
implementer who writes 1 in all 36 cells (2 versions, 6 phases, 3 scales) satisfies every line. Nothing says whether "what
lands" is measured in a run or computed from the plans, over which cases, or where the full counts are recorded, so a reader
cannot check that a floor is a half. This is also what lets a floor of 1 hide a thin attack: at `fast`, version 2 has one
seeded schedule of 25 kills plus a few fixed plans, so `egress`, `tick` and `source` may land two or three times and have
floor 1. A phase could then lose all but one kill and pass.
*Smallest fix:* reword 901: the floor is the greater of 1 and half, truncated, of the kills that the cases counted under 902
land there at that scale; D states how that number is obtained (measured, or computed for `long`) and that it stands beside
the floor in the suite's module. 903 prints number and floor; let D say that a pair with floor 1 is thinly attacked, or
state a higher minimum and add kills to reach it.

**B3. 909 compares and does not fail.** "shall compare its sinks and the slots of its last barrier with the oracle before the
outputs of that run are removed." 700, 907, 908 and 910 all state the failure; 909 can be met by a comparison whose result is
dropped. (`623` and `725` have the same older gap.)
*Smallest fix:* "… and fail the case when they differ".

**B4. D contradicts itself on call numbers.** D §5.3, older: "a call's number does not tell its name, and no number is
hard-coded." Delta, §5.5: "its header write is call 10; a restore from two images has 17 calls. The plans hold these numbers",
and the Decisions row "Written down, and confirmed by the evidence". Both cannot stand.
The numbers themselves agree with the tables of §5.3 for a one-page table (12 calls in the rewrite, header write at 10; 17 in
the restore).
*Smallest fix:* in §5.3, "no number is hard-coded, except in the aimed plans of §5.5, whose table is one page".

## The three questions of the dispatch

- **Values "stated by hand".** They are stated, in the table of D §5.5. I derived every cell again from `rules-design.md`
  §6.4, §6.5 and §10.2 and D §9.3; all are right. §9.3 alone does not give all of them (for example `payments` and
  `new_balance` of statement 1 for P1 and P21, `past_due` for P21); the rules do. A wrong value fails: a sound engine then fails 907
  or 908. A double or a missing credit changes `cycle_payments` in the image of `g + 1` (P2, P21) or of `g` (P1), so 907
  sees it. Byte 224 is right: LEDGER of account 0 is slot 3, bytes 192 to 255, and `payments_window` starts at 224.
- **Floors.** See B2.
- **The limit of 60 seconds.** It is stated: D §5.1, the Decisions row "60 seconds for a life at `fast`", and `PROOF-117`. What a
  loaded or slow machine means for the user is not. D §5.1 says only "A timeout is a failure"; `PROOF-115` only that it is
  reported. Nothing says that a sound engine can fail this way, that `NC_CONFORMANCE_TIMEOUT_S` does not raise the 60
  seconds, or what to do instead. D §15 says the opposite: "No verdict depends on speed." The delta's own paragraph on `year`
  concedes the effect ("could make a sound one look like a hang"), and the delta adds three long runs to the pool at `fast`.
  See N1.

## NON-BLOCKING

- **N1. Time limit.** Correct D §15 ("No verdict depends on speed" is false for a life at its limit), say in §5.1 what a
  timeout on a loaded machine looks like and what to do, add it to §13.2, and require the message to name the limit in seconds.
  Mostly older text; the observed failure makes it due.
- **N2. 907 checks three fields of one slot.** A credit that reaches `cycle_payments` once and `posted_balance` twice passes
  907. 908 sees it on `new_balance`, and check 3 sees it by the root unless the reference has it too. Adding `posted_balance` and
  `payment_next` costs nothing. Images with survivor `g - 1` have no stated values; D should say so.
- **N3. 911 is not observable as written.** "the engine" is not defined (`crates/`? also `nanocrick-dst`?). Name the crates, and
  require a literal root. The aimed tables have 17 slots, one chunk; the many-chunk path of the leaf's own root first runs over
  `year`, at `long`. An error there would surface only after a hundred lives.
- **N4. 906 covers commits and restores only.** The torn write from the cache, the TICK kills, the pull at the CHECKPOINT and
  both `after` kills could be left out of the plan list and no line would notice, since planned and landed would still agree.
  Require the number of plans, or a second derivation as in §5.6.
- **N5. How often 907 and 910 ran.** 907 is conditional, so `PROOF-143` asks for a floor of only 1. The number is fixed by the
  plans; require it. For 910, say that the count is one per barrier.
- **N6. 905 is a pointer.** Its eight steps are only in D, and a test could half pass it. Acceptable if D numbers stay fixed;
  splitting off step 1 (torn at byte 224) and the step with the last TICK would help. "every call" needs 906's bounds.
- **N7. No line for:** the partitions that take turns; the comparison over `year` being that of its one schedule, made before any
  life starts (at `year` the order saves a hundred lives); the pull that `P2-uncredited` must be killed on (`725` says "right after
  the commit"); outputs of a differing run being kept.
- **N8. 913 cannot be read alone.** "whose `reference/` directory has to be compared" is defined only in D. Name the runs: the
  explicit plans of `459` over each stream but `year`, and the one schedule over `year`. 700's "one kill run" has the same gap.
- **N9. 900 is silent on `--case`**, while 903 and 913 name it. `PROOF-524` settles it (no floor); add "except where `--case`
  is given" to 900.
- **N10. `459` stays `[x]` but reaches further.** "each of its streams other than `year`" takes in P1 and P21 through this delta, and
  those runs do not exist. Reopen it, or add a line that names the two streams.
- **N11. Claims (check 7).** R8 in §13.1 says the kills are "aimed at the image before and after a credit in P1, P2 and P21". In P1
  both aimed images are after the credit, as the table of §5.5 shows. Fix: "P2 and P21 before and after the credit, P1 after".
  The §3 table says `year` "its killed run at every barrier" without "by roots and offsets"; R11 says it rightly.
- **N12. §13.2, `year`:** "Of a barrier that no life was killed at and that is not the last, no image is read back" is not the
  condition. The images read are those of survivors: a life killed in the commit of `g` before the header write leaves
  `g - 1`. Say "that was no survivor". 910 also leaves the header's other fields (barrier timestamp) unchecked at those
  barriers; not said.
- **N13. Stale neighbours.** §5.5 "What only `attack barriers` is certain to hit" lists both `sync`s, every `set_len`, `write_at` and
  `sync_data`; the aimed kills meet several of these by construction. §13.2 "Payment fields under storage faults …" lists what
  attacks version 2 and omits the aimed kills.
- **N14. Budget.** By my count the aimed runs add about 185 killed lives to `fast`, a debug tier with a 5-minute budget (§15). D
  argues the cost of `year` and not this one.

## FORKS

1. **907 after another check has failed.** (a) The values are read after every kill, also when check 3 has just failed. (b) Only
   when checks 1 to 5 passed, since a failed check ends the run. D's "fails here by name, beside whatever else fails" points
   to (a); the line does not say. *Input:* a resumed life that credits twice: the root differs from the reference, so (b)
   reports a root and never the payment.
2. **"has finished" in 908, 909, 910.** (a) Reached END_OF_STREAM, other checks failed or not (D says so for `year`). (b) Finished
   and passed. *Input:* a killed run that ends with a failed verdict: (a) compares it with the oracle, (b) does not.
3. **Topology and tails of the aimed plans and of 904.** D gives turning partitions and nothing on their order, batch, ring,
   verification or garbage tail. (a) Defaults and no tail; (b) tails as in the other explicit plans. *Input:* the printed
   kill list differs, and only (b) has a restore that must cut a tail around the credit.
4. **"What lands" for a floor.** (a) Measured once and written down. (b) Computed from the plans by the suite at run time.
   *Input:* a changed fixture that loses half its `egress` kills: (a) fails, (b) lowers the floor and passes.
5. **910, which epoch is "first".** (a) First in barrier order. (b) First line in `epochs.tsv`. *Input:* epoch 9 has no line and
   epoch 7's second line, written later, is wrong. (a) names 7; a reader that checks for missing lines first names 9.

## Defects each assertion would not notice, as specified

| Line | Passes although |
|---|---|
| 900 | a phase lost all kills above its floor; kills are counted by the plan's class and not by the evidence (only a test can tell) |
| 904 | the kills land but no committed dead letter stands before any of them (`149` asks this over all versions together) |
| 906 | steps 1, 2, 3, 6 or an `after` is missing (N4) |
| 907, 908 | account 1, AUTH `open_to_buy` or `payment_next` is wrong; 909 and 910 cover these |
| 909 | the difference is dropped (B3) |
| 910 | an image's bytes differ from what was hashed at a barrier that was no survivor (stated in §13.2) |
| 912 | the name is printed from the plan and not from a comparison made; 913 is the guard |

## Where I looked hardest, and what I did not check

Hardest: the payment values and slot offsets, the call numbers against §5.3, floors, and what each comparison can miss. I read
existing code only to confirm how the 60-second limit is applied and how `P2-uncredited` is killed. I ran nothing. I did not check
how many kills land per phase, how many intervals of `hostile-payments` hold dead letters, the cost of hashing the oracle's
slots over `year`, or whether other lanes' documents collide with this delta. N14's count is arithmetic from §5.5.
