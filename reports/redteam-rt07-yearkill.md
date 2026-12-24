# rt07-yearkill: the whole year under kill -9 from outside

No break found. 716 external SIGKILLs. Every directory that was allowed to finish ended in the reference digest
`4f32e07e6f866edc9e0ec0c2e7a9d6a91f726f7eab20d75e895f5bb7fe63335c`. One directory (a2) was not finished: see below.

Every start was `nice -n 5 card-year run --world year --dir D --partition P --batch N --ring R`, P in 3 / 2,1 / 1,2 / 1,1,1,
N in 1 / 3 / 333 / 4096, R in 2 / 16 / 1024, drawn anew for each life (a tenth also `--verify-ownership`). The stream was
generated once undisturbed and copied in, except in g1. An undisturbed run took 118 s at a load of about 15.

| Directory | Rhythm | Kills | After the restore | Of these, an image torn | Topologies | Loop time | Result |
|---|---|---|---|---|---|---|---|
| a1 | delay 0.2 to 12 s | 107 | 92 | 49 | 43 | 726 s | digest equal, check 0, compare last 0 |
| a2 | delay 0.2 to 5 s | 116 | 74 | 46 | 44 | cut off at epoch 57 | **no digest** (my fault, below) |
| b1 | bursts of 15 to 30 kills at 0.05 to 0.6 s, a life of 6 to 16 s between | 260 | 12 | 8 | 48 | 554 s | digest equal, check 0, compare last 0 |
| c1 | file modification times polled; killed 0 to 120 ms after the n-th image began to change (n 1 to 6) | 174 | 174 | 173 | 45 | 1099 s | digest equal, check 0, compare last 0 |
| g1 | first command in an empty directory, killed while generating (1.6 to 10 s) | 6 | - | - | 1 | - | then left alone: exit 0 after 600 s (load 20 to 40), digest equal |
| g1, finished | reruns over the finished year, delay 0.05 to 1.6 s | 25 | - | - | 1 | - | last rerun digest equal, check 0, compare last 0 |
| b1k (b1, finished) | the same, delay 0.05 to 3.4 s | 28 (2 more ended first, digest equal) | - | - | 1 | - | last rerun digest equal, check 0, compare last 0 |

"Torn" means that my own validator found one image of the pair invalid, or a `.tmp` image present, after a life that had restored.

Month of the surviving savepoint at each kill, January to December (epoch n taken as day n, epoch 367 counted in December):

| | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| a1 | 3 | 5 | 5 | 6 | 10 | 12 | 10 | 15 | 5 | 3 | 11 | 22 |
| a2 | 70 | 46 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| b1 | 86 | 138 | 36 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| c1 | 17 | 12 | 14 | 20 | 16 | 15 | 16 | 11 | 15 | 12 | 15 | 11 |

## Checked after each of the 657 kills in a1, a2, b1, c1

- Both images were validated by separate code (`yk.py`: SHA-256 tree recomputed from the slots, compared with the root in the
  header; it does not check the header CRC or the trailer). The newest valid epoch is the predicted resume point.
- In all 352 killed lives that wrote a `life` line, and in the last life of a1, b1 and c1, the resume epoch was the predicted one.
  The other 305 were killed before that line; for them only the images are evidence.
- The surviving epoch never went back, not even by one, and was never older than the last `epoch` line. At least one image was
  always valid once one existed. Nothing was written to stderr; no life exited by itself with an error.
- `card-year check` on the half-done directory after every 40th kill: 14 of 14 exit 0, violations 0.
- At the end all `epoch` lines (offsets and state root) of a1, b1 and c1 equal those of the undisturbed run.

## Observations, not breaks

- Generation does not resume. It starts again from the first record, so `run --world year` in an empty directory that is killed
  more often than generation takes never gets past it (88 s on a quiet machine, most of the 600 s above under load). The design
  (world-design §5.4) writes a `.tmp` and renames it, so this follows from it; the README does not say it.
- Likewise a life killed before its first commit closes makes no progress. In c1 28 of 174 lives, in a1 41 of 107 (15 before the restore).

## Not done, and what went wrong

- a2: I killed the driver to finish the directory by hand, and my own `lane.sh` then removed the directory. Its 116 kills count for the
  resume checks only. The program had no part in it. So no single directory with the 0.2 to 12 s rhythm reached 200 kills; b1 did (260).
- b1's kills all landed in January to March; the start-up rhythm was not tried on a later part of the year.
- One finished directory for each of the three rhythms. `compare` was run on the last epoch only.
- No kills aimed at a restore by observation, only by delay. No power loss, no two kills at once.

## Files, in `~/projects/card-year-run/redteam/rt07-yearkill/`

`yk.py` (driver), `lane.sh`, `genkill.py`, `rerunkill.py`, `fin2.sh`; one line per kill in `a1.log a2.log b1.log c1.log g1.log rerun.log`;
summaries in `results.jsonl` (its month counts add one epoch for a torn image, and its `incommit` also counts images left torn by an
earlier kill, so both differ from the tables above); `ref.epochs`, `ref.out`.
Repeat: `generate --world year --dir gen`, then `python3 yk.py a1 1 long:0.2:12`, `yk.py b1 21 startup`, `yk.py c1 11 commit`
(delays and topologies are seeded, where a kill lands is not).
