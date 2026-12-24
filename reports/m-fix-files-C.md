**Counts.** 35 new lines read (PROOF-980 to 996, RUN-157 to 174; RUN-175 and 176 are not in the specs) and the reworded ones: none found missing or differing, but the design sentence behind PROOF-988 is false (C1). BLOCKING 2 (both shown), NON-BLOCKING 4 (N1 shown, N2 and N3 by reading, N4 shown), FORK 0. Inspection A: 8 of 10 closed, B1 and B10 in part.

# Inspection C of `cc/m-fix-files` at `36c6714`

## Blocking

**C1 (shown). A file changed under a run that then dies: the next plain `run` prints a wrong digest, exit 0, no mark**
(B-074; PROOF-988, PROOF-993; proof-design §2.2 step 5, §13.2). The mark is written only by `vouch`
(`src/proof/run_cmd/vouch.rs:52`), which is reached only when `start` returned an outcome. Append ten bytes to
`egress.bin` under a paused run, let it commit two more epochs, `kill -9`. The restore cuts the sink to `128n`, the
stray bytes stay inside, and at the end the length equals `Written`.
Shown by `t/b2.sh` part A, three of three:
`epochs at damage 2, at death 4; second run exit 0`, `digest 9919434d…` (clean: `f689d401…`). `compare` then exits 1
(`failed: egress, record 69`).
The design's sentence "a change that is still there when they are made cannot have entered the digest unseen, but for
changed bytes in a sink that keeps its length" is therefore false, and neither §13.2 nor B-074's list "Not found" names
the case. By reading, the same holds when `start` itself returns an error after the damage (`run_cmd.rs`, the `?` on
`start` and on `run_stream`): RUN-166's own `CARD-E-CHANGED` leaves no mark either.
Smallest fix: compare the length of each sink with the offset at every commit, before the commit is made (the probe sees
both), so no image ever counts a damaged sink. Otherwise: state the limit in the three places and do not call B-074 fixed.

**C2 (shown). A kill run and `compare` still delete whole directories, whatever they hold** (the root cause that B-078
names; proof-design §5.1 "An existing directory of the same kill run is removed and made again", PROOF-733).
`src/proof/parent.rs:492` calls `remove_dir_all` on `kill-<K>-<M>/`; `compare_cmd.rs:219` does so on `compare.tmp/`.
`t/break.sh` parts 3 and 4: `kill-1-3/holiday.jpg`, then `run --kill-seed 1 --kills 3`: exit 0, the photo is gone.
`compare.tmp/holiday.jpg`, then `compare`: exit 0, gone. Both follow the documents, so this is a gap of the repair and not
a deviation from a line; it is listed as blocking because it is lost data on a path of `run`, and because B-078 gives the
cause ("`compare.tmp/` removed whole") as repaired. Smallest fix: the look of `refuse_foreign` before both removals;
or say in §13.2 and B-078 that the two commands own these names. A link at `kill-1-3` is safe: the link goes, its target
stays (`t/b2.sh` part B).

## The ten findings of inspection A

| | Now |
|---|---|
| B1 | Closed for a run that reaches its end (mark `changed`). Open for one that dies first: C1 |
| B2 | Closed: state of `export.bin` against the last commit, after the last reading |
| B3 | Closed: names listed, `a_comparison_killed_early_or_late…` |
| B4, B6, B7, B8 | Closed in lines, code and tests (RUN-044/157/160, RUN-167/170/174, PROOF-985/986, PROOF-990/996) |
| B5 | Closed: "at a start check" and RUN-173; the test compares with the bare engine over the same directory |
| B9 | Closed: PROOF-991, in the code's order |
| B10 | Closed for `run`; not for a life (N1) |

## Break entries

- B-074 "fixed" is not honest while C1 stands: its "Not found" list omits the run that dies after the change.
- B-077 and B-079: honest. B-079 says that `check`, `report` and `compare` can hang on a FIFO; confirmed for all three
  (`epochs.tsv` a FIFO: killed after 5 s each; `run` refuses with 65).
- B-078: true for `--fresh`; it does not say what C2 shows.

## Non-blocking: tests that let a wrong implementation through

- **N1.** Shown by planting in the scratch copy; all of `proof-core` (168) and `run-start` (102) stayed green (`t/m1*.log`, `t/m2*.log`):
  - PROOF-992: `same_state` compares only the epoch id and not `state_root`. No test has the right epoch with another root.
  - PROOF-993: the mark is written on exit 74 as well. No test has a file that cannot be read at the end.
- **N2.** By reading, not run (no machine slot came free in time; the plants are in the scratch copy):
  - PROOF-989: a life that never compares its newest image. The only life test appends to egress.
  - PROOF-980: `makeable` without `OracleModel::new`. The test has only the 64 case, never 70.
- **N3.** `marked` opens `epochs.tsv` by name without judging its kind again (`vouch.rs:56`). Exchanged under the run for
  a FIFO it hangs; for a link, a line is appended to the file it leads to, and a last line there without a newline is cut
  first (`epochs.rs:187`). By reading. One call of `kind::plain` closes it.
- **N4.** A directory backed up with `cp -al` is refused for its second names, `--fresh` included (`command.lock`). As the
  lines say; the message could tell the user to copy the file in place.

## Looked at and held

- Healthy directories: 8 made and killed by the binary in `nanocrick-card-year/target/debug` (its commit not checked)
  and finished by the new one; 14 killed at 10 to 800 ms during or after `--fresh --keep-images all`, then a plain
  `run`. All exit 0 with the clean digest.
- False `changed`: 25 fresh runs with `tar` and `cp -r` reading the directory in a loop: 25 times exit 0. The comparison
  uses contents, lengths and the directory's inode, no time.
- `--fresh` and links: only the link goes. Order of removal keeps `epochs.tsv`, and so the mark, to the last.

## Not checked

Power cuts during `--fresh`; file systems whose inode numbers change; a run at `year`; C1's variant where `start`
returns an error (read, not run). The lines were read against the code once, not each tried. Scripts: `t/break.sh`,
`t/b2.sh`, `t/mut.sh` in the scratch copy.
