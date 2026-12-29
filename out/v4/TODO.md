# Version 4: carried forward

From the closure check of the text (`text-inspect/INSPECT-2.md`), fit to build on at `929f68be`; `cc/v4-text` is at the commit after it, which gives ENGINE-TICK-031 the premise of TICK-005.

## For the pipeline lane of version 4

- ENGINE-SETTLE-087 applies "in a build without debug assertions"; `cargo test -p nc-gym-card` builds with them. The line needs a test run with `--release`, or it stays `[ ]`.
- Tests for an unknown rules version use 4 (commit `8dad35e3`); they move to 5.
- Settlement looks at all `N` approvals of every account at each step that closes a day (author's fork 6, ruling L6: no timer library first). Measure the cost on `year` and report it.

## For the world lane of version 4

- The set `expiry`, its floor, `hostile-expiry` and mutation kind 46 were never generated; their counts in the text are hand estimates. If a floor does not hold, the floor stays and the parameters change.
- `world-design.md` §8.3 cites step 4 of §8.1 for a refusal that is step 5.

## For later areas

- ENGINE-OPS-055, PROOF-1194 and PROOF-1196 say "4 or higher" of things the request limit (version 5) and stand-in (version 6) will change. The area that changes them bounds them.

## For the judge of the oracle

- `text-inspect/model/` holds the independent Python model at version 4. Its differential runner needs `HOLD_DAYS` first (its README).

## From the oracle lane (`oracle/NOTES.md`, head `68d47639`)

- `nc-gym-card` does not compile on `cc/v4-oracle`: at least 11 `Params` initializers in the pipeline's files lack `hold_days` (list in `oracle/NOTES.md`). The pipeline lane of version 4 repairs them; until then the oracle branch merges only together with it.
- The oracle cannot hold LIFE-003, 004, 034 to 036.

## For the proof lanes of version 4

- PROOF-1065 and PROOF-1205 still overlap other refusals of `Model::new`: at `R` = 4 with `run_tag` 0 and `hold_days` 0 the oracle names `RUN_TAG`, though PROOF-1205 applies to the letter. One sentence would end the family: the first bad parameter in the order of `rules-design.md` §2.1 is named. (Oracle lane, after judging.)
