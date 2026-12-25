# Lane fix-export

Branch `claude/fix-export`, head 672d3b6, not pushed. Base `origin/cc/card-year` 71529fc, merged in. No engine file changed. Per stop and per finding: `FOR-INSPECTOR.md`. Break text: `breaks.md`.

## State

The three blocking findings of inspection C (B1 to B3) are closed, and each one's test fails when the defect is planted. One further hole was closed: a link inside `images/`, `base/`, `compare.tmp/` or a kill directory did not protect the file it leads to, and `export --out` replaced it with exit 0. The WIP commit 8f8c95c held that code; it was sound and is unchanged.

## Verified

| Command (built test binaries, run in `gym/card-year`) | Result | Built from |
|---|---|---|
| `proof-core` | 180 passed | final sources |
| `proof-check` | 29 passed | final sources |
| `sync-calls` | 1 passed | final sources |
| `proof-matrix a_run_of_golden_and_the_reports_over_it_print_the_committed_texts` | 1 passed, 85 not run | final sources |
| `proof-compare` | 72 passed | 8f8c95c, the same `src/` |
| library tests | 774 passed | 8f8c95c, the same `src/` |
| `limits` | 18 passed | 8f8c95c, the same `src/` |
| 26 planted defects, the control included | each fails at least one test | plants on the final sources |

The final commit after these runs changes only the markers in `proof-specs.md` and one `@spec` comment in `tests/proof-core/args.rs`. Logs: `logs/`, `plants-result.txt`, `plants-export-result.txt`.

To repeat a plant: `plants.py <worktree>`, `nc-cargo test -p nc-gym-card --test proof-core --test proof-check --no-run`, `run-plants.sh <worktree> <log dir>`, then `git checkout -- gym/card-year/src`.

In `plants-result.txt` the list stops after `whole-word`: that run was ended to save time, and the remaining 16 plants ran against the export and link tests of `proof-core` alone (`plants-export-result.txt`). The failing test of `damaged-unnamed` is missing in that file, because `grep` took its log for binary; it is `export_refuses_an_image_that_is_not_the_last_recorded_state_and_leaves_the_earlier_export`, and `check_and_report_refuse_an_image_that_nothing_shows_to_be_the_last_recorded_state` fails under it too.

## Not verified

- Test targets not run: `alloc`, `ops`, `proof-attacks`, `proof-barriers`, `proof-evidence`, `proof-kill`, the other 85 of `proof-matrix`, `proof-measure`, `proof-schedule`, `proof-sim`, `run-assemble`, `run-start`, `settle`, `wire`, `world-check`, `world-gen`, `world-mutate`, `world-params`; the oracle package; the workspace. Of these, `proof-attacks`, `proof-barriers`, `proof-evidence`, `proof-kill`, `proof-schedule` and the rest of `proof-matrix` lie closest to the shared readers `epochs.rs` and `image.rs`.
- The code for links inside directories has had no inspection.
- A file system that ignores case (N4): `--out d/EGRESS.BIN` is not refused by name. Recorded in design §13.2.

## Decisions for Julian to look at

- Links inside a run's directories protect what they lead to, at any depth. Turned down: following only the names at the top of the run directory.
- A link that leads back to a directory holding the run protects all of that directory, so every `--out` there is refused; `export` without `--out` still writes. Turned down: exempting such links, which needs one more rule for a picture nobody makes on purpose. The refusal is the safe side.
- A run directory that is neither `DIR` nor on the path of `FILE` is not searched for.

## For the coordinator

`proof-design.md` §2.2 on `origin/cc/card-year` itself holds step 1 of `run` ("Take `command.lock` and find the stream") twice, in two versions. Each parent of the merge 71529fc has it once. The longer text, with `check_limits`, looks like the one to keep. This lane does not own §2.2 and left it.

# Second pass: the findings of `INSPECT.md`

Head cb1bcd8. Findings 1 to 3 closed; details, plants and limits at the end of `FOR-INSPECTOR.md`, evidence in `close/`. Passed on this head: `proof-core` 182, `proof-check` 29, `sync-calls` 1. Not run again: every other target (`proof-compare`, library tests, `limits`, goldens included), clippy, rustfmt.

Decisions for Julian: a link to a directory that holds the run makes everything in it, and everything its links lead to, refused for `--out`; a place the search cannot read ends the command with 74; the new line has the number 1140, above every number in use on any branch. The search has no size limit, so a link to a very large directory makes `--out` slow.

# Third pass: the findings of `INSPECT-2.md`

Head 5dae018, tree clean, not pushed. All findings closed; the table, the property of the walk and the limits are at the end of `FOR-INSPECTOR.md`, evidence in `close2/`, break text in `breaks.md`. Commits: b5118e1 design, f4bc97b tests, 417abed code, 5dae018 text.

Passed on this head: `proof-core` 186, `proof-check` 29, `sync-calls` 1. Not run again: every other target, clippy, rustfmt.

Decisions for Julian:

- "Passes" means "the system looks a part up there", `..` included, and a relative path is taken from the root. Turned down: counting only directories that a name is looked up in.
- The losses through a file bind mount and an overlay, `export` without `--out` through a link to `export.bin`, and a passed run without its manifest are stated as False and not repaired. The first two have no cheap test for them; the third is a name `run` writes too.
- The mount test fails where `unshare --user --mount` is not allowed, and does not skip. Julian's machine was not checked.

The disk ran full for a moment at about 15:10 to 15:16 UTC; a test log of this lane was lost and the run repeated. `wt/fix-export-inspect/target` (4.3 GB) and `wt/fix-export-inspect2/target` (1.1 GB) are left from the inspections; this lane did not remove them.
