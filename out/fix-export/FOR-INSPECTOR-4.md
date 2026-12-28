# For the inspector: lane fix-export, fourth pass (closing `INSPECT-3.md`)

Branch `claude/fix-export`, base of this pass 5dae018, head 6157d50. Not pushed, nothing merged in.
Design: `docs/intent/gym/card-year/proof/proof-design.md` §2.1, §13.2, §15 and three rows of the Decisions table. Lines: NC-GYM-CARD-PROOF-573, 1009.

STATE: written by reading alone. Nothing of this pass has been compiled or run yet; the results belong in the last section.

## Commits

| Phase | Commit | What |
|---|---|---|
| A | d75acf3 | Design and requirement lines; 573 and 1009 set to `[ ]` |
| B | 4976448 | Two failing tests; the mount test reports a host without mounts |
| C | 6157d50 | `gym/card-year/src/proof/export_cmd.rs`; 573 and 1009 back to `[x]` |

Nobody inspected between these phases.

## Findings

| Finding of `INSPECT-3.md` | Closed by |
|---|---|
| 1. A run whose own named directory is `DIR` loses files there | Code. The exception holds only where another run finds `DIR` as an entry, and no link, of a directory it lists. `add_run` gives `None` for the names a run has (`images/`, `base/`, `compare.tmp/`, kill directories) and `spared` for listed entries. §2.1 says which ways to `DIR` are excepted and which are not; line 1009 the same |
| 2. A relative link out of a directory with two mounts | Text: §2.1 (which path links are followed from), §13.2 case (3) with both commands, the Decisions row on what `--out` may not replace, lines 573 and 1009 ("followed from the path …"), `breaks.md`. The code stands |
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
| `sp.a` of `DIR` itself: 64 in every row | none in this list; `OWN_FILES` without `sp.a` would do it, and older tests hold it |
| `export` without `--out` writes `DIR/export.bin` in every row | none in this list; the plant would be a search made without `--out` too (`default-judged` of the first pass) |
| `export_into_dir_is_refused_where_a_link_of_dir_leads_to_…`: 64 for the three names in `DIR` | `dir-spared` |
| The same test, `store/beside` | `links-not-listed` |
| The same test, `mine.img` beside `store/` is written | `control` |
| `export_knows_a_directory_again_at_another_path`, 64 behind a mount | `by-path` |
| The same test, `cold/mine.img` is written | `control` |

`spared-by-name` is close to the behaviour of 5dae018 for other runs.

## Limit of the mount test: Cargo prints `ok` when it is unavailable

The repository has two forms. A harness with a verdict of its own (`nc-conformance`, the layout driver) says INCOMPLETE and exits 2. A plain Rust test (`zoo/*/tests/render.rs`, `window.rs`; the GnuCOBOL listing test in `conformance/layout/tests/driver.rs`) prints a line and returns, and Cargo prints `ok`; its line is captured and not shown. The mount test is a plain test, so it follows the second form, with the zoo's words, but writes past the capture, so that the line stands in the output of every plain `cargo test`. The count still says "passed". Rust's harness has no result "unavailable" that a running test can choose. The other ways are in the Decisions table: `#[ignore]` (not run in the gate where it could be) and a harness of its own.

## Not covered

- The two accepted cases of finding 2 have no test in the repository; `close3/hand.sh` runs them.
- That the mount test prints its line where a mount is refused has no test; `hand.sh` shows it without `unshare` and with namespaces refused.

## Results

(being filled in; interim, 27 December 20:27)

- Old code (sources of 4976448) under the new tests: both `export_into_dir_…` tests fail, exit 0 where 64 is asked.
- 6157d50: 30 of 30 tests of `export_ link` pass, no `unavailable` line.
- Whole gate on 6157d50: 2342 passed, 2 failed: the known `mutants::` test, and `proof::scan::tests::no_source_file_…`, because `export_cmd.rs` used `HashSet` since cb1bcd8. Repaired in 17910c0.
- Plants on 17910c0: `none` passes, 21 plants fail.
- `export_follows_a_chain_of_links_as_far_as_the_system_does` failed 2 times in 60 on unplanted code: the system itself sometimes refuses a chain of 40 links. Cause under examination.
