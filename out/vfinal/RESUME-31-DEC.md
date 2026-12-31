# After the usage limit: what stopped, and the order of resuming (31 December, 12:10)

Every agent stopped on the weekly usage limit at about 21:30 on 30 December. The laptop was suspended from 21:43 to 11:15 on 31 December; a run that spans that does not count. Julian asked on 31 December for slow and steady work with low usage. The coordinator's reading: two or three agents at a time, each finishing before the next starts; the lock queue drains by itself and costs no usage.

Resumed at 12:10: the joining agent (step 9 only, one helper at most, no model lane beside it) and the inspector of version 9 (to finish its second look from what is on disk).

## Order (tick when resumed; ids are agent ids of this session)

**Code lines, as their queued runs come back**
1. Version 5: the gate at `cad10849` is green: legs 1 to 4 before the suspend (`out/v5/join/gate/`), legs 5 to 9 rerun on 31 December 13:2x to 13:48 with no suspend (`out/v5/join/gate-rerun5/`). Then the joining step's author `a9bcd0bb9d57ae99f` reports, then inspection.
2. Version 3: gate on `068c789d` (`out/v3/L6/gate-068c789d/summary.txt`), the inspector's plant run (`out/v3/L6/inspect/turn1.log`), the merge tests on `cc/card-year-v3` (author `a0e079ff643f4c090`). Then the inspector `aa0a5f75c5e01e5a2` for the final verdict, then the merge.
3. Version 4 step 0: author `ae0a54af6c4d74c43` (its leg was queued; `out/v4/step0/`), then inspection, then the checker and comparison lanes one after the other, not side by side.

**The joined line**
4. Joining agent `a869e4f3f6d4fb2e6`: step 9, then step 10 (version 10 final at `7d730d73`), then the model task (items 1 and 2 of step 7's reader; interest on a network-approved purchase).
5. A fresh reader for step 8 (the one started on 30 December wrote nothing), and for 9 and 10.

**Texts: second looks that were nearly done** (cheap to finish)
6. Version 9 inspector `aa30d050846c34f38`. Stand-in completed (17) inspector `a1a7f4c2f918462ab`. Openings (18) inspector `a3001b64c53455d79`. Statement (22) inspector `a385e7f029e018baa` (fix round `0e396988` is in).

**Texts: fix rounds that were running** (each then needs a second look)
7. Disputes (11) author `a9bc67c351c9e6d38` (second fix round: two claims open at once; `DISP-144`).
8. Tokens (12) author `a4c4ed89afdad3f8c`. Kinds of authorization (13) author `a59b6941be28a0781`. Acquirers (19) author `a88f69b2cff4749ef`. Entry limits (20) author `a261a2aef25328347`. Card numbers (21) author `af96b54a747d7a210`.

**Texts: first inspections that had not reported**
9. Credit balance (14) inspector `a5ce910be8c46eef4`. Payments (15) inspector `aaf0d5ddab9b65f39`. Chargebacks (23) inspector `a0fb45b2360f99952` (was writing its report). Account changes (24) inspector `acbe81c38cca392e4`. The inspectors of 12, 13 and 19 had written their findings and waited only for a Rust run: `a3c082eefc895ba33`, `aaf54b14a01124b14`, `a5d6705f61cac111e`.

**The register**
10. Fourth issue: compiler `afb681004a04e8eaf` (Sonnet) had started three helpers of its own, all stopped. Resume it alone, with no helpers, when the texts above have moved.

Order within the texts follows the joining order: 9, 10 are first; then 12, 17, 20, 21 and 11, 13, 14, 15, 16 (final), 18, 19, 22, 23, 24.

## State at 13:48 on 31 December

Done since the limit reset: version 3 closed and merged (`cc/card-year` `84593f62`); version 5's gate green at `cad10849`; version 4 step 0 reported (`cc/v4-v3b` `5b469583`) and is under inspection; texts final: 6, year change, 7, 8, 9, 10, 12, 16, 17; the joined line `cc/line` `77f79990` holds 6 to 10, 12 and 17, its fresh reader of steps 8 to 10 found seven things, all fixed. Running: the entry-limits inspector (second look; the rule changed), the card-numbers author (fix round), the version 4 step 0 inspector. Next in turn: the version 5 joining author to report, then its inspection; a fresh reader for steps 12 and 17; then disputes (second fix round), kinds of authorization, acquirers, and the first inspections still open (14, 15, 23, 24), then the second looks of 18 and 22.

## Asked by Julian (15:20, 31 December)

A Sonnet agent checks each lane against the six phases of `docs/lid/workflow.md` and reports the gaps, when a slot frees (he said: "yeah run the Sonnet LID check when a slot frees"). Report to `out/vfinal/LID-CHECK.md`. Not yet started.

## Pace raised (15:22, 31 December)

Julian: "You can go ahead and double your number of agents / usage. You're only at 2% after 3 hours". About six agents at a time from now. Running: the fresh reader of steps 12 to 21; the version 4 checker lane (part 2); the LID check (Sonnet); the disputes inspector (third look, `da318e69`); the version 13 author and the acquirers author (fix rounds). Next in turn as slots free: the statement and openings inspectors (second looks); the first inspections of 14, 15, 23, 24; the version 5 joining author's report; the register's fourth issue; the joined-model task for the line.
