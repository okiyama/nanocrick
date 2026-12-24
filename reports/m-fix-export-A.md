# Inspection A, lane fix-export (`cc/m-fix-export`, d76d349): NC-GYM-CARD-PROOF-1000..1020, reworded 009, 417, 418, 638, 658, 722

## Counts
- Lines read: 21 new, 6 reworded. Ids in range, unique, house form; no brand, no measured number in a line.
- BLOCKING 11. NON-BLOCKING 13. FORKS 6.
- The two rulings: "a kill between image and line refuses" is carried by 1000, 1001, 1011; "naming `run`" is in no line (B2).
  "`report` follows `check`" is not carried, and two older lines contradict it (B1).

## Sound states, one by one (does a command refuse that works today and should?)
| State | `export` / `check` under the delta | Verdict |
|---|---|---|
| Killed before the first commit (no image) | 66 (417) / no line gives `check`'s exit code | `export` as today; see N1 |
| Killed in a creation (`.tmp`), or inside a commit in place (torn file) | the other image, recorded last: exit 0 (009, 722) | right |
| Killed after the rename or header write, before or inside the `epoch` line | `CARD-E-NOT-LAST` | as ruled; B2 |
| Killed inside a `life` line (tail begins with `l`) | accepted by 1000 | right, but no test is asked for it (N2) |
| Next life killed in its restore before it wrote the `restored` line | `CARD-E-NOT-LAST`, `run` ends it | as ruled |
| `--stop-at-epoch` directory; finished directory run again | exit 0 | right |
| `--fresh` killed halfway | `epochs.tsv` goes last: 66, exit 1, or the last state | right |
| `reference/` or `killed/` that a failed kill run keeps | reads well; `--out` into it is refused | **B6** |
| `compare.tmp/` | no command is pointed at it; `--out` into it is refused (573) | right |
| **A run that is alive** (`check` and `report` take no lock: 017, 020) | may refuse at any commit | **B11** |

## BLOCKING
- **B1. `report`: the ruling has no line, and 745 and 746 demand the opposite.** 1000, 1001, 1002, 1011 name only `export` and `check`.
  746: "When neither the condition of PROOF-742 nor that of PROOF-743 holds, `card-year report DIR` shall print the same text ...". With
  `epochs.tsv` deleted, or that of another run with a smaller last epoch, neither holds, so 746 requires the report without a remark.
  745 requires exit 0 with one damaged file and no `epochs.tsv`. In the design, "**A damaged savepoint file under `report`**" ends
  "Otherwise the text holds the report and nothing about files or epochs", and `CARD-E-NOT-LAST` is said to belong to "`export` and `check`".
  Fix: add `report DIR` to 1000 and 1002; a line like 1011 for `report`; condition 745 and 746 on "is the last recorded state by 1000";
  change both design passages. `report` has no `--epoch`, so its message can offer only `run` or `IMAGE --manifest`.
- **B2. No line makes the message name `run`, and the design's sentence is wrong for one cause.** §2: "the message names `run`, which goes on
  from that image and records it"; the decision table adds "and `--epoch`". 1002 lists epoch ids and damaged files only.
  `run` helps when the line is missing or unfinished. It does not when the epoch has a line with **another header**: 026 writes a line only
  when the epoch has none, so on a finished run `run` adds nothing and `check` refuses again, for ever. There 1002's message
  also reads "image 9, recorded 9" and gives no reason.
  Fix: 1002 states which of the conditions of 1000 failed; a line that the message names `run` when the image's epoch has no complete `epoch`
  line; the design says what the way out is for a line with another header.
- **B3. 721 contradicts 1012 (and 1003's purpose) under `--epoch`.** 721, not reworded: "If the epoch id of the newest valid savepoint image ... is
  below the greatest epoch id ..., then `card-year check` shall judge that image ... and exit 1". 1012: "Where `--epoch ID` is given, ... shall judge
  the image of epoch `ID` ... whatever `epochs.tsv` holds". Input: B-075's own case, newest image (9) damaged, then `check d --epoch 8`:
  721 gives exit 1, 1012 gives 0. With `--epoch 5` they judge different images. Fix: "If `--epoch` is not given and ..." in 721. Also say that
  under `--epoch` a damaged savepoint file does not change the exit code (722 covers only the last recorded state).
- **B4. A malformed `epochs.tsv` has no line for `export`, `check` or `report`.** §2: "They end with `CARD-E-EVIDENCE` too where they read
  `epochs.tsv`"; §8: "ends the command with its error". 023 speaks of `run` alone. 1000 counts "the complete `epoch` lines", so a reader that
  skips a malformed line satisfies every line: spoil one digit of the line of epoch 9 and the older image 8 is "last recorded" again if 9 is
  damaged too, which is B-075. Fix: a line, exit 65 and `CARD-E-EVIDENCE`, output file unchanged. Say in 1000 that a missing file counts as one
  without `epoch` lines (F1).
- **B5. 1018 leaves half of B-082 open.** It speaks of "the length that the `slot_count` of its **valid header** requires". A file with a damaged
  header and a claimed length of 2 TB is not covered; a program that reads the whole file whenever the header check fails passes 1018 and still
  aborts. Fix: "If the header page of a file ... is not valid, or the file's length differs from ...", with both cases (and a file under 4,096 bytes) in the test.
- **B6. 1009 forbids what §2.1 allows, inside kept kill directories.** Let `K = d/kill-7-1/killed`. `card-year export K --out K/export.bin` (or `K/x.bin`):
  the directory `d` lies above `FILE`, holds an `ingress.manifest`, and `FILE` lies in `kill-7-1/`, which §2.1 names; `d` is not `DIR`, so 1009 gives 64.
  §2.1: "The one exception is `export.bin` of `DIR` itself", and "Any other name in a run directory is written as asked". `export K` without `--out`
  writes the same file and is allowed (009). Fix: judge `FILE` against the nearest directory above it that holds a manifest, or except `DIR` and what lies in it.
- **B7. Symbolic links are not mentioned, and the lexical reading keeps B-076 alive.** (a) `ln -s e/images l; export d --out l/epoch-3.img`: read as text, no
  directory above `FILE` holds a manifest, and a kept image of run `e` is destroyed. (b) `FILE` itself a link: replaced by the rename, or followed? With a
  link to a file on another file system, a program that follows it but puts the temporary file beside the link fails at the rename; with a link to a
  directory, 1008 ("is an existing directory") gives 64 or a replaced link. `NC-CORE-STATE-046` has the rule: parent directory resolved, `F` itself not
  followed. Fix: state that rule in 1006, 1008 and 1009, or another one (F2).
- **B8. The lines for the temporary file pass over a broken writer.**
  - 1006 "under a name that did not exist there": `exists()` followed by a plain create passes, and writes through a dangling link and into a file made in between.
    A fixed name such as `export.partial` that is refused when present passes too. Fix: "opened so that the open fails when anything, a link that leads nowhere
    included, has that name", the name form of §2 in the line, and a test that occupies `…-<pid>-0.tmp` with a file and with a dangling link.
  - 1007: the one easy failure of today, a directory as target, is refused by 1008 before a temporary file exists. A test that uses it proves nothing.
    Fix: require a test in which the write, the sync, the read-back and the rename each fail after the file was made.
  - 1010: two exports of one `DIR` meet at `command.lock` (020), so one exits 75 and the line holds with a shared temporary name. Two directories with equal
    states prove nothing either. Fix: "with different `DIR`s that hold different images", and a floor: at least two exits 0 with both temporary files alive at once.
  - "It is synced, read back and validated, and renamed ...; then the directory is synced" has no line, though the command stops using the engine's export,
    which has them (`NC-CORE-STATE-038`, `-047`). Nor does a line say that any failed export leaves an existing target as it was (1001 covers one refusal). Fix: two lines.
- **B9. 1014 and 1016 allow "violations 0" before the refusal.** 1011 says "without a line `violations`"; these do not. A program that judges, prints
  `violations 0` and the `judged` line, then finds `dlq.bin` missing and exits 66 satisfies 1014 and 1015, and B-085 was about that text.
  Fix: the same words in both, and "before it judges".
- **B10. 723 needs the rewording that 658 got.** An image whose cursor or epoch id was changed and resealed has a header that no `epoch` line holds, so plain
  `check` refuses with 65 where 723 asks for a failed check and exit 1. "The image judged" lets the line stand, but its case is then reachable only with
  `--epoch`, or with an `epochs.tsv` changed alike. `BREAKS.md` B-028 names a guard that by its title does exactly this in a run directory
  (test code not read). Fix: name `--epoch` in 723 or in a test line beside it. Every other test that gives a resealed newest image to `check DIR` needs the same.
- **B11. `check` and `report` beside a run that is alive.** Neither takes a lock. The image is installed before its line is written, so a command that reads
  `epochs.tsv` first and the images second finds an image later than every line and refuses; read the other way round, it finds a later epoch recorded and exits 1.
  In both cases the message about a sound run is wrong, and `run`, the way out it names, exits 75. Today the first order succeeds. Nothing states the order.
  Fix: state it, with one repetition when `epochs.tsv` changed meanwhile, or state that both commands may refuse beside a live run.

## NON-BLOCKING
- **N1.** 1001 and 1011 do not say "and a valid image exists". Without one, 418 gives 65 with no code name, and `CARD-E-NOT-LAST` or `NC-E-SAVEPOINT-INVALID` both fit.
  I found no line for the exit code of `check DIR` without a valid image.
- **N2. 1000 has three conditions, and a test can half pass.** Ask for one case each: greatest id against last line (lines out of order); two lines of one epoch of which only the
  *first* has another header; a tail `e`; and, accepted, a tail that begins with `l`.
- **N3.** Lost protection: `NC-CORE-STATE-046` refuses `sp.a.tmp` and `sp.b.tmp` as export targets. Neither table names them, so 573 and 1009 allow
  `--out d/sp.a.tmp`, and the next `run` deletes the file. Name both.
- **N4.** 573 stays `[x]` with "except `export.bin`" (of any directory) and "without writing a file"; §2.1 now excepts only `DIR`'s own and forbids a lock file.
  Fold 573 into 1009, or reword it. A run directory whose manifest is gone (B-084) is protected by 573 alone.
- **N5.** 1016 "is not a regular file": a link to a regular file is a sink that `start` accepts ("symbolic links followed"). Say "links followed", and which of 1014 and 1016 a dangling link is.
- **N6.** 1013 with a short egress file: is V17 evaluated, skipped (188) or violated? Say which.
- **N7.** 1019 covers a refused reservation. On a machine that grants more than it has, the process can still be killed while it reads. §13.2 should say so, and that
  memory for anything but an image can still end a command with an abort (first half of B-082's reproduction).
- **N8.** §2 "an option that the command would not use is a usage error" has only 1017 and 1020 as lines, and is false as written: the partition `3` "has no ring" (§7),
  yet `--partition 3 --ring 1024` is valid. Narrow it to the options named, or list them. `report --epoch` deserves a line.
- **N9.** 1004 with a *damaged* `sp.a` that held epoch 9: `export d --epoch 9` says "missing" (66) and nothing names the damaged file. Extend 1002's naming to it.
- **N10.** `run` still exports by the engine's way, so it still overwrites `export.bin.tmp` in `DIR`, a name `--out` may be given. Say so, or refuse the name.
- **N11.** An orphaned `card-year-export-….tmp` in a run directory is in no table and `--fresh` keeps it. One sentence in §2.1 or §2.3.
- **N12.** `gym/card-year/README.md` step 3 shows `check` ending in `violations 0`; with 1015 the line `judged` follows. `with --manifest` that line speaks of `egress.bin` where there is none.
- **N13.** §13.2: the two new rows are exact. The first should add `report`'s part of the ruling once B1 is done.

## Check 6: a wrong or half repair that tests from these lines would not notice
| Behaviour | Defect that passes | Where |
|---|---|---|
| Last state or refusal | compares the epoch id only with the last line, or the header with one of two lines | N2 |
| | skips a malformed line | B4 |
| `--epoch` | keeps exit 1 from 721 when the newest file is damaged | B3 |
| Temporary file | tests existence, then creates; shared name; leftover after a failed rename; no sync or read-back | B8 |
| Target | compares paths as text | B7 |
| Missing dead letters | prints "violations 0", then refuses | B9 |
| Image larger than memory | aborts when the header is damaged too | B5 |
| `report summary --account` | none found: 1020 is exact | — |

## FORKS
- **F1. `epochs.tsv` does not exist.** (a) `CARD-E-NOT-LAST`, "records none"; (b) an error of reading (`NC-E-INPUT-MISSING` or `NC-E-IO`). Input: `rm d/epochs.tsv; card-year check d`.
- **F2. `--out` is a symbolic link.** (a) The link is replaced; (b) its target is. Input: `ln -s ~/x.bin out; card-year export d --out out`.
- **F3. Two refusals at once.** `epochs.tsv` and `dlq.bin` both missing: 1011 gives 65, 1014 gives 66; both lines hold unconditionally.
- **F4. A valid header with a foreign, huge `slot_count`.** 536 gives `CARD-E-IMAGE-FOREIGN` (65), 1019 gives `NC-E-IO` (74), by which is looked at first.
- **F5. Both savepoint files valid with one epoch id but different bytes.** The engine refuses (`NC-E-INVARIANT`, 70); "the newest valid image" and "the valid image of epoch `ID`" name neither.
- **F6. The existing target is a device or a pipe** (`--out /dev/stdout`). (a) Replaced by the rename; (b) refused, as a directory is.

## Where I looked hardest, and what I did not check
Hardest: the states of the table above against design §2, §2.1 to §2.3, §5.2, §5.5, §5.6, §8, §9.2, §10 and engine §5.3 to §5.5; lines 573, 720 to 723, 742 to 746 against the delta.
The kill suites as specified read images, `life` lines and `compare`; I found no line in which one calls `check` or `export` on a killed directory. `compare` keeps its own rules
(471, 732, 735) and none contradicts the delta. 203, 643, 645, 661 speak of the checker or of `compare` and stand if their tests do not go through `check DIR`.
Not checked: any source or test code (the brief limits me to documents), so statements about today's behaviour rest on the documents and `BREAKS.md`; no command was run; the world and rules leaves only where the delta touches them.
