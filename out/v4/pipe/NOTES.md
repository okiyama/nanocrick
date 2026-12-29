# Pipeline lane, rules version 4: notes

## Forks decided

- **Version 4 is accepted by the run constants before any manifest can state it.** `run_constants` gives `hold_days: 0`, so a version 4 manifest is refused and names `HOLD_DAYS`. The world lane's `Rules::V4` replaces the 0. RUN-205, RUN-206 and the version 4 halves of RUN-144, RUN-147, RUN-201 and WIRE-013 stay open until then.
- **LIFE-027 to 033 are marked** on the pipeline's own tables. The invariants of version 3 were left open to the checker's lane; to follow that here, set these seven back to `[ ]`.
- **State 4 in a table of version 1 to 3** is posted as before, without a mark: the `EXPIRED` case of the post rule asks for version 4.
- **A due approval is skipped by the look**, not reported, in a release build (engine design §4.1).
- **README** has one sentence that says that no command runs version 4. The world lane may meet it in a merge.

## For the merge with the world lane

- `src/run/constants.rs`: replace `hold_days: 0` by the manifest's value, then test RUN-205 as RUN-200 is tested, and RUN-206 as RUN-201.
- `src/world/{generate,check}.rs`, `src/world/mutate/targets.rs`, `src/world/pay_tests.rs`: this lane put in `hold_days: 0` so that they compile. The world lane's text wins.
- `tests/alloc.rs`: its streams come from manifests, versions 1 and 2. Version 4 is covered by a direct call of the handler over a month.
