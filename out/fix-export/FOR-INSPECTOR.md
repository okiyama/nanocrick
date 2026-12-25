# For the inspector: lane fix-export (branch `claude/fix-export`)

Base: `origin/cc/card-year` 71529fc, merged in. Design: `proof-design.md` §2, §2.1, §13.2. Lines: NC-GYM-CARD-PROOF-009, 023, 417, 418, 573, 638, 658, 721 to 723, 743, 745, 746, 1000 to 1024.
Plants: `plants.py <worktree>` puts every defect below into the sources behind `NC_PLANT=<name>`; `run-plants.sh` and `run-plants-export.sh` run them. Results: `plants-result.txt`, `plants-export-result.txt`. With no plant chosen the same binaries pass.

## Commits, by stop

| Stop | Commit | What |
|---|---|---|
| A | d76d349, 899aa41 | Design and lines; inspection A closed |
| B | 625d677, c97af88 | Failing tests |
| C | aa7a6af, 83a8301 | Code; inspected in `m-fix-export-C.md` |
| after C | 984e2ec, 8500ce2, d795b67 | Design, failing tests, code for the findings of inspection C |
| merge | e947ed9 | Card-year line; one conflict of content, in the error table |
| link inside a directory | 6b2e021, 5ab4156, 8f8c95c | Design and lines 573 and 1009; failing test; code. 8f8c95c carries the message "WIP: unfinished state": it is the finished code of this step and nothing was changed in it |
| link back to the run | 4cc3646, 55ef4e4 | A design sentence and its assertions; the code already did this |
| last | 672d3b6 | Markers `[x]` on the 38 lines; 1017 named at the test that covers it |

## Findings of inspection C

| Finding | Answer | Defect planted | Test that fails |
|---|---|---|---|
| B1 changed digit in `epochs.tsv` | A line that differs from its own header is malformed (023, 1022) | `line-unchecked`, `line-id-only`, `line-no-root`, `line-skipped` | `a_line_whose_epoch_id_offsets_or_root_are_not_those_of_its_header_is_malformed`; `export_refuses_a_malformed_line_and_passes_over_none`; `check_and_report_refuse_…` (first and last plant) |
| B2 run inside `DIR` | Every directory with a manifest on the path is judged (1009) | `dir-alone` | `export_replaces_no_file_of_a_run_that_lies_inside_the_exported_directory` |
| B3 `images/` is a link | Path judged as given and as resolved, and links under the run's names followed (573) | `resolved-only`, `links-ignored`, `dir-links-only-on-path`, `kill-links-ignored`, `one-hop` | `a_link_under_a_name_of_a_run_directory_protects_what_it_leads_to` |
| N1 plant 1 | FIFO test beside a run | `read-once` | `a_command_beside_a_run_that_records_an_epoch_meanwhile_reads_the_images_again` |
| N1 plant 2 | Foreign savepoint file beside the right one | `foreign-ignored`, `foreign-older-ignored` | `report_check_and_compare_refuse_the_image_of_another_run_in_a_run_directory` |
| N1 plant 4 | Row with the tail `e` | `whole-word` | `export_refuses_an_image_that_is_not_the_last_recorded_state_…` |
| N1 plant 5 | One header byte at a time | `root-only` | `a_line_that_differs_from_the_image_in_any_one_header_byte_is_not_its_line` |
| N1 plant 6 | Kept run with its own manifest | `nearest-only` | `export_replaces_no_file_of_another_run_…` |
| N1 plant 7 | Damaged file named in the message | `damaged-unnamed` | `export_refuses_an_image_that_is_not_the_last_…`; `check_and_report_refuse_…` |
| N2 README | The line `judged` is shown | none | none (text) |
| N3 `kill-list.img` | Only the two forms of a kill directory count | `any-kill-name`, `no-kill-at` | `export_refuses_to_replace_a_file_of_the_run_directory_and_writes_any_other_name` |
| N4 file system that ignores case | Not repaired; a row "Not attacked" in §13.2 | none | none |
| F1 malformed line and no valid image | 417 and 418 decide; 1022 says "beside a valid image" | none | asserted in `export_refuses_a_malformed_line_and_passes_over_none` |

## Found after inspection C: a link inside a directory of the run

`export d --out archive/epoch-1.img`, where `d/images/epoch-1.img` is a link to that file, replaced the only copy (exit 0). Not inspected yet; look here first.

| Assertion of `a_link_inside_a_directory_of_a_run_directory_protects_what_it_leads_to` | Plant that fails the test |
|---|---|
| Links in `images/`, `base/` and a kill directory, and a link to a directory, are refused | `inner-links-ignored`, `one-level`, `kill-links-ignored`, `links-ignored`, `dir-links-only-on-path` |
| A file reached only from `sub/`, or from an inner run not on the path, is written | `links-walked` |
| With a link back to the run, `--out run/mine.img` is refused | `inner-links-ignored` (not shown apart from the row above) |
| With the same link, `export` without `--out` still writes | `default-judged` |

Other plants on `export`: `above-dir-too` and `others-export` fail `export_replaces_no_file_of_another_run_…`. The control plant `control` (an image later than every line accepted) fails two tests.

Limits of this evidence: a plant is shown to fail a test, not each assertion on its own. The plants of `export_cmd.rs` were run against the export and link tests of `proof-core` alone. The older assertions of stops B and C on temporary files, memory, sinks and `--epoch` (1003 to 1007, 1010, 1012 to 1020, 1023) have no plant here.

# Closing `INSPECT.md` (25 December, second pass)

| Stop | Commit | What |
|---|---|---|
| A | f77fd6f | Design §2.1, §13.2, Decisions; lines 573 and 1009 restated, 1140 new |
| B | e78af2d | Failing tests; four tests fail on the code of 672d3b6 (`close/red.log`) |
| C | cb1bcd8 | Code, markers |

Nobody inspected between these stops.

## The rule, and why there is no fourth case

An export's rename changes one thing: one name in one directory. A run loses a file only when that name is one the system looks up while the run's files are read. So the code collects those names and compares, and does not classify paths. A run **reaches** (1) each name the design gives it, (2) each name passed on the way of a link among them, (3) every name in a directory that a reached name is or leads to; repeated until nothing is added.

A name lookup in a directory gives nothing, a file, a link or a directory. Nothing and a file end the way (1), a link is (2), a directory is (3). There is no other kind to follow, and any mixture is the same loop, `Reached::add`. A directory is its device and file number, so another path to it (link, `..`, bind mount) is the same directory. A hard link needs no case: replacing one name leaves the other. What cannot be looked up or listed is an error (74), not "nothing".

The rule covers the runs that are looked at: `DIR`, and each directory with a manifest that the path of `FILE` passes. These are outside it, and §13.2 says **False** for them: a run that is neither (`attack.sh` case 10 still loses the file, exit 0), and a link made or turned between the search and the rename. A file system that ignores case stays "Not attacked". `export` without `--out` makes no search: if a run's link leads to `DIR/export.bin`, that file is replaced, as before.

## Findings

| Finding | Answer | Evidence |
|---|---|---|
| 1, blocking | Linked directories are listed, each once. 573 and §2.1 now use one definition | `export_replaces_no_name_that_a_run_reaches_…`; `attack-result.txt` 3 and 4: 64, kept; `after-result.txt` |
| 2, unreadable directory | 74 before anything is written, unless the name is reached anyway (64). Line 1140 | `export_ends_with_an_error_where_it_cannot_read_…`; `hand-result.txt` |
| 3, `hop` replaced | Closed by (2) | Same test as 1; `attack-result.txt` 6 |
| 4, step 1 twice in §2.2 | Left, not this lane's | none |

Permissions: this machine runs as root, which ignores them. Under root the test starts the command as user 65534 (`CommandExt::uid`); otherwise as the user it runs as. Modes: `images/` 0311 and 0644, a kill directory 0311, a linked directory 0311, the run 0333. A root user must have the target directory where user 65534 can reach it, or the test fails. By hand: `close/hand.sh`, with `setpriv`, and a bind mount of `images/` (64, kept). The mount has no test in the repository.

## Two older assertions were turned round; check them

- `store/deep/mine.img` was written although `run/images/deeper` leads to `store/deep`. It was finding 1 written down as intended. Now `store/deep/…` is refused.
- With `kill-7-1/round -> ..`, `archive/epoch-5.img` and `archive/free.img` were written. Now they are refused, because the whole run is reached through `round`. Without `round` they are still written, and asserted. The older plant `links-walked` describes today's code.

## Also closed on the way, not in `INSPECT.md`

A run that only a link in the middle of `FILE`'s path passes is judged; a link from an outer run into `DIR` protects its target (the outer run was left out entirely before); a link that `DIR` is given by is not replaced.

## Plants (`close/plants3.py`, results `close/plants3-result.txt`)

| Plant | Defect |
|---|---|
| `links-not-listed` | Directories reached by a link are not listed (finding 1) |
| `fails-open`, `lookup-fails-open` | Errors dropped: of listing, of looking up (finding 2) |
| `ends-only` | Names passed on the way are not kept (finding 3). It also drops names where nothing is yet, so it fails more tests than finding 3 alone would |
| `spared-by-link`, `never-spared` | The exemption of `DIR` too wide, missing |
| `dir-way-ignored`, `resolved-only` | The way to `DIR`, the way of `FILE` as given |
| `control` | Everything refused |

Each fails at least one test; `none` passes. They ran on the export and link tests only. Not planted: directories compared by path instead of number; the limit of 40 links. The export_cmd.rs part of the older `plants.py` no longer applies to this code.

## Limits of this evidence

- `attack.sh` makes its own slice run, which my time limits cut off here (debug build, loaded machine). `close/attack-on.sh` is the same script on a run given to it; that run is the one cut off, resting at epoch 14. `after.sh` and `hand.sh` used it too, while it was at that state.
- Full targets run on cb1bcd8: `proof-core` 182, `proof-check` 29, `sync-calls` 1 (`close/full.log`). No other target was run again, nor clippy or rustfmt.

# Closing `INSPECT-2.md` (25 December, third pass)

## The property the walk must have (written before the tests and the code)

A path is a sequence of lookups. The system stands in a directory, looks up one part of the path in it (a name, or `..`), and stands somewhere else. A path **passes** a directory when one lookup is made in it. So the walk must report the directory it stands in at every lookup, before it looks at what kind of part it has: a step up, a step down, and each part of a link's text alike. What a step finds or where it leads must not decide whether the directory it starts from is judged.

The operating system gives a test of this that does not depend on our walk: it needs the search permission on a directory for each lookup in it, `..` included. So "the path passes D" is the same as "the path stops resolving when D loses its search permission". The test takes every path of up to three steps over an alphabet of steps (down, up, `.`, links that end in, go through or leave the run), asks the system which of them pass the run, and requires a refusal for exactly those. An attack nobody has thought of, if it is made of these steps, is in it.

This is a claim about which run directories are judged. It says nothing of a run that is neither `DIR` nor passed, or of one file with two names that are two directory entries (a file bind mount, an overlay): §13.2 says False for those.

## Commits

| Stop | Commit | What |
|---|---|---|
| A | b5118e1 | Design §2.1, §13.2, Decisions; line 1009 restated, marked `[ ]` |
| B | f4bc97b | Tests. One is red on the old code: 116 of 233 paths, each of them passed and written with exit 0 (`close2/red.log`). The other three pass on the old code: they are for the plants that nothing caught |
| C | 417abed | Code; 1009 marked `[x]` |
| text | 5dae018 | One False row speaks of a passed run too |

Nobody inspected between these stops.

## The one-line repair: right, but in the wrong place

`pass(&at, &part)` before `at.pop()` reports the right thing. As a second call in a second branch it keeps the shape that made the hole: each kind of part decides for itself whether it reports. The repair makes one call, ahead of the branches; only `/`, which is looked up nowhere, comes before it. The rest of `follow` is as it was. The pair (directory, `..`) now also enters the set of names; `FILE` can never have that name (64 before the search).

## Findings of `INSPECT-2.md`

| Finding | Answer | Evidence |
|---|---|---|
| 1, blocking | One report per lookup | `export_judges_a_run_for_exactly_the_paths_…` |
| 2, blocking | §2.1 speaks of a bind mount of a directory only; the Decisions row no longer says that nothing else can be lost; §13.2 has the three mounts as False | Text. `close2/attack-again.log`: both bind mounts still lose the file; for the overlay it shows only after the next mount, which was not repeated |
| `export` without `--out` | §13.2, False, a row of its own; §2.1 points to it | Text |
| 5, lost manifest | §13.2, False | Text |
| 3, directories by path | `export_knows_a_directory_again_at_another_path`: bind mounts in a namespace made with `unshare --user --map-root-user --mount`. Where that is not allowed the test fails and says so; it does not skip | plant `by-path` |
| 4, limit of links | `export_follows_a_chain_of_links_as_far_as_the_system_does`: 1, 9, 40, 41 links, judged by whether the system reads the file | plants `links-8`, `links-41` |
| 4, kill directory to come | `export_takes_no_name_of_a_kill_directory_that_does_not_exist_yet`: both forms, in `DIR` and in a passed run | plant `kill-to-come` |

## Limits of the property test

- It says which runs are judged, for one run `other` and paths of at most three steps from three directories. Links in the alphabet are longer inside (`through` is five steps).
- "The system passes" is measured without the search permission on `other` (mode 0600), as user 65534 when the tests run as root.
- A relative path is given to the oracle as an absolute one, because the design takes it from the root. So a run that is the current directory is judged also where the system would not look a part up in it.
- What a judged run reaches is the business of the older tests, not of this one.

## Evidence of the third pass

- On 5dae018: `proof-core` 186, `proof-check` 29, `sync-calls` 1, all pass (`close2/full.log`).
- `inspect2/attack.sh` run again with the new binary (`close2/attack-again.log`): the four forms of finding 1 that it holds are 64, kept. Still lost with exit 0: the cases §13.2 names.
- Plants (`close2/plants4.py`, `run-plants4.sh`, results `plants4-result.txt`): 14, each fails at least one export or link test; with `none` all 28 pass. `up-ignored`, `by-path`, `links-8`, `links-41` and `kill-to-come` are each caught by exactly one test, the one made for it.
- Not run: every other target, clippy. `cargo fmt --check` differs in files this lane did not touch; its output for the lane's files was not looked at.
