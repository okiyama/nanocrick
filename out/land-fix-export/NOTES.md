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
