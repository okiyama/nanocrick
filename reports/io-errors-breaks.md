## B-072 A kill or a failed sync just before the end of a commit, then a loss of power in the next run, leaves no valid savepoint

- Class: engine
- Status: open (a repair is proposed on the branch `cc/m-prop-first-commit`). `attack errors` requires the loss in
  three cases, each judged alone; a repair turns its case red
- Claim: R2, as far as a loss of power is meant; every claim about `kill -9` alone holds
- Found by: two readers of the engine independently, revision `96926b4`; the third case by the inspector of
  `attack errors` and by the proposal for the engine, independently
- Reproduce: three cases, on files in memory that forget at a power cut what was not synced; no machine lost its power
  `cargo run --release -p nc-gym-card --bin card-year -- attack errors --case hostile-short:unsynced-image:failed-sync`
  prints `hostile-short:unsynced-image:failed-sync: shows B-072 of BREAKS.md`. The closing `sync_data` of the first commit
  in place, that of the third epoch, fails and the run ends with `NC-E-IO`, exit 74. A second run on storage that works
  resumes from the third epoch, and the power is cut after each of its calls
  `cargo run --release -p nc-gym-card --bin card-year -- attack errors --case hostile-short:unsynced-image:kill`
  has a kill after that header write in place of the failed sync
  `cargo run --release -p nc-gym-card --bin card-year -- attack errors --case hostile-short:unsynced-image:failed-directory-sync`
  lets the directory sync of the second creation, that of the second epoch, fail
- What happened: expected, the fifth or an earlier epoch survives. Observed, `NC-E-SAVEPOINT-INVALID`: neither image is
  valid, and every record since the beginning has to be replayed
- Root cause: a restart validates the newest image from the page cache and trusts it, whether or not it ever reached the
  disk. Its first commit then overwrites the older image in place, the only one that is known to be on the disk. When the
  closing sync failed, a later sync does not help: the kernel counts the pages of a failed `fsync` as clean.
  An image whose name was never synced is trusted as well, and a commit in place never syncs the directory
- Fix: none yet
- Guard: none yet

## B-092 After a failed directory sync at the first start, the next run can lose both sinks to a power cut

- Class: card year
- Status: fixed
- Claim: R2, as far as a loss of power is meant
- Found by: inspection of `attack errors`, revision `d96a4bd`
- Reproduce: before the fix, with the check `outputs-durable` of `602e7b6`:
  `cargo run --release -p nc-gym-card --bin card-year -- attack errors --case hostile-short:from-0:6:sync-dir:io:works-again:3`
  On files in memory, in which a failed sync leaves its changes clean for good; not seen on a real file system
- What happened: expected, a power cut after the next run leaves its outputs. Observed, `outputs-durable: a power cut at the
  end of the next run loses /sim/egress.bin and /sim/dlq.bin`, while the images that count their records stay; a restart
  would find its sinks missing. Before `602e7b6` the case passed, because only the first run was judged for durability
- Root cause: `create_sinks` created both files and its directory sync failed. The next run found the files, changed no name
  and synced the directory; that sync succeeds and has nothing to write. One more sync at every start does not help, and
  `start` made it already
- Fix: `ca94f8f`: where no image file exists `create_sinks` removes both sinks and creates them anew before it syncs the
  directory (NC-GYM-CARD-ENGINE-RUN-193). Where one exists the sinks are left as they are
- Guard: `gym/card-year/tests/proof-errors/defects.rs`:
  `after_a_failed_directory_sync_of_the_first_start_the_next_run_leaves_sinks_that_a_power_cut_does_not_take`;
  `gym/card-year/tests/run-start.rs`: `without_an_image_file_both_sinks_are_removed_and_created_anew_before_the_directory_is_synced`;
  both seen to fail without the fix
