# The first hour on the main PC: do the laptop's results hold here?

Run by the coordinator on 1 January 2027, 17:09 to 18:40 CST, as section 1 of `out/handoff/RETEST.md` asks. **They hold: every digest is the same and every leg of the gate is green with the laptop's pass counts.** What differed is about the machine, not about the results, and is listed at the end.

Machine: WSL 2 (kernel 6.18.58.1) on the reference box, i5-12600K, 16 threads, 26 GB seen by WSL; `rustc` and `cargo` 1.99.1; `cc` 13.3.0; `cobc` 3.2.0 and `strace` 7.3 from `nc-tools`. Each branch was built in a new worktree from an empty target directory: `~/projects/nanocrick-retest-v4` at `791b015f` (`main`, version 4) and `~/projects/nanocrick-retest-v5` at `e09a6038` (`cc/v5`). The scripts are `tools-main-pc/digests.sh` with its two tables, `tools-27-dec/gate.sh` and `tools-main-pc/first-hour-rest.sh`; the summaries are beside this page.

## Digests (RETEST 1.3)

| Where | Rows | Result |
|---|---|---|
| `791b015f` | the 11 rows for `cc/v4-close`: `slice`, `payments`, `fees`, `expiry`, both `hostile-expiry` fixtures, rules versions 3 and 4, the year at versions 2, 3 and 4 | all 11 the same as the laptop's |
| `791b015f` | 9 of them again with `--kill-seed 7` (all but the two fixtures) | all 9 the same |
| `791b015f` | `check` and `compare --epochs all` on the 11 run directories | 0 violations; equal at every savepoint, the 367 of each year included |
| `e09a6038` | `slice`, `payments`, `fees`, `expiry`, `limits` (also with `--kill-seed 7`), the three hostile fixtures | all the same |
| `e09a6038` | not on the retest page: rules versions 3 and 4 and the year at version 4, run by version 5's code | the same as version 4's |
| `e09a6038` | `check` and `compare --epochs all` on the 11 run directories | 0 violations; equal |

Ten of the thirteen pinned digests had never been reproduced off the laptop (all but `slice`, `payments` and the year at version 2). No digest of a year at version 5 exists on any page, and none was made here.

## The gate (RETEST 1.4)

| Leg | `791b015f`, passed | Laptop | `e09a6038`, passed | Laptop |
|---|---|---|---|---|
| 1 workspace | 3,855 (24 ignored) | 3,855 | not run | |
| 2 `nc-cli`, fault-inject | 42 | 42 | not run | |
| 3 quickstart | exit 0 | exit 0 | not run | |
| 4 `nanocrick-dst` | 45 | 45 | not run | |
| 5 conformance, layout | 49 | 49 | not run | |
| 6 `nc-gym-fraud` | 25 | 25 | not run | |
| 7 card year | 3,221 (20 ignored) | 3,221 | 3,651 (20 ignored) | 3,651 |
| 7 release `settle` | 203 | 203 | 208 | 208 |
| 8 ants | 63 | 63 | 63 | 63 |
| 9 petri | 103 | 103 | 103 | 103 |

No test failed and none had to be run twice. No log holds `unavailable:`, `skipped: cobc`, `strace unavailable`, `mount test unavailable` or `window test unavailable`, and `cargo test -p nc-layout --test driver -- --nocapture` printed no skip: the GnuCOBOL leg, the traced forms, the mount test and the window tests ran.

## What this does not show

- **No time here is a measurement.** Until 17:20 the wall clock stepped back 76 s every 5 s (below), which spoils the shell's times; after 17:25 five to six agents were compiling beside the runs, and the load stood between 4 and 14 through the gate. Sum of cargo's own test times for leg 7 at `791b015f`: 822 s. The question of the 5-minute limit for the `fast` tier (D-233) needs the leg alone on a quiet machine; it is still owed.
- The whole gate was not run at `e09a6038`, only from leg 7: nothing under `crates/` or `conformance/` differs between the two commits (`git diff --stat`, empty).
- Nothing of RETEST section 3 (the long scales, `external`, the whole mutant list) or section 4 (breaks under load) was run.
- Rust 1.101.0, the laptop's version, was installed beside the default afterwards; nothing has been run under it here yet.

## What differed from the laptop's pages

1. **The clock.** Windows' clock was 76 s ahead of network time with its time service stopped; WSL was pulled to Windows' time by the host and back by its own time service, so its wall clock stepped back 76 s about every 5 s (`clock-during-the-runs.log`: 12 steps a minute until 17:19, none after). This is B-017 in a far worse form than the laptop's pages describe. Julian synced the Windows clock at about 17:20. The digest rows up to the year at version 2 ran during it; they are SHA-256 over output and the build had no edit before it, so they stand. The gate ran wholly after it.
2. **Names and places.** The clone's remote is `github`, not `origin`. The rule documents came as an archive and were unpacked to `~/card-year-docs` (23 of 23 sums right). The local `main` and `cc/card-year` were 433 and 404 commits behind GitHub and were fast-forwarded.
3. **Tools.** `cobc` 3.2.0 here against 3.1.2, `strace` 7.3 against 6.8: the layout cross-check and the traced forms pass with both.
4. **One claim of the handover is loose**: three commits of 28 December touch files under `crates/` (comments, engine tests, one results line; no running engine code). See D-981.

The calls made on the way are D-972 to D-991 in `out/main-pc/DECISIONS-MAIN-PC.md`.
