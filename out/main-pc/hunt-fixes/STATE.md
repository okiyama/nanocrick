# hunt-fixes: state

Worktree `~/projects/nanocrick-m-hunt-fixes`, branch `cc/m-hunt-fixes`, made from `main` at `791b015f`.
**Head `d3f593c1`, working tree clean.** Twelve commits over `791b015f`; only `crates/**` and `CHANGELOG.md`.
Nothing merged, nothing pushed.

Scratch: `~/projects/cy-scratch/hf.VbeI`: `base/target/release/` holds `nc-rust`, `nc-ingest`, `nc-datagen`
built at `791b015f`, `fixed/target/release/` the same built with the five fixes; `logs/` every run's log
(grep them, never `cat`: a failed assertion prints megabytes); `gate/` the gate's and the digests' logs;
`alone-*.sh` the batches that ran with the machine alone.

## Commits

| Commit | What |
|---|---|
| `18eab176` | failing test H-4 (`NC-CORE-STATE-045`) |
| `e06472bb` | failing tests H-1, command and pipeline (`NC-INGRESS-CLI-004`, `-005`, `-SRC-003`) |
| `99e4b6d3` | failing test H-2 (`NC-INGRESS-CLI-004`) |
| `62ee6149` | failing test H-8, more rows declared than held (`NC-INGRESS-CLI-007`) |
| `bcb5b6f6` | failing test H-6, the image (`NC-CORE-RT-041`, `NC-CORE-STATE-074`) |
| `a97612ff` | tests: core limit of one byte for the children; the H-2 test's expected names sorted |
| `352d5a41` | fix H-4 (`write_synced` in `savepoint.rs`) |
| `3b38622c` | fix H-1 (`json.rs`) |
| `0a62e054` | fix H-2 (`Outputs::publish` in ingress `cli.rs`) |
| `d4d790ac` | fix H-8 (`load` in `parquet.rs`) |
| `7cada228` | fix H-6, the image (`read_through` in `savepoint.rs`) |
| `d3f593c1` | tests: the sparse 1 TiB file is removed inside the test |

Red: all six new tests failed at `bcb5b6f6`, each for its reason, machine alone, 04:32 (`logs/red.log`).
Green: `cargo test -p nanocrick-core -p nanocrick-ingress -p nc-cli` with the fixes in the working tree,
machine alone, 04:57: 307 passed, 1 failed (the H-2 test, whose expected list was unsorted: the test's
mistake), then `-p nanocrick-ingress --test cli` 21 passed at 05:00 (`logs/green-suites.log`, `green-cli.log`).
The hunter's scripts on the fixed programs: `logs/h{1,2,4,6,8}-fixed.log`.

## By finding

| Id | Ran again at `791b015f` | Line | Outcome |
|---|---|---|---|
| H-4 | 4 of 4 | `NC-CORE-STATE-045` (`[x]`, was untrue) | fixed; `nc-ingest` half is proposal P-7 |
| H-1 | 3 of 3 (command); pipeline once by the test | `NC-INGRESS-CLI-005`, `-004`, `-SRC-003` | fixed |
| H-3 | 3 of 3, both forms | none | proposal P-1 |
| H-2 | 3 of 3, four cases | `NC-INGRESS-CLI-004` (`[x]`, was untrue) | fixed; usage error is in P-2 |
| H-8 | panic 3 of 3; rows dropped 3 of 3 | `NC-INGRESS-CLI-007` for more rows declared than held; none for fewer | first fixed; second proposal P-4 |
| H-5 | 3 of 3, four cases | none | proposal P-2 |
| H-6 | 3 of 3, three commands | `NC-CORE-RT-041`, `NC-CORE-STATE-074` | image fixed; table proposal P-3 (needs a public item) |
| H-15 | 3 of 3 runs (83 of 4,000; 417 of 2,941; 353 of 3,015 exports exit 65) | none | proposal P-5 |
| H-7 | 3 of 3 on the model | none | proposal P-6 |

`PROPOSALS.md` holds P-1 to P-7; `FOR-OWNER.md` is the page for Julian (its sections *What ran after the
fixes*, *Further breaks*, *Not verified* still hold placeholders until the gate is read).

## Core dumps

`core_pattern` is `|/wsl-capture-crash`: `ulimit -c 0` does not stop the capture, only a core limit of exactly
one byte does (`prlimit --core=1:1`). The red run at 04:32, started under `ulimit -c 0` as the brief says, left
four dumps (130 MB) in `C:\Users\Julian\AppData\Local\Temp\wsl-crashes`; their names are in
`logs/my-dumps.txt`. The coordinator removed them and corrected `RULES-main-pc.md` (a message received while the gate waited for the machine):
every run that can abort is started as `prlimit --core=1:1 CMD`; afterwards look in the folder and remove the
dumps that run wrote, only those. Every run of this lane after 04:32 had the limit at 1 and left none; when this lane looked, before the gate began at 05:30,
the folder held no file of this lane. The gate and the digests run under `prlimit --pid $$ --core=1:1`.
Commits `e06472bb` to `bcb5b6f6` hold the child-starting tests with `ulimit -c 0`, and the children abort there: run them only under
`prlimit --core=1:1`.

## Next commands

1. The gate was submitted at 05:05 with the machine alone (`alone-gate.sh`; everything was built beforehand,
   after `cargo clean`, outside the lock: `logs/prebuild.log`). When `gate/frame.txt` has its `alone until`
   line: `cat gate/summary.txt | cut -c1-120`. At `791b015f` the legs gave: workspace 3855 passed, cli-fault 42,
   dst 45, conformance 49, gym-fraud 25, card-year 3221, settle 203, ants 63. Expected now: workspace 3861
   (six new tests), cli-fault 43.
2. Then `flock ~/projects/turnstile.lock flock ~/projects/machine.lock ~/projects/cy-scratch/hf.VbeI/alone-digests.sh`
   (33 minutes alone); result in `WORKTREE/target/move/digests.txt`, last line `DIGESTS ALL-SAME`.
3. Fill `FOR-OWNER.md` (GREEN_SECTION, FURTHER_SECTION, NOTVERIFIED_SECTION; head is `d3f593c1`), append
   `PROPOSALS.md` to it, copy `gate/summary.txt`, `gate/frame*.txt` and `digests.txt` beside this page.
4. A lone failure of a crash or timing test: rerun once alone, report either way.

## Not verified

The gate and the digests have not run yet. H-7 is a model, not a loss of power. P-7 (a link at an
`nc-ingest` `.tmp` name) was not run again here. No packaging check: no manifest and no public item changed.
