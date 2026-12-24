# rt05-limits: a file system and a kernel that say no while the process lives on

Target: `redteam/bin/card-year`. Host clock 07:37 to 08:17. Scripts and logs: `~/projects/card-year-run/redteam/rt05-limits/`
(called S). Every case below, unless it says otherwise: run under the limit, judge exit code, message and digest, lift the
limit, give the same `run` command again, and compare digest, egress, dead letters and export with an untouched run.

## Result

The storage path held: no refused write, short write, failed sync, full disk or missing permission gave a wrong digest, a
panic or a directory that a plain `run` could not finish. What broke is outside it: threads, memory, and files in the run
directory that are not ordinary files. Breaks 1 to 5 were each seen at least twice from an empty directory
(`repro.sh`, `repro2.sh`, logs beside them).

`B=~/projects/card-year-run/redteam/bin/card-year`

### 1. Panic (exit 101) when the system gives no thread

    (ulimit -u 1; $B run --fixture short --dir d); echo $?

- Expected: a named error and a documented exit code. Seen: `thread 'main' panicked at .../std/src/thread/scoped.rs:206:46: failed to spawn thread: Os { code: 11, kind: WouldBlock ... }`, exit 101.
- Cause: `s.spawn` in `crates/nanocrick-core/src/pipeline/exec.rs` panics on failure.
- Other ways to it: `RLIMIT_AS` of 10 MB, `RLIMIT_DATA` of 3 to 4 MB, and an injected EAGAIN at any stage thread (1st, 2nd or 3rd with `--partition 1,1,1`). No hang in any of them.
- January, 32 cases with EAGAIN at thread 1, 2, 3, 4, 5, 9, 20 or 60 (`one.py slice thread`): 8 panicked, 24 ended with the reference digest.
- After the limit is lifted, `run` gives the reference digest.

### 2. Death by SIGABRT when memory runs out

    (ulimit -v 8000; $B run --fixture short --dir d); echo $?      # also 12000

- Seen: `memory allocation of 524288 bytes failed`, exit 134 (SIGABRT). January aborts at address-space limits from 25 to 70 MB (at 30 MB it panics as in break 1) and passes at 90 MB.
- January at 7 MB is a named refusal instead (exit 70, "the oracle refuses parameters ... cannot be allocated").
- After lifting: reference digest. This is Rust's default behaviour; whether it is worth changing is a judgment.

### 3. Hang on a FIFO in the run directory

    $B generate --fixture short --dir d; mkfifo d/sp.a; timeout 15 $B run --dir d; echo $?     # 124

- Expected: a refusal. Seen: no output, no end. Reproduced twice, with 15 s, for `sp.a`, `digest.txt`, `epochs.tsv` and `ingress.manifest` (for the last two, put the FIFO in place of the file).
- Seen once each with a 6 s limit: `sp.b`, `ingress.bin`, `ingress.bin.tmp`, `ingress.manifest.tmp`, `export.bin.tmp`.
- `egress.bin` and `dlq.bin` as FIFOs are refused properly (74 or 65).
- Relative: `epochs.tsv` or `ingress.manifest` linked to an endless device (`/dev/zero`, `/dev/full`) is read without a bound. It did not end within 6 s; under `ulimit -v 2000000` it ends with 74 "out of memory". Without a limit it would go on taking memory (not tried to the end).

### 4. Exit 0 and the right digest while the run destroys its own input

    $B generate --fixture short --dir d; ln d/ingress.bin d/digest.txt      # or ln -s ingress.bin d/digest.txt
    $B run --dir d       # exit 0, reference digest; ingress.bin is now 828 bytes of text
    $B run --dir d       # exit 65 CARD-E-INGRESS-MISMATCH; the directory is lost

- The same with `export.bin.tmp` (ingress becomes the 114688-byte export, exit 0). With `sp.a` as a symlink to the ingress in a completed directory: exit 0, ingress overwritten (seen once).
- With `egress.bin` or `dlq.bin` linked to the ingress the run ends with 74, but the ingress is cut to 0 bytes first: a refusal that destroyed a file. `egress.bin` twice, `dlq.bin` in one sweep.
- Contrived: somebody must plant the link. B-021 (sinks that are one file) is the nearest known break.

### 5. A sentence of the design is false: results follow links out of the directory

proof-design.md §2.1, "One directory per command": "`generate`, `mutate` and `run` lock and write only the directory they are given and what lies in it."

    $B generate --fixture short --dir d; echo x > other; ln -s $PWD/other d/digest.txt; $B run --dir d    # exit 0

- `other` is overwritten. Also with `export.bin.tmp`, `egress.bin`, `dlq.bin` (cut to 0) and `epochs.tsv` (needs an empty target). Twice each.

## Table: limit, exit code, message

| Limit | Exit | Message (last line of stderr) | Lifted |
|---|---|---|---|
| File size, ingress being generated | 74 | `cannot write .../ingress.bin.tmp: File too large` | reference |
| File size 0 to 20 bytes, stream present | 74 | `NC-E-IO: .../epochs.tsv: File too large` | reference |
| File size below 128, stream with dead letters | 74 | `NC-E-IO: .../dlq.bin: File too large` | reference |
| File size, savepoint image, first to last byte (short, payments, January) | 74 | `NC-E-IO: .../sp.a: File too large` | reference |
| Full disk (real), by size | 74 | names `ingress.bin.tmp`, `sp.a`, `sp.b`, `egress.bin`, `dlq.bin`, `export.bin.tmp` or `digest.txt`: `No space left on device` | reference |
| No inodes left (real), 2 to 15 | 74 | names the file that could not be made | reference |
| Failed `fsync` / `fdatasync`, each call | 74 | names the file or directory: `Input/output error` | reference |
| Open files 3 | 127 | the dynamic loader fails, not the program | reference |
| Open files 4 to 10 | 74 | `Too many open files`, names the file | reference |
| Open files 11 and up | 0 | none, reference digest | |
| Address space 2 to 4 MB / 5 MB | SIGSEGV / 127 | none / loader error, before the program starts | reference |
| Address space 7 to 12 MB (short) | SIGABRT, 101 | breaks 1 and 2 | reference |
| Data segment 0.25 to 5 MB (short) | SIGABRT, 101 | breaks 1 and 2 | reference |
| Stack 8 and 16 KB | SIGSEGV | none | reference |
| Stack 32 KB | 0, and SIGABRT on the second run | `thread 'main' has overflowed its stack` | reference |
| Stack 64 KB and up | 0 | none | |
| CPU time | SIGXCPU or SIGKILL | none (the kernel's signal) | reference |
| Processes 0, 1, 2, 10 | 101 | break 1 | reference |
| Directory 555, 000, 666 | 74 | `command.lock: Permission denied` (555 on a started directory: `export.bin.tmp`, after the run) | reference |
| Directory 311 | 74 | names the directory | reference |
| Parent 000, 444, 555 | 74 | names the directory (555 with the directory there: 0) | reference |
| A file 444, 000, 200 | 74 | names the file (0 where the file needs only what is left) | reference |
| `chmod 555` in the middle of January | 74 | names the next file to be made | reference |
| Egress or dead letters to `/dev/null`, `/dev/full` or a FIFO, fresh | 74 | `NC-E-IO: ...: Invalid argument` | reference |
| Egress to the same, completed directory | 65 | `NC-E-SINK-SHORT` (dead letters: 74) | reference |
| Path of 3,950 to 4,070 bytes | 0 | none | |
| Path of 4,075 bytes and up | 74 | `File name too long` | not applicable |
| Standard output full, or its reader gone | 74 | `NC-E-IO: standard output: ...` | reference (full) |

## What held, with counts

- **Every single libc call failed in turn** (`inj.py`, with an `LD_PRELOAD` library `shim.c`): write, pwrite, read, pread, fsync, fdatasync, ftruncate, flock, rename, unlink, mkdir, open; once, from then on for ever, and for writes after half the bytes. 4,623 cases: `short` (three passes), `hostile-short` with `--partition 1,1,1 --batch 16 --ring 2`, `payments` with `--partition 2,1` (sampled where an operation has 80 calls or more). No break but the thread one, and one oddity below. The error number was one per operation (ENOSPC, EIO, EMFILE, ENOLCK).
- **Other commands under the same injection** (`cmds.py`, 1,018 cases, `short`): `compare`, `compare --epochs all`, `check`, `report summary`, `export`, `check-stream`, `run --fresh`, `--keep-images all --check-invariants`, `--kill-seed 7 --kills 3`. None printed `equal`, `violations 0` or a digest together with an error, and none exited 0 with other output than the undisturbed command.
- `run --fresh` whose removal fails after both images are gone: 10 cases; a plain `run` then refuses with `CARD-E-IMAGES-LOST` and names `--fresh`. That is the documented behaviour (§2.3), not a break.
- **`RLIMIT_FSIZE`** (`fsize.py`): 486 limits, two runs under each: short from empty 105, and with the stream present short 105, hostile-short 108, payments 108, January 60.
- **Really full file systems** (`nospc.py`, a small tmpfs mounted in an unprivileged user namespace, no root): 224 sizes and inode counts, two runs under each, over short, hostile-short, payments and January.
- **Permissions** (`perm.py`): 84 cases on a new, a half-run and a completed directory; `chmod 555` during January: 18.
- **Paths** (`paths.py`): 204 cases (17 names; `/dev/null`, `/dev/full`, FIFO, link to a FIFO, directory, dangling link, link to the ingress). A run directory behind a symlink works; a link loop or a dangling link is refused with 74.
- **tmpfs**: 12 pairs of concurrent `run`s: always one 0 and one 75 (`CARD-E-LOCKED`). 14 January runs, each killed up to 6 times with `kill -9`: reference digest. One `--kill-seed 7 --kills 8`: reference digest.

## One unexplained result, not counted as a break

In the first pass over `short`, the case "8th write fails once" ended with 74 as it should, and the next `run` refused with
`NC-E-SINK-SHORT: egress holds 0 records, committed offset is 72`. It did not come back in 40 repetitions of that case or in
two more full passes. I had just stopped an earlier sweep and replaced its scratch directory by a symlink, so a leftover
`card-year` of that sweep was probably still writing to the same path (the situation of B-013). I did not prove that.

## Observations, no break

- When the append of an `epoch` or `life` line fails, the message lacks the `card-year: ` prefix that all others have.
- A failed read during the stream check names `ingress.bin` without its directory.
- A second `run` in a completed directory needs room for one more export: it can end with 74 where the first run passed.

## Notes on method

- Most sweeps ran on `/dev/shm`, because a run on the shared disk took 4 s under this morning's load. The three reference runs were on ext4. A real I/O error of a disk was only simulated.
- In the first pass, the 63 cases "all writes fail from the n-th on" also blocked stderr, so they had no message to judge; the later passes left stderr alone.
- For a few minutes three of my sweeps ran at once instead of two.

## Not tried

- A failing sync, short write or full disk in January or the year under injection (January had file-size limits, full disk and thread failures only; the year nothing).
- `RLIMIT_FSIZE` that bites in the egress file: the images are larger than the egress in every world used, so the image hits the limit first. Egress failures come from injection and the full disk.
- A read-only remount during a run: tried 26 times, but the kernel refuses it while a file is open for writing, so it only landed after the end.
- EINTR, EDQUOT, memory pressure from a cgroup, network or FUSE file systems, `attack`, `measure` and `mutate` under limits.
