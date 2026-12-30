MERGE

Object: branch `cc/v5-world`, worktree `/home/julian/Projects/nanocrick-v5-world`, commits `5d980e3e..2f149e3c`. I edited nothing there; it was clean at `2f149e3c` when I finished. I worked in clones under `/tmp/claude-1000/s/932045526554/scratchpad/world-inspect-Bphu`: the untouched head, `7c39fd22` for the comparison with the older versions, one clone for plants, and a scratch merge `460e38e1` of `2f149e3c` with `cc/v5-pipe` at `45d1614a`. Every test and `card-year` run was made under `/home/julian/Projects/machine.lock`. Scripts that only read files with Python ran outside it.

## Blocking findings

None.

## Non-blocking findings

1. **Four of my 49 plants survive and are real test gaps.** The code is right in all four cases; the tests would not notice if it stopped being right. The smallest fix is one case for each.
   - **WORLD-415, `src/world/generate.rs:293`.** Cutting `request_limit_first_day` to 255 passes every world test. The only tested first days above 255 that reach the generator put every limit beyond a two-day range, where the cut makes no difference. Fix: one world longer than 256 days with a first day such as 300 that writes its limits. I checked the code by hand: `limits` with first day 300, spread 60 and share 1000 gives the same bytes in Rust and in the Python world (11,237 records, 24 limits).
   - **WORLD-417, `src/world/generate.rs`, function `play`.** Treating a limit in the last millisecond of the range as beyond it passes. The boundary test in `src/world/limit_tests.rs` (`a_limit_exactly_at_the_end_of_the_range_…`) has the instant of the end, not the millisecond before it. Fix: a seed for that millisecond.
   - **WORLD-118, `src/world/check.rs`, function `checkpoints`.** If W6 accepts a limit between a midnight TICK and its CHECKPOINT, W6 is still reported, but one record too late, and no test sees that. Fix: this case in `tests/world-check/limits.rs`, with the position.
   - **WORLD-119, `src/world/check.rs`, function `end`.** If W7 accepts a limit after END_OF_STREAM, no test fails. Fix: this case in the same file.

I found no line that is `[x]` and false, and no misleading test name.

## What I ran and saw

**The leg.** `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast` at `2f149e3c`, Dec 30 12:46:40 to 13:04:18: exit 0, **3,077 passed, 0 failed, 17 ignored**, as the author says. The machine did not sleep during it; the last suspend ended at 11:06:03. A first run (10:49 to 11:19) gave the same counts but spanned that suspend, so I do not count it.

**A. The stream.**
- Debug and release builds gave the same `ingress.bin` and manifest for 12 streams, ten generated and two mutated. The pins hold: `limits` `09e71b75…`, identity `2a22d35d…`; all kinds once with seed 1 `53f633ce…`; kind 53 three times with seed 1 `340ff2ad…`.
- My own reader counts in `limits` 11,034 records: 24 openings, 3,598 requests, 2,770 clearings, 289 payments, 20 limits, 367 TICK, 367 CHECKPOINT, 1 END_OF_STREAM.
- `limit_world.py` gives the same bytes as Rust for `limits` and for eight further settings of mine. A share of 0 gives the bytes of version 4.
- `limit_a.py`, `limit_b.py` and the model of the text inspection agree with the Rust oracle on the table at every CHECKPOINT, the table at the end, the egress and the dead letters, over six streams: `limits` (367 barriers), one with all kinds once (365), kind 53 three times (367), and three worlds of mine (52, 21 and 21).

**B. The checker.** I wrote a second checker for W2 to W20 from the text and compared it with `world::check` over 3,051 damaged streams: 51 named breaks and 3,000 random ones. Properties and first positions were equal in all 3,051. W20 was reported 710 times, always where mine has it. Where a stream breaks several properties, all are reported. The author's plant 52 is indeed equivalent: only the first position of a property is kept, and a limit that the plant leaves out has already broken W20 earlier. I judged that by reading.

**C. Mutations 47 to 53.** I predicted the bytes, the `applied` lines and the counts of 499 mutated streams from §8.3 and the draw rules. All 499 were equal. In 37 further requests I predicted a refusal, and all 37 were refused. In the model, `limit_repeated` and `limit_changed` leave every table and the egress as they were; kinds 49, 50 and 51 each give exactly one dead letter, the changed record, with reason 11, and leave the account's limit at 0 (two seeds each). Bases that are not well formed are refused with 65; too few targets, a repeated kind, a count of 0 and a directory with another stream with 64. The older directories were unchanged.

**D. Versions 1 to 4.** I ran the same 316 commands (18 settings over versions 1 to 4, with mutations, checks and oracle tables) with builds of `2f149e3c` and `7c39fd22`. All files are the same, among them 96 streams and 18 lists of oracle tables. The only different outputs are the two new counters, which are 0, and the message for `limit_repeated`: the old build does not know the name, the new one finds no target. Both exit 64.

**E. Manifests.** I damaged a version 5 manifest in 54 ways with a correct `identity` where that matters. The parser, `generate`, `mutate` (from it and into it), `check-stream`, `compare`, `check`, `report` and `run` all refused all 54 with 65 and `CARD-E-MANIFEST` on the last line. Nothing in the directory changed and no target was written. Four undamaged or harmless variants behaved as they should.

**F. Markers and plants.** All 457 lines are `[x]` and each is cited by a test. Apart from markers the lane changes no text of the specs. I read WORLD-405 to 421 and 423 to 464 and the older lines that name versions against their tests. Of 49 plants 41 were caught by the world tests (library `world::`, `world-gen`, `world-check`, `world-mutate`, `world-params`) and 8 survived:

| Plant | Judgement |
|---|---|
| 415 first day cut to 255 | gap, see finding 1 |
| 417 a limit in the last millisecond counted as beyond | gap |
| 118 W6 accepts a limit between TICK and CHECKPOINT | gap |
| 119 W7 accepts a limit after END_OF_STREAM | gap |
| 425 `records_limit_set = 0` read below version 5 | equivalent: the comparison with the canonical text refuses it |
| 438 a limit makes later openings count | equivalent: W20 is broken earlier |
| 140 kind 52 does not mark the opening as touched | equivalent: kinds run in table order, and none after 52 touches an opening |
| 187 a label containing `9` refused on a version 5 base | contrived; not worth a test |

**G. Outside the world.** The lane touches 36 files. Outside the world, its tests and its design leaf these are `gym/card-year/README.md` (one sentence) and `gym/card-year/tests/proof-core/support.rs` (one field, `limits_beyond_range: 0`). Both are needed and harmless. Nothing under `crates/**` or `conformance/**`.

**H. With the pipeline.** The scratch merge has no conflict. Its whole leg passed: 3,155 passed, 0 failed, 17 ignored, Dec 30 13:04 to 13:35, no suspend. In release, `run` and `compare --epochs all` exit 0 for all three streams:

| Stream | Epochs equal | Egress | Dead letters | Digest |
|---|---|---|---|---|
| `limits` | 367 | 2,926 | 0 | `a06ff7ac…` |
| all kinds once | 365 | 2,562 | 28 | `8fe064c7…` |
| kind 53 three times | 367 | 2,925 | 0 | `c732e48d…` |

I also compared the pipeline's files with the Python model of the text inspection, without the Rust oracle. Egress, the reasons of the dead letters and the last table are equal, except bytes 0 to 7 of slot 0. Those are `RUN_TAG`: the pipeline takes it from the identity, and I gave the model 1.

## The floors

| Line | What I counted in `limits` | Author |
|---|---|---|
| WORLD-456 | 31 July barriers before the first limit, 24 with all three states | same |
| WORLD-457 | 411 refused at the limit, 335 of them approved by version 4 | same |
| WORLD-458 | 14 accounts | same |
| WORLD-459 | 52 cycles | same |
| WORLD-460 | 8 accounts | same |
| WORLD-461 | 37 cycles; the smallest limit is 5 | same |
| WORLD-462 | 12 cycles | same |
| WORLD-463, 464 | hold for the two seeds I tried of each kind | holds |
| PROOF-1263, seed 1 | three repeated requests, accounts 8, 9 and 4, all three counted (`cycle_requests` 0 to 1) | same |

2,926 requests are approved and 672 declined, 411 at the limit and 261 for funds. 149 approvals are never cleared; 7 clearings, 17 payments and no limit lie beyond the range.

## For the joining step

These are not findings against this lane.

- `run` and `report summary` print response 5 and state 4 as `?`: 411 and 147 in `limits`.
- `card-year check` exits 1 over a correct `limits` run, with 286 violations (V2, V3, V4, V18). This is older than the lane: a version 4 run gives 288 at this head and in the merge alike, and the README says so of versions 3 and 4. `src/proof/check.rs`, `digest.rs`, `report_cmd.rs`, `rundir.rs` and `kills.rs` still ask for `rules_version() == 2` alone in places.
- The version 5 sentence of the README names the generator but not the pipeline. After the merge it must.
- PROOF-1263 is still `[ ]`; the stream it needs exists.
- `cc/v5-pipe` has moved on to `6909af51`. I merged `45d1614a`, as asked.

## What I did not verify

- The merge with any later state of `cc/v5-pipe` or with `cc/v5` itself.
- The author's 83 plants; I read plant 52 but reran none.
- Bases of versions 1 to 4 against `7c39fd22` beyond my 18 settings, and the large set `year` at any version.
- Property W1 through my own checker; it covers W2 to W20. W1 I saw only through the author's tests and in the reports over mutated streams.
- My 41 caught plants against the proof tests, and the four gaps against tests outside the world.
- Speed and memory.

I removed my build output, the plant binaries and the streams of the comparisons with the debug build and with `7c39fd22`. The clones, the scripts (`py/`, `turn*.sh`, `leg*.sh`) and the logs (`out/*.log`) stay in the scratch directory named at the top.
