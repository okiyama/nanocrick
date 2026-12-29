# Conflicts of version 3 with the card-year line

Merge base of both sides: `96926b41`. Measured on 28 December 2026.

## What conflicts, by target branch

`git merge-tree --write-tree` gave these counts of conflict hunks. The first column was also merged for real in the scratch worktree.

| File under `docs/intent/gym/card-year/` | line `0a9ee75c` | `cc/land-fix-export` `a82dd24d` | `cc/rules-cite-port` `d28d80ba` |
|---|---|---|---|
| `engine/engine-design.md` | 3 | 3 | 3 |
| `engine/engine-specs.md` | 3 | 3 | 3 |
| `proof/proof-design.md` | 3 | 4 | 3 |
| `proof/proof-specs.md` | 1 | 2 | 1 |
| `world/world-design.md` | 5 | 5 | 5 |
| `world/world-specs.md` | 1 | 1 | 1 |
| `rules/rules-design.md` | 0 | 0 | 9 |
| total | 16 | 18 | 25 |

Not measured: both lanes landed together, and any commit made after the hashes above.
`origin/cc/m-a6-pipe` merges without conflict after `origin/claude/a6-oracle`. No code file conflicts in any column.

No requirement id is used by both sides: version 3 adds 78 rules, 18 engine, 27 world and 50 proof ids, and the line and `cc/land-fix-export` add none of the same.
Lines whose text both sides changed: ENGINE-RUN-147, PROOF-666 and (with `cc/land-fix-export`) PROOF-638.

## The 16 hunks against the line

"Both" means that both sides' text stays, one after the other or one phrase inserted in the other's sentence.

| # | File | Place | Line's side | Version 3's side | Resolution |
|---|---|---|---|---|---|
| 1 | engine-design | "At `R = 1` a run is therefore ..." | reworded | adds "A run of version 3 differs ... in settlement alone" | both |
| 2 | engine-design | §5.2 item 2, manifest to run | `RUN_TAG` from the stream identity | amounts from the manifest | line's tag rule, plus version 3's lines |
| 3 | engine-design | start checks 3 and 4 | file kind | "1, 2 or 3" | both |
| 4 | engine-specs | RUN-144 to 149, 200 to 204 | RUN-147 names the line `identity` | versions widened, five new lines | version 3's lines; RUN-147 rewritten by hand with both |
| 5 | engine-specs | RUN-004 to 006 | tag from all bytes before the last line | RUN-004 widened | line's 005 and 006, version 3's 004 |
| 6 | engine-specs | RUN-187, 036, 037 | adds 187 | widens 036, 037 | both |
| 7 | proof-design | manifest of another version | identity checked first | "1, 2 and 3" | both |
| 8 | proof-design | §11.2 mutants | each mutant built from nothing | table of late-fee mutants | both |
| 9 | proof-design | §13.2 rows | a row on replays | texts of versions 1 and 2 | both |
| 10 | proof-specs | PROOF-666 | identity condition | "1, 2 and 3" | rewritten by hand |
| 11 | world-design | "A version 1 stream is the same ..." | tag from the identity | "a later one", new paragraph | both |
| 12 | world-design | before "Exit codes" | exit-code text | version 2 beside version 3 | both |
| 13 | world-design | §6.1 lines of a manifest | last line `identity` | version 3's lines | both; the order must read: version 3 lines before `identity` |
| 14 | world-design | §6.1 `format` | identity compared first | "1, 2 or 3" | both |
| 15 | world-design | §8.1 refusals of a base | "refused by the reader" | versions | both |
| 16 | world-specs | manifest section | WORLD-321 to 339 | 276 to 280, 313 widened, 358 to 361 new | both |

## Text that merges silently and is then wrong

No tool reports these. The lane that merges must look for them; an inspector should be told to look for more.

- WORLD-325 says "its rules version 1 or 2"; it must include 3.
- WORLD-339 lists the faults that are judged after the identity; it must list WORLD-359, 360 and 361.
- `world-design.md` §8.1 item 2 says "a rules version other than 1 and 2".
- `proof-design.md`: the text on what a version 1 stream prints ("only where the manifest says version 2"), the §13.2 row on suites that run no version 2 stream, and the refusal of other versions.
- PROOF-935 and the allocation test's 28 cases name versions 1 and 2 only. They stay true, but say nothing of version 3; `proof-design.md` §13.2 must then name the gap.
- Version 3's text was written before the manifest's `identity` line. WORLD-347 (the pins of `fees`) already speaks of the stream identity.
- `gym/card-year/README.md` line 178 lists fees among the rules that do not exist.

## The nine hunks after `cc/rules-cite-port`

They lie in `rules-design.md` §1, §6.5, §11 to §16: that branch corrects what the text says of Regulation Z in the same rows that version 3 rewrites.
Take the corrected statement of the source from the port and the rule of version 3 from `cc/m-a6`.
`origin/claude/rules-cite-fixes` has already merged the two once (`b7313a4e`, `07c2ef0f`, `7a92de0f`), so its text of those rows is the model; but it holds a provisional version 4 (`890e3197`) that must not come along.
I did not resolve these nine hunks.

## Glue that the merged tree needs to compile

`glue.patch` beside this file: 10 files, +16 / -6. It adds the two amounts to the oracle's `Params` where the pipeline and tests build one, and corrects a type at `tests/settle/fees.rs:104`, where `cc/m-a6-pipe` never compiled.
