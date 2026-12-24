# Red team rt15-topology: every pipeline layout, one digest

Scratch and scripts: `~/projects/card-year-run/redteam/rt15-topology/` (logs `*.log`, one line per cell). Window 07:37 to 08:25 host clock, machine load 13 to 78 from the other agents.

## Breaks

None.

## How a cell was judged

`drv.py` makes a fresh directory with a copy of the stream, runs one or more lives, and requires: exit 0; the whole
printed text equal to that of the reference run (default topology), but for the lines `start` and `topology`; the
set of epoch lines in `epochs.tsv` equal to the reference's (state root and image header of every savepoint, the life number
left out). About one cell in 10 to 20 also got `compare --epochs all` and `check`; the other cells were not compared with the oracle
directly, only with the reference. `timeout 600` on every command.

**Sync calls.** With fifteen agents on one disk a small cell took 2 to 4 s, nearly all of it waiting for `fsync`. Most cells
therefore ran with `nosync.so` (`nosync.c`, an LD_PRELOAD that makes `fsync` and `fdatasync` return at once). It
changes the timing of the threads and nothing a SIGKILL can see. Cells with real syncs: `g1`, `jan`, `realkill` (64 cells).

## Sweeps

Full grid: partitions `3`, `2,1`, `1,2`, `1,1,1`; batch 1, 2, 3, 7, 16, 127, 128, 129, 333, 1024, 4096, 65536; ring 1, 2, 4, 16,
1024, 65536 (partition `3` has no ring: default and 1024 only); with and without `--verify-ownership`: 480 cells a stream.
Rings 3 and 1000 are refused by rule (a ring is a power of two), so they are under refusals.

| Log | What | Cells | Bad |
|---|---|---|---|
| g1, g2, g3, g4, g5 | full grid of `short`, `hostile-short`, `dense`, `dense-hostile`, `hostile`, `payments` (the stream of `--world payments`), `golden`, `hostile-payments`, `calendar`; some cells twice | 4742 | 0 |
| jan, jan2 | January, random topologies, batch and ring also default, batch also 1048576 | 80 | 0 |
| bigr | January with `--rules-version 2 --accounts 4000`, 327,483 records, so that one pull can overflow the 65,536 noted slots of the settlement index | 6 | 0 |
| kinds | the 45 fixtures `hostile-<kind>` and `hostile-payments-<kind>`, 6 random topologies each | 270 | 0 |
| pin1 | full grid of `short`, `taskset -c 0 nice -n 19` | 480 | 0 |
| pin2 | random topologies of six streams, `taskset -c 0 nice -n 19` | 28 | 0 |
| smallkill, kindkill, jankill, realkill | chains: 3 or 7 lives with a SIGKILL from outside at a random moment, every partition in turn, batch, ring and ownership check drawn anew for each life, then a finishing life | 377 | 0 |

Total 5983 cells, 56 streams, **one digest per stream**; 1213 SIGKILLs landed while a life ran; 650 runs of `compare --epochs all` or `check`,
all exit 0. No command hung.

`calendar` is not a fixture (`--fixture calendar` exits 64, as proof-design §9.3 says; neither README nor usage names it). Its stream was
taken from `attack oracle --case calendar`, run inside the scratch.

`g5` was started twice by mistake and the two drivers shared a directory for a while; one ended with an error of the
driver, the other finished all 480 cells of `golden`.

## The year (four runs of the program)

- `y1`: the first life was killed after 45 s while it still generated the stream; the next life generated it again and was killed
  by hand as it began to run. This tests nothing of the topology.
- `y2` (`year2.sh y2 180 "--partition 3" "--partition 1,1,1 --batch 1 --ring 2"`, without syncs): killed in `3` at
  180 epoch lines, resumed from epoch 180 at record 376114 and finished in `1,1,1`, batch 1, ring 2. Digest `4f32e07e…335c`, the one in
  RESULTS.md. `compare y2 --epochs last`: equal, exit 0, about 7 minutes under this load.

## Refused values

`refuse.sh` (145 commands), `killat.sh` (16) and four more in `killflags.log`. Every invalid value exits 64 and makes no directory. Six refusals over a finished
directory, three with `--fresh`, changed no size, time or byte of it.

- `NC-E-USAGE`: partitions `4`, `0,3`, `3,0`, `1,1,1,0`, `0,1,1,1`, `1,0,2`, `1,1`, `2`, `1`, `0`, `0,0,0`, `2,2`, `1,1,1,1`, sums that wrap at
  2^64, 20,001 stages; batch 0, 2^20+1, 2^21, 2^31, 2^32, 2^63, 2^64-1; the same rings and 3, 5, 1000, 1023, 1025, 65535, 2^20-1.
- Exit 64 with a message and **no code name**: what is no number or no value: empty, spaces, a trailing, leading or double comma, `-1`,
  `+1`, `1.0`, `0x10`, `1e3`, 2^64 and above, non-ASCII digits, a flag given twice, `--batch=1`, a topology flag beside `--kill-seed` or `--kill-at`,
  any bad topology inside a `--kill-at` plan. proof-design §2 promises the code name only for `Options::validate` and the
  start checks, so this is no contradiction, but the claim "with a named code" does not hold for them.
- Accepted: leading zeros (`03`, `02,1`, `01`), read as the number; right digest.

In `refuse.sh` the 16 cases with `--kill-at` failed on my own malformed plan; `killat.sh` and `killflags.log` repeat them with a valid one. One case was
refused by the operating system (argument too long) and repeated shorter.

## Not done

- January in the full grid: 80 random topologies of 480 and more; plus 6 kill chains.
- The year in any other pair of topologies; `compare --epochs all` on the year; the year with real syncs.
- Three processes at once for contention, as the dispatch had it: the rules allow two. Pinned cells ran beside one other worker and
  the load of the other agents.
- Topology with `--check-invariants`, `--keep-images` or `--fresh` together, except in refusals.
