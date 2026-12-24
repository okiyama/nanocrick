# Inspection of the code of lane `attacks-v2` (`cc/m-attacks-v2`, `eb1226f`)

Counts: 28 lines (20 new, 8 reworded): 26 as written, 2 differ (P-918, P-1126, both by B1), 0 not found. **1 BLOCKING, 2 NON-BLOCKING, 1 FORK.** 1 finding shown, 2 by reading. P-1134 was read for the `external` rows and the bare-engine rows; for its guard and oracle rows I rely on the tests' inspection.

## BLOCKING

**B1 (shown). A sound run fails when a waiting life finishes and thereby supplies the last missing check.** `gym/card-year/src/proof/external.rs`, `Driver::finish` (`note_life(&before, &after, false)`) and the waiting loop of `planned_kills`; P-918, P-1126, P-1129.

- Path: a waiting life starts from the last epoch, compares its resume point, commits nothing and exits 0. That comparison can be the one that was missing. `kill` then empties the directory and sets `survivor` to `None`, and the loop ends because `short()` is empty.
- `finish` then runs a life that follows no kill. It calls `note_life` without the guard `survivor.is_some()` that `kill` has, so a resume point and a first epoch become due. `judge_life` compares neither without a survivor. The run fails as "skipped".
- P-918 counts landed kills and P-1126 "lives after a landed kill". This life is neither, so the failure contradicts both lines.
- Test: `insp_a_waiting_life_that_finishes_and_supplies_the_last_missing_check` in the scratch copy: `run(&[Commits(6), Commits(0), Commits(0), BeforeRestore x 7], Fault::None)`, a script with no fault. Output:
  - `dense-1: resumed at the survivor: skipped, evaluated 3 of 4 times`
  - `dense-1: the first epoch committed follows the survivor: skipped, evaluated 0 of 1 times`
- Command: `cargo test --manifest-path gym/card-year/Cargo.toml --test proof-evidence insp_ -- --nocapture`
- Shown with scripted lives. I did not meet it over real processes.
- Smallest fix: in `finish`, call `note_life` only if `self.survivor.is_some()`. Tried in the scratch copy: 52 of 52 scripted and process tests of `external` pass, my probe included (the real-process suite tests were left out of that run). F1 bears on the choice of fix. Add the script above as a test.

## NON-BLOCKING

- **N1 (by reading).** `Processes::kill_after_first_commit`: when `try_wait` itself fails, `?` returns without killing the life. The other two error paths kill it and collect it. Fix: the same on this path.
- **N2 (by reading).** The same function adds up its 1 ms pauses instead of reading time, and each turn also reads and parses `epochs.tsv`. The real limit is therefore longer than the "within N s" of its message. Fix: word the message as a sum of pauses.

## FORK

- **F1. P-367, "When the last kill ... has landed, ... one further life".** After B1's path the last landed kill was followed by the waiting life that finished by itself, and the directory was emptied. (a) Any later life will do: the finishing life starts from nothing, and its digest says nothing about a resume. The code does this. (b) The finishing life has to resume after a landed kill: the loop must go on while `survivor` is `None`. P-1129 allows waiting kills only while a number is short, so (b) needs a word there.

## The two blocking findings of the tests' inspection

- **B1 (short of resume points alone): closed.** `a_run_over_few_epochs_that_is_short_of_resume_points_alone_waits_for_them_and_fails_by_name_without_them` uses the proposed script (3 waits), and `DiesWaiting` for P-1130, which must name `RESUME_POINT`.
- **B2 (DLQ and egress): closed.** `dead_letter_more` for all five cases, `egress_less` for `n13-repeat`, and the row in section 14.1. The judge compares both sinks byte for byte (`same_sinks`), and `n8-payment` compares both lengths with the header.

## What the dispatch asked to look at hardest

- **Payments really exercised: yes, by reading.** `n13-skip` reads next number, waiting and credited amounts, every statement's payments and the past-due flag. `n4-payment` reads the ledger the payment went to, after requiring that the undisturbed run credited it. `n8-payment` reads number, waiting amount and the statement's payments. `n1-payment` compares ledgers and statements as whole ranges without the WORLD slot, and the oracle holds every slot to the mixed stream. `n13-repeat` compares all slots; its script twin shows a double credit is caught.
- **A kill counted for something it did not hit: not found.** Landed is read from signal 9 of the collected child; a header is due and compared only when a valid image is on disk; a first epoch must be a `closed` line of that very life.
- **`due` against the checks:** it comes from endings, images and lines of `epochs.tsv`, apart from the comparisons, except for headers, where both follow from the same `on_disk` result.
- **The waiting path over real processes (shown):** `insp_waiting_kills_over_real_processes` replaces every planned delay by 0, so that all 10 planned kills come early, and leaves the rest to real `card-year run` processes. 5 runs each over `dense`, `payments` and `calendar`: 15 of 15 passed, each with 10 planned and 5 waiting kills landed. Over `dense` each run also met a waiting life that had finished (16 draws) and went on correctly; there a number was still short, so B1 did not arise.
- **Swallowed failures: not found.** Errors of a life, an image, `epochs.tsv` or a clearing end the run as a failure. A stream without its uninterrupted run fails each of its cases.
- **Foreign processes: not found.** Each life has a process group of its own, and the signal is sent before the child is collected.

## The lane's claims

- **`engine`, 38 cases: confirmed.** My run of the unmodified debug binary at `fast`: 38 passed, 0 failed, exit 0. The evaluations of P-920 to P-923 are 1 each with floor 1, P-330 is 12 of 12, P-653 is 4 of 4.
- **`external`, 15 cases with 100 of 100 kills: NOT confirmed.** My run was cut off by my own limit of 420 s (which included a wait for a slot) on a loaded machine, in the fifth of 15 cases, and printed no report. The directories of `hostile-1`, `hostile-2`, `dense-1` and `dense-2` were gone, which the suite does only for a run that passed. The other 11 cases, the total of kills and the evaluations by rules version were not seen by me.
- **Floors by rules version: right by reading.** 4 and 6 runs give 12 and 18, 20 and 30, and without `dense` 6 and 18; the sums are 30, 50 and 24, as in `scale.rs`. They are computed from the plan, so a missing run leaves its number missing, and only runs with planned kills count.

## Not checked

`release` and `long`; a slow disk; the full `proof-attacks` test target; the figures of the payment cases, which I took from section 9.3 and the tests. Only the scratch copy was changed (the fix of B1 and two tests).
