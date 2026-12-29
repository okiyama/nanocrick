# For the inspector: the world side of rules version 4

Branch `cc/v4-world`, base `4f817f79`: `d7c4e8d9` failing tests, `f4916f0a` code and pins, `09eaab35` markers and citations,
`d6bbc4a0` one more test (WORLD-378, after a missed plant).
Lines NC-GYM-CARD-WORLD-369 to 404.

## Claims to check

1. **Every manifest of version 4 states all its lines, and no other manifest has one.** Writer, reader, and every command over
   a manifest that says version 4 and lacks one: 65 `CARD-E-MANIFEST`, no file changed (`tests/world-params/holds.rs`).
2. **Refusal order.** `hold_days`, then `uncleared_permille`, after the late fee amounts; the rule that joins `hold_days` with
   `clearing_lag_weights` after the burst rule and before `slot_count`.
3. **The draw.** Concern 12, first draw, key account, key day, candidate. Told a second time in `gen_expected.rs::never_cleared`.
   The hit comes before the range is looked at (WORLD-379). `pay_tests.rs` asserts that the sample holds clearings beyond the
   range that the draw hits.
4. **W19 goes by the number of the TICKs.** One boundary function, `WorldParams::term_boundary`, serves `check` and `mutate`.
   They therefore share a mistake there. What is independent of it: the hand-made tables in `tests/world-check/holds.rs` and
   `src/world/mutate/fixture.rs` (`expiring`), and the oracle in WORLD-398, 399 and 404.
5. **A request that a TICK cuts in two.** The second leg is a request of its own (§7.1), so the term counts from it. My first
   test said otherwise and was wrong; see "Tests that were wrong".
6. **Versions 1 to 3 are untouched.** Their pins, fixtures and the set `fees` have their old values in the pin targets and the leg.

## Red before the code

- `red-1-skeleton.log`, at the tree of `d7c4e8d9` (types only): 205 of 503 fail: world_check 84, world_params 45, world_gen 11,
  world_mutate 5, unit 60. The reasons are the missing defaults and settings, the oracle's refusal of `HOLD_DAYS` 0, and the
  manifest without its lines.
- **Weak spot.** In world_check 83 of the 84 are red because `wire` refuses version 4, before any property is judged. That log
  does not show the W19 tests red for W19. The plants "W19 never", "one step late" and "one step early" do.

## Tests that were wrong, corrected against the text and not against the code

`red-2-wrong-tests-corrected.log` has the run that showed them.

- `tests/world-gen/expiry.rs` counted stored seconds from one period before the range. RULES-WIRE-016 says one day. Three floor
  tests failed on it.
- W19 and a request cut in two: claim 5.
- `mutate/tests/holds.rs` expected W10 for every application. It holds only where a message stands between the clearing and its TICK.
- The version 4 fixture had a term of 2 days beside 5 clearing lags, which the reader refuses (WORLD-385).

## The set `expiry`

`before-the-pins.log`, measured with the oracle. 6,924 records, 2,755 requests, 1,044 approved, 842 clearings, 22 beyond the
range, 180 never cleared (1,044 = 842 + 22 + 180).

| Line | Floor | Count |
|---|---|---|
| 397 | term over within a day | 144 of 174 expired |
| 398 | term over exactly at a step | 30 |
| 399 | cleared at the last step in time | 33 |
| 400 | approved at version 4, declined at version 3 | 361 |
| 401 | expiry at the close of a cycle | 17 |
| 402 | late fee and expiry in one cycle | 8 of 15 late fees |
| 403 | flags other than 0 at a CHECKPOINT | 0 at each of 71 |
| 404 | kind 46 once: approvals with `AFTER_END` | exactly 1, at each of 25 seeds |

No parameter of the set was changed.

| Stream | Records | `ingress_sha256` |
|---|---|---|
| `expiry` | 6,924 | `c7bbd2d91f97245376b2799404496aa1afbaa3d3458c4454ce4ae0d5216c7697` |
| `hostile-expiry` (46 kinds once, seed 1) | 6,969 | `b4f4161514d74eab569c204356ef72eb973f0961517b74c3896f25d0a1ca5200` |
| `hostile-expiry-clearing_after_expiry` (count 3, seed 1), not pinned | 6,924 | `3f637b08f4509ad0c87ef3c3b0ccfa635f6736a4b0c1e79c54cbfb57d6961f06` |

Identity of `expiry`: `4b403aa9c9f91e95e1e6901919f69fbc60685b363de27ca0fa1c9e88a3f60f4d`.

For PROOF-1219 and 1220, by the oracle alone: `hostile-expiry` ends with 1 approval that is `EXPIRED`, posted and `AFTER_END`,
and 26 dead letters; the other stream with 3 and none.

## Runs

- `leg-09eaab35.log`: the whole leg, 2,830 passed, 0 failed, 17 ignored; the base has 2,778, 0 and 17. By name
  (`leg-comparison.txt`): nothing red, 28 names gone and 80 new. The 28 are renamed tests whose names listed the versions 2 and 3.
  No suspend in the run.
- **The leg ran at `09eaab35`, not at the head.** `d6bbc4a0` adds one unit test and changes no other line. It has the run in
  `unit-after-the-leg.log` only.
- `pin-targets-f4916f0a.log`: the six pin targets, 608 passed, 3 ignored.
- At the end of the leg log: over a complete version 4 stream, `check-stream` says well formed (0) and `run` refuses with 65.

## Plants

`plants.py` (43 plants, each alone in a copy of the source, built with `opt-level` 1), outcomes in `plants-outcomes.txt`.
The copy lacks the two pins of `expiry`, so no plant counts as caught by a pin.

- First pass: 42 caught, **1 missed**: the `UNCLEARED` draw keyed by the day of the purchase and not by its key day. They
  differ only for a burst that runs past midnight, and no sample held an approved one with another draw. The new test
  `a_purchase_of_a_burst_that_runs_past_midnight_is_never_cleared_by_the_draw_of_its_key_day` requires more than 20 of them.
- Plants at version 4 only on older lines: 132, 191, 251, 282, 283, 284, 305, 345, 349, 358.
- `hold_days` 0 (plant 8) is caught by the refusal order alone. The joined rule refuses 0 as well, so the exit code is the same.
- No plant was made for WORLD-395, 396 (the pins; both tests were red until the values were entered) and for 397 to 402 one by
  one: those measure the set, and no single line of code belongs to them.

## Not covered

- The set was generated with a debug build and with `opt-level` 1, not with `--release`.
- Older lines that name version 4 and have no plant of their own were not planted one by one; they rest on the harnesses that
  repeat every hand-made case at version 4 (`check_bytes`, `mutated`, `hear`, the manifest loops).

Second pass: plant 18 is caught by the new test, so all 43 are caught at `d6bbc4a0`.
