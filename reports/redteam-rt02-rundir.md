# Red team rt02-rundir: whole-file damage to a run directory

Binary `redteam/bin/card-year`, SHA-256 `9be04eed…`. All paths below are under `~/projects/card-year-run/redteam/rt02-rundir/`.

**Main result.** No damage to savepoints, stream, manifest or `epochs.tsv` made `run` print a wrong digest. Every wrong digest
with exit 0 came from foreign or overwritten egress or dead letters (B-003, known). An old savepoint image put back never
doubled output. The breaks are an abort in `export`, commands that call a damaged directory good, `generate` replacing the
stream of an existing run, refusals that change files, and hangs on FIFOs.

## What a run directory holds

`ingress.bin`, `ingress.manifest`, `sp.a`, `sp.b`, `egress.bin`, `dlq.bin`, `epochs.tsv`, `export.bin`, `digest.txt`, `lock`,
`command.lock`; with `--keep-images` also `images/epoch-N.img`; for a mutated fixture `base/`; for a kill run `kill-…/`;
briefly `compare.tmp/`, `sp.a.tmp`, `sp.b.tmp`, `export.bin.tmp`.

## Breaks

In each block `cy` is the binary and the directory did not exist before. `repro.sh NAME` runs all but break 1 from an empty
directory (full output `repro2.txt` and `repro3.txt`, identical); `big.sh NAME` runs break 1 (run twice, same result).
`S` is `cy run --fixture short --dir S`, digest `f689d401…`. "Killed" means SIGKILL after the sixth epoch line (`mkpart.py`).

### 1. `export` aborts on an oversized savepoint file (variant of B-020, which was fixed for `start` only)

    cy run --fixture short --dir S; truncate -s 2T S/sp.a; cy export S

Expected `NC-E-IO`, exit 74, as `run`, `check` and `report` give. Seen: SIGABRT, exit 134, no message of its own. The same with
and without `ulimit -v 8000000`. The file is sparse and takes no disk space. With 1 GiB `export` works.
Place, from reading the source: `read_through`, `vec![0u8; len]` in `crates/nanocrick-core/src/savepoint.rs:497`.

### 2. `check` prints `violations 0`, exit 0, with the dead letters gone or replaced

    cy run --fixture hostile-short --dir X; rm X/dlq.bin; cy check X

This stream has 22 dead letters. Also with random bytes, another stream's file, a directory or a FIFO in its place: `check` never
opens `dlq.bin`, and its output does not say so. `compare` finds it. Not in the README or in proof design 13.2.
Same class: `cat S/egress.bin >> S/egress.bin` through a copy, so egress is twice its length: `check` exits 0 with `violations 0`.

### 3. `generate` replaces the stream of an existing run

    cy run --fixture short --dir S; rm S/ingress.manifest
    cy run --dir S --world payments         # refused, CARD-E-STREAM-LOST, 65: right
    cy generate --dir S --world payments    # exit 0: ingress.bin overwritten beside the old savepoints

Afterwards `run` refuses for good with `CARD-E-IMAGE-FOREIGN`. The guard of `run` (PROOF-484) is missing in `generate`. The world
design gives "the directory may hold a run in progress" as its reason for not overwriting, but tests only for the manifest.
Without the wrong `generate`, `cy generate --dir S --fixture short` brings the manifest back and the run resumes to the reference digest.

### 4. A refused `run` changes files (README and design: a refusal leaves every file as it was)

| Damage | Refusal | Changed |
|---|---|---|
| `sp.a`, `sp.b` empty, both sinks missing | `NC-E-SAVEPOINT-INVALID` 65 | empty `egress.bin` and `dlq.bin` created, which hides that they were lost |
| `sp.a`, `sp.b` empty, `epochs.tsv` missing | same | `epochs.tsv` created |
| egress too short, torn last line in `epochs.tsv` | `NC-E-SINK-SHORT` 65 | the torn line is cut off |
| killed run, `dlq.bin` read-only, unreadable or a directory | `NC-E-IO` 74 | `egress.bin` cut to the committed length |

No committed record is lost in any of these. The cause: these refusals come from the engine, after `start` has opened its files.
An I/O error later in the run (74, for example `sp.b` read-only) also leaves the work done so far; I do not count that.

### 5. A foreign `epochs.tsv` is accepted

    cy run --fixture short --dir S
    cy run --world slice --accounts 24 --end-date 2028-01-08 --settlement-period-s 14400 --approvals-per-account 64 \
       --burst-permille 100 --cycle-day-min 5 --cycle-day-max 7 --seed 00000000000000aa --dir O
    cp O/epochs.tsv S/; cy run --dir S; cy check S

Both exit 0 (`run` with the right digest, `check` with `violations 0`) although every epoch line has another run's state root.
`run` appends to the file. `compare S` exits 1. On a killed run it goes further: with the foreign file of a run killed after three
epochs, `run`, `check` and plain `compare` all exit 0, and `compare` prints `equal`; only `compare --epochs all` exits 1.
The output itself is right in all cases; it is the evidence file that is wrong.

### 6. `compare` prints `equal`, exit 0, while both savepoints are garbage or of another stream

    cy run --fixture short --keep-images all --dir K; echo x > K/sp.a; echo x > K/sp.b; cy compare K

Needs a kept image of the last epoch. `compare` then does not mention the pair, while `check` and `run` refuse the directory (65).
Proof design 9.2 says a kept image is enough, so this may be intended; the output does not say which file was compared.

### 7. `kept 9 of 9 images` for nine files that are not images

    cy run --fixture short --keep-images all --dir K; for i in 1 2 3 4 5 6 7 8 9; do echo x > K/images/epoch-$i.img; done
    cy run --dir K --keep-images all

Exit 0. PROOF-424 counts files, so the program does what its specification says; the line still misleads.

### 8. With the newest savepoint and `epochs.tsv` both gone, `check` passes an older state

    cy run --fixture short --dir S; rm S/sp.a S/epochs.tsv; cy check S

Exit 0, `epoch 8`, `violations 0`, of a stream with 9 epochs. `report summary` exits 0 without a remark. `compare` exits 2, and `run`
resumes from epoch 8 and reaches the reference digest. The ingress, which `check` reads, would show that epoch 9 is missing.

### 9. A FIFO in the place of a file hangs the command

    cy run --fixture short --dir S; rm S/ingress.manifest; mkfifo S/ingress.manifest; timeout 10 cy run --dir S   # 124

Also `ingress.bin`, `sp.a`, `sp.b`, `epochs.tsv` (`run`, `check`), `digest.txt` (`run`), the sinks and a kept image (`compare`), and
`sp.a`, `sp.b` under `export`. Limits were 6 to 10 seconds. The command holds `command.lock` while it hangs. Contrived.

### 10. Links that make a result file the stream (variant of B-021, now reached through `run`)

    cy run --fixture short --dir S; ln -sf ingress.bin S/egress.bin; cy run --dir S

Exit 74 `failed to fill whole buffer`, and `ingress.bin` is cut to 53,632 of 173,824 bytes; the directory can never run again. The
same for `dlq.bin` (stream cut to 0 bytes) and for a hard link. With `digest.txt` as the link `run` **exits 0, prints the reference
digest and has overwritten the stream** with its report. With `egress.bin` of a killed run linked to another run's egress, `run`
exits 0 with a wrong digest (B-003) and has also damaged the other run, whose own next `run` exits 0 with a wrong digest.
Contrived; the damage cannot be undone.

## Noted, not counted

- `export` checks nothing against the manifest: with images of another stream it exits 0 and writes them. It also exits 0 with the older
  epoch when the newer image is damaged, and does not say so. It prints the epoch and claims nothing more.
- `export.bin` replaced by a directory: refused (74), and `export.bin.tmp` is left behind.
- Image A copied over B, or B over A: refused with exit 70 `NC-E-INVARIANT`, whose message names no way on. Removing one of the two works.

## What was tried

| Attack | Script | Count | Outcome |
|---|---|---|---|
| Damage by file, 6 commands each on a fresh copy | `sweep.py`, `results/*.jsonl` | 725 damages, 4,349 commands | no panic, no signal; hangs only on FIFOs (one other timeout was my own pause of the script; run again twice, it ends) |
| of these, `run` with exit 0 | same | 453 | 445 reference digest, 8 wrong, all B-003 (sink overwritten at full length) |
| January killed at epoch 15 | `jan.sh`, `jan2.sh`; `jan1.txt`, `jan2.txt` | 19 damages and a control | reference digest or a named refusal |
| `payments` killed at epoch 40 | `jan2.sh`; `pay.txt` | 15 damages | same |
| Old images put back during repeated kills, random topology | `rollback.py` | 30 rounds: 24 pairs put back, 5 mixed from two deaths | 30 of 30 reference digest, `compare` and `check` exit 0 |
| Links, FIFOs, read-only directory, `--fresh`, `compare.tmp`, 2 TB sparse files | `manual.sh`, `misc.sh`; `manual1.txt`, `misc1.txt` | 41 and 15 cases | breaks 3, 7, 9, 10; the abort of break 1 |

`sweep.py` states: `short` finished (with kept images) and killed at epoch 6, `hostile-short` killed at epoch 7 with tails in both sinks.
Damages: delete; cut to 0, to half, by 1, 64, 128, 4096 bytes; append 1 byte, LF, a zero record, the last record, 5,000 random bytes;
random or zero bytes; doubled; the file of another run or an older copy, copied or linked; chmod 000 and 400; directory; FIFO;
dangling link; and up to 36 combinations of several files.

**The roll-back question.** With an old image put back, `run` resumes from the old epoch, cuts both sinks back to that epoch and writes them
again, so nothing is doubled and the digest is the reference. If the sinks are also older and shorter than the image counts:
`NC-E-SINK-SHORT`, 65.

**Held:** every damaged or foreign stream or manifest was refused by `run`, `check`, `compare` and `report`; images of another stream were
refused by `run` and `check`, also when only one of the two was foreign; a damaged newer image falls back to the older one and ends at
the reference digest; `--fresh` refused three damaged or mismatched directories with no file changed, repaired one full of foreign
files, and did not follow links to other directories.

## Not done

- `--world year`; the finished states of January and `payments` in the sweep.
- `sweep.py` did not finish two file groups: the last kept image (epoch 8) in part, and for the killed `short` run only
  `epochs.tsv`, the savepoints and the sinks were damaged.
- Damage inside a `kill-…/` or `base/` directory, `check --previous`, `report statements` and `decisions`.
- Damage made while a command runs (B-013), full disks, other file systems.
- `--kill-at` was not used to stop runs; all partial runs come from SIGKILL.
