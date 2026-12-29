# For the inspector: `cc/land-fix-export`

Read `git diff cc/card-year...cc/land-fix-export` (worktree `/home/julian/Projects/nanocrick-land-fix-export`). Line `cc/card-year` at 0a9ee75c; lane `claude/fix-export` at 69f3dbac, inspected five times (`out/fix-export/INSPECT-5.md` is the last). No engine file changed (`git diff --stat cc/card-year...cc/land-fix-export -- crates conformance` is empty). Not pushed. Nobody inspected between the phases.

## Commits

- `12e668f2` Merge claude/fix-export: export, check and report take the last recorded state or refuse, and export --out spares every name a run directory reaches
- `1e9c54f6` card year, proof design: the temporary names of the digest and of the generator are names that export --out refuses
- `80ad2f92` card-year tests: export refuses every temporary name of a run directory, and says of a directory marked as changed what it is (NC-GYM-CARD-PROOF-573, 994, 1009)
- `52604bd0` AGENTS.md: the bind-mount test of the card year is reported unavailable where the system lets an ordinary user make no mount
- `a82dd24d` card year: proof design §13.2 says on which two machines the suites ran, and Surviving mutants names the runs at e95ce4820f36
- `f29f73c5` card year: export --out refuses the temporary names of the digest and of the generator (NC-GYM-CARD-PROOF-573, 1009)
- `47d6d768` card year: BREAKS.md and README.md after the landing of the export's repairs; B-098 closed, B-102 taken (NC-GYM-CARD-PROOF-573)

## The merge: conflicts and resolutions

| Place | Line | Lane | Resolved to |
|---|---|---|---|
| `proof-design.md` §2, table of code names | wider `CARD-E-STREAM-LOST` | wider `CARD-E-EVIDENCE` | one row of each |
| §2, below the table | paragraph on `CARD-E-FILE-KIND`, `CARD-E-CHANGED`; *Standard output* reworded | paragraph on `CARD-E-NOT-LAST` | both, the line's *Standard output*; the lane's paragraph also names `CARD-E-CHANGED` (new words) |
| §2.1, row `export.bin`, `digest.txt` | written under `.tmp`, renamed | "the export that `run` or `export` wrote" | one row; the `.tmp` part is said of `run` alone |
| §15 | two bullets on time limits replace "No verdict depends on speed" | old bullet kept, bullet on the mount test added | the line's two and the mount bullet |
| `proof-specs.md`, `export` | 573 set to `[ ]` for B-098 | new text of 009, 573, 417, 418; 1000-1010, 1021-1023, 1140-1142 | the lane's text; 573 `[ ]` in the merge commit |
| `proof-specs.md`, 023 | base text, then new lines 985-991 | wider 023 | the lane's 023, the line's new lines |
| `common.rs`, `epochs.rs`, `tests/proof-core/support.rs` | one item each | one item each | both |

Merged without a conflict and changed by hand:

- `OWN_FILES` in `export_cmd.rs`: 14 entries under `[&str; 13]`. The length, in the merge commit.
- NC-GYM-CARD-PROOF-994 said that every reader of `epochs.tsv` refuses the line `changed` with 65; the lane's 417 and 418 say that `export`, `check` and `report` end with 66 or 65 first where no image is valid. The code does the second. 994 now says "only where `--epoch` is not given and a valid image exists", as 1022 does for malformed lines; one sentence in design §2.

No requirement id stands twice or was given by both sides; none is lost; no section number stands twice (line: §6.6 new, lane: none).

## Beyond the merge

- **B-098.** On the merge commit `export.bin.tmp` was refused already (the lane's list had it); `digest.txt.tmp`, `ingress.bin.tmp` and `ingress.manifest.tmp` were written, exit 0. Order: design §2.1 rule 1 and PROOF-573; tests `80ad2f92`, 1 failed (12 cases, those three names) and 9 passed at that commit, log `target/logs/tests-red.log`; code `f29f73c5`; 573 `[x]` in `47d6d768`. `export_cmd.rs` no longer lists the results itself: it takes `rundir::RESULT_FILES`, the list of `--fresh`.
- The lane's text had left the generator's two temporary names out of 573. They are in now, because B-098 asks for 64. To undo: the two names in `STREAM_AND_LOCKS`, in 573, in design §2.1 and in the test.
- PROOF-994 reworded (above), with a test for `export` and `export` added to the commands of the line's own test.
- `BREAKS.md`: B-075, B-085, B-089, B-098 `fixed`; B-076 `mitigated (...)`; B-082 corrected, still `mitigated`; new B-102, open: an `export` killed inside `kill-…/killed/` leaves its temporary file, and the next kill run refuses it with `CARD-E-FOREIGN-FILE`. It comes from the merge of the lane's temporary name with the line's check. Reproduced, not repaired.
- `README.md`: the paragraph on `check`, the list of open breaks. `AGENTS.md`: the clause on the mount test. `proof-design.md` §13.2, row "R9, in part". `BREAKS.md`, "Surviving mutants": the two runs at `e95ce4820f36`, both rows read in `RESULTS.md` (52 of 52 killed each). The mutants suite was not run on the merged tree.

Reproductions, both builds: `breaks-fixed.txt`, `breaks-merged.txt` (they differ in the three names of B-098, and in paths and process ids).

## What I would attack

- `own_files()` takes the results from `rundir::RESULT_FILES`. Is a name in design §2.1 or engine §5.3 still missing? `paused` and `continue` (§5.2, internal `--pause-at`) are not in §2.1 and are not refused.
- The reworded 994: are there orders of refusal between `changed`, a foreign image, two images of one epoch and damaged files that no line or a wrong line describes?
- `export`, `check` and `report` beside what the line added: `life.lock`, `compare.tmp/`, `kill-*/killed/` with its foreign-file judge (B-102).
- B-076 is `mitigated`, not `fixed` as the lane's note proposed: read whether the entry and the README say exactly what §13.2 says.
- The README paragraph on `check` and the row "R9, in part": do they claim more than was run?

@RUNS@
