# Red team rt06-extkill: `kill -9` from outside at moments nobody chose

Scripts, logs: `~/projects/card-year-run/redteam/rt06-extkill/` (`ek.py`, `ek2.py` main loops; `misc.py`; `parent.py`, `repro.sh`, `orphan*.sh`;
`log-*.jsonl`, one line per kill; `sum.py` prints the totals below). Binary: `redteam/bin/card-year`.

## Break 1: SIGKILL the parent of `run --kill-seed`, start the same command again: it fails on its own orphan

A plain `run` starts no child (looked at in every kill: 0 children) and one thread group holds everything. `run --kill-seed` / `--kill-at`
starts `card-year life ...` children, each in its own process group. Killing the parent alone leaves the current life running.

    B=~/projects/card-year-run/redteam/bin/card-year; D=<new directory>
    $B run --fixture short --dir $D --kill-seed 7 --kills 1 & p=$!
    until [ -e $D/kill-7-1/reference/epochs.tsv ]; do sleep 0.01; done; kill -9 $p
    $B run --fixture short --dir $D --kill-seed 7 --kills 1

(`repro.sh DIR --fixture short`; without `--fixture short` it is January.)

- Expected: exit 0 and digest `f689d401...`, or a refusal with a named code (75, locked). `proof-design.md` §2.1: "An existing directory of
  the same kill run is removed and made again, so a parent that was itself killed leaves nothing to clean up."
- Seen, from empty directories, ordinary binary, no shim: exit 1 in 3 of 4 tries on `short` and 2 of 2 on January. No digest is printed. Last lines of stderr:
  - `failed: the reference run exited with 74: NC-E-IO: .../kill-7-1/reference/sp.a: No such file or directory (os error 2)` (4 times)
  - `failed: the reference run exited with 65: NC-E-SINK-SHORT: egress holds 0 records, committed offset is 6287` (January, once)
- Other faces of it, from random kills (`parent.py`, `parent.sh`, `orphan3.sh`):
  - `failed: life 0, survivor as predicted: the survivor must be epoch 0, found 9`
  - `failed: life 0, finishing life passed: ... NC-E-SINK-SHORT: egress holds 0 records, committed offset is 755`
  - exit 74, `card-year: .../kill-at-f48cb576327742b3: Directory not empty (os error 39)`
  - Rates: `parent.py` without shim on `short` failed in 5 of the first 8 rounds (then its time limit ended it); with the shim 1 of 60, 2 of 25, 3 of 9.
- Not permanent: once the orphan has ended, the same command gives the reference digest (11 of 11 failures whose retry was recorded;
  the 5 of the unshimmed `parent.py` run were retried too, but its time limit ended it before it printed the outcome).
  In no case was a wrong digest printed, or exit 0 given for wrong data.
- Cause, from reading the source and matching the messages (not traced with a debugger): `gym/card-year/src/proof/parent.rs:492` removes the
  kill directory without asking whether a life still holds `killed/lock` or `reference/lock`, and makes it anew. The orphan's locks are on the removed
  inodes, so they protect nothing, and it goes on opening and renaming `sp.a`, `sp.b` by path, now in the new directory. That is a new way
  into the situation of B-001 (two processes on one base) past the lock that mitigates it. `command.lock` is freed with the parent.
- Why it matters: a sound engine is reported as having failed its kill schedule.

## Not breaks, but seen

- **`digest.txt` can be left empty.** It is written in place (`run_cmd.rs`, `write_results`), unlike `export.bin`. 22 kills left it with length 0, also in
  a directory whose earlier run had finished. The next `run` writes it again. `check`, `compare` and `report` do not read it.
- **`export.bin.tmp` left by a killed `run` or `export`** stays until the next export; it is not in the list that `--fresh` removes, nor in the list
  `export --out` protects. Harmless as far as seen.
- **`run --fresh` killed while it removes, then plain `run`**: `CARD-E-IMAGES-LOST`, 65, 16 of 120, as designed; the same `--fresh` command always recovered (all 16).
- **`run` again without waiting for the killed process to be gone**: `CARD-E-LOCKED`, 75, 15 of 160; passes on the next try. A script that kills and restarts at once must expect it.
- **`run --check-invariants` after a kill** ends with 2 (documented) and the right digest: 20 rounds.

## What held

**The shim.** Up to 15 agents shared the disk and an fsync took so long that a 0.2 s run took 3 to 40 s. Most kills were therefore made with
`LD_PRELOAD=nosync.so`, which makes `fsync`, `fdatasync` and `sync_file_range` return 0 at once. What a SIGKILL leaves does not depend on them (the page cache
survives), but the instants at which kills land do: few land inside a sync. With real syncs only 50 of the kills below were made.
The program under test is otherwise unchanged. Up to two processes at a time, not counting the idle parent of a kill run beside its life.

| What | Kills landed | Rounds | Wrong |
|---|---|---|---|
| `run`, killed 1 to 25 times, then finished | 5,295 | 567 | 0 |
| `generate` / `run` in the first moments, then `generate` and `run` | 34 | 10 | 0 |
| `check`, `compare`, `export`, `report` (3 kinds) killed | 571 | 731 attempts | 0 |
| two `run` at the same instant after a kill, half of them killed too | 128 | 174 pairs | 0 |
| `run --fresh` killed, then `run`; kill and `run` without waiting | 223 | 280 | 0 (refusals above) |

Each finished `run` round: exit code, digest, and SHA-256 of `egress.bin`, `dlq.bin`, `export.bin`, `ingress.bin`, `ingress.manifest` against an undisturbed run in
another directory, then `check` and `compare --epochs last`. No digest differed, no plain resume was refused, nothing panicked, nothing hung (limit 120 s).

Kills by world: short 614, dense 590, payments 566, hostile 497, hostile-payments 497, hostile-short 427, dense-hostile 422, golden 396, January 193,
the 45 per-kind fixtures (`hostile-<kind>`, `hostile-payments-<kind>`) 1,093. A few more rounds were cut short when I stopped a worker; their kills are counted, their ends were not judged.

How far the directory had come at the kill (distinct epochs in `epochs.tsv`):

| stream not complete | before epoch 1 | 1st quarter | 2nd | 3rd | 4th | all epochs committed |
|---|---|---|---|---|---|---|
| 598 | 378 | 391 | 543 | 622 | 656 | 2,107 |

The last column is large because finished directories were run and killed again on purpose, and late resumes are short. Files caught half way: `ingress.bin.tmp` 170,
`ingress.manifest.tmp` 9, `sp.a.tmp` 26, `sp.b.tmp` 13, `export.bin.tmp` 170.

Topologies: all 48 of partition 3 / 2,1 / 1,2 / 1,1,1, batch 1 / 3 / 333, ring 2 / 16, ownership check on and off. 269 rounds drew a new topology for every life, 298 kept
one. 340 undisturbed runs in drawn topologies also gave the reference digest. 52 of the rounds used `--keep-images all`, `--check-invariants` or `--fresh`.

Read-only commands: after every kill all files of the directory were hashed; none changed but the command's own (`export.bin`, `export.bin.tmp`, `compare.tmp/`, lock files).
The command run again gave the same exit code and text as before, and a half-finished run resumed to the reference digest.

Two at once: never two winners at the same time. 164 pairs had one refusal with 75; in 10 the first was done or dead before the second asked.

## Not reached

- January got 193 kills, not thousands (5 to 25 s a run under this load). The year: none.
- Thousands of kills with real syncs, and so kills inside a sync.
- Ending the current life of a kill run instead of its parent; killing `mutate`, `attack`, `measure`.
- Kills of `compare --epochs all` on January were cut short (too slow); on the small worlds they are in the count.
- An early trial marked one kept directory (`keep/ro-1-46441109`) as BAD: my rule did not yet allow `export.bin.tmp`. It is no break.
