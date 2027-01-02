# O6: the inspector's open list, closed

Branch `cc/v6-oracle`, head `817d6b11` (two commits of tests on `eddd4645`; no oracle code changed). Logs under `fixes/`.

**Plants** (each alone on `eddd4645`, all 17 test programs, shared slot; `fixes/plants/`)

| Plant | Line | Red of 704 before | Held now by |
|---|---|---|---|
| I20 | STANDIN-063 | 4 | `a_pending_approval_of_the_network_is_confirmed_…`, cites it |
| I22 | STANDIN-066 | 3: `s30`, `s63`, the page | `s30`, citing only through the examples' shared `@spec` block |
| I24 | STANDIN-068 | 1 | `a_step_that_closes_days_ends_the_networks_day_…`, cites it |
| I25 | STANDIN-069 | 5 | the same test, cites it |
| I32 | STANDIN-071, SETTLE-017/-018 | **0** | new: `an_approval_of_the_network_neither_makes_a_break_nor_hides_one` |
| I33 | STANDIN-047/-053 | 2, **neither cites them** | new: `an_approval_of_the_network_of_any_amount_is_emitted_once` |
| I42 | PROOF-597 | 0 | nothing, rightly: the line permits version 20, so the plant breaks no line; no test written |
| I54 | LIFE-011/-017 at 6 | 4, three cite them | `a_hold_ends_at_the_first_step_…` and `the_longest_term_ends_to_the_second_…`, run at 6 |

Both new tests: red under their plant, green without (`fixes/vectors-and-new-tests.log`).

**Floors** (`tests/standin.rs`). `9df4fb09` thinned new request numbers to one record in five, so the streams changed, and set the floors "below what was found".

| Floor | Before `9df4fb09` | At `eddd4645` | Met (lowest) | New |
|---|---|---|---|---|
| `network_next` written | 1,000 | 100 | 53,744 | 53,000 |
| dead letters, each version | 200 | 100 | 675 | 650 |
| changed, each seed | 100 | 50 | 374 | 350 |
| barriers | 40 | 20 | 216 | 200 |
| approvals / resets / kept / advices | 300 / 50 / 500 / 100 | 50 / 30 / 100 / 100 | 59 / 45 / 645 / 840 | 55 / 40 / 600 / 800 |

300 approvals and 50 resets were wrong for these streams (the earlier ones met 99 approvals, says the commit); a comment beside the floor gives the reason.

**Two runs** (shared slot, `eddd4645`)
- E3, version 5 vectors at 6: as written it goes red at "seed 39" (`fixes/E3-as-written.log`). That is the patch, not the oracle: it skips `R = 4` only, and "seed 39" has `R = 2`, whose `LIMIT_SET` records version 6 accepts. With every vector but `R = 5` skipped (`fixes/E3b.diff`): all 113 give their bytes, 1 passed, 0 failed.
- One thread: 704 passed, 0 failed (`fixes/threads.log`).

**Final suite**, machine alone, no target directory before: 706 passed, 0 failed (`fixes/final-suite.log`). Clock log's last line before and after is the same one: `11:20:05 back 0`; the run fell between two of its lines.

**Not verified**: the new floors against a deliberately thinned stream; the other plants of the inspector against the new head. No pipeline code was seen; I did open `third-model/mid-year-rule/vectors.json`, the data the oracle's own test reads, for the `R` of its vectors.
