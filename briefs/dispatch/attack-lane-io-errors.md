# Attack lane io-errors

Read `~/projects/card-year-run/briefs/m-attack-lane.md` first (it sends you to `lane-rules.md`). Both bind you.

**Lane** `io-errors`. **Worktree** `~/projects/nanocrick-m-io-errors`, **branch** `cc/m-io-errors` (at the head of `cc/card-year`; everything compiles and passes).

**Your files:** a new suite. New files `gym/charge`... no: new files `gym/card-year/src/proof/errors.rs` and the directory `src/proof/errors/` (first line `// lane: proof-errors`), a new test target `gym/card-year/tests/proof-errors.rs` with `tests/proof-errors/`, and the two proof documents. To register the suite you may add the smallest necessary lines to these files of other lanes, and list each line in your reply: `src/proof/mod.rs`, `src/proof/attack_cmd.rs`, `src/proof/scale.rs`, `src/proof/cli.rs`, `gym/card-year/Cargo.toml` (a `[[test]]` entry only). **Id range:** `NC-GYM-CARD-PROOF-935` to `954`.

**The claim you attack** (quoted from the list of what was never attacked): "A sink or savepoint file that reports a full disk, a short write or a failed sync while the process lives on." Every existing fault suite kills the process or cuts the power. Nobody tried storage that answers with an error and lets the process go on.

Build `attack errors`: a run of the card year over storage that fails one storage call with an error and then either keeps failing (the disk stays full) or works again (a transient error). The engine reaches storage through a seam (read `docs/intent/core/state/state-design.md` on the storage seam and `docs/intent/dst/sim/sim-design.md`; see how `src/proof/power/model.rs` and `src/proof/sim/` wrap it for the existing suites, and how the file sinks of `src/run/sinks.rs` are reached). For every storage call of a run (each write, sync, rename, open, truncate of each sink and each image, in the first life and in a restarted one), and for several kinds of error (no space, an input/output error, a write that reports fewer bytes than asked, a sync that fails once), the claims to hold the run to are:
- the run ends and reports failure with the engine's error; it never reports success and never returns a digest;
- it does not go on to commit a savepoint whose egress or dead letters were not written and synced;
- a new run over the same files, on storage that works again, reaches the reference digest and equals the oracle (whatever the failed run left behind is recoverable);
- nothing panics.
Sweep rules version 1 and rules version 2 streams, one-stage and multi-stage partitions, with floors per kind of call and of error.

You will very likely find engine behaviour that breaks one of these (an error that is swallowed, a failed sync followed by a commit, a short write taken as whole). That is the point of the lane: each such finding is reported with the case id that shows it, the suite keeps failing for it, and you do not fix the engine or weaken the case. Say in STOP C which cases fail and why; a known-failing case is recorded as such in the suite's report (see how the existing suites mark a case that shows a known break, `proof-design.md` §1.3 and §10).

Design first (STOP A), then failing tests (STOP B), then code (STOP C), as the brief says. For change 5 of the brief (an attack must be shown able to fail): a run double that swallows a failed sync and reports success must fail the suite by name; so must one that commits after a failed write.
