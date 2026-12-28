# For the inspector: lane fix-export, fourth pass (closing `INSPECT-3.md`)

Branch `claude/fix-export`, base of this pass 5dae018, head ec6294e. Not pushed, nothing merged in.
Design: `docs/intent/gym/card-year/proof/proof-design.md` §2.1, §13.2, §15 and three rows of the Decisions table. Lines: NC-GYM-CARD-PROOF-573, 1009.

A, B and C were written by reading alone; a second agent then compiled and ran them and made the last two commits. What was run and seen is in the last section.

## Commits

| Phase | Commit | What |
|---|---|---|
| A | d75acf3 | Design and requirement lines; 573 and 1009 set to `[ ]` |
| B | 4976448 | Two failing tests; the mount test reports a host without mounts |
| C | 6157d50 | `gym/card-year/src/proof/export_cmd.rs`; 573 and 1009 back to `[x]` |
| C | 17910c0 | `HashSet` becomes `BTreeSet` in `export_cmd.rs`. Corrects cb1bcd8, a commit from before this pass: the source scan of the gate (`proof::scan`, house rules) forbids hash maps and was red since then |
| B | ec6294e | Tests only. Corrects 4976448: the test of the link above `DIR` stopped at its first wrong name, so no plant said anything about the others. Corrects f4bc97b: the test of link chains failed about once in 30 runs (see "Chain of 40 links") |

Nobody inspected between these phases. Between C and the first run, 573 and 1009 stood at `[x]` without evidence; they stay `[x]` now because their tests pass and fail under the plants below.

## Findings

| Finding of `INSPECT-3.md` | Closed by |
|---|---|
| 1. A run whose own named directory is `DIR` loses files there | Code. The exception holds only where another run finds `DIR` as an entry, and no link, of a directory it lists. `add_run` gives `None` for the names a run has (`images/`, `base/`, `compare.tmp/`, kill directories) and `spared` for listed entries. §2.1 says which ways to `DIR` are excepted and which are not; line 1009 the same |
| 2. A relative link out of a directory with two mounts | Text: §2.1 (which path links are followed from), §13.2 case (3) with one command and the path of the other, the Decisions row on what `--out` may not replace, lines 573 and 1009 ("followed from the path …"), `breaks.md`. The code stands |
| 3. The mount test fails without namespaces | It first makes the mount without `card-year`. If that fails it prints `mount test unavailable: <reason>` and checks nothing. §15 says what the gate needs, a Decisions row why. See the limit below |
| 4. The comment on `follow` | Names the four ways in which the walk goes further |

## One divergence more, found while closing finding 1

`Reached::spared` also applied to `DIR`'s own run. With a link of `DIR` to a directory above it (`store/run/images/up -> ../../../store`), §2.1 and line 573 ask for a refusal of every `--out` in there; the code skipped `DIR` when it listed `store/`, so `--out store/run/sub/kept` was written. `DIR` now has no exception. The older test has a link straight to `DIR` (`round -> ..`), which was refused already.

## Consequences to look at

- `export outer/compare.tmp --out outer/compare.tmp/x`, and `--out DIR/export.bin` in such a place, exit 64 now. `export` without `--out` still writes `DIR/export.bin` there. No command of the card year calls `export` itself. Only a killed `compare` leaves an image in such a place (`compare.tmp/`); `reference/` and `killed/` of a kill run are entries of the kill directory and can still be exported into themselves.
- `outer/images/more` as `DIR` is excepted as before: it is an entry of a listed directory. No run reads a file there by a name of its own.

## Assertions and the plant that fails each

Plants: `close3/plants5.py`, run by `close3/run-plants5.sh`; it holds the older plants too, fitted to this code.

| Assertion | Plant |
|---|---|
| `export_into_dir_spares_the_run_around_it_…`, rows `images`, `base`, `compare.tmp`: 64 and unchanged | `spared-own-directories` |
| The rows of the two kill directories | `spared-kill-directories` |
| Row `kill-7-1/killed/images`, listed by one run and named by another | `spared-own-directories` |
| Rows `killed`, `reference`, `images/more`: written, exit 0 | `never-spared` |
| Row `killed` with a link of `outer` to it: 64 | `spared-by-link`, `links-not-listed` |
| Last row, no manifest: written | `manifest-ignored` |
| `sp.a` of `DIR` itself: 64 | `own-file-missing`. It shows in the four rows where `DIR`'s names are not refused anyway (`killed`, `reference`, `images/more`, no manifest); in the others the run around it reaches `sp.a` too |
| `export` without `--out` writes `DIR/export.bin` | `default-judged` (the search is made without `--out` too). It shows in the seven rows where the outer run reaches `DIR`'s names. In the other four such a search would refuse nothing, so there it changes nothing |
| `export_into_dir_is_refused_where_a_link_of_dir_leads_to_…`: 64 for the three names in `DIR` | `dir-spared`: all three are written |
| The same test, `store/beside` | `links-not-listed`: written. Under `dir-spared` it is still refused |
| The same test, `export` without `--out` | `default-judged` |
| The same test, `mine.img` beside `store/` is written | `control` |
| `export_knows_a_directory_again_at_another_path`, 64 behind a mount | `by-path` |
| The same test, `cold/mine.img` is written | `control` |

`spared-by-name` is close to the behaviour of 5dae018 for other runs. The last two plants of the list, `own-file-missing` and `default-judged`, were added when the pass was run.

The test of the mount stops at its first wrong name, so `by-path` shows the first of its five paths only (`archive` at `cold`, `--out cold/epoch-1.img`).

## Chain of 40 links

`export_follows_a_chain_of_links_as_far_as_the_system_does` first asks the system whether it reads a file through 1, 9, 40 and 41 links. On unplanted code this failed 2 times in 60 at 40 links: the read ended with an error. Measured apart from `card-year` (15,000 opens for each length, kernel 7.0.0-56): with nothing else running, or with renames beside it, 40 links always open and 41 never do; while mounts are made in other namespaces, chains of 30, 39 and 40 links fail with `ELOOP` in 4 to 5 % of the opens, and 20 never. That fits a lookup that Linux begins anew without setting its count of links back; I did not read the kernel source. The mount test, which runs beside it, makes such mounts. The test now asks up to 100 times; 41 links must fail every time. `card-year` follows links one by one and is not affected.


## Limit of the mount test: Cargo prints `ok` when it is unavailable

The repository has two forms. A harness with a verdict of its own (`nc-conformance`, the layout driver) says INCOMPLETE and exits 2. A plain Rust test (`zoo/*/tests/render.rs`, `window.rs`; the GnuCOBOL listing test in `conformance/layout/tests/driver.rs`) prints a line and returns, and Cargo prints `ok`; its line is captured and not shown. The mount test is a plain test, so it follows the second form, with the zoo's words, but writes past the capture, so that the line stands in the output of every plain `cargo test`. The count still says "passed". Rust's harness has no result "unavailable" that a running test can choose. The other ways are in the Decisions table: `#[ignore]` (not run in the gate where it could be) and a harness of its own.

## Not covered

- In the rows of the new tests `command.lock` is left out of the comparison. That a refusal leaves no lock file is held by older tests (`export_replaces_no_file_of_another_run_…` for 64, `export_ends_with_an_error_where_…` for 74).
- The two accepted cases of finding 2 have no test in the repository; `close3/hand.sh` runs them.
- That the mount test prints its line where a mount is refused has no test; `hand.sh` shows it without `unshare` and with namespaces refused.

## At the merge with `claude/card-year-next` (not made here)

Checked with `git merge-tree` against f37b083 (the same commit as `origin/claude/card-year-next`); the merged tree was not compiled.

- Five files conflict: `proof-design.md`, `proof-specs.md`, `src/proof/common.rs`, `src/proof/epochs.rs`, `tests/proof-core/support.rs`.
- `export_cmd.rs` merges without a conflict and is wrong in two ways:
  - That branch adds `life.lock` to `OWN_FILES` and this lane `export.bin.tmp`. Both changed the length from 12 to 13, so the merged array has 14 entries under the type `[&str; 13]`, which does not compile.
  - That branch writes `digest.txt.tmp` (its lines 982 and 985, `rundir::DIGEST_TMP`), and neither side has it in `OWN_FILES`. Nothing reports this. With it the array has 15 entries.
- The list `own` in `export_refuses_to_replace_a_file_of_the_run_directory_and_writes_any_other_name` (`tests/proof-core/files.rs`) needs both names too; it merges without a conflict and lacks both. Line 573 counts the temporary names it means and needs `digest.txt.tmp` as well.

## Results

Laptop, cargo 1.101.0, kernel 7.0.0-56, an ordinary user, every run under the machine lock. Logs are in `target/run4/` and `target/plants5/` of the worktree, which is not in git.

| Step | On | Seen |
|---|---|---|
| The two new tests, `export_into_dir` | sources of 4976448, tests of 4976448 | Both fail. The first lists 36 names with exit 0 where 64 is asked: six for each of the five directories by name and for `killed/images`. The second: exit 0 for `store/run/mine.img` |
| `export_ link` (30 tests) | the same sources, tests of ec6294e | The same two fail, 28 pass. The second now shows `mine.img`, `sub/kept` and `sub/new` written; `store/beside` was refused already |
| `export_ link` | 6157d50 | 30 pass, no line `unavailable` |
| The gate, `cargo test -p nc-gym-card -p nc-gym-card-oracle` | 6157d50 | 2342 pass, 2 fail: `mutants::the_real_cargo_builds_each_mutant_and_none_answers_for_another` (known on this toolchain, `out/gate-27-dec/MUTANTS.md`) and `proof::scan::tests::no_source_file_of_either_package_holds_anything_the_house_rules_forbid` (`HashSet`; repaired in 17910c0) |
| `export_ link`, 60 times | 17910c0 | 58 pass, 2 fail in the test of link chains (above) |
| `export_ link`, 100 times | ec6294e | 100 pass |
| `close3/run-plants5.sh` | ec6294e | `none` passes, each of the 21 plants fails, in the tests that the table names (`close3/plants5-result.txt`). In a run on 17910c0 the plant `spared-by-name` also failed the test of link chains, for the reason above |
| `close3/breaks-commands.sh`: the commands of `breaks.md` over finished runs of the binary itself | binary of 4976448 | `images/`, `kill-7-1/`, `base/`, `compare.tmp/` and the link above `DIR`: exit 0, the file is replaced (`breaks-commands-4976448.txt`) |
| The same | 17910c0 | The same five: 64, kept. The two accepted cases with a second mount: exit 0, replaced; their control 64 (`breaks-commands-head.txt`). ec6294e changes tests only |
| `close3/hand.sh`: findings 1 and 2 over the run directory of the third inspection, and the mount test | ec6294e, rebuilt without plants | All eight cases as expected (`hand-result.txt`). The mount test: here `ok` with no line `unavailable`; without `unshare`, and with namespaces refused, the line with the reason and `ok` |
| The same without the mount test | binary of 4976448 | `images/`, the kill directory, `compare.tmp/` and the link above `DIR`: exit 0, LOST; the three cases with mounts as on the head (`hand-result-4976448.txt`). The row `base/` says 64 there because the script then wrote to `base/ingress.bin`, a name of `DIR` itself; it writes to `base/x` now, and `breaks-commands.sh` shows that name lost on this binary |
| The gate, whole | ec6294e | 2343 pass, 1 fails: the known `mutants::` test. No line `mount test unavailable` |

The laptop slept from 27 December 20:34 to 28 December 08:04. No run of this lane was in progress then: the 100 repetitions were waiting for the lock and began at 08:11. Nothing had to be repeated for it.

Mistakes of the scripts as first written, repaired: `run-plants5.sh` and `hand.sh` looked for the test binary in `target/debug/deps`, which cargo 1.100 and later no longer fill; the break text copied into a directory that it did not make.

`gym/card-year/BREAKS.md` is not changed in this lane, by no commit since it left the card-year line (71529fc); the text for it is in `breaks.md` here.

Not run: clippy to its end (it stops with an error at `src/proof/compare/payments/tests.rs:494`, which this lane does not touch, and named nothing in the lane's two changed Rust files before that; it is no part of the gate), rustfmt (the repository does not follow it), the release and long tiers, the WSL2 machine.

Outside this lane's work: `proof-design.md` §2.2 has its step 1 twice, in two versions. It was so at 71529fc already.
