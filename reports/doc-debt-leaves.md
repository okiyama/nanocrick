# doc-debt-leaves: engine, rules, world

Only the six named files were edited; nothing was built, tested or committed. Id check against `HEAD`: no duplicate, none gone.

| Leaf | Lines before / after | Reworded | Added | Decision rows | Highest new id |
|---|---|---|---|---|---|
| engine | 190 / 192 | 8 | 2 (RUN-141, RUN-142) | 1 | RUN-142 |
| rules | 291 / 292 | 9 | 1 (SETTLE-059) | 0 | SETTLE-059 |
| world | 234 / 237 | 10 | 3 (WORLD-235 to 237) | 1 | WORLD-237 |

## Engine

1. §4.3 (second bound). TICK-012 already so. See open point 1.
2. RUN-052, RUN-111 reworded; RUN-141 added (`sp.a`'s error wins over a source failure at `sp.b`); §5.4 "The images".
3. RUN-058; §5.4 "The images".
4. RUN-112; §5.4 step 8 and "The sinks"; decision row "When a sink exists".
5. RUN-044, RUN-106; §5.4, sentence below the table.
6. RUN-132 reworded; RUN-142 added (which files each check needs); §5.5.
7. RUN-026; §5.4 "The lock".

## Rules

8. AUTH-029 (refers to WIRE-117); §5.3 table, §2.3.
9. SETTLE-017, SETTLE-018 (`n < N`, not limited by `window_next`); SETTLE-059 added (slot neither read nor written); §6.2 step 2.
10. SETTLE-026; §6.3 confirm rule. SETTLE-027 had the same list "2, 3, 4 or 15" and was reworded too, though the item does not name it.
11. STMT-005, STMT-010; §6.4 (table condition and first bullet).
12. INV-017; §7, row V17.
13. INV-003; §7, row V3.

## World

14. WORLD-118; §7 row W6. The item says "control records"; the text says CHECKPOINTs, which is what W6 and WORLD-118 are about.
15. WORLD-122; §7.1 W10.
16. WORLD-123; §7 row W11.
17. WORLD-128; §7.1 W15; decision row "A record of unknown kind in the order of W15".
18. WORLD-120; §7.1, new bullet W8.
19. WORLD-127; §7.1 W14.
20. WORLD-005 reworded; WORLD-235 added (order of checks); §2.3. The `slot_count` limit is placed last, as §2.3 and `validate` have it; the item does not mention it.
21. WORLD-236 added; §8.4. WORLD-208 (`generate`, `mutate`) and WORLD-234 (failure before the rename) already so.
22. WORLD-086; §5.4 table.
23. WORLD-237 added; §4.5. WORLD-055 itself unchanged.
24. WORLD-207; §4.5 and §5.4 "Order of refusals", step 2.
25. WORLD-131 (scoped to manifests the reader accepts). WORLD-084 and the table of §5.4 already so.
26. Already so: no sentence asks the reader to judge the count lines or the slot plan.

## Open points, not resolved

1. **Item 1 / TICK-012 against item 11 / STMT-010.** For an account with `cycles_closed = C` whose cycle day closes, STMT-010 says the step skips the close. `settlement.rs` (`assert_bounds`) counts that close as due and panics; the oracle skips it. TICK-012 says "the number of times its cycle closes", which under STMT-010 is 0 there, so by the text no panic follows. The rules specs bind the pipeline to every line. No stream reaches this table. To decide: engine panics (TICK-012 must then say "closed days that are its cycle day", and STMT-010 be limited to the oracle or to tables without that bound), or engine skips and panics only when `cycles_closed > C`.
2. INV-004 and INV-006 still use `statement(a, c)` for `c` up to `cycles_closed − 1` without a bound by `C`. For `cycles_closed > C` those slots do not belong to the account. `proof/check.rs` skips V4 and limits V6 to `c < C`.
3. RUN-066 and RUN-113 say a sink "exists" without saying whether links are followed. `create_sinks` uses the storage's `exists`, which does not follow them, so on a fresh start a dangling link counts as existing there, unlike in step 8.

## Rulings on the open points

This section supersedes "Open points, not resolved" and the entry for item 1 above. No id was added.

1. ENGINE-TICK-012 reworded as ruled; engine §4.3 (second bound, and the skipped close at `C`); decision row "Closes beyond `C`". Engine totals: 11 lines reworded, 2 added, 2 decision rows.
2. RULES-INV-004 and RULES-INV-006 range below the smaller of `cycles_closed` and `C`; §7 rows V3, V4 and V6 say the same. Rules totals: 11 lines reworded, 1 added.
3. ENGINE-RUN-066 and RUN-113 name the storage's `exists`, which does not follow links; RUN-112 names step 8, which does; §5.4 "The sinks" states both.

Code to match, read and not changed:
- `settle/settlement.rs`: `assert_bounds` panics on closes due beyond `C`, and `close_day` has no skip at `C`.
- `proof/check.rs`: `statements` does not judge V4 when `cycles_closed > C`; INV-004 now judges it with the last statement below `C`.
