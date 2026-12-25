DO NOT MERGE

Second inspection of `claude/fix-export` at cb1bcd8, 25 December 2026. Findings below were written before `INSPECT.md` and `REPORT.md` were opened. `FOR-INSPECTOR.md` was read, as the brief says.
Commands: `unshare -m bash inspect2/attack.sh` (output `inspect2/attack.log`) and `inspect2/mounts.sh`. Exports in `attack.sh` run as uid 65534 on copies of a real `--fixture short` run; "LOST" means that the bytes or the file number the run reads have changed. `mounts.sh` runs as root.

## Blocking

**1. The code does not do what line 1009 says: a run passed just before `..` is not judged.** A file of that run is replaced with exit 0.
`other` is a run whose only copy of a kept image is in `cold/`, reached through a link in `other/images`:

    card-year export run --out other/../cold/e              exit 0, LOST
    card-year export run --out l/../cold/e     (l -> other) exit 0, LOST
    card-year export run --out up/cold/e       (up -> other/..) exit 0, LOST
    card-year export run --out other/../cold/sp.a (other/sp.a is a link) exit 0, LOST
    card-year export run --out other/images/../../cold/e    exit 64, kept (control)

Cause: `follow` in `export_cmd.rs` calls `pass` for a name but not for `..`, so a directory left by `..` straight away never enters `passed`. The system does pass it, so this is not the open case of §13.2 ("neither `DIR` nor passed"). Line 1009 is marked `[x]` and no test has this shape.
Repair tried in a scratch worktree, not committed: `pass(&at, &part);` before `at.pop();`. All five are then 64 and kept, and the 43 `files::` tests pass. It needs a failing test first.

**2. The design claims more than the code does about mounts.** §2.1: "a second path to one, through a link or a mount, is no way around". Decisions, *What `--out` may not replace*: the search "leaves no other way to lose one". Three counterexamples, all exit 0 and lost:
- `run/images/epoch-1.img` is a bind mount of the file `archive/e1.img`; `--out archive/e1.img`. `DIR` itself loses it; the loss shows at the next mount.
- `run/images` is an overlay; `--out` names the file in its upper directory (another device number). `DIR` itself loses it; the loss shows at the next mount.
- `other/images` is bind-mounted at `cold`; `--out cold/epoch-1.img`. `other` is not passed.
Bind mounts of `DIR`, of its `images/` and of an archive directory are handled (64, kept). Repairing the text is enough: limit both sentences, and add these to the False row of §13.2.

## The two cases reported as open

- **Case 10** (a linking run that is neither `DIR` nor passed): confirmed, exit 0, LOST. §13.2 says so plainly. Acceptable to merge.
- **`export` without `--out` when a kept image links to `DIR/export.bin`**: confirmed, exit 0, the image is replaced; `--out run/export.bin` on the same directory is refused with 64. Acceptable as behaviour, since `run` writes that name too. But it is **not documented in the repository as a loss**: §2.1 says only that the command "makes no search and still writes `export.bin`", and the False row speaks of `--out` alone. The loss is stated only in `FOR-INSPECTOR.md`. Add it to §13.2 in the same change.
- The READMEs (root and `gym/card-year/`) claim nothing about what `export` protects. No overclaim there.

## Not blocking

3. "Two directories are the same when their device and file number are" (573) has no test that fails without it: with identity taken from the path, the 17 export and link tests pass. By hand the clause holds.
4. Two more plants pass all 17 tests: a link limit of 8 instead of 40, and not counting a kill directory's name that does not exist yet. The plants `other-export` and `given-ignored` fail 2 and 4 tests.
5. A passed run that has lost its `ingress.manifest` is not judged: `--out other/sp.a` replaces it with exit 0. Line 1009 says "holds an `ingress.manifest`", so this is as designed, but §13.2 does not list it.

## Held

`..` after a name, `..` after a link inside link text, `//`, `/.`, trailing slash, relative `--out` from another directory, `DIR` as `.` or by a link, a chain of 40 links, links through `/proc/self/cwd` and `/proc/self/root`, link names that are not UTF-8, hard links (the run's own name stays), a manifest that is a link, a directory that cannot be listed (64 when reached anyway, else 74).

## Not checked

- A link turned between search and rename: §13.2 calls it False; not run.
- A file system that ignores case: no `mkfs.vfat` here. Still "Not attacked".
- Network and FUSE file systems, macOS.
- The full suite, clippy, rustfmt. Run: 27 tests by the filters `export` and `link` on cb1bcd8, all pass.
- The rest of the lane's lines (`--epoch`, `check`, `report`, memory): outside this round.

## The first inspection's findings, read afterwards

Findings 1 (both forms), 2 and 3 of `INSPECT.md` were run again by hand on cb1bcd8 as uid 65534: 64, 64, 74 and 64, every file kept. They are closed. Finding 4 is still there and is not this lane's.
