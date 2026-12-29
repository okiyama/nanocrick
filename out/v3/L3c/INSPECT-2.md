MERGE

Closure check of `cc/v3-world` at `29448e9f` (merge of `cc/v3` at `0df5b169`, then four commits of the lane), 29 December 2026. All blocking findings of `INSPECT.md` are closed. I found no new one.

# 1. The seven lines

My 12 missed plants, rebuilt at `29448e9f`: **12 caught, 0 missed at version 3**. The same plants at version 2 only (11; 364 has none): **11 caught**.

| Line | Test that turned red |
|---|---|
| WORLD-364 | both tests of the edited manifest in `src/world/edited/tests.rs`; the fixture now has 2,345 and 1,234 |
| WORLD-132 (generator version, kind, SHA-256) | `a_base_that_is_not_an_intact_well_formed_stream_of_this_program_is_refused_with_65` |
| WORLD-085 (generator version, kind, seed) | `generate_refuses_a_target_that_holds_anything_but_the_requested_stream_and_changes_no_file` |
| WORLD-121 (payload, time) | `w9_is_reported_for_legs_that_differ_in_time_amount_or_payload` |
| WORLD-128 | `w15_is_reported_for_records_of_one_timestamp_out_of_rank_or_out_of_order_within_a_rank` |
| WORLD-225 | `w11_w13_and_w14_pass_over_a_data_record_of_no_known_kind` |
| WORLD-052 | `the_generators_oracle_is_built_from_the_run_parameters_with_run_tag_one` |

The tests come from the lines, not from the code: the expected values are those the version 1 tests already had, and each test now runs at every version its line names. `check_bytes` leaves out one case, a version 1 stream with a data record of `category_code` 5. That is the only code the lines W1 to W16 treat otherwise from version 2 on, so the exception is right, and a test of its own holds it.

**Range refusals (WORLD-004, 216, 313).** The gap the author found was real. The table `REFUSED` now runs through `validate` and through the reader at each version, with the expected parameter names unchanged. Four plants of mine were caught: `merchants` unchecked at 3, `prompt_max_s` unchecked at 2, the reader without `validate` at 2 and at 3.

# 2. README

The paragraph is true at this head. I ran each statement that a command can show:
- `run` and `compare` follow version 3.
- `check` and `run --check-invariants` exit 1 with violations over a run that equals the oracle.
- `report` prints neither payments nor late fees.
- `--rules-version` takes 1 or 2 only, and `--world` knows no version 3 set. No attack suite has a version 3 stream (read in `src/proof`).

I ran no `mutate` command. I found no other sentence in the README, `BREAKS.md` or the world documents that the merge makes false. The check and report lane must change this paragraph again.

# 3. Scope, code, pins

- Against `0df5b169` only `src/world`, world tests, `world-specs.md`, `BREAKS.md` and `README.md` differ. The merge itself changed nothing further.
- **Code under `src/world` since the inspection:** only the removal of `Rules::version_of_kinds`, in `check.rs` (two places), `edited.rs`, `generate.rs`, `mutate/edit.rs`, `mutate/targets.rs` and `params.rs`. No missing test forced it; my closing condition 6 asked for it. Three plants on the new expressions were caught (W16 at 3, the code above the highest kind at 3, an unknown version judged as 2).
- **Pins and fixtures:** no pin of version 1 or 2 changed, and no fixture file. The five world binaries are green without a plant: 207 (`world::` only), 83, 36, 10, 115. `slice`, `payments` and `fees` generate the same bytes as at `76515547`.
- The author's leg log adds up to 2,718 passed, 0 failed, 17 ignored.

# 4. The fork

| # | Condition | Result |
|---|---|---|
| 1 | `wire` knows version 3 | holds (read) |
| 2 | amounts handed over; an image made with others refused | holds by command: `CARD-E-IMAGE-FOREIGN`, 65, for each of the two amounts. RUN-201 is `[ ]` |
| 3 | `run`, `compare`, 208 fees | holds: `run` 0 with 0 dead letters; `compare --epochs all` 0 over 366 epochs. The exported image holds the oracle's 576 statement slots byte for byte, 208 with a late fee |
| 4 | `check` evaluates V19 to V25 | open: V1 to V18 only, 542 violations |
| 5 | no `== 2` for "has payments" in `src/proof` | open; the author's list of places is right. `kills.rs:304` chooses version 2 streams by intent: look before changing it |
| 6 | `version_of_kinds` gone | holds |
| 7 | README | holds at this head |

A version 3 manifest without `late_fee_first`, without `late_fee_repeat` or without both is refused by `run` with `CARD-E-MANIFEST`, 65. Without both I also tried `compare`, `check`, `report summary` and `check-stream`: 65 each.

The earlier danger is gone: `check` no longer passes a version 3 run in silence, it fails it. Until conditions 4 and 5 hold, a red `check` at version 3 says nothing. `report` still leaves payments and fees out without a word.

**The test condition 2 needs (ENGINE-RUN-201).** Model: `an_image_of_the_same_stream_under_the_other_rules_version_is_foreign` in `tests/run-assemble.rs`.
1. Three version 3 manifests of one `ingress.bin`: base, another `late_fee_first`, another `late_fee_repeat`. Assert that their texts differ in that line and in `identity` alone.
2. Run the shortest stream (it has a TICK and a CHECKPOINT) under one of them. `check_images` with its own manifest gives `Valid`.
3. With each other manifest it gives `CARD-E-IMAGE-FOREIGN`, 65. Try both directions, and 0 as one of the amounts.
4. Plant to turn it red: leave one fee line out of the bytes `Manifest::identity` hashes, once for each line.

# What I ran and did not verify

Under the lock, no suspend: 30 plants (all caught), the five world binaries unplanted, the commands above in a release build. Logs: `run3.out`, `fork2.log`, `plants3.json` in `/tmp/claude-1000/s/932045526554/scratchpad/insp-l3c-f9Nh`. For a plant I stopped at the first binary that turned red.

Not verified: the full leg (log only), the causes of the 542 violations, kills and attack suites at version 3, set `year` at version 3, and the code that came in by the merge.
