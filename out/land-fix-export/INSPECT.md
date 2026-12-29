DO NOT MERGE

Inspection of `cc/land-fix-export` at `47d6d768`, 28/29 December 2026. The code is right wherever I looked. What blocks is text and one missing test, all about the line `changed` of `epochs.tsv`: the branch repaired the contradiction between NC-GYM-CARD-PROOF-994 and 417/418 only in part. In every case below the directory is still refused; only the code name or the exit code differs from the text. The repair is a few clauses and a few test rows, no code.

## Blocking

**1. The design still says what the branch took out of PROOF-994.** `docs/intent/gym/card-year/proof/proof-design.md:299` (§2.2, step 5): "every command that reads this file refuses it from then on with `CARD-E-CHANGED`". Also `:218` ("A file that holds it is refused") and `:1514` ("refused by every reader"). All three are the line's text, merged without a conflict; the lane has none of them. They contradict `:155` ("Without a valid image the command says that first (66 or 65), whatever `epochs.tsv` holds") and the new 994.
Seen: a finished `short` run, `changed` appended to `epochs.tsv`:

| Images | `export`, `check`, `report summary` | `compare`, `run` |
|---|---|---|
| both good | 65 `CARD-E-CHANGED` | 65 `CARD-E-CHANGED` |
| both damaged | 65 `NC-E-SAVEPOINT-INVALID` | 65 `CARD-E-CHANGED` |
| both removed | 66 `NC-E-INPUT-MISSING` | 65 `CARD-E-CHANGED` |

Smallest fix: at `:299` add that `export`, `check` and `report` first say what is wrong with the images (§2), and let `:218` and `:1514` point there.

**2. PROOF-994, as this branch rewrote it, is false in two cases and contradicts 1016.** `proof-specs.md:176`, `[x]`: where `--epoch` is not given and a valid image exists, `export`, `check` and `report` exit 65 with `CARD-E-CHANGED`. Seen, with `changed` in the file and valid images:

- `sp.a` copied over `sp.b` (one epoch twice): all three exit 70, `NC-E-INVARIANT`, as 1016 (`proof-specs.md:474`) requires;
- valid images of another run: `check` and `report` exit 65 with `CARD-E-IMAGE-FOREIGN`, as 536 and 537 require (`export` says `CARD-E-CHANGED`).

The order is that of `choose` in `gym/card-year/src/proof/image.rs`. Smallest fix: 994 yields to 417, 418, 536, 537 and 1016. By the code, 1022 (malformed lines, from the lane) has the same two holes, since both come from one evidence value judged after these refusals; I ran only `changed`. One sentence could cover both.

**3. No test holds the half of 994 that speaks of `check` and `report`.** Plant in `choose`: for a command with a manifest, judge `epochs.tsv` before the images. `check` and `report` on a `changed` directory without images then say `CARD-E-CHANGED` instead of `NC-E-INPUT-MISSING` (run by hand, both builds), against 994, 417 and 418. `proof-core` (227), `proof-check` (29) and `sync-calls` (1) all pass. The new test `export_refuses_a_directory_marked_as_changed_once_it_has_found_an_image` tries `export` alone; `a_directory_without_one_newest_valid_image_is_refused_alike_by_export_check_and_report` (`tests/proof-core/pipeline.rs:1043`) tries all three, but only with a sound `epochs.tsv`. Smallest fix: run the rows of that second test also with `changed` appended. That pins 2 as well.

## Other findings, by weight

4. **994 against the lane's lines where the image is not the last one.** With `changed` and an older image, 1001 asks `export` for `CARD-E-NOT-LAST`, and 721 and 743 ask `check` and `report` for a judgement or a report and exit 1. The code says `CARD-E-CHANGED` (run). 009, 745 and 746 likewise promise a result where the image is the last recorded one, `changed` or not. Design `:155` settles it in favour of the refusal; the lines do not. 721 and 743 against 994 stood on the line before; 1001 came with this merge. 1022 has the same overlap inside the lane.
5. **`proof-design.md:125`** says `CARD-E-FOREIGN-FILE` is for "something that no command of this program makes", and `:161` says of the export's leftover temporary file that nothing reads it. Beside B-102 (and B-099) the first is not so. Recorded as an open break, so not counted as blocking; the repair of B-102 should touch both.
6. **`export` now waits for ever on a FIFO named `epochs.tsv`**, holding `command.lock` (seen: `timeout 5`, 124). `run` refuses such a file with `CARD-E-FILE-KIND`. By reading, `check` and `report` read that file already on the line, so the gap is new for `export` alone. No text promises otherwise. Not in BREAKS.md.
7. **`world-specs.md:382`** lists the names that `--fresh` removes without `export.bin.tmp` and `digest.txt.tmp`. Older than this branch (same text at `0a9ee75c`).
8. **Stale comment**, `gym/card-year/src/proof/args.rs:140`: "A run directory: its newest valid image."; it is now the last recorded state or a refusal.

## The merge commit

I read every hand resolution in `git show --remerge-diff 12e668f2`: §2 table and paragraphs, §2.1 row, §15, the `export` lines, 023, `common.rs`, `epochs.rs`, `support.rs`, `OWN_FILES`. Each keeps both sides, and the dropped bullet "No verdict depends on speed" was rightly dropped. What went wrong lies outside the conflicts (1 to 4).

- Requirement ids by script: 2,436 at the head, none twice, none lost from either side. Only 573 and 994 differ from both sides. All 42 new or changed lines are `[x]`; each is named by a test, and all but 638 and 658, which are requirements on tests, by code as well. Finding 3 is the one clause I found without a test; I did not plant against all 42.
- No engine change: `git diff 0a9ee75c 47d6d768 -- crates conformance` is empty.

## The six commits

- B-098, order in history: `1e9c54f6` design and line together, `80ad2f92` tests, `f29f73c5` code, `47d6d768` marker. The author's red log shows 12 cases, the three names `digest.txt.tmp`, `ingress.bin.tmp`, `ingress.manifest.tmp`, each with exit 0: the stated reason. I read the log and did not rerun that commit.
- The AGENTS.md clause agrees with §15 and with the test. The §13.2 row agrees with the README. "Surviving mutants" agrees with the two rows in `RESULTS.md` (52 passed, 0 failed each).
- BREAKS.md and README: every entry that is `open` or `mitigated` stands in the README's list. The commits named in the changed entries exist and are ancestors of the head.

## Breaks marked fixed, and B-076, B-082

Run by hand on the head:

| Break | Seen |
|---|---|
| B-075 | 65 `CARD-E-NOT-LAST`, earlier `export.bin` byte for byte as it was |
| B-085 | `dlq.bin` gone: 66. `sp.a` and `epochs.tsv` gone: 65 `CARD-E-NOT-LAST` |
| B-089 | 64, names `--account` |
| B-098 | 64 for all four names, and for `life.lock` and `digest.txt` |
| B-076, mitigated | the three first cases are repaired; the bind-mount case is still open as described (64 without the mount, 0 and the file replaced with it) |
| B-082, mitigated | 2 TB sparse `sp.a`: `export` 65, `run` 74 `NC-E-IO` and names the file |

Each fixed break has a test that failed under a plant (next section; for B-089 I only read the test named in the entry and planted nothing).

## B-102

Reproduced with the entry's commands and seed: 153, a temporary file of 20,480 bytes, then 65 `CARD-E-FOREIGN-FILE` with the quoted message; after removing the file by hand the kill run ends with 0. Class, root cause and "nothing is lost" are true as written.

- For waiting: this merge makes it, neither side has it alone. The message says something false ("no command of card-year makes this"). The repair looks small: one more name form allowed in `reference/` and `killed/` (998, design §2.1).
- For merging with it open: it fails closed, loses nothing, names the file, and deleting the file ends it. It takes an `export` run by hand in a scratch directory and killed while it writes. B-099 of the same kind is already open on the line. The merge closes B-075, which silently replaced a right export with an older one, and most of B-076, which destroyed files. The repair widens what a kill run may delete, which deserves its own pass through design, line and test.

My view: it should not hold the merge. The coordinator decides.

## My plants

Scratch clone of `47d6d768`, never committed; `proof-core`, `proof-check` and `sync-calls` for each. Unplanted: 227, 29 and 1 passed.

| Plant | Caught by |
|---|---|
| `check`/`report` judge `epochs.tsv` before the images | **nothing** (finding 3) |
| `epochs.tsv` read with `--epoch` too | `export_of_an_epoch_by_name_…`, `export_refuses_a_directory_marked_as_changed_…`, `check_judges_the_epoch_asked_for_…` |
| `export` exports an older image (B-075) | `export_refuses_an_image_that_is_not_the_last_recorded_state_…` and 1 more |
| line not compared with its header (B-075) | `a_line_whose_epoch_id_offsets_or_root_…` and 3 more |
| unfinished `epoch` line ignored | `export_refuses_an_image_that_is_not_the_last_…`, `check_and_report_refuse_an_image_…` |
| `export.bin` of another run not refused (B-076) | `export_replaces_no_file_of_another_run_…`, `export_replaces_no_file_of_a_run_that_lies_inside_…` |
| temporary file kept after a failure (B-076) | `an_export_that_fails_at_any_step_…` |
| `digest.txt.tmp` left out (B-098) | `export_refuses_every_temporary_name_…` |
| short sink no failure (B-085) | `check_requires_both_output_files_…` |
| missing sink passes where the image counts 0 (B-085) | `check_requires_both_output_files_…` |
| older state called the last in `judged` (B-085) | `check_judges_the_epoch_asked_for_…` |
| older `report` exits 0 | `a_report_of_an_older_epoch_…` |
| one reading of `epochs.tsv` only | `images_are_read_again_…`, `a_command_beside_a_run_…` |
| directory not synced after the rename | `every_commit_syncs_both_sinks_…` (`sync-calls`) |

## Trial merge with `40f5ece7`

No conflict. Both sides touched only `gym/card-year/README.md`, in different paragraphs; the merged file has the line's Regulation Z paragraph and this branch's text on `check` and the open breaks, and I found no two sentences that disagree. The line's four commits change no requirement line; ids after the merge: 2,436, none twice. I built and ran nothing on the merged tree.

## What I ran

- The gate logs against the claim: nine legs with exit 0 at `47d6d768`; card year 2,516 passed, 0 failed, 17 ignored; workspace 3,137 passed, 21 ignored. The mount test is `ok` in both legs, without a line `mount test unavailable`.
- In my clone, under the machine lock: the three test binaries above, unplanted and under 14 plants, and the commands by hand. No `PM: suspend` since 21:00.

## Not verified

The gate itself (logs read, not rerun); the plant of finding 3 against the other test binaries (I searched them for a test of this and found none); the GnuCOBOL checks (`cobc` is missing); the `mutants` suite on the merged tree; the ignored tests; the author's own plants and the lane's 22; the `/proc` reproduction of B-076; the README's sample outputs; anything on a second machine.

## A note on the scratch directory

The scratch directory is shared with older or other sessions, which I saw only at the end. My script began with `rm -rf` of a directory `r` in it, and I wrote and later removed `build.log`, `run.log`, `run.sh`, `build.py`, `plants.py`, `plants.log`, `ids.py`, `mount.sh`, `show.sh`, `repro.sh`, `repro.log`, `x`, `y` and `bins` there. I did not look first whether files of these names stood there from somebody else (`x` and `y` did not, the clones would have failed). Nothing outside that directory was touched.
