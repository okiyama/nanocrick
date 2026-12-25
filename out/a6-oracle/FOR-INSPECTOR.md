# For the inspector: lane a6-oracle, rules version 3 in the independent oracle

Branch `claude/a6-oracle`, worktree `/home/claude/nc/wt/a6-oracle`. Only `gym/card-year/oracle/` differs from `origin/cc/m-a6`
(`git diff origin/cc/m-a6 --stat`). The pipeline's version 3 was not read.

## Stops and commits

| Stop | Commit | What changed |
|---|---|---|
| A (rules and leaves, inspected before) | `26409af`, merged up to `cea9fd6` by `454b6af` | The merge brings the wording after inspection. In the rules only WIRE-143 (who states the defaults; not the oracle's line) and sentences of §10.3 changed: no code or test had to |
| B (failing tests) | `6984c40`, `92e0816`, `dcaee54` | `Params` with two amounts; 38 tests |
| C (code) | `0258401` (the snapshot at the shutdown), `237f4ec` | `plan.rs`: version 3 accepted, amounts range-checked at version 3 alone. `settle.rs`: `charge_late_fee`, the close, the minimum payment |

`0258401` mixes code with test changes (below); it was one snapshot and its history was kept.

## The findings of `m-a6-oracle-B.md` (0 blocking)

| Finding | Closed by |
|---|---|
| 1. Three tests passed before the code | Two are guards; the table below shows the version that fails each. The third checks the generator's published values |
| 2. Stream tests stopped at the refused version | They now reach their assertions; the wrong versions below fail them there |
| 3. WIRE-145 did not count met minimums in the obedient run | `met` is counted there, at least 200 |
| 4. Both amounts out of range | Added to `at_version_3_an_amount_above_65_535_is_refused_by_name` |
| 5. The row `i64::MIN` | Left: it repeats a row of version 2 and asks nothing new |
| 6. The mark expected on random tables came from version 2 of the code under test | The table's maker now says which accounts miss; both versions are held to it |
| Fork 1, `R = 4` with amounts out of range | The refusal names `rules_version` alone. Both readings refuse |
| Fork 2, bytes 58 and 59 of LEDGER not zero at `R = 2` | Left as found. No stream makes such a table |

## What each assertion fails on

