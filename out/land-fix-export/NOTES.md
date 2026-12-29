# Notes: landing `claude/fix-export` (69f3dbac) on `cc/land-fix-export` (from 0a9ee75c, the line)

## Merge

`git merge --no-ff claude/fix-export`, merge base 71529fc4. Conflicts in five files, as foretold:

| Place | Ours (the line) | Theirs (the lane) | Resolution |
|---|---|---|---|
| `proof-design.md` §2, table of code names | `CARD-E-STREAM-LOST` covers every result; `CARD-E-EVIDENCE` as at the base | `STREAM-LOST` as at the base; `EVIDENCE` also for a line that differs from its header | one row of each side |
| `proof-design.md` §2, below the table | paragraph on `CARD-E-FILE-KIND`, `CARD-E-CHANGED`; one sentence of *Standard output* reworded | paragraph on `CARD-E-NOT-LAST` | both paragraphs, the line's *Standard output*. The lane's says "with `CARD-E-EVIDENCE` and, for the line `changed`, with `CARD-E-CHANGED`" (new words) |
| `proof-design.md` §2.1, row `export.bin`, `digest.txt` | written under `.tmp` and renamed | "the export that `run` or `export` wrote" | one row with both; "each under its name with `.tmp`" is said of `run` alone, since `export` has its own temporary name (§2) |
| `proof-design.md` §15 | two bullets on limits in place of "no verdict depends on speed" | the old bullet, and a new one on the mount test | the line's two and the lane's mount bullet; the old bullet is gone |
| `proof-specs.md`, `export` | 573 `[ ]` (B-098), rest as at the base | 009, 573, 417, 418 restated; 1000-1010, 1021-1023, 1140-1142 new | the lane's text throughout; 573 stays `[ ]` until B-098 is closed |
| `proof-specs.md`, 023 | as at the base, followed by new 985-991 | 023 widened | the lane's 023, then the line's lines |
| `common.rs` | `FOREIGN_FILE` | `NOT_LAST` | both |
| `epochs.rs`, `Epochs::read` | arm for `changed` | new message for a malformed line | both |
| `tests/proof-core/support.rs` | `Stopped::at_sight` | `Stopped::go_on` | both |

No conflict, but wrong as merged:

- `OWN_FILES` was `[&str; 13]` with 14 entries (`life.lock` of the line). Length 14 in the merge commit. `digest.txt.tmp` and the generator's two are B-098, closed after the merge.
- NC-GYM-CARD-PROOF-994 (line: "every command that reads `epochs.tsv` exits 65, `CARD-E-CHANGED`") contradicted 417 and 418 (lane: without a valid image 66 or 65 first) and the lane's design ("whatever `epochs.tsv` holds"). 994 now says that `export`, `check` and `report` do so where `--epoch` is not given and a valid image exists, as 1022 does for malformed lines. Design §2 has a sentence for it. Code unchanged.

Checks: no requirement id twice in any card-year spec file; no id new on both sides (line 82 + 22 new, lane 28 new, disjoint); none lost; only 573 and 994 differ from both sides. No section number twice; the line added §6.6, the lane none.

## After the merge

Merge commit 12e668f2, card-year suites in a scratch clone, 21:51 to 22:04: 2514 passed, 0 failed, 17 ignored, the mount test ran (`target/logs/merge-suite.log`).

- **B-098.** On the merge commit `export.bin.tmp` was refused already (the lane's list had it); `digest.txt.tmp`, `ingress.bin.tmp` and `ingress.manifest.tmp` were written, exit 0. Order: design §2.1 rule 1 and PROOF-573; tests `80ad2f92`, 1 failed (12 cases, those three names) and 9 passed at that commit, log `target/logs/tests-red.log`; code `f29f73c5`; 573 `[x]` in `47d6d768`. `export_cmd.rs` no longer lists the results itself: it takes `rundir::RESULT_FILES`, the list of `--fresh`.
- The lane's text had left the generator's two temporary names out of 573. They are in now, because B-098 asks for 64. To undo: the two names in `STREAM_AND_LOCKS`, in 573, in design §2.1 and in the test.
- PROOF-994 reworded (above), with a test for `export` and `export` added to the commands of the line's own test.
- `BREAKS.md`: B-075, B-085, B-089, B-098 `fixed`; B-076 `mitigated (...)`; B-082 corrected, still `mitigated`; new B-102, open: an `export` killed inside `kill-…/killed/` leaves its temporary file, and the next kill run refuses it with `CARD-E-FOREIGN-FILE`. It comes from the merge of the lane's temporary name with the line's check. Reproduced, not repaired.
- `README.md`: the paragraph on `check`, the list of open breaks. `AGENTS.md`: the clause on the mount test. `proof-design.md` §13.2, row "R9, in part". `BREAKS.md`, "Surviving mutants": the two runs at `e95ce4820f36`, both rows read in `RESULTS.md` (52 of 52 killed each). The mutants suite was not run on the merged tree.

Reproductions, both builds: `breaks-fixed.txt`, `breaks-merged.txt` (they differ in the three names of B-098, and in paths and process ids).

Forks, each cheap to reverse: the generator's temporary names are refused; B-076 `mitigated`, not `fixed` (losses in §13.2 remain); 994 follows the lane's 417 and 418; B-102 recorded and not repaired.

proof-core at the code of f29f73c5: 227 passed, 0 failed.
