# Inspection B, lane io-errors (documents `c8ca8f8`, tests `facb595`)
## Counts
- 31 lines in scope (935-954, 1110-1119, 407); each is cited by at least one test. BLOCKING 2. NON-BLOCKING 7. FORKS 2.
- Run `cargo test -p nc-gym-card --test 'proof-errors*'`: compiles; 54 failed (53 `todo!()`, 1 "the entry B-072" missing from
  `BREAKS.md`), 2 passed, 2 ignored (scale release, scale long). The 2 that pass test finished things: the suite list, the design table.
- Inspection A: all 11 blocking findings are closed in the documents; B4 and B5 are not fully held by tests (below).
## BLOCKING
- **B1. "exactly" of 1118 has no test for too much loss.** Line: "the restart fails with `NC-E-SAVEPOINT-INVALID` after *exactly* the
  cuts that follow the first `sync_data` and the header write ..., and the restart after every other cut finishes". The doubles of
  `unsynced.rs` give no loss (`WritesAnew`, `Syncs` on the kill, `Forgives`), another resume epoch (`TakesOlder`) or wrong outputs of a
  restart that finished (`Spoils`). None loses at a third cut, at only one of the two, or with another error code.
  Wrong implementation that passes: "both named cuts refuse, and every restart that finishes has right outputs". Behind it hides an
  engine that also loses its images elsewhere, for instance one that leaves out the closing sync: still `shows B-072`, still green.
  Fix: three doubles, each required to give `[LOSES]`: a second run whose storage reports the closing `sync_data` of its first commit as
  done without doing it; a restart that answers `NC-E-SAVEPOINT-INVALID` after every cut; one that refuses with another code.
- **B2. Checks that are tested alone and never through the suite (950, 1114, 1113, 935, 951).** 950, 1113 and 1114 say "the suite
  shall fail" and 1110 "require that the suite fails", but:
  - `run_gaps` (950, 1114) is called directly only. `a_restarted_run_without_a_tail_in_one_of_the_sinks_fails_the_suite` and
    `calls_that_differ_between_partitions_..._fail_the_suite` never call `suite_failures`. A suite that never calls `run_gaps` passes all.
  - The missing payment (1113) goes to `stream_gaps` only; `suite_failures` is handed only the missing dead letter.
  - No test sees that `errors()` runs `hostile-short-v2` (935), or its two limit cases (951): `streams()` is tested alone, the report
    test looks for no v2 text, and `run_limit_case` is called with `hostile-short` only. An `errors()` over one stream passes.
  Fix: hand the spoiled references and a payment count of 0 to `suite_failures`; require of the fast report `hostile-short-v2`'s
  oracle and limit cases (or its number of cases).
## The known break, B-072
- **What is excused.** Two case ids only, `hostile-short:unsynced-image:failed-sync` and `:kill`. The sweep has no exception: none of
  its cases cuts the power, so none can meet B-072. The condition is 1118, inside the case; every other assertion stays in force.
- **Can another defect hide?** By the line, hardly: the two cuts are fixed and all others must finish rightly. By the tests, yes: B1.
- **The day of the repair.** The case fails, the suite exits 1 and prints `does not show B-072`. Tested with `WritesAnew` (both red)
  and `Syncs` (only the kill red). But the same words follow any other failure: see fork F1.
## Is each planted defect of the table caught by its named check?
- Yes, by reading: `reports-the-error` (2), `no-hang`, `no-panic`, `no-call-after`, `counted-output-synced` (3), `resumes-from-predicted` (2),
  `restart-finishes`, `outputs-equal`, `invariants`, `oracle-agrees`, `limit-fails` (2), `limit-recovers`, `adapter-passes-on`,
  `loses-both-images` (4). Each is required by name; six of them as the only failure.
- Row "The counts": a short list, an error never returned and a dead letter missing are caught; a missing payment, a missing tail and
  the three faults of the calls only in the helper (B2).
- These are predictions: all code behind them is `todo!()`.
## NON-BLOCKING
1. **A third way into the loss is not attacked, and request 4 does not repair it.** From the code and the model, not run: the `sync_dir` of a
   *creation* (epoch 1 or 2, `savepoint.rs:961`) fails without effect. The next run sees the image and resumes. In the model the name
   never becomes durable (940, and `files.rs` tests it for `sync_dir`); a commit in place never syncs the directory. When the other
   image is overwritten in place, a cut before its closing sync leaves no image, and again at every second commit. A first commit
   through a temporary file (§16 request 4) gives that one image a durable name, not the other. §6.6 says "Two ways lead there". The
   dispatch describes B-072 as a failed *directory* sync; the documents say the closing `sync_data`. Decide before `BREAKS.md` is written:
   add the case, or state it as not attacked in §13.2 and correct request 4.
2. **407:** `ENGINE_BREAKS` in `src/proof/evidence.rs` still has 10 entries; nothing requires "an unsynced image trusted at a restore" there,
   so `missing_breaks` will not miss the entry. N13 has such a test (`proof-core/versions.rs`). The lane's own test does check B-072.
3. **954, 1111:** no test looks at *which* commit the first run was stopped in; any later commit in place would pass. Let `Noting` read the
   newest image the second run finds and require the third epoch.
4. **1119:** no test sees the line in the report of a suite that failed, only from `shows()`.
5. **946:** "from record 0 if there was none": the prediction is tested (position 0), no `run_case` of a failure before the first image.
6. **1114:** the tail test cuts whole sinks to the counted length; the "part of a fourth" record of §6.6 is not tested.
7. **945:** "the header's counts" differing from the reference has no double; only lost bytes have.
## FORKS
- **F1 (1119).** `does not show B-072` whenever the case failed (the line, and the tests), or only when the images were not lost? Input:
  an engine that loses its images at three cuts prints `does not show B-072`, though it shows more than that. A reader takes a new defect for
  the repair. The two could be told apart by the failure's detail, which no test requires.
- **F2 (1118).** Is the case after a partial repair (kill red, failed sync green) one open break or two? `BREAKS.md` has one entry and one status.
## Inspection A, one line each
B1 closed (1119, 407). B2 closed (954 names stream, scale, commit, partitions). B3 closed (940; §6.6 and §16 say what a sync repairs).
B4 closed in the line (1118), test gap B1 above. B5 closed by 1110, test gap B2 above. B6 closed (939, 942, number in the text; tested, 7
against 71). B7 closed (949, two splits summed; tested). B8 closed (1116, 21 kinds). B9 closed (§6.6 gives values; tested). B10 closed (1113,
1114). B11 closed (1112; tested with bounds).
## Recomputed and found right
`n + n/4` parity for n = 0..9; partition `n mod 4`; the kinds, 13 of storage; half of 3 records = 192 bytes, of 7 = 3; the predicted position
table; the limits for the pushes in `real.rs`; the commit order in `savepoint.rs` against the two losing cuts.
## Not checked
No scale beyond fast; no other test target, so `proof-core` and `proof-evidence` (changed for the ten suites) were not run; `/dev/full`
and `ulimit` on this kernel; whether the fast tier stays short enough.
