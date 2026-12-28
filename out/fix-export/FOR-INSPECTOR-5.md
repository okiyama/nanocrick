# For the inspector: lane fix-export, fifth pass (closing `INSPECT-4.md`)

Branch `claude/fix-export`, base of this pass ec6294e8, head de64dfc0. Not pushed, nothing merged in. This file holds only what changed since ec6294e8; `FOR-INSPECTOR-4.md` holds the rest.

No behaviour of `card-year` changed. `export_cmd.rs` differs from ec6294e8 in one comment and one `@spec` line.

| Phase | Commit | What |
|---|---|---|
| A | 6c6b9b94 | Design §2.1, §13.2, §15, two rows of the Decisions table; lines 573 and 1009 restated, 1141 and 1142 new; 1009, 1141, 1142 at `[ ]` |
| B | 8dfd5027 | One new test; three older tests name 1141 or 1142; the three lines to `[x]` |
| C | 9f75b062 | Comment on `follow`, `@spec` line of `is_reached` |
| A | de64dfc0 | Text only: lines 009, 1008 and 1010, §2, §2.1 and one row of §13.2 say where `export` writes when text and system differ |

Nobody inspected between the phases.

## The promise as it stands now

A refusal is promised for a `FILE` that a judged run reaches on a way, the paths of `DIR` and `FILE` included, on which

1. no mount gives a directory or a file a second path, and
2. the text of every path leads to the place that the system goes to.

Otherwise nothing is promised (§2.1, *How far the promise goes*; 573, 1009). Where a mount shows something at two places, the first test fails for both of them; neither counts as "the original". Beside the promise one thing is held, line 1142, which is what the mount test shows: only `FILE` goes through the second place, and the name in the mounted directory is reached at the other one.

## Findings of `INSPECT-4.md`

| Finding | Closed by |
|---|---|
| B1 | Text, as a class: test 1 fails. No sentence says any more that a bind mount is seen through |
| B2 | Text, as a class: test 2 fails |
| N1 | Test `export_out_of_dir_is_refused_where_the_run_around_it_reaches_the_file_through_dir`. Fails under your plant `spared-always`; no code change was needed |
| N2 | 1009 says "without the names passed on the way to it" |
| N3 | The row of §13.2 no longer counts cases; it states the class and calls its cases examples. Files mounted on any name and all layers of an overlay are among them |
| N4 | §2.1 says that `ingress.bin.tmp` and `ingress.manifest.tmp` are not counted, and why |
| N5 | The exception is a line of its own, 1141; 1009 is shorter |
| N6 | Left: §2.2 has its step 1 twice since before the lane, and the merge with `claude/card-year-next` touches that place |
| N7 | Left: a relative link in a directory with two mounts is outside the promise, so there is no behaviour for a test to hold. `close4/breaks-commands.sh` shows what happens today |

Why not by code: the row "Mounts and links of `/proc` in the search of `--out`" in the Decisions table.

## Your cases with a lost file, against the text

| Case (`inspect4/attacks2.txt`) | Fails |
|---|---|
| M/N (1), (1') a file mounted on a name of the run | Test 1: the file has two paths |
| N (2), (2') upper and lower layer of an overlay | Test 1: the file is shown in the layer and in `images/` |
| N (3), O (three cases) | Test 1: `d` has two paths |
| P (four cases), Q | Test 1: the archive `ar` has two paths |
| R, `/proc/<pid>/root` as `DIR` | Test 2: the text of the link is `/` |
| S, `.` below a later mount | Test 2: the path of the current directory leads to the mount |

The other losses in `attacks1.txt` are names that no judged run reaches (group "not named", "not passed", `DIR` free), the link of N2, and the six script mistakes that you name.

## Found in this pass

`export` writes where the text of the path leads, not where the system goes: `--out /proc/<pid>/root/…/x` ends with exit 0, and the file is in the caller's own namespace, where it replaces what has the name. The same holds for `DIR/export.bin` without `--out` when `DIR` is given so, and for a relative `FILE` below a later mount. Line 009 said "to the file given by `--out`", which was not true there. It now says how the place is found and names this case (de64dfc0). Two neighbours that spoke of the same file refer to it: 1008 (a directory where the system goes is not noticed) and 1010. The code is as it was; no test holds the case. The loss is stated in §13.2 and `breaks.md`.

## New assertion and its plant

| Assertion | Plant |
|---|---|
| `export_out_of_dir_…`: `--out outer/../cold/kept`, which `outer` reaches only through a link in `DIR`, is 64 | `spared-always`, under which no other test fails. `up-ignored` and `resolved-only` fail it too |
| The same test: another name in `cold/`, and the link in `DIR` itself, are written | The other name by `control`, the link by `never-spared` |
| Line 1142, the mount test | `by-path`, as before |

## Run

Laptop, cargo 1.101.0, under the machine lock.

| What | On | Seen |
|---|---|---|
| `cargo test -p nc-gym-card --test proof-core` | 9f75b062 | 189 pass, none fails, no line `mount test unavailable` |
| `cargo test -p nc-gym-card --lib -- scan::` | 9f75b062 | 23 pass |
| `close4/run-plants6.sh`: the 21 plants of the last pass and `spared-always` | 9f75b062 | `none` passes, all 22 fail (`close4/plants6-result.txt`) |
| `close4/breaks-commands.sh`: B1 (five cases), B2 (two), N3 (two), five controls, and the case under "Found in this pass" | 9f75b062, rebuilt without plants | The nine files are replaced with exit 0; the five controls are 64 and kept (`close4/breaks-commands-result.txt`) |
| `close4/where-written.sh`: the four cases under "Found in this pass" | 9f75b062; de64dfc0 changes text only | Each: exit 0, the file at the place of the text and none where the system goes (`close4/where-written-result.txt`) |

Not run: the whole gate (the code is as at ec6294e8, where it had only the known `mutants::` failure), the WSL2 machine, file systems whose device and file numbers do not stay with a directory (§13.2 says "Not attacked").

## After the fifth inspection (head 69f3dbac, documents only)

- Lines 009 and 1008 hold where the text of the path leads where the system goes; 1010 no longer refers to 009. Where the two differ, the behaviour is a stated limit (§2.1, §13.2), not a requirement.
- Line 1142 takes the same condition on the path of `FILE`. With 009 narrowed it would otherwise be false of case D7 of `inspect5/mounts.sh`.
- §2.1 says that writing where the system goes is not promised, and that the refusal of an existing directory or pipe is not promised where the text leads elsewhere.
- F2: one passage in the §13.2 row "whatever is mounted and wherever a path leads". Cases added to `breaks.md` (sixth pass).
- Run under the machine lock: `cargo test -p nc-gym-card --test proof-core`, 189 passed, 0 failed, no `mount test unavailable`; `inspect5/mounts.sh` on the same build, same results as in the inspection (C1 to C4 and D7 exit 0). No test reads `proof-specs.md` or `proof-design.md`.
