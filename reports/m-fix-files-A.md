# Inspection A of `cc/m-fix-files` at `c77d700`

**Counts.** 26 new lines (RUN-157 to 172, PROOF-980 to 989), 8 reworded lines, 1 reworded definition. **10 blocking, 11 non-blocking, 4 forks** (the `--keep-images` fork is ruled and not counted).
Basis: the documents. The code of the worktree was read only to learn what a killed command leaves and what the bare engine does; nothing was run.

## Blocking

**B1. A run refused for a changed sink prints the wrong digest on the next try, exit 0 (PROOF-988, RUN-170; design §2.2 step 5).**
Take B-074's own case: ten bytes appended to `egress.bin` in mid-run. The engine goes on appending, so the file ends at `128n + 10` bytes and the first run ends with 65. The user repeats the command. It resumes from the last epoch, and the restore cuts egress to `128n`. The stray ten bytes stay inside, every later record is shifted, the length equals `Written`, the count equals the expected one: digest, exit 0. No text mentions this. The N2 exclusion ("changed bytes in a sink that keeps its length") does not tell a reader that the refusal itself leads there.
Smallest fix: say in §2.2 step 5 and §13.2 that the refused directory still holds the damage and a plain `run` accepts it; add a line that the message for `CARD-E-CHANGED` on a sink names `run --fresh`. Whether the second run must refuse too is the coordinator's decision.

**B2. The end check does not look at the images or `export.bin`, and the text says it covers them (PROOF-design §2.2 step 5, §13.2; engine §5.6).**
"a change that is still there when it is made cannot have entered the digest unseen, but for changed bytes in a sink that keeps its length (N2)". The digest also covers the export, which is made from `sp.a`/`sp.b` after `start` has returned. `Begun::check` compares directory, ingress, manifest and sink lengths only. Flip one bit in the newest image between the checks of step 4 and the export: the export is that of the epoch before, the digest is wrong, the change is still there, exit 0. The same for a byte of `export.bin` changed before it is read back for the digest. The §13.2 row lists what is not found and omits both. The table in §5.6 says `CARD-E-CHANGED` covers "its images"; that is true only of RUN-166.
Smallest fix: either a fifth comparison (epoch and `state_root` of the export against the last commit of the run) with a line, or name the images and `export.bin` as exceptions in all three places.

**B3. `--fresh` may refuse what a killed `compare` leaves (PROOF-983, design §2.3).**
Allowed in `compare.tmp/`: "files that a run directory has by `proof-design.md` §2.1 or `engine-design.md` §5.3". Neither section names `sp.a.tmp` or `sp.b.tmp`; they stand in engine §5.4 step 7 and in PROOF-058. `compare` runs `start` in that directory, and a kill during the first or second commit leaves exactly such a file. Read literally, `--fresh` then ends with `CARD-E-FOREIGN-FILE` on a directory only this program wrote.
Smallest fix: list the names in 983, the two temporary ones included, and add a line: after `compare` was killed at any point, `run --fresh` succeeds.

**B4. A link that leads back to itself has two codes (RUN-044 against RUN-157, RUN-160, PROOF-985).**
044: "a symbolic link there that leads back to itself, is such a failure" → `NC-E-IO`, 74. 160: "neither a plain file nor a directory, a dangling symbolic link included" → `CARD-E-FILE-KIND`, 65; a looping link is a symbolic link and no plain file. §5.4 holds both sentences: "must itself be a regular file, not a symbolic link, dangling or not", and "a link that leads back to itself ... gives `NC-E-IO`". Input: `ln -s egress.bin egress.bin`. Looking at the entry itself, as the rule for written files demands, does not fail on a loop. A link to a *directory* at `egress.bin` is open in the same way.
Smallest fix: loops give `NC-E-IO` only for the two inputs, where links are followed; every link at a written name is `CARD-E-FILE-KIND`, whatever it leads to.

**B5. The program before the repair satisfies RUN-073, RUN-074 and RUN-127 as reworded.**
They say `start` "shall refuse with" the code. RUN-161 to 163 say "shall refuse **at a start check**"; these three do not. A `start` that still leaves them to the engine returns the same codes, after calling the wrappers, creating missing sinks (the third case of B-077) and, for 127, cutting both sinks. RUN-164 does not help: it speaks only of refusals already made at step 9. RUN-125 protects only sinks that existed.
Smallest fix: "at a start check" in all three, and one line: when the restore of the engine would refuse the directory, `start` has called no wrapper, created no sink and changed no byte. That line also gives the direction nothing states today: whatever the engine's restore refuses, step 9 refuses first.

**B6. `Begun::check` on a directory or sink that is gone (RUN-167, 168, 170).**
Design, item 1: the path "leads to the directory it led to at the beginning (`CARD-E-CHANGED`)". RUN-167 covers only "leads to **another** directory". After `mv d elsewhere` the path leads nowhere: by the design 65, by the lines 168 applies and `check_inputs` gives `NC-E-INPUT-MISSING`, 66. Likewise a deleted `egress.bin`: 170 speaks of a length, so `CARD-E-CHANGED` or `NC-E-IO`.
Smallest fix: "leads to another directory or to none" in 167; "is missing or its length ..." in 170. The order of the four items has no line either.

**B7. A directory without a manifest: some file kinds are refused only after the stream was made (design §2.1 "Plain files", PROOF-985, 986).**
"before it takes `command.lock`, and before it changes anything, it judges each name that it will open". The list that follows, and 985/986, omit `lock`, `sp.a.tmp`, `sp.b.tmp`, `egress.bin` and `dlq.bin`, which `start` judges at steps 1 and 7. Input: no manifest, `egress.bin` a FIFO, plain `run`. By the lines the whole stream is generated, then 65; by the sentence nothing is created. §2 says "Two things cannot be judged so early"; this would be a third.
Smallest fix: add the five names to 986, or name the exception.

**B8. `--fresh` and directories at file names: design and lines differ.**
- Design: results are not judged by kind under "`--fresh` on a directory **with a manifest**". PROOF-987 exempts every `--fresh`. Input: no manifest, `images` a link, `run --fresh --keep-images all`: refused by the design, link removed by the lines.
- Design §2.1: "a directory in the place of a file with `NC-E-IO`". 985, 986 and 987 exclude directories and no PROOF line gives the 74. `mkdir d/digest.txt; card-year run --dir d` may run the whole stream and fail at the end.
- The same directory under `--fresh` without a manifest: `NC-E-IO` by §2.1, `CARD-E-FOREIGN-FILE` by 983/984.
- "A symbolic link at one of these names is removed, and what it leads to stays" has no line. 983 read alone lets an implementer look through a linked `images` and refuse.
Smallest fix: one line for directories (74, before anything is changed, unless `--fresh`), one for links under `--fresh`, and the same condition in 985, 987 and §2.1.

**B9. Double faults with no order (PROOF-980, 981 against 484, 985, 986, 020).**
980: "shall exit with that code" (64 or 70). 484: no manifest but an `sp.a` → 65. Input: a directory with only `sp.a`, `--approvals-per-account 1`: both lines are unconditional. So are 981 against 985 (`digest.txt` a FIFO and `--keep-images 99`) and 985 against 020 (`digest.txt` a link while `command.lock` is held: 65 or 75).
Smallest fix: one line with the order, as RUN-045 does for `start`.

**B10. Two repairs whose natural tests cannot tell them from a wrong one.**
- PROOF-988 fixes the *place* of the check, after the last reading. A `run` that calls it directly after `start` passes every test that changes a file during the pipeline, which is all `--pause-at` can reach. Require a test that changes a file after the digest's files were read and before the check, through a seam, and a defective subject that checks too early. PROOF-989 has the same gap in part: a life that checks before its end is not told apart.
- PROOF-982 speaks of a kill "while it writes its results". A `run` that still writes `digest.txt` in place passes unless a kill lands in a window of microseconds. Require the order of calls to be shown (temporary file written, then renamed; `digest.txt` never opened for writing).

## Every directory a sound run or kill leaves

| Left by | Result |
|---|---|
| Kill run, `reference/` and `killed/` | Starts. Ingress is a hard link (RUN-159), manifest a copy, the rest is made by the run |
| Copies made by `barriers` | Start. Only the ingress is linked |
| `compare`'s scratch, and the run directory it links from | Both start; the second name is the ingress's |
| Killed `compare`, then `run` / `run --fresh` | Starts / **B3** |
| Kill in a commit (`sp.a.tmp`) | Starts; plain file, removed by the engine |
| `--keep-images`, killed in a copy (`images/*.tmp`) | Starts and passes 983 |
| Killed `--fresh` | Images gone and `epochs.tsv` left: refused by PROOF-055, `--fresh` works again. One image left: resumes. Images left and sinks gone: `CARD-E-SINK-MISSING`. As §2.3 says |
| Kill between writing and renaming `digest.txt.tmp` or `export.bin.tmp` | Starts by the lines, but no line says that the leftover is **overwritten**. An implementer who opens it "create new", tempting beside the plain-file rule, makes the directory unusable. Add the line |
| Killed `generate`, or mutated fixture with `base/` | Starts; leftovers are plain and replaced |

## The other points asked about

- **Step 9 and the engine.** Agreement is held by shared functions for two of six rows and by RUN-164 for the rest. 164 holds one direction only (B5) and exempts the sink that cannot be opened.
- **Killed and resumed runs** print the same: hashing again prints nothing and does not go through the probe, so no kill index moves. PROOF-045 holds. It does lengthen each life that ends by itself, which counts against the fixed limit of B-086, and may change what `measure` times.
- **Order of the end check.** A writer between two of its steps cannot alter a digest whose text is already made. The overclaim is B2, not the order.
- **Lock files.** PROOF-529 and "every file unchanged may leave an empty lock file" stay true but allow what 980 and 981 forbid; no contradiction, since both name their condition.
- **Codes 64 and 65** are used as the tables say, except in B4, B6, B8 and B9.
- **The ruled fork.** §2 says it: refused "after the stream has been made and before it is run; the stream stays, complete". PROOF-422 agrees. No line says that the stream stays.

## Non-blocking

1. §5.4, "in the engine's order": the engine compares both sink lengths before it opens either for writing. With `egress.bin` read-only and `dlq.bin` short it says `NC-E-SINK-SHORT`; the table and RUN-045 say `NC-E-IO`. The lines agree with each other, the sentence is wrong.
2. "A life makes the same check at its end" (§2.2) against PROOF-989, which exempts `--raw` and `--stop-at-epoch`. State the exceptions and why.
3. PROOF-983 must be tested with a *directory* named `epoch-1.img` that holds a file: a check of names alone deletes it.
4. PROOF-983, 985, 986 and 987 each join three or more conditions; a test can half pass them. A table in the design with one line per row would do.
5. No line requires `export.bin` to be written by rename; the design claims it for both files. If the engine's `savepoint export` guarantees it, cite that line.
6. The plain-file rule holds for `run` only. `generate` writes the same temporary files, and `compare`, `check`, `report` and `export` open the same names, so a FIFO at `epochs.tsv` can still hang those that read it. The §13.2 row on foreign files should say so.
7. "Two things cannot be judged so early" is not exhaustive: a kill run on a stream without barriers (PROOF-104) is refused after the stream exists too.
8. RUN-164 compares messages that contain paths, so its test must run the engine over the same directory after `start`, not over a copy.
9. RUN-165 needs a resumed run with dead letters on both sides of the resume point, or a `Written` without the restored offsets passes for the DLQ.
10. RUN-159, "treat it like any other", states no observable; say that `start` runs the directory with the same outputs.
11. Decisions table, "The new name is for what the system would open": "new" tells of the change; write `CARD-E-FILE-KIND`. Otherwise no narration, no measured number, no real party; ids are unique and in range.

## Forks

1. **Epoch ids in file names.** Is `images/epoch-007.img` or `epoch-0.img` a file "named `epoch-<epoch id>.img`"? Removed with the directory, or foreign.
2. **A kept image or a file of `base/` that is a symbolic link to a regular file** (986, 987: "regular file"). The engine leaf follows links for files that are only read; the proof leaf does not say which rule it means. Accepted, or `CARD-E-FILE-KIND`.
3. **`card-year export DIR --out DIR/digest.txt.tmp`.** §2.1 describes the temporary name; PROOF-573 refuses what §2.1 "names". 64, or written and later removed by `--fresh`.
4. **No valid image and changed files at once.** 988 ties the check to a digest that does not exist here, and "completes" now requires the check to have passed. Exit 1 by PROOF-426, or 65.

## Where I looked, and what I did not check

Hardest: restarts after a refusal, the window between `start` and the printed digest, the names in `compare.tmp/`, and each pair of lines that share an input. B1, B2 and B5 were traced through the code of the worktree by reading; no case was run. Not checked: whether the listed older tests still pass (one, in `src/run/start/tests.rs`, holds a linked sink to be a sink and a dangling one to be missing, which RUN-160 changes), the power model of §6.4, file systems other than the usual Linux ones, and the cost of the second pre-pass.
