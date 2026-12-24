# Red team rt14-concurrent: two things at once in one run directory

Target: `~/projects/card-year-run/redteam/bin/card-year`. Scripts: `~/projects/card-year-run/redteam/rt14-concurrent/`
(`lib.sh` sets `B`, the binary, and `W`, the scratch). 2026-12-24, 07:37 to 08:21 CST, load 6 to 66.

**The shim.** The disk was shared by all agents and one `fsync` took 76 to 688 ms. Where a line says *shim*, the program
ran with `LD_PRELOAD=nosync.so`, in which `fsync`, `fdatasync` and `sync_file_range` do nothing. `slownew.so` is the same,
but `fsync` of a file named `*.new` takes 100 ms. Everything else ran the plain program.

**How the lock works.** Two `flock`s, non-blocking, released by the kernel. `command.lock` (a file) is held by `generate`, `mutate`,
`run`, `compare` and `export` to their end. `lock` (a file) plus the directory itself are held by the pipeline inside
`start` only. `check`, `report` and `check-stream` take neither.

## Breaks

### 1. Ctrl-C or a kill of `run --kill-seed` leaves a life running, and the same command then fails

    P="run --fixture short --kill-seed 7 --kills 2 --dir D"
    card-year $P        # Ctrl-C, or kill -9 of this process, while a life runs
    card-year $P        # at once

- Expected: exit 0 with `f689d401...`, or exit 75. proof-design.md §2.1 says "a parent that was itself killed leaves
  nothing to clean up".
- Seen, second command: usually exit 0 and the right digest, but often exit 1 or 74 with a failure that blames the engine:
  - `failed: life 0, survivor as predicted: the survivor must be epoch 0, found 5`
  - `failed: life 0, no image for survivor 0: no image may exist with survivor 0, found one`
  - `failed: the reference run exited with 65: NC-E-SINK-SHORT: egress holds 0 records, committed offset is 360`
  - `failed: the reference run exited with 74: NC-E-IO: .../reference/sp.a: No such file or directory`
  - `.../kill-7-5: Directory not empty (os error 39)`, exit 74
- How often:

| Stream | Signal | Shim | Second command failed |
|---|---|---|---|
| short | Ctrl-C to the process group, random moment | no | 3 of 12 |
| short | the same | yes | 2 of 101 |
| short | Ctrl-C at the first `reference/sp.a` | no | 0 of 8 (a life was still running in all 8) |
| short | SIGTERM to the parent | no | 2 of at most 14 (loop cut off by its time limit) |
| short | SIGKILL to the parent | yes | 15 of 150 |
| January | SIGKILL to the parent | no | 1 of 7 |

- No wrong digest with exit 0 was seen. The failures are false alarms. I did not count how often a third try passes.
- Cause (read): `spawn_in_group` puts each life in its own process group, so Ctrl-C does not reach it, and nothing ends it with
  its parent. Lives do not hold `command.lock`. The second parent removes `kill-7-2/` and makes it again; the orphan reaches
  its files by path and writes its images into the new directory. The lock on the old directory protects nothing there.
- Scripts: `a14-ctrlc.py 12 2.5`, `a1b-orphan.sh short 5 150 150 KILL`, `a1-orphan.sh`.

### 2. A run directory moved away under a run: two runs in one directory, exit 0 with a digest of no stream, a finished run destroyed

    P="--accounts 50 --end-date 2028-01-05"; Q="$P --clearing-lag-weights 50,35,10,3,2"
    card-year run $P --dir d &                # A; Ctrl-Z (SIGSTOP) once d/sp.b exists
    mv d d.old
    card-year run $Q --dir d                  # B: exit 0, digest d63696fb..., check: violations 0
    fg                                        # A goes on

- Expected: A refuses, or ends in its own directory with `01c1bcfc...`.
- Seen: A **exits 0**, prints the identity of B's stream (`2bc576d6...`) and digest `84ca1e1b...`, which belongs to neither
  stream (A alone `01c1bcfc...`, B alone `d63696fb...`).
- B's finished directory is destroyed: `check d`, `compare d` and `run $Q --dir d` all exit 65, `CARD-E-IMAGE-FOREIGN`.
- Twice from nothing without the shim (`a4b-ctrlz.sh`), twice with it and the internal flag `--pause-at` (`a4-move.sh`).
- The two streams were chosen to have equal counts of approvals (234). With streams of different counts A exits 1, and B's
  directory is destroyed all the same (2 of 2, shim).
- Same stream in both, B behind A and then killed: B's directory holds A's image of epoch 9 and 42 egress records. Every later
  `run --dir d` exits 65, `NC-E-SINK-SHORT: egress holds 42 records, committed offset is 419` (2 of 2, shim). I did not try
  `--fresh` on it.
- Same stream, B finished before A goes on: nothing wrong (2 of 2, shim).
- Cause (read): the lock is on A's old directory (the inode), but every commit, the end checks and the digest use the path.
- Relation to what is known: a variant of B-013 and B-014. engine-design.md §5.4 says that a rename "takes the resolved path away
  from under the run". It does not say that the run goes on in a directory whose lock it does not hold. With `rm -rf d`
  instead of `mv` (`a4c-rm.sh`, shim) A did the same in 1 of 2; in the other A had already committed
  its last epoch when it was stopped, exited 1, and B's directory stayed good.

### 3. `command.lock` removed during the last step of a run: exit 0 with a wrong digest

    cp -r <finished January directory> D; rm -f D/export.bin
    card-year run --dir D &                   # run 1; SIGSTOP when D/export.bin.tmp or D/export.bin appears
    rm D/command.lock
    card-year run --fresh --dir D &           # run 2, somewhere in the middle
    kill -CONT <run 1>

- Expected: run 2 exits 75, or run 1 does not pass.
- Seen: run 1 **exits 0** with digest `88d8e0b8...`; the reference is `fd486ba3...`. Run 2 then ends with the reference.
- 7 of 8 with the shim, 2 of 2 without (`a7-cmdlock.sh`; run 2 is held at record 40000 by the internal `--pause-at`). In the
  eighth, run 1 was stopped after its export was in place and it printed the reference digest.
- Cause (read): the lock on the directory (the fix of B-015) ends with `start`. The export and the digest after it are covered by
  the file `command.lock` alone, and a removed file is no lock.
- Also with `command.lock` removed: `run --kill-seed`, `export`, `compare` and `generate` are let in beside a live `run` (exit 0,
  0, 2, 0). `run` and `run --fresh` are still refused with 75 while the pipeline itself runs.

### 4. `attack X --record` beside `attack Y --record`: a row is lost with exit 0, or a passed suite exits 74

    card-year attack invariants --scale fast --record &  card-year attack determinism --scale fast --record

Each side in a loop, in a scratch Git repository, `slownew.so` (`a12b.sh SECONDS`):

| Loop | `invariants`: exit 0, exit 74, rows in the file | `determinism`: exit 0, exit 74, rows |
|---|---|---|
| 75 s | 65, 5, 66 | 35, 4, 35 (one more run of 40 ended otherwise; I did not keep its exit code, and it did not recur) |
| 60 s | 35, 7, 39 | 30, 2, **26** |
| 40 s | 57, 6, 57 | 19, 7, 19 |
| 65 s | 47, 12, 53 | 62, 6, **56** |

- Expected: a row for every suite that exits 0. Seen: 4 and 6 rows of suites that exited 0 are missing, and rows are present for
  suites that exited 74 with `gym/card-year/RESULTS.md: No such file or directory (os error 2)`.
- Without the shim: 11 recorded runs in 120 s, all exit 0, no row lost. The defect needs two suites that end within one `fsync`;
  with the real program I did not hit it.

- Cause (read): both read `RESULTS.md`, write the shared name `RESULTS.md.new` and rename it, without a lock. The lock of
  `attack` is one for each suite. The design names only `measure` beside `attack --record`.

### 5. Files changed under a running `run`: the end checks pass wrong results

All with the shim, `--fixture short` held at record 650 by `--pause-at`, then the change, then the run goes on (`a5-under.sh`,
`a5r.sh`). These are variants of B-013 and B-003: another program writes into the directory.

| Change | `run` | Printed | Afterwards | Times |
|---|---|---|---|---|
| 10 bytes appended to `egress.bin` | exit 0 | wrong digest | `run` again: exit 0, wrong digest; `compare` 1, `check` 1 | 3 |
| last egress record replaced by zeros | exit 0 | wrong digest | the same | 3 |
| 60 bytes appended to an empty `dlq.bin` | exit 0 | wrong digest | `run` again repairs it | 3 |
| 60 bytes appended to `dlq.bin`, `hostile-short` | exit 0 | wrong digest | `run` again: wrong; `compare` 1, **`check` 0** | 1 |
| one committed egress byte changed | exit 0 | wrong digest | `run` again: wrong; `compare` 1, **`check` 0** | 1 |
| `ingress.manifest` of another stream put there | exit 0 | right digest under the **other stream's identity** | 65 | 3 |
| January, an unread ingress record overwritten by the one before it (two different records) | exit 0 | wrong digest | not run | 1 each |

- The first and third rows need no guess about time: the file length is no multiple of 128, and the end check counts
  `length / 128` and does not look at the rest (`records_in` in `run/outcome.rs`, `sink_records` in `proof/run_cmd.rs`).
- `ingress.bin` and the manifest are not hashed again at the end.

### 6. `export A --out B/FILE` replaces files of another run, also while that run holds its lock

`card-year export ref-hostile-short --out D/egress.bin`, with a run paused in `D`: exit 0 (shim; three times for each file, `sp.a` once).

| FILE | The run in D | `run --dir D` afterwards |
|---|---|---|
| `egress.bin` | exit 1 | **exit 0, wrong digest** `0a976d66...` |
| `ingress.bin` | exit 0, reference | 65, the stream is gone |
| `epochs.tsv` | exit 65 | 65 |
| `sp.a` | exit 0, reference | exit 0, reference |

`export` refuses the names of a run directory only for the directory it exports from, and does not look at the lock of the
other one.

### 7. Two `export`s to one `--out` file

400 pairs, two different runs (shim). 331: both exit 0, the file is one of the two. 51: one exits 0 and
the other 74, and the file holds the export of the one that **failed**. 10: both fail (65 and 74) and leave the file **empty**.
8: one failed, and the file is that of the one that passed. Never a mixture of the two. Cause (read): the shared temporary name `FILE.tmp`.

## Known gap shown: `measure` beside `attack --record`

`a13-measure.sh`, once, with the write of `measure` stretched to 4 s: the suite's row is recorded, and `measure` exits 74 after all
its runs, `RESULTS.md: No such file or directory`. The whole measurement is lost, not the row as the design expects.

## Smaller things

- `check` and `report` beside live `run --fresh` loops give false failures, never a false pass that I could tell. `check`, 167
  calls: 82 exit 0, 62 exit 66, 17 "newest valid savepoint: epochs.tsv records epoch 5, and the image judged is of epoch 4", 6
  with false violations (`V17: ... expected 1 egress records, found 0`). `report`: 91, 62, and 14 exit 1. `check-stream`: 167
  of 167 exit 0. The README does not say that these must not run beside a run.
- `kill -9 P; card-year run` without waiting for P to be gone: 10 of 50 refused with 75. The kernel had not finished P.
- `lock` and `command.lock` as hard links of one file: `run` refuses itself with 75, "another run holds the lock".
- `run --dir D/kill-7-25/killed` during the kill run of D is let in and fails that kill run (15 of 15). `compare` there: 1 of
  15 kill runs ended with 74, which I did not look into. `export` of `reference`: 0 of 15.

## What held

| Attack | Count | Outcome |
|---|---|---|
| Two `run`s at once, empty directory | 100 pairs (shim) | 96 one refused with 75; 4 ran one after the other; every digest right, `compare --epochs all` 0 |
| Two `run`s at once after `kill -9` | 100 pairs (shim) | 97 and 3, the same |
| Three `run`s at once | 40 (shim) | one or two passed, the rest 75, digests right. Ten at once not tried: limit of 3 processes |
| `run`, `compare` and `export` at once after `kill -9` | 60 (shim) | each passed or was refused; no wrong digest, every export passed `check`, every later `run` right |
| 7 locking commands against a held directory | once each, holder paused and holder under SIGSTOP | all 75 at once, no file changed, holder ends with the reference |
| `run` and `compare` through a link, `D/.`, `D/`, `D/../D` | once each | 75 |
| `lock` and `command.lock` removed or replaced; `run`, `run --fresh` | once each | 75 (but see break 3) |
| Lock files read-only | once | 74, and works again when writable |
| Same suite of `attack` twice at once | 20 pairs (shim) | always one pass and one exit 2 |
| During a run: images removed, damaged or foreign; `epochs.tsv` or both locks removed; `ingress.bin` replaced by rename | once each (shim) | exit 0, reference digest |
| During a run: sinks cut, removed or replaced by a copy, 128 bytes appended | once each (shim) | exit 1 or 74 |

A failed run (exit 1) still prints its wrong digest on stdout; the design says so.

## Not tried

Ten processes at once; `--world year`; two streams swapped during the hash (B-013 itself); a file system without `flock`; a
bind mount; `mutate --from` a directory that is being written; two `measure`s with different `--lock` files; the suites `power`,
`oracle`, `external` and `mutants` beside each other.

## Scripts

`a1-orphan.sh`, `a1b-orphan.sh`, `a1c.sh`, `a14-ctrlc.py` (1); `a4-move.sh`, `a4b-ctrlz.sh`, `a4c-rm.sh` (2); `a7-cmdlock.sh` (3);
`a12-record.sh`, `a12b.sh`, `a13-measure.sh` (4); `a5-under.sh`, `a5r.sh` (5); `a2-lock.sh`, `a6-locks.sh`, `a8-readers.sh`,
`a11-nested.sh`. The attacks of 6, 7, the same-stream part of 2, the three at once and the 60 rounds were typed at the shell and have no script.
Before a rerun: `a5r.sh` and `a6-locks.sh` need `gen-short` and `gen-hostile-short`, which `a5-under.sh` makes;
`a7-cmdlock.sh` needs `ref-slice`, a finished `run --fixture slice`; `a12*` and `a13` use the scratch Git repository `att/`.
