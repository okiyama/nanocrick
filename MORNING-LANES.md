# Morning agents (ids for SendMessage)

## Wave 1, 07:36 (hand back 08:30; Python models 09:00)
rt01-cli a3073d5990ef5a470 | rt02-rundir ae183197f57c8c8db | rt03-flips ab1f0b6eb243bcf2a | rt04-signals a505b8357a8a9dab1
rt05-limits a18fd769801cce090 | rt06-extkill a067c38a46630b13c | rt07-yearkill a287622f52d9039b8 | rt08-seeds a93b0e6e5c1668401
rt09-corners1 ad3a64d7a74be2da5 | rt10-corners2 a002466865f4dc262 | rt11-mutants a0129fbebee245c63 | rt12-handmade a34015cc6fad49b5b
rt13-clone a499cfbb24d51997d | rt14-concurrent a38cb709616c69642 | rt15-topology a81ae5b91dfa7ebb1
pyoracle-a a8f759d4e12d4bab7 | pyoracle-b ac8107712251cf4d0

## Wave 2, 07:45 (attack lanes: stops A, B, C; worktrees ~/projects/nanocrick-m-<lane>, branches cc/m-<lane>)
sim-v2 a2d17dc7ec0985e28 (PROOF 870-889) | barriers-v2 abbde6eb278b8050e (890-899) | kills-v2 a710de44012da6e04 (900-914)
attacks-v2 aadf811db6a652a57 (915-924) | oracle-year a9899c7ca17a97c1a (925-934) | io-errors a95f0fd8b6a7b1220 (935-954)
alloc a1cd31fedb4bfd5dc (955-964)
prop-tickdirty ac68e0829c9bacc66 (engine proposal, B-047; stops A-D)
a6 rules author ae020520286649e7f (late fee, rules version 3; worktree nanocrick-m-a6; hand back 08:40)

## Wave 3, 07:52
sk-approval-life a593ecbd6d24b66fd | sk-stand-in afaa381efcac52f7f | sk-mid-year-rule aa1b46b9712c64e41 | sk-disputes a629766307a3834cf | sk-interest a582b759692e987f4   (decision sketches, one file each, hand back 08:45-08:50)
prop-restore a440abc665522cdb2 (B-012, B-009, B-002, B-006) | prop-sinks a47efcb3cc35415c7 (B-003, B-063, B-010)   (engine proposals, stops A-C)
rt16-growth a6f68087e41483fe6 (Sonnet; the year at 10,000 accounts; hand back 09:15)

## Inspectors (zero context)
alloc stop A: a53c8e8e7236d7ef4 -> reports/m-alloc-A.md (lane commit bda82c3)
oracle-year stop A: a5bc1c27b3dba3aab -> reports/m-oracle-year-A.md (lane commit af3a82e)
prop-tickdirty stop A: aa0850647e9a89a1e -> reports/m-prop-tickdirty-A.md (lane commit 53e6331; ids RT-085..096, DST-SIM-ORACLE-014..018)
miri probe (engine soundness: as_bytes beside write_slot): a1f97cd41d1986627 -> reports/m-miri.md (due 08:40)
oracle-year: inspection A back 07:50 (6 blocking, 5 forks ruled), lane resumed toward stop B

## Second wave (08:55, after the user's "2 more hours" message; model is Opus 5.6)
Inspectors: alloc B ac1083b93b1b82445 -> m-alloc-B.md; oracle-year B a7b407c7a78552ffa -> m-oracle-year-B.md;
barriers-v2 A a0bcfb99b3832ad6a; kills-v2 A ab4007407a9c7a490; io-errors A acfe89b63c851243a; sim-v2 A a820a3b623a0e9407;
attacks-v2 A aefc20f1be61a9a7b; prop-restore A ae20769d4d5a98e53; prop-sinks A a7fcb052d545ce189; late fee rules a9d0a9152163635ae -> m-a6-A.md
Fix lanes (08:56, brief m-fix-lane.md): fix-life a4ff92a048a4492e8 (B-073, 086, 087; PROOF-965..979); fix-files a6304bc57bd2ce92b
 (B-074, 077, 078, 079; RUN-157..176, PROOF-980..989); fix-export a18637d764780ce3d (B-075, 076, 085, 082b, 089; PROOF-1000..1024);
 fix-limits ad0bb41794850a117 (B-080, 081, 082a; PROOF-1025..1034, RUN-177..186); fix-manifest af58631ea9b875c71 (B-083, 084; WORLD-321..339, RUN-187..192)
Resumed with rulings 08:57 (page m-continue.md): kills-v2, io-errors, barriers-v2, sim-v2, attacks-v2 toward B; alloc toward C;
 prop-restore (option C) and prop-sinks toward B; prop-tickdirty measuring option F then B
New proposals 08:59: first-commit (B-072), sound-table (B-088)
Late fee: rules inspected 09:00, 0 blocking (m-a6-A.md); rules author ae020520286649e7f closing non-blocking; leaf authors: engine+world a01536ce552e64946
 (branch cc/m-a6-ew), proof ac5de2e37edc171d7 (cc/m-a6-proof); brief m-a6-leaves.md
fix-manifest STOP A d5e440c 09:01 -> inspector m-fix-manifest-A.md; prop-restore STOP B 8475db7 -> inspector m-prop-restore-B.md
09:10 inspectors: alloc C a5c93c0e60a71fb06; kills-v2 B a4f99f12a3e6adb4c; a6 engine+world a22bccb4a298c0430; fix-limits A a5d8cf303ec546b35;
 fix-files A ac2510e663b8f7537; oracle-year B a7b407c7a78552ffa. Late fee: oracle lane aec737081bcf7a825 (cc/m-a6-oracle).
 Mutation hunts: mh1 a7524ddd045fea399, mh2 acec69c33cf32dc6c, mh3 a8ba360018827b3f9. Python v3: a8f759d4e12d4bab7, ac8107712251cf4d0.
 Hand-backs so far at C: alloc ffd7c8b. sound-table A ad75d41 (stops there).
09:24 a6-oracle STOP B 92e0816, inspector -> m-a6-oracle-B.md. prop-restore C inspector a2a7d8bbb2e5718ab, prop-sinks C a4bf8a9d1fc8b1a81.
 Lanes writing code now: fix-manifest, fix-export, fix-files, fix-life, fix-limits, oracle-year, kills-v2, barriers-v2, attacks-v2, io-errors.
 sim-v2 toward B. a6-pipe toward B. Proof lanes of version 3 start from a6-pipe's tests commit.
