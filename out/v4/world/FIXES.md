# World lane of version 4: fix round after the inspection

Branch `cc/v4-world`, worktree `/home/julian/Projects/nanocrick-v4-world`, not pushed. Inspected head: `d6bbc4a0`.

| Commit | What |
|---|---|
| `dd89a5b5` | Tests: findings 3 and 4, and the citations |
| `6427a33f` | Text: finding 2 |

No program code changed. Finding 1 is untouched: nothing in `src/run`, `src/wire` or the three `hold_days: 0` callers.

## Finding 2: sentences before and after (`world-specs.md`)

All five lines stay `[x]`. Only the part that changed is quoted; the rest of each sentence is as it was.

| Line | Before | After | Tests that name the line and hold it at version 4 |
|---|---|---|---|
| WORLD-244 | "on parameters of another rules version than 2 and 3, an unknown one included" | "... than 2, 3 and 4, an unknown one included" | `tests/world-params/pay.rs`: `a_payment_setting_at_any_version_but_2_3_and_4_...`; `tests/world-params/holds.rs`: `at_version_4_every_setting_of_every_version_can_be_set_each_alone` |
| WORLD-304 | "... the default late fee amounts of §2.5 there for 3, and for any other number an `Unknown` ..." | "... §2.5 there for 3, `V4` with the same payment settings, the same late fee amounts and the default hold settings of §2.6 there for 4, and for any other number an `Unknown` ..." | `tests/world-params/pay.rs`: `rules_of_a_number_are_version_1_version_2_3_or_4_...` |
| WORLD-216 | "of `world-design.md` §2.1, §2.2, §2.4 or §2.5" | "of `world-design.md` §2.1, §2.2, §2.4, §2.5 or §2.6" | `tests/world-params/holds.rs`: `a_version_4_manifest_with_a_setting_that_validate_refuses_or_none_at_all_is_exit_65` |
| WORLD-339 | "`278`, `279`, `313` or `359` to `361` names" | "`278`, `279`, `313`, `359` to `361` or `383` to `385` names" | the same test |
| WORLD-368 | "has the line `rules_version = 3`, otherwise only the lines of rules version 1 or only those of rules version 2, a last line `identity` ..." | "has the line `rules_version = 3` and otherwise only the lines of rules version 1 or only those of rules version 2, or the line `rules_version = 4` and otherwise only the lines of one of the rules versions 1, 2 and 3, and if it has a last line `identity` ..." | `tests/world-params/holds.rs`: `every_command_over_a_manifest_that_says_version_4_with_the_lines_of_a_lower_one_...`, which now cites 368 too |

`world-design.md` is unchanged. I searched it for the versions and for "payment setting" and read the comments of section 11: they already say 2 to 4, or name `V4`.

## Finding 3: tests, each seen red

The plants are the inspector's own (`plants.py`, copied, source text unchanged), built over a copy of this branch with the new tests. The unplanted copy passed 507 of 507 in the same run.

| Plant | Line | Test that names the line | Result |
|---|---|---|---|
| 17 | WORLD-376 | `a_term_shorter_than_the_longest_clearing_lag_is_exit_64_and_named`, now with shares 0, 10 and 1,000 | red, the only one |
| 23 | WORLD-131 | new: `a_finished_target_that_differs_in_one_setting_of_versions_3_and_4_alone_is_refused_with_64` | red, the only one |
| 28 | WORLD-388 | new: `w19_is_reported_beside_w14_for_a_late_clearing_that_does_not_match_its_request` | red, the only one |
| 11 | WORLD-349 | `the_generators_oracle_charges_the_late_fee_amounts_of_a_version_three_or_four_world_and_none_below_it`, now at version 4 too (renamed) | red, with 5 others |
| 33 | WORLD-391 | `clearing_after_expiry_touches_the_clearing_alone`, which now cites 391 | red, with 1 other |
| 36 | WORLD-138 | new: `clearing_after_expiry_draws_its_targets_under_its_number_46` | red, with 4 others |

The new WORLD-131 test changes one setting at a time: `hold_days`, `uncleared_permille`, `late_fee_first`, `late_fee_repeat`. Only the `hold_days` case was seen red.

Red logs: `fix-red/outcomes.log` and `fix-red/plant-<number>.log`.

## Finding 4: names (`tests/world-check/payments.rs`)

- `a_data_record_of_category_5_is_counted_as_a_payment_at_versions_2_and_3_and_as_other_elsewhere` is now `..._at_versions_2_3_and_4_and_as_other_elsewhere`
- `w17_and_w18_are_reported_at_versions_2_and_3_only` is now `..._at_versions_2_3_and_4_only`
- `a_payment_is_a_record_of_no_known_kind_at_every_version_but_2_and_3` is now `..._but_2_3_and_4`

## Runs, under the machine lock, at `6427a33f`

| Run | Dec 29 | Result | Log |
|---|---|---|---|
| Pin targets: `world-gen`, `world-check`, `world-mutate`, `world-params`, `proof-matrix`, `proof-core` | 16:32:46 to 16:36:56 | exit 0; 609 passed, 0 failed, 3 ignored | `pin-targets-6427a33f.log` |
| Whole leg: `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast` | 16:36:56 to 16:51:54 | exit 0; 2,834 passed, 0 failed, 17 ignored | `leg-6427a33f.log` |

Compared by name with the inspector's leg at `d6bbc4a0` (2,831 passed, 0 failed, 17 ignored), in `fix-leg-comparison.txt`: three tests are new, four are renamed (the three of finding 4 and the WORLD-349 test), nothing went from green to red or ignored, and nothing else is gone.

No suspend fell in the leg: the kernel log held 10 lines `PM: suspend` before and after it, the last from Dec 28 19:41. The worktree was clean at the start of both runs and is clean now. No pinned digest changed.

The 17 ignored tests were not run.
