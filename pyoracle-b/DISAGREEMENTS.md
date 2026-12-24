# Disagreements between model B and the pipeline

An entry is written for every difference, before any line of `oracle.py` is changed.

| Verdict | Entries |
|---|---|
| my bug | 0 |
| two readings | 0 |
| pipeline departs from the text | 0 |

There was no difference in any egress file, dead-letter file or exported image, so there is no entry. After the first
comparison (`short`) no line of `oracle.py` was changed. Before it, the 128-byte header of an image was read to learn
the container's field offsets (`FORKS.md`, F2); `tests.py` had one mistyped literal of its own.

## What was compared

Every image of every epoch, whole (header, slots, padding, Merkle trailer), unless it says "last".

| Streams | Rules version | Exports |
|---|---|---|
| `short`, `golden`, `hostile`, `hostile-short`, `dense`, `dense-hostile` | 1 | all |
| `payments`, `hostile-payments` | 2 | all |
| January (`--world slice`) | 1 | all 32 |
| the year (`--world year`) | 2 | last (367) |
| the year with all 45 mutation kinds, 20 times each | 2 | last (367) |
| 172 further streams of `mutate`: each kind alone, random subsets, all kinds; four base streams | 1, 2 | all |
| 784 random streams of `fuzz.py` (seeds in `streams.log`, `fuzz-2.log`), 9,663 approvals, 26,785 dead letters | 1, 2 | all |
| `calendar`, built by `calendar_stream.py` from proof-design 9.3; its 178 marks hold | 2 | all 123 |
| 9 hand-made streams of `corners.py`: sums at and above 2^32, the cap on the minimum, request numbers to 65,534, epochs to 2^64 - 1, one step over four closes, a ten-year range, faults in pairs and triples | 2 | all |

## What equality does not show

- `power.txt` lists 60 other readings; `FORKS.md` names the four that no stream can tell apart.
- `fuzz.py` and `corners.py` use the layout tables and the CRC of `oracle.py`. The known-answer records of the text
  (`tests.py`) guard those.
- Of the year only the last image was compared. Egress and dead letters were compared whole.
- Runs with exit 1 in the logs carry an accepted END_OF_STREAM before their last record; `card-year run` reports that,
  and their files are equal all the same.
