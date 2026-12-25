# Integration of the landing queue, `claude/card-year-next`

Head `f37b083`, from `origin/cc/card-year` (`71529fc`). Not pushed. Nothing under `crates/` or `conformance/` changes. (`claude/card-year-next-io` is the side branch on which io-errors was merged and tested; same commit.)

## Lanes
| Lane | Result |
|---|---|
| oracle-year `ec4e531` | merged, `9bb3052`; 925 to 934 and 1045 to 1048 marked |
| fix-files `5e53c8f` | merged, `ad4c06e` |
| fix-life `f778f98` | merged, `fbffa9f`; 20 lines marked in `06f5023` |
| io-errors `928b9a2` | merged, `ca3ed6b`; ENGINE-RUN-193 and 194 marked |
| fix-export | left out: INSPECT-2 and INSPECT-3 both say DO NOT MERGE |
| kills-v2, barriers-v2, attacks-v2, sim-v2 | left out: not worked on tonight, no INSPECT.md |

The first three merges were built and tested together, not one by one.

## What the merges needed
- fix-life with fix-files: the kill run takes all locks, then judges the old directory, then removes it. `life.lock` is allowed in `reference/` and `killed/` only, not in `compare.tmp/` (PROOF-998 amended). Repeating a kill run over a kept directory by hand works.
- io-errors with fix-files, all found by failing tests:
  1. `start` refuses a linked sink at step 7, so one io-errors test could not reach its case. It now calls `create_sinks` directly, and a new test shows that `start` makes new sink files (`23cd8c3`).
  2. `attack errors` started commands without the suite's lock (PROOF-979). Fixed in `f37b083`.
  3. `--fresh` asked the real file system what exists before removing, so tests over files in memory saw no removal. That check is gone; removing an absent name is no error (`f37b083`).
  4. Five BREAKS.md entries did not meet the format test (`f37b083`).

## Whole suite at `f37b083`
`nc-cargo-alone test --no-fail-fast -p nc-gym-card -p nc-gym-card-oracle`, exit 0 (`suite.log`). It ran under `setpriv` without `CAP_DAC_OVERRIDE` and `CAP_DAC_READ_SEARCH`, because two tests take write permission away and root ignores that. As plain root those two are expected to fail. The year ran beside the start of the suite.

| Target | Passed | Failed | Ignored |
|---|---|---|---|
| nc_gym_card (src/lib.rs) | 812 | 0 | 2 |
| card_year (src/main.rs) | 0 | 0 | 0 |
| alloc (tests/alloc.rs) | 5 | 0 | 1 |
| limits (tests/limits.rs) | 18 | 0 | 0 |
| ops (tests/ops.rs) | 126 | 0 | 0 |
| proof_attacks (tests/proof-attacks.rs) | 90 | 0 | 0 |
| proof_barriers (tests/proof-barriers.rs) | 5 | 0 | 0 |
| proof_check (tests/proof-check.rs) | 26 | 0 | 0 |
| proof_compare (tests/proof-compare.rs) | 72 | 0 | 3 |
| proof_core (tests/proof-core.rs) | 195 | 0 | 0 |
| proof_errors (tests/proof-errors.rs) | 68 | 0 | 2 |
| proof_evidence (tests/proof-evidence.rs) | 110 | 0 | 3 |
| proof_kill (tests/proof-kill.rs) | 15 | 0 | 0 |
| proof_matrix (tests/proof-matrix.rs) | 86 | 0 | 0 |
| proof_measure (tests/proof-measure.rs) | 6 | 0 | 0 |
| proof_schedule (tests/proof-schedule.rs) | 47 | 0 | 0 |
| proof_sim (tests/proof-sim.rs) | 120 | 0 | 2 |
| run_assemble (tests/run-assemble.rs) | 25 | 0 | 0 |
| run_start (tests/run-start.rs) | 109 | 0 | 1 |
| settle (tests/settle.rs) | 90 | 0 | 0 |
| sync_calls (tests/sync-calls.rs) | 1 | 0 | 0 |
| wire (tests/wire.rs) | 79 | 0 | 0 |
| world_check (tests/world-check.rs) | 82 | 0 | 0 |
| world_gen (tests/world-gen.rs) | 23 | 0 | 0 |
| world_mutate (tests/world-mutate.rs) | 7 | 0 | 0 |
| world_params (tests/world-params.rs) | 95 | 0 | 3 |
| nc_gym_card_oracle (src/lib.rs) | 80 | 0 | 0 |
| intake (tests/intake.rs) | 28 | 0 | 0 |
| intake_legs (tests/intake_legs.rs) | 14 | 0 | 0 |
| intake_with_settlement (tests/intake_with_settlement.rs) | 9 | 0 | 0 |
| payments (tests/payments.rs) | 18 | 0 | 0 |
| payments_with_settlement (tests/payments_with_settlement.rs) | 8 | 0 | 0 |
| settle (tests/settle.rs) | 8 | 0 | 0 |
| doc-tests nc_gym_card | 0 | 0 | 0 |
| doc-tests nc_gym_card_oracle | 0 | 0 | 0 |

An earlier run at `ca3ed6b` had failures (`first-run/`). Besides the four causes above, two `proof-sim` tests failed because I ran two `proof-sim` processes at once over the same scratch directory; both pass in the whole run.

## Digests at `f37b083`, release build
January `fd486ba3d5e1e12f6c7e3750eb740aa0ccbf00f7e0b1a9a6d5596273088d193c`, year `4f32e07e6f866edc9e0ec0c2e7a9d6a91f726f7eab20d75e895f5bb7fe63335c`: both as expected (`january.txt`, `year.txt`).

## BREAKS.md
Numbers: `break-numbers.md`. New: B-091 to B-095. B-095 is open and names all three ways to the loss. B-074 and B-093 read "mitigated", not "fixed" as the lanes wrote, because each entry says that a part stays open. The message of commit `d4b6622` still calls B-074 fixed. B-075, B-076, B-085 and B-089 stay open and B-082 mitigated until fix-export lands.

## Open
- Requirement lines still `[ ]`: ENGINE-RUN-113, PROOF-269, 407, 412 (marked before, reopened by io-errors) and the lines of `attack errors` (PROOF-935 to 954, 1110 to 1119). I was told to mark 193 and 194 only.
- The merged tree has had no inspection. Not run: the workspace gate, clippy, rustfmt, ignored tests, scales release and long.
- The inspectors' non-blocking findings are not worked on.
