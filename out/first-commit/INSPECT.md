(verdict pending; notes in progress)

# Notes
- Read engine diff savepoint.rs 18e4c5e..HEAD: every path to commit_in_place needs leaves[target]=Some; no hole found on reading.
- MISHAP (mine): a clone command failed and the copy after it put 4 test files + 1 line of tests/common/mod.rs into /home/julian/Projects/nanocrick (main checkout) and built there, 23:27:54. Undone 23:30: files removed, mod.rs back to HEAD, target/ (created by that build) removed; git status clean.
- Plants P1-P6 (predictor), E1-E6 (engine), env NC_PLANT, in scratch clone insp-fc/x.
- Candidate blocking: MERGE-MESSAGE.md (and CHANGELOG) do not say (a) that a reader holding B.x open/mapped over a restart of the writer now stays on the old image and must reopen by path; (b) nanocrick-dst consumers: Trigger::Point in-place points (PayloadPartial/HeaderWritten/Synced) never fire in the first commit of a restarted run, op indices shift (11 calls -> 9), order_violations reports a new kind. Probe zz_reader to measure (a).
- Non-blocking so far: core-design.md:17 still "each written dirty page by dirty page"; crates/nanocrick/README.md "local journaling file systems" wider than the table; flush-disabling mount options (nobarrier) not named in 5.1; 486 in-place expectation repeats predictor formula.
- Gate logs agree with FOR-INSPECTOR table (counts re-summed). cargo doc -D broken_intra_doc_links: ok with and without default features.
- Card-year follow-up: nothing contradicts the engine.
- Runs queued behind the machine lock from 23:3x (run1.sh in scratch insp-fc).
