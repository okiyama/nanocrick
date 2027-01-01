# What to run again on the second machine

Written 1 January 2027, from the pages only. Nothing was built or run for it.

**How to read the sources.** Paths without a root are under `/home/julian/Projects/nanocrick-notes/out/`. `RESULTS`, `BREAKS`, `README` are the files in `gym/card-year/`; "proof design" is `docs/intent/gym/card-year/proof/proof-design.md`; each with its branch. "My inference" marks what I concluded and did not read.

## 0. Three things to know first

1. **The main PC is very probably the "reference machine" of the pages** (my inference). `AGENTS.md`, Environment, describes "WSL2 Ubuntu on Julian's Windows desktop, the reference box", an i5-12600K with an RTX 3080. Confirm with `grep -m1 'model name' /proc/cpuinfo`: the reference machine is an `i5-12600K` with 16 logical cores (`RESULTS`, Measurements).
2. **So versions 1 and 2 already agree across the two machines.** The digests of `slice` (`fd486ba3…`) and of `year` (`4f32e07e…`) were recorded at `92e99d80` under WSL2 with rustc 1.99.1, and came out the same on the laptop with rustc 1.101.0 (`RESULTS`, Measurements and *Runs of rules version 3*; `readme-truth/RUNS.md`, r1 and r9).
3. **Versions 3, 4 and 5 have never run off the laptop.** `v3/L6/FOR-INSPECTOR.md` "Not verified" says so of version 3. Versions 4 and 5 were built after it, on the laptop (my inference for those two). `errors`, `external` and `mutants` have no row from the reference machine at any version (`README` at `cc/v4-close`, *What was run*). This is where the move tests most.

Record with every result: machine, `rustc --version`, load, commit (`v5/P5.md` 8).

## 1. The first hour

### 1.1 Branch heads

| Line | Branch, head | What is known here |
|---|---|---|
| Version 3, merged | `cc/card-year` `84593f62` | The nine legs were green on `068c789d`. On the merge itself I found only four test programs run (`v3/L6/FOR-INSPECTOR.md`, lines 293 and 301) |
| Version 4, finished | `main` = `cc/card-year` = `cc/v4` `791b015f` | Whole gate green on `0aee7e50` (`v4/step4/gate-0aee7e50/summary.txt`); `791b015f` changes two text files after it, and legs 7 to 9 were green again on it (`v4/whole/gate-791b015f/summary.txt`). Inspected as a whole: `v4/whole/INSPECT.md` |
| Version 5, joined | `cc/v5` `e09a6038` (= `cc/v5-m3`), on top of `cc/v5-m2` `0076ca87` | `0076ca87`: card-year leg and release settlement, by the author and again by the inspector (`v5/m2/INSPECT.md`, MERGE). `e09a6038` brings the end of version 4: author's leg only, not inspected (`v5/m3/FOR-INSPECTOR.md`). No whole gate at either head. Last whole gate: `cad10849` (`v5/join/gate/`, `v5/join/gate-rerun5/`) |

`cc/v5-suites` and `cc/v5-change` are work in progress; do not judge portability by them. (Lines above corrected by the coordinator at 08:56 on 1 January, after this page was written: every branch is level with GitHub.)

If time allows one branch only, take `cc/v5` at `e09a6038`: it holds versions 1 to 5 and all of version 4.

### 1.2 Tools

There is **no pinned toolchain**: I found no `rust-toolchain.toml` and no `.cargo/` in the tree of `cc/v5-m2`. The laptop ran 1.101.0. The reference machine had 1.99.1 (`RULES-28-dec.md`, Building and testing).

```sh
export PATH="$HOME/.cargo/bin:$HOME/micromamba/envs/nc-tools/bin:$PATH"
unset NC_RUST_BIN NC_RUST_FAULT_BIN NC_DATAGEN_BIN NC_SIM_SEED NC_SIM_CASES NC_SIM_RESULTS NC_CONFORMANCE_TIMEOUT_S
uname -r; nproc; free -g; df -T ~/projects; df -h /mnt/c
rustc --version; cargo --version; rustup toolchain list; rustup target list --installed
cc --version | head -1; cobc --version | head -1; strace -V | head -1
unshare --user --map-root-user --mount true && echo "mount namespace ok"
cat /proc/sys/kernel/yama/ptrace_scope
```

| Tool | Needed by | When it is missing |
|---|---|---|
| target `wasm32-unknown-unknown` | leg 1: `tests/wasm_build.rs` of `nanocrick-core` and `nanocrick` | the test **fails** and names the `rustup target add` command (the test's own message) |
| `cc`, a C11 compiler | the C reference operators (`AGENTS.md`, Environment), so leg 5 | not stated in the pages I read |
| `cobc` | leg 5, layout cross-check | three tests print `skipped: cobc does not run` and still **pass** (`conformance/layout/tests/driver.rs`) |
| `strace` | leg 5, and one storage test in leg 1 | reported "unavailable", and the tests still **pass** (`crates/nanocrick-core/tests/storage.rs`, `conformance/runner/src/strace.rs`) |
| `unshare`, `mount` | leg 7, one export test | prints `mount test unavailable: …` and **passes** (proof design 15; D-199) |
| `Xvfb`, or a desktop | legs 8 and 9, window tests | prints `window test unavailable`, **passes** (`gate-29-dec/tools-check/README.md`) |
| nightly with `miri` | no leg | `cargo miri` cannot run (`AGENTS.md`, Environment) |

**A green gate therefore does not show that these parts ran.** On the laptop `cobc` 3.1.2 and `strace` were present (`gate-29-dec/tools-check/README.md`; the gate summaries).

### 1.3 Digests first: about ten minutes

These are SHA-256 over output, so any difference in processor, compiler or file system that reaches the result shows here. In a checkout of each branch under `~/projects/`:

```sh
cargo build --release -p nc-gym-card
B=target/release/card-year
$B run --world slice --dir target/move/slice        # then payments, fees, expiry, limits
```

| Command (`$B run …`, each with its own `--dir`) | Digest | Branch | Seen on WSL2 before |
|---|---|---|---|
| `--world slice` | `fd486ba3d5e1e12f6c7e3750eb740aa0ccbf00f7e0b1a9a6d5596273088d193c` | both | yes |
| `--world payments` | `9d2750f6d6bf6d5bd4eb553ee6f964e3e76d6c4eca96d6ed379278951681f962` | both | not recorded in `RESULTS` |
| `--world fees` | `07d6462a06c58519558a2e6290513d20b6efc29278e55dd01dcb08cc42aa9041` | both | no |
| `--world expiry` | `1ee4b27c60f50b1c0811bed04e5e153e68eca1b9886ed23a32be16599219aa6f` | both | no |
| `--world limits` | `a06ff7accc787fac5dc5588ce4ff7da3c2bd6a3d74e33bcce27133aecae73142` | `cc/v5-m2` | no |
| `--fixture hostile-expiry` | `a83e48a471598377e3c40d68a0b2abbcee05a77274aa7d0c09f254ce0dafd774` | both | no |
| `--fixture hostile-expiry-clearing_after_expiry` | `4f4c0a5d87d378e924f5cdc5b5b8d775b4f9375eb6184a0c595feb5657adc8a4` | both | no |
| `--fixture hostile-limits` | `8fe064c7aaa5876a132b8c2f4a3d3ce092109d10eafc6811483606cd5eb9c80f` | `cc/v5-m2` | no |
| `--rules-version 3` | `110d6ff54f686d66921d06c84b6638b2b74c3ad98d8e7d02a921985d74adf46d` | `cc/v4-close` | no |
| `--rules-version 4` | `677b638fb89717151533aa0cb660abf033e405ec077725ab2c86e9c7ff6a53ad` | `cc/v4-close` | no |
| `--world year` | `4f32e07e6f866edc9e0ec0c2e7a9d6a91f726f7eab20d75e895f5bb7fe63335c` | `cc/v4-close` | yes |
| `--world year --rules-version 3` | `2e485bd64917798b17961cf16ca4285b49763b5c00de301c88cf94235f01e191` | `cc/v4-close` | no |
| `--world year --rules-version 4` | `56155d4ac4f5a1b6741c44096edff9d16dcebbdf1557cc2af1d7f445eb0dd43a` | `cc/v4-close` | no |

- Sources: `RESULTS` at `cc/v4-close`; `tests/proof-matrix.rs`, `tests/proof-matrix/expiry.rs` and `limits.rs` at `cc/v5-m2`.
- Add `--kill-seed 7` to any of them: the digest must not change (`README`, step 2; recorded for the year at versions 2, 3 and 4).
- Then `$B compare DIR --epochs all` (every savepoint against the oracle) and `$B check DIR`: no difference, no violation.
- One year took 59 s on the reference machine, 86 s on the quiet laptop and 216 s at load 41 (`RESULTS`; `readme-truth/RUNS.md`; `v3/L6/FOR-INSPECTOR.md`).
- No digest of a year at version 5 is on any page I read. `limits` is its only pinned run from generator to digest.

The pins over generated streams (`short` `261be291…`, `hostile` `47f9ccde…`, `dense` `9587fce3…`, the sets `fees` `0782b094…`, `expiry` `c7bbd2d9…`, `limits` `09e71b75…`) are held by tests and come with leg 7. To see them alone:

```sh
cargo test -p nc-gym-card --test proof-matrix --test world-gen --test world-mutate --test world-params
```

**Two pages are out of date here.** `v5/P5.md` 5 says `hostile-limits` has no known value; `v5/P5b/FOR-INSPECTOR.md` gives it. `v5/P5.md` 8 finds no digest for the year at version 4; `RESULTS` has one since 1 January.

### 1.4 The gate

`tools-27-dec/gate.sh WORKTREE LOGDIR` runs the nine legs of `AGENTS.md`, "Green before merge", plus the release settlement run as part of leg 7. Run it alone: no other build beside it.

| Leg | Command | Laptop, tests passed and time |
|---|---|---|
| 1 | `cargo test --workspace --no-fail-fast` | 3,855 at `cc/v4-close`, 1,292 s |
| 2 | `cargo test -p nc-cli --features fault-inject` | 42, 16 s |
| 3 | `cargo run -p nanocrick --example quickstart` | exit 0 |
| 4 | `cargo test -p nanocrick-dst` | 45, 28 s |
| 5 | `cargo test -p nc-conformance -p nc-layout` | 49, 53 s |
| 6 | `cargo test -p nc-gym-fraud` | 25, 9 s |
| 7 | `cargo test -p nc-gym-card -p nc-gym-card-oracle` | 3,221 at `cc/v4-close` (1,146 s); 3,651 at `cc/v5-m2` (940 s) |
| 7, release | `cargo test --release -p nc-gym-card --test settle` | 203 at `cc/v4-close`; 208 at `cc/v5-m2` |
| 8 | `cargo test -p nc-ants` | 63, 10 s |
| 9 | `cargo test -p nc-petri` | 103, 14 s |

Sources: `v4/step4/gate-0aee7e50/summary.txt`, `v4/step4/FOR-INSPECTOR.md`, `v5/m2/logs/turn.txt`, `v5/join/gate-rerun5/summary.txt` (legs 8 and 9, at `cad10849`). The pass counts should be the same; the times should not.

After it: `grep -rnE 'unavailable:|skipped: cobc|strace unavailable' LOGDIR`. Cargo hides the output of passing tests, so for the tools also run `cargo test -p nc-layout --test driver -- --nocapture`. The mount line gets past cargo's capture (proof design 15).

## 2. What is expected to differ on WSL

| What | Why it matters | How to tell |
|---|---|---|
| **The wall clock steps back** (most important) | Cargo decides by file time what to rebuild, so tests can run against old code. Three steps in 15 s were seen, the largest 36 s (B-017) | `sudo dmesg \| grep -i clock`, or sample the date against a steady clock. Build the first time without a target directory (B-017, Fix). Be most careful right after an edit |
| **The adjusted clock runs up to 10 % fast** | Sleeps and time limits end early. Ratio 1.0998 in both measured sections (`RESULTS`; B-017) | `card-year measure` prints the ratio. Do not compare times taken by `time` with the raw-clock figures |
| **Cargo version** | From cargo 1.100 on, cargo keeps its build records elsewhere; the old `attack mutants` and `rerun.sh` went wrong (B-096, B-097). Both are repaired, but branches from before the repair fail one test on 1.100 and later (`RULES-28-dec.md`) | `cargo --version`. Run `proof-evidence` under 1.99.1 and under the newest version |
| **File system** | ext4 on both, but under WSL it is a virtual disk on `C:` (`AGENTS.md`, Disk). The sync of a real disk may cost and mean something else (my inference) | `df -T`; `tests/sync-calls.rs` shows that the calls reach the kernel, not that the disk obeys |
| Rename, directory sync | Savepoints are installed by rename. No page reports a difference on WSL. `barriers` passed there at `92e99d80` | `attack barriers`, `attack external`, `tests/sync-calls.rs` |
| Sparse files | Tests and breaks use files that claim far more than the disk holds (B-020: 1 TiB; B-082: 2 TiB) | `cargo test -p nc-gym-card --test proof-core files` |
| Upper and lower case | Ext4 tells them apart. No two tracked files differ by case alone (checked by me at `cc/v5-m2`), and I found no page on it | nothing to do under `~/projects` |
| **Kill timing** | Where an outside kill lands depends on speed and load (proof design 5.7). Seeded kills are aimed at planned calls and should not move | `attack external`; compare the landed kills, not their places |
| Process start cost | `kills` at `release` makes 2,354 kills in 8 to 20 s here (`v4/step4`, `v5/m2` pages). `attack change` will start 238 processes at `fast` and 455 at `long`, never timed (`v5/P5.md` 6 and 8) | time both suites |
| `strace`, ptrace | A refused trace counts as unavailable, not as failed (`conformance/runner/src/strace.rs`). The laptop has `ptrace_scope` 1 | look for "unavailable" in the output of `nc-conformance` |
| Mount namespace | The export mount test was never run on the WSL2 machine (`vfinal/BACKLOG-NOTES.md`, item 65) | the `unshare` line of 1.2, and no `mount test unavailable` in leg 7 |
| Locks (`flock` and Rust file locks) | No difference is reported. A lock can outlive its holder while another process starts (B-016) | `proof-compare` and `proof-core`, several times |
| Memory | WSL saw 27.7 GB; the laptop has 16 GB (`RESULTS`). Some tests limit address space on purpose (`tests/limits.rs`) | `cargo test -p nc-gym-card --test limits` |
| Cores | 16 logical cores against 12. Suites use one thread for each core (proof design 15), so more processes run at once. WSL hides which cores are slow (my inference) | `nproc` |
| `/proc` | Read by `measure` (load, processor, memory, mounts, process times), `limits`, `external` and its tests, `sync-calls`, and the `nanocrick-dst` suite | these tests are in legs 4 and 7 |
| **Load is half blind** | WSL's load average does not see Windows, so a busy host passes the load bound of `measure` (`RESULTS`, Measurements) | close heavy Windows programs first |
| `measure` refuses | It wants a one-minute load of at most 1.00 and its lock, waits 600 s, then exits 2 and writes nothing (`src/proof/measure/gate.rs`) | exit 2 means "not measured", not "failed" |
| Time limits | Lives of `kills` and `barriers` stop only after 300 s (`fast`) or 900 s without any change; other suites limit the whole duration (proof design 5.1 and 15) | a failure that names a limit: run once more, alone |
| Suspend | The lid and battery suspends of the laptop end. If Windows sleeps, WSL stops too, and the laptop's check (`journalctl -k \| grep 'PM: suspend'`) may show nothing (my inference) | turn Windows sleep off for long runs; compare start and end times |
| Graphics | No hardware Vulkan in WSL; tests use the software adapter (`AGENTS.md`, GPU) | frame rates from WSL say nothing about the card |
| Scratch | `/tmp` is wiped when WSL restarts, and WSL crashed once when `C:` was full (`AGENTS.md`, Disk, Restarts) | `df -h /mnt/c`; keep logs under `target/` |
| Paths in scripts | The laptop's scripts name `/home/julian/Projects/…` and its `machine.lock`; the other machine uses `~/projects/…` (`v5/P5c/STATE.md`) | `grep -rl '/home/julian/Projects'` in the scripts before use |

`/mnt/c` is a Windows drive over 9p: slow, with other line endings and executable bits (`AGENTS.md`, Where to work). No promise about power loss holds there (`prop-first-commit/REPORT.md`, line 96).

## 3. Runs never made, or never made cleanly, in order of worth

`card-year` below is the release build. Add `--record` only in a clean checkout meant for it: it appends a row to `RESULTS`.

| # | Run | Branch | Why | Rough time |
|---|---|---|---|---|
| 1 | `card-year attack all external --scale release` | `cc/v4-close`, then `cc/v5-m2` | At `6420bf18` only `kills`, `matrix`, `determinism`, `oracle` and `invariants` have rows. `barriers`, `sim`, `power`, `errors`, `engine` and `external` have none since version 3 (`v4/step4/FOR-INSPECTOR.md`, Not verified) | the same suites took about 2 min in all at version 2 (`readme-truth/RUNS.md`) |
| 2 | `card-year attack external --scale release`, several times | both | Not replayable: each run tests new moments. Version 1 streams only (proof design 13.2) | 4 to 9 s each |
| 3 | `card-year attack kills --scale long` | both | Recorded twice, at `92e99d80` and `e95ce482`, never for versions 3 to 5. Its floors are sums and were never met by a run (`v4/step3/FOR-INSPECTOR.md`, Floors) | 531 s at version 2 |
| 4 | `card-year attack oracle --scale long` | both | One row, at `e95ce482`. Never with versions 3 to 5 | 346 s at version 2 |
| 5 | `card-year attack barriers --scale long` | both | Never run anywhere (`v5/P5.md` 8; `README`) | not known |
| 6 | `card-year attack matrix determinism invariants engine --scale long` | both | No row at `long` at any revision (`README`) | not known |
| 7 | `card-year attack sim power errors --scale long` | both | No row. But see the disagreement below | 2.5 min as tests |
| 8 | `card-year attack mutants` | `cc/v4-close`: 114 | The whole list never ran on one commit after the first 52. Then 38 (version 3) and 24 (version 4) ran apart | about a minute each, so about 2 h (`v4/L4.md` 5) |
| 9 | the same | version 5, when `cc/v5-suites` is merged: 153 expected | The 39 new ones were built once and never run (`v5/P5c/STATE.md`) | about 155 min (`v5/P5.md` 6) |
| 10 | the card-year leg, alone on the machine, timed | `cc/card-year`, then `cc/v5-m2` | The limit for `fast` is 5 min on the reference machine; the laptop takes 14 to 22. Julian's decision waits for this number (D-233; `v3/RULINGS-V3.md`). Time `attack change` too once it exists | 5 min or more |
| 11 | `gym/card-year/rerun.sh`, then `rerun.sh --world year --runs 1` | `cc/v4-close` | All measurements are still of `92e99d80` (D-200; `rulings/RULINGS-LIST.md` 6.6) | 227 s and 501 s on the laptop |
| 12 | `cargo test --release -p nc-gym-card --test proof-measure -- --ignored --exact scale_long_the_settlement_steps_of_the_year_are_timed_without_and_with_the_look_at_every_approval --nocapture` | `cc/v4-close` | The only version 4 cost figure (28 ms for each day closed) was taken at load 3 to 6 | 13 min |
| 13 | `cargo test --release -p nc-gym-card scale_release -- --ignored`, and the other ignored tests | both | 20 at `cc/v4-close`, 19 at `cc/v5-m2`. Version 4's step 3 ran 13 of its 19. At `cc/v5-m2` I found one mutant run and no other (`v4/step3`, `v5/m2` pages) | 6 min for ten of them |
| 14 | `NC_ZOO_DESKTOP=1 DISPLAY=:0 cargo test -p nc-petri --test window on_a_desktop -- --nocapture` | any | Prints ok without testing unless asked, and never ran on the laptop (`gate-29-dec/tools-check/README.md`). It passed under WSL2 on 5 December 2026 (`zoo/petri/RESULTS.md`), so this is a repeat on today's code | short |
| 15 | `cargo publish --workspace --dry-run --target-dir <new empty directory>` | `main` | The full packaging check is still owed (`RULINGS-LIST.md` 6.6). It publishes nothing. First read the note on old packages in `AGENTS.md` | not known |
| 16 | `cargo +nightly miri test` on the engine | `main` | Never run on the engine change (`BACKLOG-NOTES.md`, item 30). Would also show B-088 | not known |

**Owed and without a command on the pages:** the cost of checking a file's length at each push (`BACKLOG-NOTES.md`, item 53); what `check_partitions` costs on a year (`v5/TODO.md`); two `rerun.sh` at once, and a suite ended by `SIGKILL` (item 58); a real power cut or a failed sync on a real device (item 29: do not try this on the main PC's own disk).

**Runs lost to a suspend, and repeated here:** `mutants` at `fast` on 28 December (`readme-truth/RUNS.md`), and leg 5 of the version 5 gate, which shows 48,756 s (`v5/join/gate/summary.txt`; the rerun took 52 s). I found none that was left unrepeated.

**Rows taken under load or on battery.** They are verdicts, not speeds, so they stand:
- `e95ce482`, 28 December: all `fast`, `release` and `long` suite rows but `mutants` on battery, load 1 to 8 (`readme-truth/RUNS.md`).
- `2381b558`, 29 December: from `errors` at `fast` on, on battery; load up to 18 (`results-29-dec/RUNS.md`).
- `78397d16`, 31 December: load 42 to 59 (`v3/L6/FOR-INSPECTOR.md`).
- `6420bf18`, 1 January: load 6 to 8 after each suite (`v4/step4/FOR-INSPECTOR.md`).

**Where pages disagree**
- `BACKLOG-NOTES.md` and `RULINGS-LIST.md` 6.6 say `errors` at `long` was never run. `v4/step3/FOR-INSPECTOR.md` says the ignored tests of `errors` and `sim` at `long` passed at `21c5b716` in 2.5 min. That test of `sim` runs `power` too (`tests/proof-sim.rs`). So these three ran once as tests, never as a recorded suite.
- `BACKLOG-NOTES.md`, item 40, says the year's seeds 9001 and 9002 were not rerun. `attack oracle --scale long` includes both (`src/proof/compare/worlds.rs`), and it passed on 28 December. So the item looks done for version 2 (my inference; I found no case list of that run).
- `RULINGS-LIST.md` 6.6 says the long `nanocrick-dst` suite is owed. `crates/nanocrick-dst/RESULTS.md` has a line for native Linux, 1,000 cases, 8.7 s (commit `56069788`). Only the WSL line is old: `NC_SIM_CASES=1000 NC_SIM_RESULTS=1 cargo test -p nanocrick-dst --release --test sim property_suite`.
- `v5/P5.md` 8 says `kills` at `long` ran once; `RESULTS` has two rows.
- `BACKLOG-NOTES.md` says no suite but `oracle` and `invariants` ran for version 4. That is older than steps 3 and 4 of version 4.

## 4. Breaks worth trying there

Numbers as in `BREAKS.md` at `cc/v5-m2`. Load on purpose only after the clean runs are done.

| Break | What | What a second machine adds |
|---|---|---|
| B-090, open | `attack sim` fails on a loaded machine: no record was handed out during a stall | First seen at a load of 44 on 16 threads. Run `attack sim --scale fast` in a loop beside a build; note how often. The cause is not settled |
| B-023, not reproduced | `proof-matrix` gave no result within 595 s, once | No cause known: a hang or a starved machine. Loop the program under load, with `timeout`; if it hangs, take the stacks before ending it |
| B-068, not reproduced | A crash-harness test failed once at load 77 to 130 | Its 1 s limit ends a tenth early where the clock runs fast. Loop `cargo test -p nc-conformance --test crash` |
| B-017, mitigated | The wall clock steps back and cargo runs old programs | Only WSL showed it. Check whether it still happens with today's kernel |
| B-096, B-097, fixed | Mutants and measurements could use old builds | Tested only with changed file dates. WSL with a real clock step is the true test (`BACKLOG-NOTES.md`, item 58) |
| B-051, fixed | `rerun.sh` measured an engine from older sources | Has a recipe at `1d54da5`; "not checked" there (`BACKLOG-NOTES.md`, item 58) |
| B-062, mitigated | `git status` misses a change of equal size | 1 failure in 150 runs; the likely cause is the clock. Repeat the named test a few hundred times |
| B-016, fixed | A lock outlived its handle, once in four runs | No test holds the race. Loop `proof-compare` and `proof-core` on 16 threads |
| B-024, B-040, B-091, B-094, all fixed | Tests that failed under load | Each now has a repaired test. One loaded run of the card-year leg covers all four |
| B-086, fixed | `kills` failed when a life took over 60 s | Has a command: one core beside 40 busy loops |
| B-072, B-092, B-095 | Loss after a failed directory sync and a power cut | Shown on files in memory only. A normal run on WSL adds nothing; a throwaway virtual machine could (my inference) |
| B-081, B-082, mitigated | Too few threads or too little memory | Limits behave by kernel and C library: run `--test limits` |
| no number | `without_a_world_flag_generate_and_run_make_the_default_world` timed out once at load 33 (`oracle-year/REPORT.md`) | Passed on the second try. I found no entry for it in `BREAKS.md` |

The other entries without a command were mostly shown by planted defects or by inspectors' scripts, some no longer on disk. A new machine adds nothing to those.

## 5. What must not be done there

- Never commit, build or test under `/mnt/c`; work only under `~/projects/` (`AGENTS.md`, Where to work).
- Never build or check out commit `83c3ed1`: it holds planted defects (`RULES-28-dec.md`, rule 5).

## 6. Not known

- Which Rust version and tools the main PC has today, and whether its WSL kernel still steps the clock. The pages are from December 2026 or earlier.
- (Settled after this page was written: the gate on `cc/v4-close` ended green, see 1.1.)
- Whether `strace` and `unshare` work under that WSL.
- How long `barriers`, `matrix`, `determinism`, `invariants` and `engine` take at `long`. The design allows 2 hours for the whole long tier, `mutants` included (proof design 15); the mutant list alone now needs about that.
- Why `barriers`, `power` and `errors` plan fewer cases since `2381b558`; the author did not look into it (`v3/L6/FOR-INSPECTOR.md`).
- What leg 5 does without a C compiler.
- I gathered the "Not verified" sections by their headings and read them by search for the kinds of run. A gap stated elsewhere on a page can have escaped me. I did not read the pages of versions 6 and later: nothing of them is built.
