DO NOT MERGE

# Inspection 4 of lane fix-export at ec6294e8

Written before the three earlier inspections, `REPORT.md` and `breaks.md` were opened; the section "Earlier findings" was added after.
Scripts and raw output: `inspect4/` beside this file, copied from `/home/julian/Projects/nanocrick-fix-export-inspect/target/insp/`, where they run and where the logs are (`attacks1.sh`, `attacks2.sh`, `attacks3.sh`, `*.txt`, `gate.log`, `myplants.py`, `pl/`). The template is a finished `run --fixture golden --keep-images all`. "LOST" means that the bytes `precious` under the name are gone and the exit code is 0.

Without mounts and `/proc` I found no loss that the text does not state. Every blocking case below needs a directory with two mounts, or a `DIR` whose path as text is not the place that the system reads. That is rare. They block because the brief's rule is that an unstated loss with exit 0 blocks, and because lines 573 and 1009, both `[x]`, are false in them.

## Blocking

### B1. A directory with two mounts is searched from one of its paths only, also where the run or the command line goes through both

`Reached::whole` is keyed by device and file number, and a directory is listed only when it is first inserted there. Its relative links are therefore followed from whichever path came first. The accepted loss (3) of §13.2 is another case: there `FILE` is reached "from the mount that the command was not given".

Commands (`mount` runs inside `unshare --user --map-root-user --mount`):

1. **One run, nothing odd on the command line.** `near/ar` holds `l -> ../cold/f`; `d/images -> ../near/ar`; `d/base -> ../x/far/ar`; `mount --bind near/ar x/far/ar`. `d/base/l` reads `x/far/cold/f` (checked with `cat`).
   `card-year export d --out x/far/cold/f`: **exit 0, LOST**. `--out near/cold/f`: 64, kept. With the two links exchanged, or with `kill-1-1` for `base`, it is the other file or the same one that is lost: always the one behind the directory listed later. Line 573 asks for the refusal: the name is the end of a reached link, followed from the path of `DIR`.
2. **The search for `DIR` switches off the protection of another run.** The same archive; `d/images -> ../near/ar`, `o/images -> ../x/far/ar`, `o` a run with a manifest.
   `card-year export d --out o/../x/far/cold/f`: **exit 0, LOST**. Remove the link `d/images`, and the same command says 64, kept. Line 1009 asks for the refusal: `o` is passed, and its link is followed from the path by which it was passed.
3. **`FILE` passes `DIR`, or a run, at its second mount.** `d/images/l -> ../../cold/f`, `mount --bind d far/deep/d`.
   `export d --out far/deep/d/../cold/f`, `export far/deep/d --out d/../cold/f`, `export run --out d/../far/deep/d/../cold/f`: each **exit 0, LOST**. Control `export run --out far/deep/d/../cold/f`: 64. §2.1 says that a link is followed "from the path that `DIR` or `FILE` gives"; both paths are given here. For the first two, line 573 ("from the path of `DIR`") and line 1009 ("a directory other than `DIR`") do not ask for the refusal, so §2.1 and the lines disagree. For the third, 1009 does ask for it.

Ways to close it: keep `whole` by identity for the decision, but list a directory once for each resolved path, and search a passed path of `DIR` that differs from the first one too (the number of resolved paths is finite, so the search still ends). Or state the loss: §2.1, row (3) of §13.2, 573 and 1009 would have to say that each directory is followed from the first path only, whichever that is. I have not built either.

### B2. `DIR` is searched where the text of its path leads, not where the system reads it

`follow` takes a link in `/proc` by its text, and a relative `DIR` is made absolute from the text of the current directory. The comment on `follow` says the first; no document does. `sp.a` and the images are opened through the path as given.

1. `DIR` = `/proc/<pid>/root/…/c/run`, the run of a process in another mount namespace, as with a container. Its `images/epoch-77.img` is an absolute link to `cold/f`. The binary itself shows that it reads that file: `export DIR --epoch 77` ends with `TooShort` for the 8 bytes there, and with `no kept image holds epoch 77` once the file is removed.
   `card-year export /proc/<pid>/root/…/c/run --out cold/f`: **exit 0, LOST**. The search resolved `DIR` to a directory of this namespace that is empty.
2. The current directory lies below a later mount: `cd d && mount --bind ../empty <path of d>`, then `card-year export . --out ../cold/f` with `d/images/l -> ../../cold/f`: **exit 0, LOST**.

Line 573 is false in both, and §13.2 says "Three cases are not [seen through]". Cheapest way to close it: compare `identity(dir)` of the path as given with that of the place `follow` found, and end with 74 when they differ; or state the case in §2.1 and §13.2.

## Not blocking

N1. **A clause of line 1009 has no test.** "Where `FILE` lies in `DIR`": with the plant `spared-always` (the exception holds for every `FILE`) all of `files::` passes. The code is right today, and the plant loses a file: `o/kill-7-1/killed/sub/l -> ../../../../cold/f`, `export o/kill-7-1/killed --out o/../cold/f` is 64 on the head and exit 0, LOST under the plant (`attacks3.sh`). One more row in `export_into_dir_spares_the_run_around_it_…` closes it. I would ask for it in the same pass.

N2. **Lines 1009 and 573 read together promise more than §2.1 for the way to a passed run.** 1009 says that the run "reaches `FILE` as 573 says of `DIR`", and 573 counts the names passed on the way to `DIR`. §2.1 counts them for `DIR` alone, and so does the code. `oln -> o` (a run): `export d --out oln/../oln` replaces the link `oln`, exit 0. Nothing of the run is lost, only the link. 1009 should say "without the names on the way to it".

N3. **§13.2, "Three cases are not", counts too few.** The general sentence in §2.1 ("a mount that shows a file under a second name in a directory with another number") covers these, the row does not: a mount of a file on another name of the run (`mount --bind st/f d/dlq.bin`, `--out st/f`: exit 0, LOST; the row speaks of a kept image), and the lower directory of an overlay (`--out lo/epoch-2.img`: exit 0, LOST; the row speaks of the upper one, though a kept image that nobody rewrote lies in the lower).

N4. §2.1 names `sp.a.tmp`, `sp.b.tmp` and `export.bin.tmp` as "the temporary names …, which a run writes and removes". `run` also writes `ingress.bin.tmp` and `ingress.manifest.tmp` when it generates (`src/world/files.rs`). `--out d/ingress.bin.tmp` is written, exit 0. No finished run needs that file, and `command.lock` keeps a live one out, so nothing is lost; the sentence should say that the two are left out.

N5. Line 1009 is one sentence of about 150 words with three nested conditions. It can be read correctly, but only with §2.1 beside it. Splitting off the exception would help the next reader.

N6. `proof-design.md` §2.2 has step 1 twice, in two versions. The base has it too; not this lane's.

N7. The mount test checks only the names in a directory that is mounted twice. No test has a relative link in one, so B1 and the accepted case (3) are held by no test. The handover says so for case (3).

## 1. The property

- **Refused** (573): for `DIR`, every name that §2.1 or the engine's §5.3 gives a run directory, whether it exists or not; every name passed on the way to `DIR` and along each link of a reached name; every name, at any depth, in a directory that a reached name is or leads to. `DIR/export.bin` is excepted.
- **Which runs** (1009): `DIR`, and each directory with an `ingress.manifest` in which a part of `FILE`'s path is looked up, `..` and link texts included, from the root. For those `export.bin` counts too.
- **The exception**: for `FILE` in `DIR` and a run other than `DIR`, names in `DIR` that the run reaches only by finding `DIR` as an entry of a directory it lists. It does not hold where `DIR` is the run's `images/`, `base/`, `compare.tmp/` or a kill directory, nor through a link, nor for `DIR` itself.
- **Stated losses**: a run neither passed nor `DIR`; a passed run without its manifest; a link turned between search and rename; a file system that ignores case; three cases of mounts; `export` without `--out` through a link to `export.bin`.

It is the right promise: it is the widest set that the command can find from its two paths without searching the disk, and a refusal costs only another file name. §2.1, §13.2 and the lines agree on it except where B1, B2, N2 and N3 say. A `FILE` outside every run is still written.

## 2. Attacks

"as wanted" means refused with 64 (74 where noted) and the file kept, or a stated loss that happened as stated.

| Group | Cases | Result |
|---|---|---|
| Own names of `DIR` and of a passed run, 18 names each | 36 | as wanted |
| Names not in the list (`kills.txt`, `life-0.tsv`, `paused`, `ingress.bin.tmp` …), default `export.bin` | 7 | written, as wanted (N4) |
| `FILE` that ends in a slash | 2 | 64 |
| Spelling: links to the run, to `images/`, `//`, `/./`, `..`, trailing slash, `/proc/self/cwd`, `/proc/self/root`, `/proc/self/fd/9`, `/dev/fd/8` as `DIR`, from inside `images/` | 15 | as wanted |
| Hard link outside and inside `DIR` | 2 | the other name is replaced, the image keeps its bytes |
| Each of 8 names of the run as a link to a file and to a directory | 16 | as wanted |
| Chains file-directory-link in turn, dots in link texts, every hop as `FILE`, a kill directory in a kill directory, names that only look like kill directories | 11 | as wanted |
| Runs beside, above, passed by `..`, by link, by the current directory; not passed (stated loss) | 8 | as wanted; `oln/../oln` is N2 |
| `DIR` inside another run: `images`, `base`, `compare.tmp`, both kill forms, `killed/images`, each at two depths; `images/more`, `killed`, `sub`; links of the outer run to a file in `DIR`, to a directory in it, above it; links of `DIR` into the outer run | 25 | as wanted |
| Link of `DIR` above `DIR` | 5 | as wanted |
| Permissions: a closed directory on a link's way, `images/` unlistable, a run beside it closed, a passed run unlistable | 4 | 74, or 64 where the name is reached anyway; kept |
| Paths over 4,096 bytes: a run that reaches such a tree, a current directory that deep | 2 | 74, kept |
| Bind mounts: names in a directory seen twice, parent mounted | 4 | as wanted |
| Mounts, stated losses (1), (2), (3) and variants; the whole run as an overlay | 7 | as stated, N3 |
| Two mounts, both used | 15 | 8 lost: **B1**; the other 7 are controls or the path listed first |
| `/proc/<pid>/root`, current directory below a mount | 2 | **B2** |

Six cases of the first run of `attacks1.sh` show "LOST" because of mistakes in my script (a link that already existed, one `..` too many); they are repeated correctly in group T of `attacks2.sh`: 64, kept.
Other users are out of reach: everything ran as one ordinary user.

## 3. Tests and plants

My own plants (`myplants.py`, 50 of them; the handover's script had been read by then, none of its plants run) on the tests of `files.rs`, and for the lines on the last recorded state also `pipeline.rs` and `proof-check`; result `myplants-result.txt`. Without a plant all pass. **49 fail at least one test, one does not (`spared-always`, N1).**

| Lines | Plants that a test catches |
|---|---|
| 573 | each of the 13 own files and 3 own directories left out in turn; `kill-at-…` unknown; every `kill-*-*` taken for one; only existing names refused in a reached directory; `..` taken by text |
| 1009 | no other run judged; only the directory of `FILE`; only runs above `DIR`; `export.bin` of another run free |
| 1140 | a refused permission taken for absence; 74 before 64 |
| 1006, 1007, 1008, 1010, 1023 | temporary file reused; left behind; a directory as target; a trailing slash accepted; the lock taken before the refusal; no sync; no sync of the directory; no reading back |
| 1000, 1001, 1011, 1022, 023 | header ignored; root alone compared; last line for the greatest; no line accepted; later image accepted; unfinished line accepted, or any unfinished line refused; a line that disagrees with its header |
| 1005, 1013, 1016, 1018, 1019, 1024 | kept image of another epoch; short outputs; one epoch twice; length ignored; abort for want of memory; one reading; six tries |

Of the handover's 21 plants I ran 13 again (`handover-plants-result.txt`): each fails in the tests that its table names, and `none` passes.

No plant of mine for 1002, 1003, 1004, 1012, 1014, 1015, 1017, 1020 and 1021: they have tests, which I read and saw pass, and I did not show that those can fail.

## 4. The mount test

Meets the brief (`mount.txt`). On this machine it runs: no line `unavailable`, in the gate either, and it fails under `by-path` and `miss-images`. Without `unshare`, with `unshare` but without `mount`, and with namespaces refused, the line `mount test unavailable: <reason>; export_knows_a_directory_again_at_another_path checked nothing` stands in the output of a run with normal capture, directly before the `ok`. With a defect planted it still says `ok` there, so it asserts nothing, as it says.
What is left is Cargo's: the count says "passed", and with standard error thrown away nothing but `ok` remains. §15 says both that the count is so and what the absence of the line means, and a Decisions row gives the reasons. As far as the harness allows, this is "reported unavailable".

## 5. The gate

`cargo test --no-fail-fast -p nc-gym-card -p nc-gym-card-oracle` at ec6294e8 under the lock, 16 minutes with the wait: 2343 passed, 1 failed, 10 ignored. The one failure is `mutants::the_real_cargo_builds_each_mutant_and_none_answers_for_another`, the known one.

## 6. The documents read cold

The changed text states current intent. I found no narration of change and no mention of a session, a brief or an inspection, in the design, the lines, the README or the comments. Wrong or unclear places are B1, B2 and N2 to N5.

## Earlier findings

Opened after all of the above but the plant tables was written. Their cases, run on this head (`attacks4.sh`, `attacks4.txt`):

| Finding | Now |
|---|---|
| `INSPECT.md` 1, both forms | 64, kept. Closed |
| `INSPECT-2.md` 1, four forms and the control | 64, kept. Closed |
| `INSPECT-2.md` 2, text on mounts | stated in §2.1 and §13.2, but the count of three cases is short (N3) |
| `INSPECT-3.md` 1, `images/`, kill directory, `base/`, `compare.tmp/` | 64, kept. Closed |
| `INSPECT-3.md` 2, M2 and M3 | exit 0, LOST, as §13.2 (3) now says; control 64. Closed as written. B1 is the neighbouring case that the new sentence does not cover |

The findings not called blocking that have a case (`images/` at 0311; `--out hop`; the default export through a link; a lost manifest; the mount test) behave as the text says. `INSPECT-3.md` lists links of `/proc` whose text is not where the kernel jumps as not checked; B2 is that case.

## Not checked

- Another user, root outside a namespace, set-id directories: one ordinary user only.
- A link turned between the search and the rename; a file system that ignores case; network and FUSE file systems. The first two are stated as losses.
- The repairs that I propose for B1 and B2: not built, not tried.
- The plants named above as missing, and 8 of the handover's 21.
- The WSL2 machine, the release and long tiers, clippy, rustfmt, the merge with `claude/card-year-next`.
- One slip: I ran `card-year` without arguments once outside the lock; it prints the usage text and touches nothing.

The worktree is clean at ec6294e8. Its `target/debug` holds a planted build; build again before using it.
