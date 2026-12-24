# Test inspection: engine attack N13 (suite `card-year attack engine`)

Worktree `~/projects/nanocrick-pay-proof-attacks`, working tree against `ebcac58` (uncommitted): `edit.rs` +7 (stub),
`tests/proof-attacks.rs` +130/-16.

## Counts
- Lines in scope 5 (651, 652, 653, 407, 303): all cited by a test. New tests 6. Existing tests/tables extended: listed below.
- My one run of `--test proof-attacks`: 68 passed, 20 failed, 0 ignored; no compile error. This matches the author's report.
- **BLOCKING 2. Non-blocking 5. Forks 0.**

## BLOCKING

**B1. PROOF-652, "shall require the raw run to return **success** without that record in egress": no test requires the success.**
Wrong implementation that passes every test: the verdict `began_at(&end, moved)` and "the record is not in egress", without
`success(&end)`.
- `when_the_bare_engine_refuses_instead_...` uses `refuses`, whose `first_record` is `None`, so `began_at` alone fails it.
- `a_raw_run_that_is_wrong_in_the_one_fact_...` has only `resumed_elsewhere` and `whole_egress` for `n13-moved`.
- `n13_the_approval_a_moved_offset_jumps_over_...` reads the files and never looks at how the raw run ended.
This matters here: the author has not yet seen the real run return success. If it resumes and then fails, the clause can be
left out and all stays green.
Smallest fix: add the row `("n13-moved", "PROOF-652", other_error)` to `changes`. `other_error` keeps `first_record` and the
files, so only a check of success can fail it. Add `("n13-epoch", "PROOF-651", other_error)` too; there the digest comparison
makes the gap small, but nothing states it.

**B2. PROOF-652, "moved to directly after the next approved `AUTH_DECIDE`": an implementation that moves the offset by one record
of any kind passes.** The test's expectation itself is right (`next_approved(cursor) + 1`, from the oracle's prediction). But the
case chooses the epoch, and the choice the suite's other cases make (`epoch_with(Egress)`) falls where the two are equal.
Recomputed from the generated `short` (1358 records, 9 barriers, 458 `AUTH_DECIDE`, 419 of them approved):

| Epoch | Cursor | Next approved | Records jumped |
|---|---|---|---|
| 1 | 26 | 26 | 1 |
| 2 | 122 | 123 | 2 |
| 3 | 210 | 219 | 10 |
| 4 | 370 | 381 | 12 |
| **5 (`epoch_with`: index 9/2 = 4)** | **604** | **604** | **1** |
| 6 | 803 | 813 | 11 |
| 7 | 1087 | 1107 | 21 |
| 8 | 1239 | 1245 | 7 |

At epoch 5, `cursor + 1` and the right offset are both 605. The delivered attack would still be a correct one on this stream;
what is missing is a test that tells the two apart.
Smallest fix: in the N13 arm of `prepared`, for `n13-moved`, `assert!(next_approved(cursor) > cursor)`. The case must then take
an epoch such as 6 (cursor 803, offset 814), where `cursor + 1` fails.
*Declined records:* after no barrier of `short` does a declined `AUTH_DECIDE` come before the next approved one, so "after the next
`AUTH_DECIDE`, approved or not" passes at every epoch, and no choice of epoch can change that. If this is to fail as well, make
the choice a function of its own and call it from a position that is no barrier: from 653 on (653, 657, 659, 663, 667, 669 and
671 are declined) it must return the first position of `prediction.egress` at or after 653.

## NON-BLOCKING
1. **407, stale words in B-012.** The test looks for `engine attack N13` and both commands anywhere in the entry. The present
   sentences "no repository command shows this" and "there is none yet" could stay beside them. Add an assertion that they are
   gone, or look in the `Reproduce` field only.
2. **303 cited for the number of cases.** The line is about the base (`short`, `hostile-short`), not a count.
   `the_attacks_start_from_short_...` exercises it for both N13 cases. `the_suite_has_32_cases_...` tests no requirement line; it
   is a harmless pin (an older test cites 303 the same way).
3. **651, record 0.** The tampered start is record 1 only. `first_record: Some(0)` is the wrong start the line is about; a row
   with it would say so. An exact comparison with the cursor, as N5 and N12 make, already passes and fails rightly.
4. **`ENGINE_BREAKS`** is in `evidence.rs` (another lane): length 9 to 10. `nine()` and its comment in
   `tests/proof-evidence/evidence.rs` follow the array but keep the old number in their words.
5. Comments that still say N12 is the last: `engine_attacks.rs` line 2, `cases.rs` line 31.

## The points of the dispatch
- **651, really resumed?** Yes. The observable is `RawEnd.first_record`, the last `seek` target before the first pull (`First` in
  `sides.rs`). For an image of epoch 0 `check_ingress` makes exactly one seek, to the image's offset; a start from nothing seeks to
  0. `resumed_elsewhere` (outputs right, start wrong) must fail 651. Egress, DLQ and slots: the digest covers all three, and
  `outputs_that_are_not_...` must fail 651.
- **652, absence.** On the bytes of egress, by (`sequence_id`, `timestamp_ns`, `domain_id`): once in a sound run, never in the raw
  one. The key is unique in `short`. `whole_egress` must fail 652, so a verdict that compares whole records (never equal,
  since egress has another status and CRC) is caught. "Next approved" comes from the oracle crate, not the code under test, and the
  sound bare run confirms it.
- **653.** Exit (0, 1, 74 fail), code name (another or none fails), and all files: `refusal` compares a snapshot of every file,
  subdirectories included. Tampering with egress, DLQ, ingress, manifest, `epochs.tsv`, an image, a new file, and removing the
  image must each fail, for both cases. A new empty lock file is allowed, as for N1, N6 and N12.
- **The edit.** `forged` puts back bytes 32-47 and 124-127 and requires the rest to equal the good image; `validate_bytes` checks
  the CRC. `prepared` checks, for both halves, that the older image is gone, the newer one is the forged one, and no other file changed.
- **407.** Fails for another attack, a missing command, another class, or a missing row in `ENGINE_BREAKS`.

## Existing tests changed (check 9)
All additive; none accepts more than before. `HALVES` 23 to 25, `REFUSALS` 9 to 11, `entry` (+B-012), `prepared` (`n13` in the
list of cases that sort the images, one new arm), rows in `a_refusal_that_removed_...`, `outputs_that_are_not_...`,
`a_raw_run_that_is_wrong_...` (plus the `stale` check for N13), 46 to 49 assertions with one more pair of required breaks, N1..N12 to
N1..N13. The other edits are `@spec` lists. The 30 existing cases, their texts and their counts are untouched in `src/`, and `floors()`
still compares counts exactly. The suite's streams are of version 1 only (design §13), so check 10 does not apply.

## Failing now, for the right reason
19 fail on a missing case, row or text, 1 on `todo!("N13")`. In the table-driven tests the N13 rows stand last or near it, so
older rows ran before the failure.

## Recomputed
Header offsets 32, 40, 124 (ABI layout tests); assertions 46 + 3; cases 30 + 2; the table above; egress = 419 approvals, all kind 2.

## Not checked
That the real raw run of `n13-moved` returns success (no code yet; nothing else may be run here); whether the probe the suite uses
accepts an image of epoch 0 (only `the_suite_engine_passes_...` and the command test will show it); `evidence.rs` once changed.
