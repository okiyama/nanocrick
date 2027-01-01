# Inspection of lane P5b: the comparison at rules version 5

**Verdict: MERGE.** Judged: `262e81e3..ca8662e7` (`29bfe531`, `35018c7b`, `a6182a03`, `ca8662e7`), in my own clone. I found no blocking finding and no break of the program.

## Blocking findings

None.

## Non-blocking findings

1. **PROOF-1052 is held only where the late fee equals the year's total.** My plant prints `fees this year` in the place of `late fee` at version 5, and `the_statements_of_the_fee_cases_at_version_5_...` stays green. With the same plant at every version, the `fee` and `statement` tests of `proof-compare` and the `report` tests of `--lib` stay green too, so the gap is older than this lane. A plant that prints 0 is red. The code is right by reading (`src/proof/report_cmd.rs`). Smallest change: state one printed line of a statement that carries the second fee of its year.
2. **The sums of PROOF-583, 584 and 1055 are never held with both parts above 0.** I replaced "statements plus ledger" by the larger of the two for credited and charged, and limited missed to 1. The two version 5 tests stay green. At version 2 and above, all of `--lib` and `proof-compare` stay green too. Each part alone is held: leaving the ledger part out is red. The gap is older than the lane. Smallest change: one stream with a payment on a statement and another on the ledger, and the same for a fee and a missed minimum.
3. **A defect in one program that changes the number of egress records or dead letters stops the case before the stated values are judged.** `run` takes its expected counts from the oracle, so it ends with `EgressRecords: required 2, found 3`. The case is red, but no assertion names a side. For 8 of my 26 defects this was the only red. It is the design of the earlier fee and expiry cases too. Smallest change: judge the oracle's stated values before the run is required to succeed.
4. **Y16's table of cases has one value that is not entered:** STATEMENT 6, `late_fee` 3,000 from 11 Feb. The page says the value tables and the "At the end" lines are what is stated, and the digests of Y16 cover it.
5. **`value_failures` falls back to the version 5 field where the run's version has none.** K29 needs this. The cost is that a field wrongly named at a lower version is read and no longer panics.
6. **`EdgeStream::write` itself does not refuse an unknown version.** It writes a manifest that says 6. The failure comes one step later, see "EdgeStream".

## The stated values

I wrote my own reader of the page (`mine.py`) before I read the author's scripts.

- **Typed rightly:** 0 differences between the page and `limits.rs` in all 42 examples: 995 cells (929 values, 66 "Responses" cells with 260 responses), 250 records, 13 digests, both end counts, run parameters, TICKs, and K23's other timestamp.
- **Counts reconciled:** 995 cells; 237 are replaced by a later row before a barrier, 9 are gone at the barrier, 749 are asked once; asked again at every later barrier where they still hold, that is 3,362. These equal the author's.
- **The 1,579 of the text inspector** counts facts on the page of `219f53ba`, which had 40 of the streams and no K32 or K33: 861 value cells + 65 "Responses" cells + 420 outcomes + 40 end counts + 13 digests = 1,399; for Y2, Y3, Y4, Y10, Y11 95 + 30 + 2 + 5 = 132; for Y14 31 + 17 = 48. Together 1,579. K32 and K33 add 68 values and one "Responses" cell: 929 + 66 = 995. Nothing is missing.
- **From neither program:** `gen_limits.py` reads the page only. Run on the page in a scratch directory, it gives `limits.rs` byte for byte.
- **A changed page is noticed.** Four builds with one change each, and each red: a cell (996,500 to 996,501), a record's amount, one digit of a digest, and one added row.

Decided by hand, worked from the rules:

| Place | Worked out | Result |
|---|---|---|
| K18, 15 Jan 12:05 | The barrier is 16 Jan 00:00. The repeated leg writes nothing, the hold of 12 Jan 11:00 ends on 19 Jan, no cycle closes: every cell counts. | right |
| K19, 12 Jan 09:30 | Requests 0 to 2 follow before the barrier of 13 Jan; only `request_limit` 2 stays, since a later `LIMIT_SET` changes nothing. | right |
| K33, 11:00 | Slot 264 is declined (response 15), 1,076,400 is settled, and the repeated leg 255 touches AUTH only: every cell counts. | right |
| Y12, 3 Feb 12:05 | The TICK of 13:00 credits 1,000; `payments_owed` 1 and `payment_next` 2 stay. | right |
| K24, sentence | 12 Feb is day 21,226, and `cut_day` is the day of the step, for slots 5 and 6. | right |

**PROOF-1290 was corrected to what is true, not fitted to the run.** 997,000 is 0xF3688 (low byte 136) and 998,000 is 0xF3A70 (low byte 112). Every AUTH byte before byte 8 is equal under both versions at epoch 13, so byte 8 (`open_to_buy`) is the first difference.

## Each program held by itself

26 defects of mine, each in the pipeline alone (P), in the oracle alone (O) and in both, over the 42 limit cases and the two cases of versions 4 and 5: 3,520 runs of `attack oracle --scale fast --case ID`. Without a plant all 44 cases are green, before and after.

- **No plant on one side ever turned the other side's assertion red.**
- **18 of the 26 turn their own side's stated values or digests red,** in each program. The other 8 are red by a stopped run only (finding 3). For those the shared plant shows that the stated values catch them: both sides' assertions are red there, and each reads only its own program.
- **All 26 shared defects are caught.** `MCC` is stated by no cell; the digests of Y1 and Y16 and the comparison of versions 4 and 5 catch it.

"Stopped early" counts the cases in which a run ended on the wrong number of records.

| Defect at version 5 | P: cases red (stopped early) | O: cases red (stopped early) | Both: cases red | One side named |
|---|---|---|---|---|
| DECL-COUNTED: a refused request is counted too | 26 (0) | 26 (0) | 22: K1, K3, K4, K5 … | yes |
| NEXT-LATE: `limit_next` stays at a refusal | 27 (0) | 27 (0) | 23: K1, K3, K4, K5 … | yes |
| LOW8: `limit_next` keeps 8 bits | 1 (1) | 1 (1) | 1: K33 | no, stopped |
| OVERTAKEN-OK: an overtaken or repeated request is within the limit | 3 (3) | 3 (3) | 3: K8, K11, K31 | no, stopped |
| BEYOND-UNCOUNTED: a request past the log's 16 entries is not tested | 4 (3) | 4 (3) | 4: K11, K12, K17, K33 | yes |
| ONE-LESS: one request fewer is allowed | 32 (26) | 32 (26) | 32: K1, K3, K4, K5 … | yes |
| BASE-REPEAT: a request below `window_base` is within the limit | 2 (2) | 2 (2) | 2: K14, K15 | no, stopped |
| WINDOW-COUNT: requests seen before the limit are refused | 2 (2) | 3 (3) | 3: K10, K14, K15 | no, stopped |
| SET-AGAIN: a second `LIMIT_SET` counts | 1 (1) | 1 (1) | 1: K19 | no, stopped |
| SET-NEVER: `LIMIT_SET` does nothing | 39 (27) | 39 (27) | 39: K1, K3, K4, K5 … | yes |
| OPEN-CLEARS: an opening clears the limit | 2 (2) | 2 (2) | 2: K6, K26 | no, stopped |
| CAP: limit 65,535 becomes 65,534 | 2 (0) | 2 (0) | 2: K13, Y13 | yes |
| RANGE: a limit out of range is accepted | 1 (1) | 1 (1) | 1: K28 | no, stopped |
| PAYLOAD: a payload that is not zero is accepted | 1 (1) | 1 (1) | 1: K28 | no, stopped |
| ORDER-FUNDS: funds tested before the limit | 1 (0) | 1 (0) | 1: K4 | yes |
| ORDER-ROUTE: limit tested before route and status | 2 (0) | 2 (0) | 2: K4, K6 | yes |
| NO-RESET: the close keeps the count | 38 (13) | 38 (13) | 15: K21, K22, K23, K24 … | yes |
| RESET-NEXT: the close clears `limit_next` | 38 (0) | 38 (0) | 9: K21, K22, K23, K24 … | yes |
| RESET-LIMIT: the close clears the limit | 38 (1) | 38 (1) | 11: K21, K22, K23, K24 … | yes |
| RESET-TICK: every step clears the count | 39 (14) | 39 (14) | 39: K1, K3, K4, K5 … | yes |
| GIVE-BACK: an expiry gives a place back | 33 (2) | 33 (2) | 6: K27, K30, Y1, Y6 … | yes |
| EXPIRY-OFF: version 5 ends no hold | 38 (1) | 38 (1) | 10: K25, K27, K30, Y1 … | yes |
| FEE-OFF: version 5 charges no late fee | 9 (1) | 9 (1) | 7: Y1, Y6, Y9, Y12 … | yes |
| OWED-OFF: version 5 keeps no owed payment | 8 (0) | 8 (0) | 6: Y1, Y6, Y9, Y12 … | yes |
| MCC: `mcc` of an approval one too high at version 5 | 42 (0) | 42 (0) | 4: Y1, Y16, expiry-versions-4-5, L1-versions-4-5 | yes |
| AFTER-END-OFF: the work after the end is left out at version 5 | 1 (0) | 1 (0) | 1: Y9 | yes |

WINDOW-COUNT is not quite the same defect in both programs, which is why K10 stops in the shared run; K14 and K15 catch it by stated values.

## The 26 lines

Each test was green without a plant before and after (40 of 40 tests). "Red" means red with my plant. Only the lines in findings 1 and 2 have a plant that stays green.

| Line | My plant | Result |
|---|---|---|
| 1259 | `limits` made from other settings | red |
| 1260 | one kind applied twice in `hostile-limits` | red |
| 1261 | two of the seven kinds exchanged | red |
| 1262 | `hostile-limits` with the kinds of version 4 only | red |
| 1263 | the oracle refuses legs from before the limit | red |
| 1264 | no `limits` case; none at `long` | red, red |
| 1265 | the seven kinds at the last barrier only; at `long` only | red, red |
| 1281 | K2 runs K1's stream; K29 at version 5 | red, red |
| 1282 | `mcc` off by one in the pipeline; in the oracle; agreement asked of K1 only | red, red, red |
| 1284 | the pipeline's values read from the oracle; values asked one barrier late; `limit_next` late in the pipeline | red, red, red |
| 1285 | the oracle's values read from the pipeline; `limit_next` late in the oracle | red, red |
| 1286 | only the first digest judged; `mcc` off by one in each program (Y1, Y16) | red, red, red |
| 1287 | `card.limit` also writes byte 46 | red |
| 1288 | the check allows bytes 40 to 45 of any slot | red |
| 1289 | version 4 run twice; expiry off in the pipeline; in the oracle | red, red, red |
| 1290 | a run compared with itself; `LIMIT_SET` without effect in each program | red, red, red |
| 1294 | off by one tolerated; STATEMENT values not judged; dead letters not judged | red, red, red |
| 1067 | the minimum of the last statement is 0 | red |
| 1068 | the two fee amounts exchanged for the oracle | red |
| 1234 | the oracle's term one day longer | red |
| 1177 | the owed bits named `reserved` | red |
| 1052 | late fee printed as 0; printed as the year's total | red, **green** (finding 1) |
| 1053 | the years counted together | red |
| 1055 | the ledger part left out; the larger part in place of the sum | red, **green** (finding 2) |
| 583 | waiting added to credited; the larger part in place of the sum | red, **green** (finding 2) |
| 584 | due of one statement only; missed limited to 1 | red, **green** (finding 2) |

## EdgeStream

`write` has an arm each for versions 1 to 5 and one for `Unknown`, with no catch-all. The version 5 manifest states the example's fees and term, `uncleared_permille` 0 and the default limits; a share of 10 is red. At version 6 `write` gives a manifest that says 6, and `card-year run` refuses it: `CARD-E-MANIFEST: ... rules_version is 6, this program follows 1 to 5`, exit 65.

## The author's own decisions

- The fallback in `value_failures` for K29: acceptable, see finding 5.
- `with_hold_days` raises a version below 4 to 4 and leaves 5 at 5 (run: 1, 3, 4, 5 give 4, 4, 4, 5). Right.
- The design change in `29bfe531` writes down what the page and section 9.4 already give. It loosens no requirement.

## Runs in my clone at `ca8662e7`

31 December 23:16 to 23:21, under the lock, 18 suspends before and after.

| Run | Result |
|---|---|
| `--lib` | 947 passed, 2 ignored, 50 s |
| `proof-compare` | 223 passed, 3 ignored, 57 s |
| `proof-matrix` | 118 passed, 158 s |
| oracle `late_fee` | 32 passed, 3 s |
| `attack oracle --scale fast` | 181 cases passed, 7 s |
| `attack oracle --scale release` | 242 cases passed, 0 failed, 13 s |

`compare --epochs all` ends with exit 0 for each:

| Fixture | Digest begins | Barriers |
|---|---|---|
| `slice` | `fd486ba3` | 32 |
| `payments` | `9d2750f6` | 67 |
| `fees` | `07d6462a` | 366 |
| `expiry` | `1ee4b27c` (as pinned) | 71 |
| `hostile-fees` | `8128fbe9` (as claimed) | 364 |
| `hostile-expiry` | `a83e48a4` (as claimed) | 70 |
| `limits` | `a06ff7ac` (as claimed) | 367 |
| `hostile-limits` | `8fe064c7` (as claimed) | 365 |

**Test names:** 3,522 in the merge's leg (3,504 passed, 18 ignored), 3,609 at the head. None gone, 87 new.

**Nothing outside the lane:** 20 files, none under `crates/` or `conformance/`, none of the checker lane's files, and no change to `BREAKS.md`. PROOF-1283, the checker's line, is rightly left open.

## The order of work

The code came before the failing tests, and it shows: the author's log of the red run has mostly missing cases and fixtures, which says little about what the tests hold. The evidence stands all the same. The stated values come from the page alone, a changed page is noticed, all 26 shared defects are caught, and every one of the 26 lines has a plant of mine that turns its test red.

## What went wrong in my own work

My first run of the plants for the 26 lines is void. One plant made the pipeline read bytes outside its mask in debug builds even when switched off, and 11 of 40 control tests were red. I repaired it, built again and repeated the run; the results above are from the second.

## Not verified

- The other suites at the head (`proof-check`, `proof-core`, kill, sim, attacks and the rest). I compared their test names only.
- `attack oracle` at `long`, and any kill run at version 5.
- The digests of `slice`, `payments` and `fees` against a pinned value: I ran them and they agree with the oracle, but I compared only the digests marked above.
- The digests of the seven `hostile-limits-<kind>` by `compare`; the release attack ran them.
- The 13 digests of the page from a source other than the page. I checked that they are entered rightly and that both programs give them.
- The plants of finding 2 against suites other than `--lib` and `proof-compare`, and that of finding 1 beyond the tests it names.
- The red run of `35018c7b`: I read the author's log and did not repeat it.

My scripts and logs are in `/tmp/claude-1000/s/932045526554/scratchpad/insp5b/` (`mine.py`, `apply.py`, `grid.py`, `lines.py`, `base.log`, `lines-final.txt`, `page.txt`, `grid.json`).
