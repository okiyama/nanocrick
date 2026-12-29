# Lane L3c: repairs after the inspection

Branch `cc/v3-world`, inspected at `76515547`. Head after the repairs: `29448e9f`.

| commit | content |
|---|---|
| `5bfc6ddd` | merge of `cc/v3` at `0df5b169` |
| `f0f4603e` | the missing tests |
| `e6f8bf76` | `Rules::version_of_kinds` removed (closing condition 6) |
| `81b74598` | README: what follows version 3 and what does not yet |
| `29448e9f` | tests: the refusals of `validate` and of the manifest reader at versions 2 and 3 |

Changed against `cc/v3`: `src/world`, world tests, `world-specs.md`, `BREAKS.md`, `README.md`. Nothing under `src/proof`,
`src/wire`, `src/ops`, `src/settle` or `src/run`. The fixtures of versions 1 and 2 are untouched.

## The lines, their tests, the plants

A plant changes one clause at one rules version only. `plants-fixes.log` has each diff, the red tests and the first
messages. All five world binaries ran for each plant.

| Line | Plants (each at 3 only and at 2 only) | Test that turned red |
|---|---|---|
| 364 | `364-edited-default` (3 only) | `an_edited_manifest_of_a_version_2_or_3_base_copies_…`, `…_is_written_beside_the_stream_and_read_again` |
| 132 | `132-generator`, `132-kind`, `132-sha` | `a_base_that_is_not_an_intact_well_formed_stream_of_this_program_is_refused_with_65` |
| 085 | `085-generator`, `085-kind`, `085-seed` | `generate_refuses_a_target_that_holds_anything_but_the_requested_stream_and_changes_no_file` |
| 121 | `121-payload`, `121-time` | `w9_is_reported_for_legs_that_differ_in_time_amount_or_payload` |
| 128 | `128-clearing` | `w15_is_reported_for_records_of_one_timestamp_out_of_rank_or_out_of_order_within_a_rank` |
| 225 | `225-w14` | `w11_w13_and_w14_pass_over_a_data_record_of_no_known_kind` |
| 052 | `052-tag` | `the_generators_oracle_is_built_from_the_run_parameters_with_run_tag_one` |
| 122, 125, 117 (mine) | `122-w10`, `125-w13`, `117-w5` | the test of W10, of W13, of W5, and others |
| 216, 313 (mine) | `313-reader` | not caught in the first run; now `a_manifest_with_a_parameter_outside_its_accepted_values_is_exit_65` |
| 004, 217, 218 (mine) | `004-range`, `217-count`, `218-label` | the version 1 test of each line, which now runs at each version |

The first twelve plants are the inspector's. All twelve are caught at version 3 and, but for 364, at version 2. The last
two rows are in `plants-fixes-reader.log`.

Two plants of mine on WORLD-097 stayed green and break no line. The reader refuses a surplus line and, after that, any
text that differs from the one its values give. With either check removed at one version, the rest of the reader still
refuses every text tried; at version 1 that includes every one-byte change. With both removed at 2 or at 3, five tests
turn red (`plants-fixes-reader-2.log`).

Version 2 had the same gaps for 085, 121, 128, 132, 225 and 052. The same tests close them.
WORLD-364 has no version 2 half: there are no amounts.

What the tests do now:

- `check_bytes` in `tests/world-check.rs` judges a stream under a version 1 manifest again at 2 and 3, and requires the
  same findings. The lines W1 to W16 name no version except for `category_code` 5, so a stream with a data record of
  that code is left out. A test of its own holds this rule, so that the repetition cannot fall away unseen.
- `a_base_that_is_not_an_intact_well_formed_stream_of_this_program_is_refused_with_65` and
  `generate_refuses_a_target_that_holds_anything_but_the_requested_stream_and_changes_no_file` run at each version. The
  second one tries the kind `mutated` beside `edited`.
- The version 3 bases of `src/world/mutate/fixture.rs` have the amounts 2,345 and 1,234.
- `the_generators_oracle_is_built_from_the_run_parameters_with_run_tag_one` reads the tag at each version.
- `all_refused_at_each_version` in `tests/world-params.rs` reads each refused text of version 1 again with the lines of
  versions 2 and 3 added. The range tables of `validate` run at each version. The inspector did not name this gap; my
  plant `313-reader` found it, at version 2 as well.
- Four test names that said "version 2" and meant 2 and 3 are corrected.

## Removing `version_of_kinds`

`wire` knows the kinds of version 3 on the merged tree, so the helper was a second statement of them. My first removal was
wrong: two places in `src/world` compared the version with 2 (the code above the highest kind in `mutate/edit.rs`, the
count of payments in W16 in `check.rs`), and the helper had hidden them. Eleven world tests went red. Both places now ask
`RecordKind::all`. The one rule left in the checker is WORLD-312: an unknown version is judged as version 1.

## The fork on the merged tree

Set `fees`, release build, under the lock. The log is `fees-merged.log`.

| command | exit code | what it printed |
|---|---|---|
| `check-stream` | 0 | well formed |
| `run` | 0 | 7,301 records, 366 epochs, 0 dead letters, 576 statements |
| `compare --epochs all` | 0 | 366 epochs compared; egress and dead letters equal over their whole length |
| `check` | 1 | 542 violations, V1 to V18 evaluated |
| `run --check-invariants` | 1 | V4 at `posted_balance`, among others |
| `report summary`, `report statements` | 0 | no payments, no late fees |
| `mutate`, then `run` and `compare` over its result | 0, 0, 0 | 2 dead letters, reason 11, as requested |
| `run`, `compare`, `check`: version 3 manifest without the two fee lines | 65 | `CARD-E-MANIFEST` |
| the five commands: such a manifest with the lines of version 1 or 2 | 65 | `CARD-E-MANIFEST` |
| `run` in a directory with a finished run, one fee amount changed | 65 | `CARD-E-IMAGE-FOREIGN`, for each amount |

The violations of `check` are taken for false alarms because `compare` finds the images equal to the oracle's at every
epoch. I did not trace each of the 542.

## The inspector's closing conditions

| # | Condition | State |
|---|---|---|
| 1 | `wire` has the kinds and layouts of version 3 | holds (read in `record.rs` and `layout.rs`) |
| 2 | The pipeline gets the fee amounts, and an image made with others is refused | holds in the commands above; ENGINE-RUN-201 is still `[ ]`, and I found no test that names it |
| 3 | `run` 0 without dead letters, `compare` 0, 208 late fees | holds; 208 counted in the exported image |
| 4 | `check` evaluates V19 to V25 | waits for the check and report lane |
| 5 | No `== 2` for "has payments" in `src/proof` | waits: `digest.rs:133` and `:332`, `report_cmd.rs:108`, `rundir.rs:79`, `check.rs:169`, `:265`, `:276`, `:314`, `:588`, `:650`, `:878`, `measure/section.rs:290`, `kills.rs:304` |
| 6 | `version_of_kinds` removed | holds |
| 7 | README | holds for this head; the check and report lane must change the paragraph again |

## Corrections to FOR-INSPECTOR.md

The table there says that `38db6fe9` holds four test corrections. It changes only the pin. The corrected expectations
are in `18786f6e`, whose message does not say so.

## The full leg

Under the lock at `29448e9f`: 2,718 green, 0 red, 17 ignored (`leg-29448e9f.log`). Against `leg7-0df5b169.log`: nothing
red, 25 names gone, 63 new (`leg-comparison-fixes.txt`). 21 of the 25 are explained in FOR-INSPECTOR.md; the other four
are the test names corrected in `f0f4603e`. The leg ran twice: first at `81b74598` with the same totals, then again
because the plant `313-reader` led to one more commit, of tests only.

## Not verified

- The year at version 3, and any attack suite at version 3. No set or flag offers them.
- Kill runs at version 3.
- `check` at version 3 beyond its exit code and its count of violations.
