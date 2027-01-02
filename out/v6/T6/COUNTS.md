# Requirement lines by file, `[x]` / `[ ]`

| File under `docs/intent/gym/card-year/` | `cc/v5` `e09a6038` | `cc/line` `6a00c67e` | `cc/v6` `cebabd99` | `cc/v6` `b1d502ea` |
|---|---|---|---|---|
| engine/engine-specs.md | 348 / 0 | 298 / 482 | 272 / 508 | 270 / 510 |
| proof/proof-specs.md | 1083 / 32 | 851 / 1106 | 1026 / 939 | 1025 / 940 |
| rules/account-openings-specs.md | 0 / 0 | 0 / 33 | 0 / 33 | 0 / 33 |
| rules/approval-kinds-specs.md | 0 / 0 | 0 / 86 | 0 / 86 | 0 / 86 |
| rules/approval-life-specs.md | 37 / 0 | 33 / 4 | 9 / 28 | 9 / 28 |
| rules/approval-parts-specs.md | 0 / 0 | 0 / 82 | 0 / 82 | 0 / 82 |
| rules/card-numbers-specs.md | 0 / 0 | 0 / 50 | 0 / 50 | 0 / 50 |
| rules/credit-balance-specs.md | 0 / 0 | 0 / 150 | 0 / 150 | 0 / 150 |
| rules/disputes-specs.md | 0 / 0 | 0 / 168 | 0 / 168 | 0 / 168 |
| rules/entry-limits-specs.md | 0 / 0 | 0 / 64 | 0 / 64 | 0 / 64 |
| rules/front-of-path-specs.md | 0 / 0 | 0 / 37 | 0 / 37 | 0 / 37 |
| rules/interest-specs.md | 0 / 0 | 0 / 82 | 0 / 82 | 0 / 82 |
| rules/mid-year-rule-specs.md | 66 / 38 | 0 / 144 | 30 / 114 | 30 / 114 |
| rules/payments-specs.md | 0 / 0 | 0 / 218 | 0 / 218 | 0 / 218 |
| rules/refunds-specs.md | 0 / 0 | 0 / 95 | 0 / 95 | 0 / 95 |
| rules/rules-specs.md | 460 / 0 | 435 / 25 | 338 / 122 | 336 / 124 |
| rules/second-rate-specs.md | 0 / 0 | 0 / 135 | 0 / 135 | 0 / 135 |
| rules/stand-in-complete-specs.md | 0 / 0 | 0 / 88 | 0 / 88 | 0 / 88 |
| rules/stand-in-specs.md | 0 / 0 | 0 / 91 | 0 / 91 | 0 / 91 |
| rules/tokens-specs.md | 0 / 0 | 0 / 76 | 0 / 76 | 0 / 76 |
| world/world-specs.md | 457 / 0 | 398 / 989 | 346 / 1041 | 346 / 1041 |
| **all** | 2451 / 70 | 2015 / 4205 | 2021 / 4207 | 2016 / 4212 |

6,228 ids on `cc/v6` = 6,220 of the line + the 8 that only version 5 has (`PROOF-676` to `-679`, `-684` to `-687`). None twice, none lost. 2,451 - 430 = 2,021.

After the five lines of the reader (`b1d502ea`): 2,021 - 5 = 2,016 `[x]`, 4,212 open, 6,228 in all. The next commit, `a3964d8f`, changes no marker.
