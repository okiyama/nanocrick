DO NOT MERGE

Third inspection of lane `fix-export`, branch `claude/fix-export` at 5dae018, 25 December 2026. Written before `INSPECT.md` and `INSPECT-2.md` were opened; the section "Earlier findings" at the end was added after reading them.

## Verdict in short

The path walk has the property that the requirement lines state, and the property is the right one for what it is used for. I found no path, made of any kind of step Linux has, for which the walk fails to report the directory a lookup happens in. No code change to the walk is needed.

The lane still may not merge as it stands, for two places where the text promises more than the code does. Both are a loss with exit 0 of a file of a run that is judged, has its manifest and (in the first) involves no mount. Both can be closed by text alone, with no rebuild. They are findings 1 and 2.

## What was run, and on what

- The binary in the lane's `target/` was the planted build of `close2/run-plants4.sh` (it holds the `NC_PLANT` switches). I used it once, for the plants below, then rebuilt the committed sources in the lane's worktree (clean tree, `nc-cargo test -p nc-gym-card --test proof-core --no-run`, 12 s, `inspect3/build.log`). Everything else below ran on that build.
- `target/debug/deps/proof_core-3daf298ec66e801c`, whole: 186 passed (`inspect3/full-proof-core.log`).
- Attack scripts `inspect3/a1.sh` to `a7.sh` with `lib.sh`; results in the `.log` beside each. They use `inspect3/tpl`, a run directory as the tests' `linked()` makes it (`sp.a`, `epochs.tsv`), and the binary at `/home/claude/nc/scratch/fix-export-inspect3/card-year`. "kept" and "LOST" say whether the file a run needs still held its bytes.

## Is the property the right one

Lines 1009 and §2.1: a path passes each directory in which the system looks up a part of it, a name or `..`, link texts included; `FILE` is judged against `DIR` and against every passed directory that holds a manifest.

It is right for its job, which is only to decide which run directories are judged. It is the widest set that the path as given can name without looking anywhere else, and it can be measured against the system (a lookup needs the search permission), which is what the property test does. What a judged run then needs is the closure of line 573, a separate claim with its own tests.

Three limits belong to the property itself. The first two are stated in the text, the third is not (finding 2):

- A run that the path does not pass is not judged. Shown again here: `a1.log` cases 13 and 14 (an absolute `FILE` from inside the run; a run that only the path of `DIR` passes). Both exit 0, LOST, and both are inside §13.2's first `export --out` row.
- A directory inside a run can be entered without a lookup in the run only through a mount (`a4.log` M4, exit 0, LOST; stated in the same row).
- A judged directory is read from the path it was reached by. Under a bind mount at another depth that is not the path the run's own reads take.

## Does the code have it: every kind of step

`follow` in `gym/card-year/src/proof/export_cmd.rs`, lines 67 to 100. The call `pass(&at, &part)` at line 77 stands before the kinds are told apart; only the root, which is looked up nowhere, comes before it.

| Step | The walk reports the directory of the lookup? | Shown by |
|---|---|---|
| A name | Yes, line 77 | property test; `a1` 01 |
| `.` at the start of a path or link text | Yes, reported with the part `.` | `a1` 07 |
| `.` in the middle or at the end | No call: Rust's `components()` drops it. No verdict changes: the same directory gets the call of the next part, or it is the end of `FILE`'s directory, which line 193 adds by itself | `a1` 04, 07 |
| `..` | Yes, before `at.pop()`. `at` holds no link, so the textual parent is the real one | `a1` 01, 10, 12 |
| Link to a file, link to a directory | Yes, in the link's directory; the text is walked from there | `a1` 11; lane tests |
| Link with `..` in its text | Yes, each `..` in the directory reached | `a1` 02, 10 |
| Absolute link | Yes; the root resets the place, the next part reports `/` | `a1` 03 |
| Trailing slash | Dropped; adds no lookup. On `FILE` it is refused with 64 | `a1` 05, 15 |
| Repeated slashes, leading `//` | Dropped | `a1` 06, 17 |
| Link loop | On `FILE`'s path the resolution fails first, 74. In a run's reach the walk ends at the 41st link with the names so far reported | `a1` 21 to 24 |
| A `/proc` link (`/proc/self/cwd`, `/proc/self/fd/3` open on `other/images`) | The kernel jumps without a lookup in the run; the walk takes the link's text and reports the run. More is judged than the system passes | `a1` 08, 09 |
| Path longer than the limit | Never written: 64 where the resolver copes (4,500 bytes of `other/../`), 74 where the absolute form of a short relative path exceeds 4,096 bytes | `a2` 26 to 30 |
| Link text near the limit (3,513 bytes of `sub/../`) | Followed, 64 | `a2` 25 |
| The run directory under a second name, by link | Same directory by device and file number | property test (`l`, `abs`) |
| The run directory under a second name, by bind mount | Judged (M1). Its links that leave it by `..` are followed from the mount's path (finding 2) | `a4` M1, M2, M3 |
| Hard link to a kept image | Not a step of a path. `--out` on the second name replaced that name only; `images/epoch-1.img` kept its bytes and its file number | `a1` 20 |

Where the walk and the system differ, the walk follows further, so more is refused: `x/..` behind a plain file (the system says "not a directory", the walk steps up), the count of 40 links started anew for each name, a relative path taken from the root, `/proc` links. I found no difference in the other direction.

As user 65534 (`a3.log`, 39 cases): with `other` at 0711, 0311, 0111, 0755 and `images/` at 0755, 0311, 0644, 0000, a kept image is 64 or 74 and never lost; a free name is written only where everything can be read. A manifest that is a link to nothing or has mode 000 still makes the directory a run. A kill directory hidden in an unlistable `DIR`, and a chain through a closed directory, end with 74 naming the place.

## Findings

### 1. BLOCKING. A run whose own directory is `DIR` loses its files there, exit 0

`spared` (lines 111, 153 to 155, 197 to 199) leaves `DIR` unlisted whenever a judged run finds it by containment. That is meant for a run kept deeper inside (`kill-7-1/killed`). It also applies when `DIR` is the very directory the outer run names: its `images/`, a kill directory, `base/`, `compare.tmp/`.

```
mkdir outer; echo m > outer/ingress.manifest; cp -a tpl outer/images; echo precious > outer/images/epoch-1.img
card-year export outer/images --out outer/images/epoch-1.img     # exit 0, the kept image of outer is replaced
card-year export run          --out outer/images/epoch-1.img     # control: 64
```

`inspect3/a5.log` (s1, s1b, control), `a3.log` (s4: `DIR` = `outer/kill-7-1`, `--out DIR/kills.txt`, exit 0, LOST).

Line 1009 excepts only "the names that it reaches only because `DIR` lies in it". `images/epoch-<id>.img` and `kills.txt` are names that §2.1's table gives the outer run, so line 573's first rule reaches them whatever lies where; the line requires 64. No test puts `DIR` at a named directory of the run around it. The layout is odd (a run directory standing where another keeps its images), no command of the card year makes it, and I rate it as unlikely as the four holes before it. It is the same kind of loss: the path passes the run, the run has its manifest, there is no mount.

Either closes it. Text: say in §2.1 and line 1009 that the exception covers every name in `DIR`, those the outer run is given by name included, and add the case to §13.2. Code: make the exception only for a directory found by listing, not for one the run names (then `export outer/compare.tmp --out outer/compare.tmp/x`, written today, `a7.log`, becomes 64), with a test.

### 2. BLOCKING (text). "A bind mount of a directory is seen through" is false for a link that leaves the directory

§13.2, row "`export --out` spares the files of `DIR`, and of a run directory that is passed, under every mount", names two mounts that are not seen through and says the bind mount of a directory is. In a namespace of its own (`unshare --user --map-root-user --mount bash a4.sh`):

- M2: `other` bound at `far/deep/m`, `other/images/epoch-1.img -> ../../cold/f`. `export run --out far/deep/m/../../../cold/f`: exit 0, LOST. The path looks `..` up in `other` (same device and file number), `other` is judged, and its link is followed from `far/deep/m/images`, where it leads to `far/deep/cold/f`.
- M3: `run` bound at `far/deep/r`, `run/images/epoch-1.img -> ../../cold/g`. `export far/deep/r --out cold/g`: exit 0, LOST. Control with `DIR` by its own path: 64.

The names inside the bound directory are spared (M1, and the lane's own mount test). A relative link that climbs out of it is followed from the path that `DIR` or `FILE` gives, and what the run reads at its other path is replaced. Line 573 can be read to allow this ("the names that the system passes on the way"), so the code may stand; the row in §13.2 and the sentence in §2.1 ("a second path to one, through a link or a bind mount of the directory, is the same directory") need the third case.

### 3. Not blocking, for Julian. The mount test fails where a namespace is refused

`export_knows_a_directory_again_at_another_path` runs `unshare --user --map-root-user --mount`. Here it passes. With namespaces refused it fails and says why (shown by setting `user.max_user_namespaces` to 0 in a namespace: "a mount in a namespace of its own must be possible here … unshare failed"). Without the `unshare` program it fails too.

What `AGENTS.md` implies: its rule for a leg whose tool is missing has two halves, both in Environment and in the gate list. The leg is "reported unavailable instead of passing", and the gate still runs ("the GnuCOBOL leg is reported unavailable without `cobc`"; the GPU tests "use the software adapter when no hardware adapter is present"). The lane keeps the first half and drops the second: on a machine that refuses unprivileged user namespaces, `cargo test -p nc-gym-card` is red for every branch, whatever the branch changed, and "green before merge" cannot be met there. A stock WSL2 kernel normally allows these namespaces, so Julian's gate probably stays green; nobody has run it there, I could not, and Ubuntu 24.04 outside WSL and most containers refuse them by default. The harness has no "unavailable" result, so the lane's choice is the one that cannot read as a pass, and that part is sound. What is missing: in the repository the choice is written only in a comment above the test (the lane's `REPORT.md` lists it for Julian). It is not in the Decisions table of `proof-design.md`, the design does not say that the gate needs `unshare` and user namespaces, and `AGENTS.md`'s gate line for `gym/card-year/` does not say it either. Before the merge is relied on: run the test once on the WSL2 machine. If it fails there, the form that fits `AGENTS.md` is `#[ignore]` with the reason, run by a named command, since "ignored" is a count of its own and not a pass.

### 4. Not blocking. Smaller things

- The comment on `follow` says "as the system does". It follows further in the four ways listed above. Harmless; the comment claims a little much.
- A link from a run to `/` makes every `--out` 64 after an 11 s crawl (`a5.log`). The Decisions table says the search can be long.
- With `other` at mode 0600 and user 65534, `--out other/../cold/f` ends 74, not at path resolution: the C library steps over `x/..` by text, so the command's own system calls never look anything up in `other` for such a path. The design defines "passes" by the path as given, so the verdict is right; it shows that the definition is wider than what the process does.
- `README.md` says nothing about what `--out` spares, so it claims nothing too much. The usage text and the error message claim nothing either.
- The three stated losses behave as stated (`a6.log`: `export` without `--out` through a link to `export.bin`, exit 0, LOST; a passed run without its manifest, exit 0, LOST; with the manifest, 64). The proposed `breaks.md` text lists the accepted losses and would need findings 1 and 2 added.

## Requirement lines and plants

- Line 1009 as restated, test `export_judges_a_run_for_exactly_the_paths_that_the_system_looks_a_part_up_in_it_for`. I ran the lane's plant `up-ignored` myself (`NC_PLANT=up-ignored`, after reading `close2/plants4.py`: it skips the call for `..` only): the test fails, 116 of 233 paths, each "passed true, exit Some(0), kept false" (`inspect3/plant-up-ignored.log`). `never-spared` fails two tests (`plant-never-spared.log`). I planted nothing of my own.
- The other plants of `plants4-result.txt` (`by-path`, `links-8`, `links-41`, `kill-to-come`) I read and did not run.
- The exception clause of line 1009 has no test at its edge (finding 1).

## Earlier findings

Read after the above was written.

Run again on the committed build as user 65534 (`inspect3/a8.sh`, `a8.log`):

| Finding | Now |
|---|---|
| `INSPECT.md` 1, both forms (a link in a directory reached by a link) | 64, kept. Closed |
| `INSPECT.md` 2 (`images/` at 0311) | 74 naming `run/images`, for the kept image and for a new name; nothing written. Closed |
| `INSPECT.md` 3 (`--out hop`) | 64, link unchanged. Closed |
| `INSPECT-2.md` 1 (a run left at once by `..`), its four forms and the control | 64, kept, all five. Closed, and held by a test that fails under the plant |
| `INSPECT-2.md` 2 (text on mounts) | Its three counterexamples are now stated: §2.1 speaks of a bind mount of a directory only, the Decisions row names what the search does not see, §13.2 has the rows. Closed as it was written. Finding 2 above is a further mount case that the repaired sentence gets wrong |
| `INSPECT-2.md`, `export` without `--out`; 5, lost manifest | Stated in §13.2; behaviour confirmed (`a6.log`). Closed |
| `INSPECT-2.md` 3 and 4 (identity by path, limit of links, kill directory to come) | Tests exist and pass; their plants I read and did not run |

The lane's `REPORT.md` does list the mount test's failing as a decision for Julian and says his machine was not checked. It is still absent from the Decisions table of the design, where a reader of the repository would look.

## Not checked

- Julian's WSL2 machine: whether `unshare --user --map-root-user --mount` is allowed there.
- The gate `cargo test -p nc-gym-card -p nc-gym-card-oracle` as a whole. Of the card-year targets I ran `proof-core` only; `proof-check`, `sync-calls`, `proof-compare`, `proof-matrix` and the oracle package were not run on 5dae018 by me. Clippy and rustfmt: not run.
- Overlay mounts and a bind mount of a single file (stated as False; I did not repeat them).
- `/proc` links whose text is not where the kernel jumps (a deleted or overmounted directory, another process's root).
- File systems that ignore case or normalise names; network and FUSE file systems, where device and file number may not identify a directory.
- A link made or turned between the search and the rename (stated as False).
- `check` and `report`, the older lines of the lane (1003 to 1007, 1010 to 1023) and their plants.
- Whether every name a run really opens is in `OWN_FILES` and `OWN_DIRECTORIES`; I took the list from the design.
