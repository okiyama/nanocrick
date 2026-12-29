DO NOT MERGE

Second inspection of `cc/land-fix-export`, delta `47d6d768..ef62be98` without the merged line, 29 December 2026. The code does what the round set out to do, and I found no fault in it. What blocks is text again, and two clauses without a test. Every item is a clause or a test row; none needs a change of behaviour. No case below loses data. Specs lines are in `docs/intent/gym/card-year/proof/proof-specs.md`, the design is `proof-design.md` beside it.

## Blocking

"New" = text this round wrote or changed. "Older" = the sentence stood at `47d6d768` and the round passed it by.

**1. Design §2, the order itself, steps 7 and 8 (new).** `proof-design.md:158-166`: the commands "make the first that applies, in this order"; step 7 is, for an older image under `check`, "the judgement ... with exit 1", step 8 a missing sink. Seen, older image and no `egress.bin`: `check` exits 66 `NC-E-INPUT-MISSING` and judges nothing. The author's own test row ("an older image and no egress") requires 66, and §8 says the sink's refusals "come before any judgement". Line 1154 is right, since it lists refusals only. Fix: take the exit-1 half out of step 7, or say that it comes after step 8.

**2. PROOF-994 contradicts 023 and 1022 (new).** A file whose first line is `changed`: 994 asks for `CARD-E-CHANGED` (no line *before* it is malformed). 023 and 1022 ask for `CARD-E-EVIDENCE` (first line other than `format 1`). Seen: `CARD-E-EVIDENCE` from `export`, `check`, `report`, `compare` and `run`. Only a file edited by hand looks like this. Fix: in 994, "a complete line `changed` after the first line".

**3. PROOF-1016 with `--epoch` (new wording, older hole).** It now promises 70 "also with `--epoch`, whatever ... 1012 say". Its exception points to 1154, which speaks only of the case without `--epoch`. Seen, one epoch of another run in both files: `check --epoch 9` and `check --epoch 2` exit 65 `CARD-E-IMAGE-FOREIGN`, as 536 and 537 require (`export --epoch`: 70). The design's "with `--epoch` as without" (`:155`) has the same hole.

**4. PROOF-722, 720 and 742 still promise what the order refuses (older).** 745, their sibling, was made to yield; these three were not.

| State | Line says | Seen |
|---|---|---|
| last image good, other file damaged with the header of another world | 722: exit code unchanged (0). 720, 742: one line on stdout for the file | `check`, `report`: 65 `CARD-E-IMAGE-FOREIGN`, no such line |
| last image good, `sp.b` a directory | 722: 0 | 74 |
| `sp.a` damaged, `sp.b` a directory | 720, 742: a line for each | 74, no line |

**5. README, B-103 (new).** `gym/card-year/README.md`: "every command refuses one named `epochs.tsv`". Seen with a FIFO there: `export --epoch 9`, `check --epoch 9` and `check-stream` exit 0, and the new test requires that of the first two. BREAKS.md has it right: "every command that reads `epochs.tsv`".

**6. PROOF-1024: two clauses no test defends, one not quite true (new, `[x]`).** Both plants below change the answer by hand, and `proof-core` (230) and `proof-check` (29) pass with them:
- "or when both end in the same refusal". Plant I4 makes refusals of a growing file differ: 75 where the code says 65 `CARD-E-CHANGED`. The first form of the author's test met this case; the present one no longer does.
- "agree on whether an unfinished line that begins with `e` follows". Plant I5 leaves this out of the comparison: 65 `CARD-E-NOT-LAST` where the code says 75.
- "the same complete lines": an empty file and one with `format 1` alone are the same to the code. Seen: the file alternated between the two, and `check` ended after one try with `CARD-E-NOT-LAST`. Not reachable by a run. Fix: "the same `life` and `epoch` lines".

**7. With `--epoch`, the silence leaves false sentences (older).** Asked: is it only a silence? No. With a valid image of another run in `sp.b`:
- 1012: `check --epoch 9` "shall judge the image ... that `export --epoch ID` would export". Seen: `export` 0, `check` 65 `CARD-E-IMAGE-FOREIGN`.
- 1004: `check --epoch 3`, which no file holds, exits 66. Seen: 65 `CARD-E-IMAGE-FOREIGN` (`export`: 66).
- Design `:172`, "a damaged savepoint file does not change the exit code": false for `check --epoch 9` when the damaged file has another world's header (65).
- 1003 says that `export --epoch 9` writes the image. With `sp.b` a directory it exits 74.

Fix for 3 and 7 together: say that with `--epoch` steps 1, 3 and 4 of the order come first, then the epoch asked for.

**8. Images other than `sp.a` and `sp.b` under `check` (older; 536 and 1014 were edited).** These are read after `epochs.tsv` and before the sinks, and the order does not mention them.
- 1014 asks for 66 when `dlq.bin` is missing. Seen: 65 `CARD-E-IMAGE-FOREIGN` when the kept image or the one of `--previous` has another run's tag, 74 when the kept image cannot be read.
- 536 and design `:142` refuse any image read that has another slot count. Seen: such a file as `images/epoch-8.img` is a failed check, exit 1, with `violations 0` and `judged` printed.

Items 1, 2, 5 and 6 are the round's own. The coordinator may prefer to take the older ones (4, 7, 8) as a break entry or a next round; by the letter of the brief they are false sentences.

## Findings 1 to 8 of the first inspection

| Finding | State |
|---|---|
| 1 | closed: the three places say that images come first |
| 2, 4 | the pairs named there are closed; new or remaining holes are 1 to 4 above |
| 3 | closed: the plant is caught by three tests |
| 5 | left as it was, as the author says; not blocking then or now |
| 6 | closed for `epochs.tsv`; the rest is B-103 |
| 7 | closed: 13 names, those of `rundir::RESULTS`, and the test's list has 13 |
| 8 | closed |

**The order in the code** (`choose` in `src/proof/image.rs`, then `check_dir`) is the order of line 1154.

## Pairs tried by hand

Built at `ef62be98`, a finished `short` run, `export` / `check` / `report summary`. All agree with 1154 unless a finding is named. The new tests do not try those marked *.

| Pair | Seen |
|---|---|
| * FIFO `epochs.tsv` + one epoch twice | 70 / 70 / 70 |
| * FIFO `epochs.tsv` + unreadable `sp.b` | 74, names `sp.b`, all three |
| * FIFO `epochs.tsv` + image of another run | `FILE-KIND` / `FOREIGN` / `FOREIGN` |
| * unreadable `epochs.tsv` + no `dlq.bin` | 74, names `epochs.tsv`, all three |
| * unreadable `epochs.tsv` + no images | 66, all three |
| * `epochs.tsv` a directory + older image | 74, all three |
| * no `epochs.tsv` + no `dlq.bin` | `NOT-LAST`, all three |
| * malformed line + unfinished `epoch` line | `EVIDENCE`, all three |
| `changed` + no `dlq.bin` | `CHANGED`, all three |
| `changed` + older image | `CHANGED`, all three |
| older image + no `egress.bin` | `NOT-LAST` / 66 / 1 (finding 1) |
| * `epochs.tsv` a link that leads nowhere | `NOT-LAST`, all three: read as absent |

## The FIFO (PROOF-1155, B-103)

- **LID order holds:** `fd5957c6` design and line `[ ]`, `424b263d` test, `1898012b` code and `[x]`. `close/red.log`: 16 cases, each "did not end".
- **Window:** there is one between `kind::readable` and `std::fs::read`, and `ends_in_an_epoch_line` opens the file again without a look. No text claims otherwise; §13.2 and BREAKS.md both say that an exchange in between is not noticed.
- **What still hangs is told truly.** Reproduced: `rm d/sp.a; mkfifo d/sp.a; timeout 5 card-year export d` gives 124, the same for `check` and `report summary`; `compare` meanwhile is refused with 75. `compare` with a FIFO `egress.bin`: 124; `check`: 74.
- **Status.** By the letter of §12.1 `mitigated` is "a break in the engine that the card year guards against", which this is not. The file already uses it for harness breaks closed in part (B-074, B-076, B-080, B-093), and the parenthesis is clear. I would keep the status and correct §12.1.

## Other findings

1. **Unreadable `epochs.tsv` is in the design (step 6), not in 1154, and no test holds its place.** Plant I2 judges it before the images, and everything passes.
2. **1155 is tested with a FIFO, a link to one and a directory only.** Plant I6 opens character devices (a link to `/dev/null`) and nothing fails.
3. Between `1898012b` and `09cdd4d7` two older tests fail, repaired in `c2e7470a`. The notes say so; it matters only to a bisection.

## Plants

Scratch clone of `ef62be98`, never committed; `proof-core` and `proof-check` whole. I confirmed by hand that I2, I4, I5 and I6 change an answer.

| Plant | Tests that fail |
|---|---|
| none | none (230 and 29 passed) |
| I1, the first inspector's: `epochs.tsv` before the images for a command with a manifest | `a_directory_without_one_newest_valid_image_is_refused_alike_...`, `an_epochs_file_that_is_no_regular_file_...`, `export_check_and_report_make_the_first_refusal_of_one_order` |
| I2: unreadable `epochs.tsv` before the images | **none** |
| I3: `check` looks at its sinks before it says `NOT-LAST` | `check_and_report_refuse_an_image_that_nothing_shows_to_be_the_last_recorded_state` |
| I4: refusals of a growing file count as different | **none** |
| I5: the unfinished line is not compared | **none** |
| I6: a character device is opened | **none** |

## README, BREAKS.md, engine

- By script, every `open` or `mitigated` entry stands in the README's list (B-007 to B-009 inside "B-006 to B-010"). B-102 is open, B-103 mitigated.
- The merged citation paragraph contradicts nothing else in the README that I found. The merge `0954fdbd` had no conflict.
- `git diff 47d6d768 ef62be98 -- crates conformance` is empty. No requirement id stands twice.
- `close/card-year.log`: 2,519 passed, 0 failed, 17 ignored, exit 0, at `ef62be98`. As claimed.

## What I ran

In my own scratch clone, runs under the machine lock: the two test binaries unplanted and under six plants, the hand cases above, and a script that changes `epochs.tsv` while `check` and `report` read. No suspend since 02:00. The lane worktree is clean and untouched.

## Not verified

- The card-year leg, the author's 16 plants and the red run of the FIFO test: logs read, not rerun.
- `NC-E-IO` for want of memory, as a pair with another refusal.
- `report statements` and `report decisions` in the pairs (only `summary`).
- The content of the four merged citation commits; the ignored tests; the workspace legs of the gate; any other machine.
