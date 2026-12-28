DO NOT MERGE

# Inspection 4 of lane fix-export at ec6294e8

Written before the three earlier inspections, `REPORT.md` and `breaks.md` were opened; the section "Earlier findings" was added after.
Scripts and raw output: `/home/julian/Projects/nanocrick-fix-export-inspect/target/insp/` (`attacks1.sh`, `attacks2.sh`, `attacks3.sh`, `*.txt`, `gate.log`, `myplants.py`, `pl/`). The template is a finished `run --fixture golden --keep-images all`. "LOST" means that the bytes `precious` under the name are gone and the exit code is 0.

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

