MERGE

# Inspection 5 of lane fix-export at de64dfc0

Evidence and scripts: `inspect5/` beside this file. Binary: `card-year` built fresh from de64dfc0 (hash in `binary.txt`). "LOST" means that the bytes under the name are gone and the exit code is 0.

No blocking finding. Six that do not block; F1 should be settled in the merge commit, where line 009 has to be written by hand anyway.

## 1. Behaviour

Unchanged. `git diff ec6294e8..de64dfc0 -- gym/card-year/src` is one comment and one `@spec` line in `export_cmd.rs`. The full suite was therefore not run again.

## 2. Does the text close the family?

Every lost-file case of INSPECT-4 was run again (`attacks2.txt`, `breaks-commands.txt`): same results as at ec6294e8. The mount cases of `inspect3/a4.sh` were compared with the text; their script names paths of another machine and was not run, and its shapes M2, M3 are cases O and N (3) here.

| Case | Sentence that states it |
|---|---|
| B1.1 (P), B1.2 (Q), B1.3 (O), M3 / N (3) | §13.2: "a relative link out of a directory with two mounts, whichever of them `DIR`, `FILE` or another link goes through, both included"; first test of §2.1 |
| `a4` M2, a passed run reached by its second mount | The same; the row speaks of "a run directory that is passed" too |
| `a4` M4, `images/` of a run not passed, by its mount | §13.2, the row "every run": "a mount shows its directory at the place of `FILE`" |
| N (1), (1') a file mounted on a name of the run | §13.2: "a file of the run that is a bind mount of `FILE`" |
| N (2), (2') overlay, both layers | §13.2: "an overlay, with `FILE` in one of its layers" |
| B2.1 (R), B2.2 (S) | §13.2: "a run given as `/proc/<pid>/root/…`"; "`export .` in a directory whose path a later mount has covered"; second test of §2.1 |

**Looking for a loss that is not stated.**

- Without mounts and `/proc`: `fuzz.py` makes random trees of links with three runs, one inside another, and random spellings of `DIR` and `FILE`. Its oracle reads each judged run through the system before and after. 9,000 cases on the clean build (`fuzz.txt`): 3,250 exports written, 3,161 refused with 64, the rest 66 or 74. In 27 cases the name lies in `DIR` and a run around it finds it; 1141 excepts each. 26 are sorted out by the script. The other, seed 16/361, is printed as LOST, because `o/digest.txt` is a link to a directory above `o/kill-7-1/killed`; the run still finds `DIR` there as an entry, so 1141 excepts it too. No other loss. The fuzz can fail: with the plants `links-not-listed` and `ends-only` it finds 8 and 14 losses in 1,000 cases (`fuzz-planted.txt`). It does not find the plant `up-ignored`, so it says little about directories passed only by `..`; the tests catch that one.
- With mounts (`mounts.sh`, `mounts.txt`): see F2. No case makes line 573, 1009 or 1142 false.

## 3. Sentences against the code

- No sentence says that a mount is "seen through" (`grep -rn 'seen through'` over the design tree, sources and tests: nothing).
- 1142 is true as far as I could push it: the second place inside `images/`, a name reached by a link only, a new name, a link to the second place, `export.bin` (D1 to D6 of `mounts.txt`). It says what the mount test shows and no more, but for F4.
- 573, 1009 and 1141 agree with §2.1 and with the code.
- 009: true of the code. `where-written.sh` on my build shows all four forms (`where-written.txt`). As a requirement it is wrong, F1.

## Findings

**F1, not blocking, settle it in the merge. Line 009 turns a defect into a demand.** `card-year export d --out /proc/<pid>/root/…/x` replaces a file that the user did not name, ends with 0 and prints the path as given (`where-written.txt`, case 1). §13.2 lists exactly that under "known to be false". 009, marked `[x]`, says that the program *shall* do it, "even if the system goes to another place". So the two documents disagree on whether it is a shortfall; an export that refused there, or wrote where the system goes, would break the line; and no test holds the clause, as the lane's own note says. The honest form is a stated limit, which §2.1 and §13.2 already give, and a narrower line. Proposed:

> 009 — When `card-year export DIR` is run without `--epoch`, the newest valid image of `sp.a` and `sp.b` is the last recorded state by NC-GYM-CARD-PROOF-1000, and the text of the path of the file to write, given by `--out` or else `DIR/export.bin`, leads to the place that the system goes to, it shall write the `savepoint export` of that image to that file.

> 1008 — If the file that `card-year export` is to write, given by `--out` or `DIR/export.bin`, exists and is neither a regular file nor a symbolic link, and the text of its path leads to the place that the system goes to, or if `FILE` ends in `/`, `.` or `..`, then … (rest as it is).

> 1010 — "are to write the same file" without the reference to 009.

It does not block, because nothing in it is false of the code and the loss is stated.

**F2, not blocking. The text does not say that the search knows only what is mounted at the time.** Three cases with exit 0 in which the run reads the file again once a mount is made or undone, and in which nothing has a second path (`mounts.txt`):
- C1: `mount -t tmpfs t d/images` covers a link `d/images/l -> ../../cold/f`; `export d --out cold/f`.
- C2: the same cover, `FILE` is the hidden file by way of a mount of the parent directory.
- C3: `d/images/more -> ../at`, where the archive is to be mounted at `at` and is not at the moment; its link leads to `cold/f`.

And one without any mount, C4: a run made in a chroot, whose absolute link `/arch/f` means `jail/arch/f` there; `export jail/d --out jail/arch/f` from outside.
I do not count them as holes. At the time of the command the run does not reach the file for this process, so 573 is true, and §2.1 says "Something that does not exist hides nothing". It is the same as moving `images/` away, exporting, and moving it back. One clause in §13.2 would make it plain: "nor for a file that the run reads only while something else is mounted than now, or from another root".

**F3, not blocking, for whoever merges.** `git merge-tree --write-tree claude/card-year-next de64dfc0` (next at f37b083b) gives conflicts in the proof design, the proof lines, `common.rs`, `epochs.rs` and `support.rs`, line 009 among them.
- `export_cmd.rs` merges without a conflict into an array `[&str; 13]` with 14 entries, because next adds `rundir::LIFE_LOCK`. That does not compile, so it will be seen.
- Next also has `digest.txt.tmp` (`rundir::DIGEST_TMP`), which `OWN_FILES` will silently lack. Its B-098 names that file, and also `ingress.bin.tmp` and `ingress.manifest.tmp`, which this lane leaves out on purpose (N4). The merge has to add the first and to answer B-098 for the other two.

**F4, not blocking.** 1142 lacks the condition that the text of the path leads where the system goes. `mount --bind ar cold`, then from inside `cold` with its path covered by a later mount, `export ../d --out f` is exit 0 and not 64 (D7). Nothing is lost: the file is written elsewhere, and `ar/f` is kept. Under 009 as it stands `FILE` is then another name, so the line can be defended; if 009 is narrowed, 1142 needs the condition.

**F5, not blocking.** The first test of §2.1 is broad: any directory on the way that is mounted twice ends the promise, for example a whole home directory that is also bound elsewhere, although the export refuses correctly there (`attacks2.txt`, group M, "parent at m"). It is honest and errs on the safe side. The text does not say that only mounts that this process sees count.

**F6, not blocking.** §2.1 says of directories "Each is listed once". A run directory itself is listed again for each path by which it is passed (`add_run` lists `run` for kill directories). Harmless; the next sentences speak of the directories in the search.

## 4. The new test

It can fail (`plants.txt`; unplanted, all pass):

| Plant | Fails |
|---|---|
| `spared-always`, the one that the note names | The new test alone |
| `spared-below-passed`, mine: the exception holds as soon as `DIR` lies below a passed directory, wherever `FILE` is | The new test alone |
| `dir-links-dropped`, mine: links found below a kill directory are not followed | The new test and three others |
| `never-spared`, `up-ignored`, `resolved-only`, `control` | The new test among others |
| `by-path` | The mount test alone |

The other half of the test, the link in `DIR` itself and another name in `cold/`, is written as 1141 and §2.1 say.

## 5. N2 to N7

| | |
|---|---|
| N1 | Closed by the new test |
| N2 | Closed: 1009 "without the names passed on the way to it" |
| N3 | Closed: the row states a class and calls its cases examples |
| N4 | Closed in §2.1; the reason holds, since `ingress.manifest` is written last. See F3 for next |
| N5 | Closed as far as asked: 1141 is its own line. 1009 is still long |
| N6 | Left, reason sound: next has step 1 once, and the merged text has it once too |
| N7 | Left, reason sound: with the class stated there is no behaviour to hold. A test would freeze an accident of listing order |

## 6. Read cold

The changed text states current intent. No narration of change, no inspection, session or brief, in the design, the lines, the comments or the test. The Decisions row on mounts gives alternatives and reasons, as the table should.

## 7. proof-core

`cargo test -p nc-gym-card --test proof-core` under the lock: 189 passed, 0 failed, no line `mount test unavailable` (`proof-core.log`). The mount test really ran.

## Not checked

- The plants of `plants6.py` other than those named in section 4.
- The full suite, since the code did not change; clippy, rustfmt, release and long tiers; the WSL2 machine.
- Another user, real root, a real chroot (C4 shows only the command outside), network or FUSE file systems, one that ignores case, one whose device and file numbers do not stay with a directory.
- A link or mount that changes between search and rename (stated as a loss).
- The merge itself beyond what `merge-tree` prints; the wording proposed in F1 against the merged lines.
- `breaks.md` and the earlier handovers were not opened.
