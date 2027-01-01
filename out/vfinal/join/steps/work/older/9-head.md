# Step 9: version 9, merchant refunds

Worktree `/home/julian/Projects/nanocrick-line`, branch `cc/line`. Not pushed.

| | Commit |
|---|---|
| Head before | `2734a70b` (step 8) |
| The text's head | `0a0e6de1` on `cc/v9-text`, after its fix round |
| Renumbered copy | `47a6f343` on `cc/line-in-v9-text` |
| **Head after** | **`@@HEAD@@`** |

No file under `crates/`, `conformance/`, `gym/card-year/src` or `gym/card-year/tests` differs from `2734a70b`. The table of proof §6.6 and the world lines with "scale `release`" are the same byte for byte.

## What the fresh reader should look at first

1. **Refunds and interest.** `REFUND-084` to `-095` are new. They turn the seven needs of `refunds-design.md` §11 into rules, and the interest lines they replace end at 8. Look first at `REFUND-086`, what is left out of a closed day as fresh money, and at `-095` with its paragraph *The recount*.
2. `refunds-examples.md` gives of a statement's `flags` its bit 0 alone. Bit 1 (`NO_GRACE`) follows from the interest lines and is set at rate 0 too.
3. `ENGINE-TICK-095`: the hand-made table now gives `flags` 3, since the due test and the full-balance test both fail.
4. The set `refunds` has the default rates of version 8. Its floors were counted without interest (`WORLD-782` to `-795`, `PROOF-1614`).
5. The order of lines in a manifest and in the output of `run`: refunds stand behind interest.

## Numbers moved

929 places. ENGINE-OPS 90–94 → 151–155, TICK 44–49 → 91–96, SETTLE 95–100 → 141–146, RUN 236–243 → 301–308, WORLD 549–624 → 761–836, PROOF 1374–1429 → 1601–1656, RULES-REFUND 1–83 unchanged. Mutation kinds 69–79 → 84–94, draw concern 16 → 21, W23–W24 → W26–W27, rank 8 → 9. Engine section 13, world section 17, proof section 19, proof specs section 14.

@@LINES@@

## Lines ended twice

`LIMIT-012`, `-042`, `-048`, `ENGINE-TICK-022`, `-036`, `-062`, `ENGINE-OPS-112`, `-118`. Each keeps the earlier end.

## Pieces settled by hand

60 were left by the script and 140 were to be read, of 156 conflicts. Rules 20 and world and proof 26 are in the annexes. The other 14, in `engine/` and `decisions/`, I settled: the line's text stands, with 9 added.

## Sentences changed for meaning

Those of `rules/`, `world/` and `proof/` are in the annexes with old, new and why. Mine:

| Place | Old → new | Why |
|---|---|---|
| `ENGINE-TICK-071`, `-072`, `-074`, `OPS-132` | "8 or higher" → "is 8" | version 9 has its own order, bytes and fresh amount, and a kind 11 |
| `ENGINE-TICK-062` | "7 or higher" → "7 or 8" | version 9 writes `last_cycle_posted` at 32 |
| `ENGINE-TICK-091` | "the order and the rules of refunds §7" → the documents of `TICK-071` with refunds §7 and §11 before them | interest and stand-in |
| `ENGINE-TICK-092`, `OPS-152`, `RUN-304` to `-306` | compared with 7 → with 8 | version 9 stands on 8 |
| `ENGINE-TICK-095` | `flags` 1 → 3 | see above |
| `ENGINE-TICK-097` | **new**: the fresh amount after a refund in the same step, by `REFUND-086` | `TICK-074` ends at 8 |
| `ENGINE-RUN-274`, `-277`, `-304` | versions 1 to 9; kind 8 at 7, 8 and 9; codes 9 and 10 name no kind, 7 does | 6 and 8 are on the line |
| Engine design | a column for 9; `F` after `N` in the order of refusals; what is fresh at version 9 (§13.2) | the same |
| `decisions/year-change.md` | a row: no change to version 9 | the table of a savepoint has another length |

@@READER@@

## Checks

| Check | Result |
|---|---|
| `joined_check.py --landed 1,…,9 --read` | @@JC@@ |
@@CHECKS@@
| Rust, `proof-core` and `proof-errors` | @@RUST@@ |

## Not verified

- **No joined model has refunds with interest, parts and stand-in together.** `refunds_interest.py` lays interest over one account and one rate; it reproduces RI1 to RI12 and is no second model.
- The digests, floors and targets in part 8 of the second annex wait for the model lane.
- The vectors of `refunds/` come from models without stand-in and interest. A Rust oracle must not be tested with them before they are written again.
- `refunds_check.py compare` and `misreadings`, and `refunds_world.py`, were not run.

## Forks taken

| Fork | Taken | Other answer |
|---|---|---|
| `flags` in `refunds-examples.md` | bit 0 is stated, bit 1 follows | write 2 and 3 into 74 lines, and `interest_sum` and `grace` as well |
| Refund streams of the proof | 77, with the twelve that have interest | a suite of their own |
| Records compared at versions 8 and 9 | `parts`, P1 and `interest` | without `interest`; then no compared stream has a rate |
| Sums as fractions (`PROOF-1573`) | streams of version 8 alone | also `refunds` |

@@FORKS@@

## Clock

Start 21:07:45. @@CLOCK@@
