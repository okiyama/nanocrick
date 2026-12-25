# Proposed entries, lane io-errors

B-092 and B-072 are in `run-notes/reports/io-errors-breaks.md`. For B-092 add to *Guard*: `gym/card-year/tests/proof-errors/starts.rs`
(NC-GYM-CARD-ENGINE-RUN-194), whose defective subject `KeepsNames` loses both sinks as the unrepaired program did.

## B-NEW-io-errors-1 After a `--fresh` whose directory sync failed, a power cut can bring back an old savepoint beside new, short sinks

- Class: card year
- Status: open
- Claim: R2, as far as a loss of power is meant
- Found by: checking whether the repair of B-092 is complete, revision `eb186eb`
- Reproduce: `cargo test -p nc-gym-card --test proof-errors -- starts::a_fresh_whose_directory_sync_failed`. The test passes while
  the break exists and turns red when it is repaired. On files in memory, in which a failed sync leaves its changes clean for good;
  not seen on a real file system
- What happened: expected, a power cut during the next run leaves files that a restart finishes from. Observed, after cuts before the
  second commit is durable, `NC-E-SINK-SHORT`: an image of the old run is the newest valid one and counts more records than the new
  sinks hold. No wrong output is written, and another `--fresh` finishes with the right outputs
- Root cause: `--fresh` removes the images, its directory sync fails and the command ends. The next run finds no image and starts
  anew, but its directory sync has no removal left to write. Only the creation of an image under the same name replaces an old one,
  so the second old image stays on the disk until the second commit
- Fix: none yet
- Guard: the same test holds the break as it is
