# Inspection C, lane io-errors (code, head `d96a4bd`)

Lines in scope 31: 31 as written, 0 differ, 0 not found (by reading; the runs below cover them at `fast` and `release`).
BLOCKING 0. NON-BLOCKING 4. FORK 0. Shown 1, by reading 3.

## BLOCKING
None. The two blocking findings of inspection B are closed:
- B1: `tests/proof-errors/unsynced.rs` now hands in a loss at a third cut, one cut fewer, every cut, and another code; each must be an
  ordinary failure with neither B-072 text. `run_unsynced` compares the set of losing cuts for equality.
- B2: missing payment, missing tail and all faults of the calls go through `suite_failures`; the oracle and both limit cases of
  `hostile-short-v2` are run through `errors()`.

## NON-BLOCKING
1. **Shown: a second way to lose output after an injected error, not in B-072, that the suite passes.** `create_sinks`
   (`src/run/sinks.rs`) creates both sinks and then calls `sync_dir`. When that first `sync_dir` fails without effect (`io` or `full`),
   the run ends rightly. The next run finds both names, creates nothing, and its `sync_dir` reports success; by PROOF-940 the names are never
   durable. It commits epochs that count records in both sinks and ends with the right digest. A power cut after the *finished* run leaves
   valid images and no sinks: the restart refuses with `NC-E-SINK-SHORT` (through the seams; `start` has its own check for a missing sink
   before that).
   Case ids: `hostile-short:from-0:6:sync-dir:{io,full}:works-again:3`. Both pass, because `counted-output-synced` looks at the first
   run only, and 947 at what a program sees.
   Test: `the_next_run_leaves_durable_outputs` in the scratch copy (`gym/card-year/tests/zz-inspect-errors.rs`): the 1,305 fast cases of
   `hostile-short`, with a look at the durable content after the next run and one cut at its end. These two cases fail it, no other does.
   No line is broken, but §13.2 (R2) names B-072 as the only loss of this kind. It rests on the model's rule for a failed directory sync,
   as the third B-072 case does; no real file system was tried.
   Smallest fix: an entry in `BREAKS.md` and a sentence in §13.2. Better also: `judge_counted` on the files after the next run, with these
   two cases stated as the known break.
2. **Model against Linux.** After a failed sync, a later write makes only its own bytes durable. Linux writes whole pages, so a later append to
   the same page would carry the lost bytes along. The model is the stricter one (it can report a loss that would not happen, not hide one).
   §6.6 could say so.
3. `judged_case` takes empty files when the case's run is not in the reference (`map_or_else(Files::new, ..)`). Not reachable from
   `errors()`; an error would be safer than a silent default.
4. The requirement lines are still `[ ]`; they need marking at the merge.

## What was tried
- **Swallowed errors.** A test-only engine that swallows every error of one kind of call (a failed `open` is made again), for all 21 kinds, up to
  about 36 cases of each, every error and both continuations over the sample: none passes the suite's judges.
  My first run showed 10 `open-read` cases as not caught. That was a fault of the probe: it also repeated opens of files that do not
  exist, which moved the call numbers. Corrected, 0.
- **An engine that swallows the error, goes on and reports it at the end** passes in some cases, mostly where the storage keeps failing or the
  failed call is one of a sink. The sampled ids I read are cases where no storage call follows; the design states that calls of a sink
  after the failure are not judged (§13.2). I did not go through every one.
- **An error that is never reached** fails three ways: `reports-the-error`, the missing required checks, and the split counts.
- **A run that ignored the error and printed a digest** cannot pass `limit-fails` (exit 74, no digest printed, no `digest.txt`).

## The lane's numbers (release build)
- `attack errors --scale fast`: exit 0, 2,582 injected + 15 others = 2,597. `--scale release`: exit 0, 10,056 + 17 = 10,073. 0 failed.
  All three cases print `shows B-072`.
- `long` was **not run**. 40,241 follows from the plan (4 x 10,056 + 17); "0 failed" there is the lane's word.
- `cargo test --release --test proof-errors`: 58 passed, 1 failed (`breaks_md_names_every_case_of_b_072_in_its_entry`, the one that waits
  for `io-errors-breaks.md`), 2 ignored (scales release and long).
- `reports/io-errors-breaks.md` agrees with the code and holds the three ids and the text the test asks for.

## Looked hardest at / not checked
Hardest: `files.rs` (fate of a call, failed syncs, names), `judge.rs`, `unsynced.rs`, and what the next run leaves durable.
Not checked: scale `long`; a debug build; the other test targets changed by the lane (`proof-evidence`); finding 1 on `hostile-short-v2` or on
real files; B-072 on a real file system.
Scratch copy: `target/` deleted, the added test and logs (`run*.log`, `suite-*.log`) kept.
