Lines in scope 37 (25 new, 12 reworded): 36 as written, 1 differs (573), 0 not found. BLOCKING 3, NON-BLOCKING 4, FORK 1. Shown 7, suspected 1.

# Inspection C, lane fix-export (`cc/m-fix-export`, 83a8301)

Scripts are in `~/projects/card-year-run/scratch/code-fix-export/insp/` (`a.sh`, `live.sh`, `plants.sh`, `control.sh`; run with `insp/a.sh $PWD/insp/cy`). Stream: `hostile-short`, last epoch 9 in `sp.b`.

## BLOCKING

**B1. One changed digit in `epochs.tsv` makes an older state "the last recorded" again (B-075; B4 of inspection A is only partly closed). Shown.**
`epochs.rs:141` (`parse_line`), used by `image.rs:267` (`stands`); lines 1000, 1022.
An `epoch` line holds the epoch id twice: as a field, and inside its 128 header bytes. Nothing compares the two. Change the field of the last line from 9 to 1 and damage the image of epoch 9 (`a.sh`, second case):
```
$ export d          epoch 8, 114688 bytes, d/export.bin                              => 0   (the right export.bin is replaced)
$ check d           violations 0 / judged the state at epoch 8, the last that epochs.tsv records   => 0
$ report summary d  reported is epoch 8, from d/sp.a                                 => 0
```
The line still holds the header of epoch 9. It takes two faults, as do the lane's own test rows for a malformed line and a turned last LF.
Smallest fix: `parse_line` refuses a line whose epoch id, offsets or `state_root` differ from its header; 1022 (or 023) says that such a line is malformed. This also changes `run` and `compare`, which use the same reader.

**B2. `export` destroys a file of a run directory that lies inside `DIR` (B-076). Shown.**
`export_cmd.rs:45-47`; line 1009 ("does not lie in `DIR`") and design §2.1 ("judged against `DIR` alone").
`d/inner` is a complete run directory (made with `cp -a`):
```
$ export d --out d/inner/egress.bin   => 0, and d/inner/egress.bin differs from the run's
$ export d --out d/inner/sp.a         => 0, and d/inner/sp.a differs from the run's
```
The code does what the line says; the line has the hole. The reason the design gives concerns `DIR` inside another run, not another run inside `DIR`.
Smallest fix: also judge `FILE` against every directory between it and `DIR` that holds a manifest. Reword 1009 to match.

**B3. `export` destroys a kept image when `images/` is a link. Shown.**
`export_cmd.rs:45-49`; line 573 (differs).
With `d/images` a link to `../store/images`, `export d --out d/images/epoch-1.img` exits 0 and `store/images/epoch-1.img` is replaced. The resolved path is no longer in `DIR`, and no manifest lies above it. 573 names every file in a directory that §2.1 names, and `images/` is one.
Smallest fix: judge the path as given as well as the resolved one, or compare the resolved parent with the resolved `DIR/images`, `DIR/base` and so on.

## NON-BLOCKING

**N1. Six wrong implementations pass the tests. Shown.** Each was planted behind an environment switch. I ran all of `proof-check` and the 50 of 163 `proof-core` tests that match `export image report newest epoch`; the other 113 and the other test binaries were not run. A control plant (an image later than every line accepted) failed two tests, so the switch reaches the commands. I also saw plants 2, 4, 5, 6 and 7 change the output of the command on a directory made for it.

| Plant | Wrong behaviour that passes | Test to add |
|---|---|---|
| 1 | `choose` reads `epochs.tsv` once, before the images; 1024 is tested only on the helper `between_two_readings` | `check` with `epochs.tsv` changed between the readings, e.g. by a FIFO |
| 2 | a sound foreign savepoint file is ignored; `report` then exits 0 without a remark where it must give `CARD-E-IMAGE-FOREIGN` | foreign newest image beside the last recorded one, with `report` |
| 5 | only `state_root` is compared, not the 128 bytes (1000) | a line that differs in another header byte; the resealed-cursor test, now with `--epoch`, should also require 65 without it |
| 6 | only the nearest directory with a manifest is judged (1009) | `other/kill-7-1/killed/` with a manifest of its own |
| 7 | `check` and `report` leave the damaged file out of the `CARD-E-NOT-LAST` message (1002) | require `sp.a` or `sp.b` in that message |

Plant 4 passes too: only an unfinished end that begins with `epoch` counts, not `e` (1000). A row with the tail `e` closes it.

**N2.** `gym/card-year/README.md:45` still shows `check` ending in `violations 0`; the line `judged` now follows (N12 of inspection A).

**N3.** `export d --out d/kill-list.img` exits 64: every first name that begins with `kill-` is taken for a kill directory (`export_cmd.rs:36`). §2.1 says any other name is written. Shown; the refusal is safe.

**N4.** Suspected: on a file system that ignores case, `--out d/EGRESS.BIN` passes `is_own`, which compares exact names, and replaces `egress.bin`. Not tried, since work under `/mnt/c` is forbidden.

## FORK

**F1.** A malformed `epochs.tsv` and no valid image. 1022 read alone gives `CARD-E-EVIDENCE` (65); 417 and 418 give `NC-E-INPUT-MISSING` (66) and `NC-E-SAVEPOINT-INVALID` (65). The code takes 417 and 418 (`image.rs:235`). Shown.

## The eleven blocking findings of inspection A

- Closed: B1, B2, B3, B5, B6, B8, B9, B10, B11 (B11 in the code; its wiring is untested, plant 1).
- Partly closed: B4 (its own example, one spoiled digit, still passes when the result is a number: B1 above) and B7 (a link into another run is refused, a link out of `DIR` is not: B3 above).
- B5, B8, B9 and B10 were judged by reading the code and the tests, not by an attack of mine.

## Healthy directories

- Accepted with exit 0 by all three commands: a finished run, and a directory with one image and one line (built by hand from a kept image). `check` and `report` also accept a run after its restart.
- A killed run whose last line is missing or unfinished, or that has no `epochs.tsv`, is refused as the design rules. `run` ended the refusal in each case, and also with a damaged newest image.
- Beside one live run of `golden`: 49 calls of `check` and `report` exited 0, 50 exited 66 before a manifest or image existed, none exited 65 or 75. That is one run, not a proof about the window between image and line.

## Changed tests

- The resealed images now judged with `--epoch` keep their old assertions. What is lost: no `proof-check` test gives such a directory to plain `check` and requires 65 (plant 5).
- The golden text of `check` is still compared byte by byte, with the new line added.
- The `epochs.tsv` that tests now write matches the image under test; I found no assertion removed.

## Where I looked

Hardest: `image.rs` (`choose`, `stands`, `read_file`), `export_cmd.rs`, `check_dir`, `epochs.rs`.
Not checked: `run`'s own export, which still uses `export.bin.tmp`; a kill during an `export` (the design says the temporary file stays); the suites outside the two test binaries. The scratch copy holds the plants in `image.rs` and `export_cmd.rs`; the originals are `insp/image.orig` and `insp/export.orig`. Its `target/` is deleted.
