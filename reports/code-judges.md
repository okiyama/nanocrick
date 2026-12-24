Lines: 133 as written, 3 differ, 0 not found (of 136). Findings: 3 BLOCKING, 8 NON-BLOCKING, 1 FORK; 9 shown, 3 suspected (N6 to N8).

# Code inspection: `judges` at `e6aaa82`

Scope counted: PROOF Digest 12; 070; Invariants 36 (174-203, 465, 466, 545, 554, 558, 559); Interface of the oracle 14 (read at its public surface only, not run); Comparison 36 (216-236, 469-477, 561-566); 533-538; 130-135; and RULES-INV-001 to 024 and 029.
Paths are under `gym/card-year/src/proof/`. Scripts are in `~/projects/card-year-run/scratch/code-judges/attack/`; each takes the clean binary `attack/card-ok` and runs from that directory. They start from `run-short` (9 barriers), `run-slice` (32) and `run-hs` (hostile-short, 8), made as the dispatch says.

## Can tonight's sentences be true while the pipeline is wrong?

- **"January equals the oracle at all 32 barriers": I found no way to make it pass on a difference in what it compares**: every byte of every slot, both sinks over their whole length, the three offsets of each `epoch` line, and the image's root against that line. It does not cover the image header (N2). An error in the rules text, or one both programs read the same way, stays invisible by design.
- **"The year equals at its last barrier"** says nothing about the 366 barriers before it.
- **"22 checks clean at 367 barriers" is stronger than what `run --check-invariants` establishes.** V18 needs an earlier image, so it cannot have been evaluated at the first barrier; if the run was ever resumed, it was not evaluated at the first commit after each resume either (B2). The output says neither (B1). Several wrong pipelines also pass all 22 (table below).

## BLOCKING

**B1. `run --check-invariants` discards what was skipped and prints the epoch as checked.** `probe.rs:616-641` returns `report.violations` only; `evaluated` and `skipped` are dropped, and `probe.rs:489` counts the epoch. Lines PROOF-188 and PROOF-558 (differ).
Shown: `card-ok run --fixture hostile-short --dir whs --check-invariants` prints `checked    8 of 8 epochs` and nothing about skips. `card-ok check whs` on the same run names `recon_breaks`, `ticks_ignored` and `approval_flags` as skipped. By reading, the same path is silent when V14-V16 are skipped (unclean barrier, or cursor on no barrier) and when V18 is.
If the authors read "its output" in PROOF-188 as `card-year check` alone, the line needs to say so, and the line `checked` still claims too much.
Smallest fix: keep evaluated and skipped counts per invariant in `Observed` and print each invariant evaluated at fewer than `E` epochs.

**B2. V18 is not evaluated between the epoch a life resumed from and the first epoch it commits.** `probe.rs:637` takes `previous` only from memory; a new process starts with `None` (`probe.rs:660`), although the other savepoint file, and `images/` when kept, hold the earlier image. Line PROOF-185 (differs). This is the transition the resilience claim is about. By reading, it also holds for each resumed life of the killed case of `attack invariants`, whose judge (`check.rs:559`) counts epochs, not invariants.
Shown: `python3 v18.py 'finish@3/b64/r16/v0+0,0,0x0000000000000000'`. It stops a life at epoch 5, marks a statement as cut in that image and reseals it, then resumes with `run --check-invariants --keep-images all`. The run reports no violation (exit 2, only because 4 of 9 epochs were checked). `check epoch-6.img --previous epoch-5.img` on the images that same run kept: exit 1, `violations 7`, all V18 at slot 53.
Smallest fix: when `previous` is `None`, load the latest earlier image from `images/` or the other savepoint file, as `check_dir` does.

**B3. `check DIR` and `report DIR` pass over a damaged newest savepoint without a word.** `image.rs:57` skips an invalid file; `check_cmd.rs:149` and `report_cmd.rs:22` then use the older one. No line covers it; it is a pass on a final state that was not checked.
Shown: `python3 inval.py`. In a finished run without `images/`, the newer savepoint file (epoch 9) was emptied, cut, lengthened, or given a wrong header CRC, root, leaf or slot byte. In all nine cases `check` prints `epoch 8 ... violations 0`, exit 0, although `epochs.tsv` records epoch 9; `report summary` prints the figures of epoch 8, exit 0, and names no epoch.
Smallest fix: name the invalid file in both outputs; in `check`, do not exit 0 when the judged epoch is below the greatest in `epochs.tsv`.

## FORK

**F1. PROOF-222, "an image that was not kept".** Reading 1: no file of that epoch exists. Reading 2: no usable one does. The code took 2 for the savepoint pair (`compare_cmd.rs:123-137`): a torn `sp.a` or `sp.b` is ignored and the pipeline is run again. A torn file in `images/` is a failure (PROOF-476).
Shown (`plants.py`, `inval.py`): without `images/` and with both savepoint files torn or deleted, `compare` exits 0 with "epochs compared: 9". The verdict about the committed state is still sound, because the new image's root must equal the run's `epoch` line. But nothing says that the judged bytes were made just now and that the run's own files are unusable.

## NON-BLOCKING

- **N1. An image whose cursor names no barrier loses V14-V16 and still exits 0** (`check_cmd.rs:54`). Shown (`inval.py`): `open_to_buy` one cent high gives V14, exit 1; the same image with `ingress_record_offset` + 1 gives exit 0 and "nothing says whether the barrier is clean". Fix: in a run directory, a cursor or epoch id that is not a barrier of the ingress is a failed check. Epoch id 2^64-1 also passes.
- **N2. `compare` never reads the image header's offsets or `barrier_timestamp_ns`, nor the `header` field of `epochs.tsv`.** Shown (`plants.py`): a kept image resealed with other offsets and timestamp 0, and an `epochs.tsv` with every `header` zeroed, both exit 0. An engine that committed a wrong offset would be caught through its `epoch` line; a wrong timestamp by neither judge. Fix: compare the image's first 128 bytes with the line's `header`, and the timestamp with the CHECKPOINT's.
- **N3. An epoch whose image was unreadable is listed under "epochs compared"** (`compare.rs:346`, pushed before the comparison). Shown; exit 1 is right.
- **N4. One missing image makes `compare --epochs all` remake all of them** (`compare_cmd.rs:132`). Shown on the slice: 551 MB in `compare.tmp`, 12.5 s against 3.1 s. For the year, 367 x 132 MB is about 48 GB inside the run directory. Fix: ask only for the missing epochs.
- **N5. `proof-design.md` §13.2 names two defects the invariants cannot see; there are more** (tables below). A statement cut a day late and a credit limit exceeded by 1,000.00 belong there, since R5 cites §8.
- **N6 (suspected, read only).** `compare.tmp` is not in the file table of §2.1; a `compare` killed midway leaves it, and `run --fresh` does not remove it.
- **N7 (suspected, read only).** The oracle gets `RUN_TAG` from the engine side's own function (`predict.rs:44`), so an error in deriving the tag is shared by both sides and by `check_belongs`.
- **N8 (suspected, not measured).** `judge_images` (`check.rs:610`) holds every kept image at once, harmless for today's suites. The probe reads the whole egress file at every barrier. `check_cmd.rs:62` searches a list for each V18 violation, quadratic when `--previous` gives many.

## (a) Planted differences, `compare DIR --epochs all` (`plants.py`)

| Plant | Exit | Reported |
|---|---|---|
| slot byte in image 5, raw / resealed | 1 / 1 | `Leaf(0)`, file named / epoch 5, slot 300, `request_amount` |
| image 5 replaced by 4, plain / relabelled | 1 / 1 | wrong epoch / WORLD `last_settle_ns` |
| image 5 removed; also its root changed in `epochs.tsv` | 0; 1 | remade; `state_root` |
| egress: byte flipped, 1 byte short, 5 or 128 bytes extra, emptied | 1 | the record index |
| egress file removed | 66 | file named |
| a dead letter added to an empty file | 1 | record 0 |
| `epochs.tsv`: root or egress offset of epoch 5 | 1 | that epoch |
| `epochs.tsv`: `header` field, or the mark `closed`/`restored` | 0 | nothing (N2; the mark is exempt by line) |
| `epochs.tsv`: last or middle line gone, last LF gone, emptied, removed | 2 | each missing epoch named |

No epoch was skipped and counted. With both sinks empty the oracle's must be empty too. In 60 random changes to the sinks and `epochs.tsv` (`fuzz.py`) none passed.

**Defects planted in the pipeline** (`defects.py`, `run_defects.sh`; oracle untouched). `compare` found all nine on `short` and on the slice, naming epoch and field; exit 1 each time. With no defect both judges pass.

| Defect | First difference on the slice | Invariants |
|---|---|---|
| posted one cent low (approval and ledger) | epoch 2, `open_to_buy` | V9 |
| ledger one cent high | epoch 2, `open_to_buy` | V2 |
| statement cut one day late | epoch 2, `cycles_closed` | **silent** |
| due date one month late | epoch 2, `due_day` | silent (known) |
| decline code 2 stored as 3 | epoch 2, `response` | silent (known) |
| limit exceeded by up to 1,000.00 | epoch 2, `open_to_buy` | **silent on `short`**, `approval_flags` on the slice; `run`'s expected egress count fails on both |
| `purchase_count` one high | epoch 2, `purchase_count` | silent (known) |
| `settled_s` not updated on posting | epoch 3, `settled_s` | **silent** |
| merchant stored wrong | epoch 2, `merchant` | **silent** |

## (b) Corruptions of one field (`sweep.py`: 1,092 on `short`, more on `run-hs`)

Each of V1 to V18, INV-029 and the three well-formed checks was reported, exit 1, for at least one single-field change. What passes all of `check DIR`:

- APPROVAL: `mcc`, `merchant`, `request_s`, `clearing_s`, `settled_s`, any value; `request_amount` unless `OPEN` or `OVER_CLEARED`; `clearing_amount` while nothing is posted; undefined bits of `legs`, and bit 0 on a `CLEARED` approval; one decline code for another, undefined codes included. In a mutated stream also undefined `flags` bits, `OVER_CLEARED` removed, and `NO_APPROVAL` added or removed on a `CLEARED` approval.
- AUTH `status`, any value. LEDGER `cycle_purchase_count`. WORLD `windows_settled`, `last_settle_ns` within the same day, `run_tag` 0 (announced); in a mutated stream `ticks_ignored` and `recon_breaks`.
- Header: ingress offset (N1), DLQ offset, `barrier_timestamp_ns`, `slab_write_offset`.
- An undefined `state` is caught by V18, so it passes only where there is no earlier image (shown: state 77, exit 0).

`compare` finds every slot field, since it compares bytes; I ran it for 13 of them (`silentcmp.py`) and each was named. It finds none of the header fields (N2).

## (c) Invalid inputs (`inval.py`)

| Image | `check` / `report` on the file | `compare`, kept image |
|---|---|---|
| empty, cut, too long, wrong CRC, root, leaf or slot byte | 65 `NC-E-SAVEPOINT-INVALID` | 1, file named |
| other slot count, profile or run tag, sealed | 65 `CARD-E-IMAGE-FOREIGN` | 65 |
| no run tag | 0, announced | 1, `run_tag` |

Both savepoint files invalid: `check` and `report` 65. Both holding one epoch: 70. `DIR` with one damaged file: B3. A debug build over 150 random sealed images (`fuzz.py`) did not panic in `check`, `report` or `compare`.

## (d) Digest

Unambiguous: a fixed 29-byte prefix, then each part preceded by its length as `u64`, in fixed order, so two different triples cannot give the same hash input. Recomputed independently for `run-hs`; equal.

## (e) Predicted survivor

It is in `schedule.rs:234`, not `predict.rs`, which only builds the barrier list. It takes the plan, the evidence, the previous survivor and the reference run's `epoch` lines, and is given no directory, so it cannot read the files it predicts.
Shown (`surv.py`, `surv2.py`): I killed lives at every call of the commits of epochs 1 to 4 (creation, cached and rewrite) and at 12 cut points of the header write, and read the disk with my own validator. In every case where the kill landed as planned the prediction was right. 36 cases of `surv.py` print MISMATCH: my plan put a cut on a call that writes nothing, and the parent rightly refused them as not landed. `surv2.py` repeats the header cuts at the right call: 60 cases, 0 mismatches.

## (f) Memory and time

The oracle runs once over the stream, and one image is held at a time. On the slice, `compare --epochs all` peaked at 84 MB and took 3.1 s; the last barrier alone, 83 MB and 1.3 s; `check` 69 MB. The ingress and both sinks are held whole. The year was not run.

## Annotations and house rules

Every id cited in the files read exists. No `unsafe`, hash map, float, clock or environment access in the nine source files in scope.

## Where I looked hardest, and what I did not check

Hardest: which bytes `compare` trusts, what `check` skips, the first commit after a resume. Not checked: the year itself; the oracle's rules logic and its own tests; the suites `attack invariants` and `attack oracle` as whole runs; kills in the restore, sink and tick classes; real power loss. I did not run the existing tests. The lines about `run` (190-196, 070) were read, and exercised only as described above.
