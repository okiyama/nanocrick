# Red team rt04-signals: signals and output channels

Binary: `redteam/bin/card-year`. Scripts and logs: `~/projects/card-year-run/redteam/rt04-signals/`.
"REF" is the reference digest: `9d2750f6…` (payments), `fd486ba3…` (January), `4f32e07e…` (year).

**Method note.** The disk was so loaded that one fsync took about 0.5 s. Most loops therefore ran with
`LD_PRELOAD=nosync.so` (`nosync.c`: fsync, fdatasync, syncfs and sync_file_range return 0). A signal does not lose the
page cache, so this changes timing only. Break 1 was also reproduced without it. Break 2's exit-0 half was seen
without it, and its two-times-from-empty check used it. Break 3 was seen with it only.

## Breaks

### 1. The parent of a kill run dies, its child lives on, and the same command run at once fails
Each life runs in a process group of its own and does not notice that its parent is gone. Ctrl-C, SIGTERM, SIGHUP,
SIGQUIT, SIGKILL, SIGALRM or SIGUSR1 to `run --kill-seed` leaves it writing into `kill-7-25/reference` or `killed`.
The orphan does not hold `command.lock`, so the repeated command passes the lock, deletes the directory and makes it
again. The orphan opens its files by path, so it then writes into the new one; its lock is on the deleted inode.

    timeout -s INT 1.5 card-year run --world payments --kill-seed 7 --dir D
    card-year run --world payments --kill-seed 7 --dir D

(`orphan.sh "--world payments" 1.5 D`.) Expected: REF, exit 0. Seen, depending on the moment:
- exit 1, `the reference run exited with 74: NC-E-IO: …/reference/sp.a: No such file or directory`
- exit 1, `the reference run exited with 65: NC-E-SINK-SHORT: egress holds 0 records, committed offset is 48`
- exit 1, `the reference run exited with 65: CARD-E-SINK-MISSING: …/reference/egress.bin: the file is gone and a savepoint counts its records`
- exit 1, `life 0, survivor as predicted: the survivor must be epoch 0, found 6`
- exit 74, `…/kill-7-25: Directory not empty (os error 39)`
- once only: exit 1 with a full summary and the wrong digest `2a79d41a…` on stdout, and `life 25, digest equals the reference` failed

Frequency, every trial from an empty directory: 4 of 8 without the shim (`orphan-noshim.log`), 4 of 24 with it
(`orphan-shim.log`), 11 of 40 with it over eight signals (`b_orphan.py payments 40 1 now 25 1.3`). In a further loop, which its time limit cut off
after 33 trials, 3 (`b-now.log`). January: not reproduced in the few trials that finished.
Limits of the break: never exit 0 with a wrong digest. In the 14 failures of `b_orphan.py`, the command run once more after the
orphan had ended gave REF. When the first repeat waited for the orphan, 24 of 24 passed (`b-wait.log`). A plain `run`
in the parent directory gave REF after every completed trial.
Suggestions, not tried: PR_SET_PDEATHSIG on the lives, or let a life inherit the lock.

### 2. Exit 0 when nothing could be printed: stdout closed, or open for reading only

    card-year run --world payments --dir D >&-            # exit 0, no output, nothing on stderr
    card-year run --world payments --dir D 1</dev/null    # the same

Expected 74, as with `/dev/full`. The same for `check`, `compare`, `export`, `report`, `check-stream`, `--help`, no
arguments and `run --kill-seed`. Likely cause, from knowledge of Rust's standard library and not traced here: it opens
/dev/null in the place of a closed descriptor and treats EBADF on stdout as success. `digest.txt` is written and right.

### 3. A panic (exit 101) when a thread cannot be started

    (ulimit -u 1; card-year run --world payments --dir D)

`thread 'main' panicked at …/thread/scoped.rs: failed to spawn thread: … WouldBlock`, exit 101; partitions `3`, `2,1`
and `1,1,1`, and also with `RUST_MIN_STACK=99999999999999`, there also for `run --kill-seed`. Expected a refusal with
a code. The same command without the limit then gives REF. No hang seen, also with an address-space limit
(`RUST_MIN_STACK=1000000000`, `ulimit -v` of 1.5 and 2.5 GB).

### Smaller, for a ruling
- `ulimit -f 1`, `200` or `500` before `run --world payments`: death by SIGXFSZ (shell status 153), no message. With SIGXFSZ
  ignored it is a clean 74. `run` on a finished directory under `ulimit -f 100` dies the same way. REF afterwards.
- `ulimit -v` of 8 or 12 MB: abort (signal 6), `memory allocation of … bytes failed`. REF afterwards.
- A caller that ignores SIGCHLD: `run --kill-seed` exits 74, `wait …: No child processes` (2 of 2); plain `run` is fine.
- `run --kill-seed … >/dev/full` exits 74, but its message has no code name (`card-year: stdout: …`); nor has that of
  `compare`. `run` prints `NC-E-IO`.
- `-h` is exit 64; the usage text does not promise it.
- An interrupted `export` can leave `export.bin.tmp`; no later command was wrong for it.

## Held

| Attack | Count | Outcome |
|---|---|---|
| `a_sig.py`: TERM INT HUP QUIT PIPE USR1 USR2 ALRM WINCH, and STOP TSTP TTOU then CONT after 0.3 or 1.5 s, at random moments of `run`, 1 to 3 in a row; then the same command, sinks, export and stream compared with a reference directory, no extra file, `check`, `compare` | 360 payments, 60 January | all REF; `check` and `compare` exit 0 |
| A second `run` during a stop | 153 | 150 refused with 75; 3 exit 0 |
| `c_other.py`: TERM INT HUP QUIT USR1 ALRM KILL STOP/CONT during `check`, `compare` (also `--epochs all`), `export`, `report`, `run --fresh`, `--check-invariants`, `--keep-images all --fresh` | 220 | no result file changed by a reading command; REF after each; `check` and `compare --epochs all` exit 0 |
| Year, plain `run` (`year3.sh`): TERM at 20 s, then STOP, CONT and USR1 | 1 directory, 2 deaths | REF. The planned HUP and QUIT came after the end and hit nothing |
| `out.sh`: 11 commands under closed, full, read-only and broken-pipe channels | 1 pass; its last case (`kill`, `head -1`) was not recorded | exit 74 for `/dev/full` and `\| true` wherever there was output to write; stderr or stdin closed changes nothing. `\| head -1` gave 0 where recorded: the text had already gone into the pipe |
| stdout a file at its `ulimit -f`, SIGXFSZ ignored | 2 | 74; REF afterwards |
| Terminal closed during `run` | 2 | 74 with SIGHUP ignored, else death by SIGHUP; REF afterwards |
| Open files limited to 4…10, and 5, 7, 9 for a kill run | 10 | 74 (1 where a life failed); REF afterwards |
| `env.sh`, `misc.py path`: empty environment, PATH empty or unset, no HOME, bad TMPDIR, C, UTF-8 and Turkish locales, RUST_BACKTRACE, TZ, nine `NC_*` names, seven values of `NC_CONFORMANCE_TIMEOUT_S` and one that is not UTF-8 | 1 pass | REF; an invalid time limit is refused with 64, by the kill run only |
| Current directory deleted | 16 commands | absolute paths work; relative ones 74 or 66 |

By design, not a break: `run --fresh` killed during its removals leaves a directory that plain `run` refuses with
`CARD-E-IMAGES-LOST`; `run --fresh` again gives REF.

## Not done
- A signal to the parent of `run --world year --kill-seed 7`: two attempts. The parent had made no kill directory after
  25 s, nor after more than 4 minutes of CPU time in the second, so no signal reached a life.
- January under break 1 in any number. Most of its trials ran into my own time limits.
- Signals sent to the lives themselves. Signals to `attack`, `measure`, `mutate`, `generate` and `check-stream` alone.
- `mutate` to `/dev/full`: my mutation name was wrong, so it was refused with 64 before it wrote.
- Signal loops with real fsync: a first loop of 120 was abandoned after about 16 cases, when a run exceeded 60 s on the loaded disk.
