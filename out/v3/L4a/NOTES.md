# L4a: command line, report, digest text and checker at rules version 3

Branch `cc/v3-check`, started at `52b06114`. Line numbers below are of that commit, `PROOF-` stands after `NC-GYM-CARD-`.

## 1. What the code does at version 3 before any change

Read from the source, nothing run.

| Place | At version 3 today | Line |
|---|---|---|
| `proof/cli.rs` `--rules-version` | takes "1" and "2" only; "is neither 1 nor 2" | 575, 577 |
| `proof/cli.rs` `parameters()` | chains `PAYMENT_SETTINGS`; `--late-fee-first`, `--late-fee-repeat` are unknown flags (64, but as "unexpected flag") | 1050 |
| `proof/cli.rs` `--world` | `fees` unknown | 1055, design section 2 |
| `proof/rundir.rs` `default_name` | version line only at `== 2`; versions 1 and 3 hash the same tail | 004 |
| `proof/report_cmd.rs:108` | `== 2`: version 3 prints the line of version 1 | 579, 580, 1052, 1053, 1170 |
| `proof/digest.rs:133` | `== 2`: no `payments`, no `minimums` | 583, 584, 1055 |
| `proof/digest.rs:332` | `== 2`, literal 2: no `rules` | 582 |
| `proof/digest.rs` digest | does not look at the version | 585 (test only) |
| `proof/check.rs:169` | `version_2` is `== 2`: V19 to V23 neither evaluated nor skipped | 586 to 589, 591, 644, 188 |
| `proof/check.rs:265` | V21 not judged | 587, 1174 |
| `proof/check.rs:276, 285, 314` | payments taken as 0: false V2, V3, V4 on any stream with a payment | 174 |
| `proof/check.rs` V2, V3, V4 | no fee term: false breaks on any stream with a fee | 174 |
| `proof/check.rs` `minimum_payment` | no fee in it | 586 |
| `proof/check.rs:588` | V23 filter `== 2` | 644 |
| `proof/check.rs:650` | payments noted at `== 2` only | 589, 590 |
| `proof/check.rs` `stream_notes` | `taken` only above the highest | 1171 |
| `proof/check.rs` `arrived_payments` | next = number of the last taken + 1, wrong after one taken out of turn; `payments_owed` not looked at | 1171, 1173 |
| `proof/check.rs` | no V24, V25 | 1056, 1060 |
| `proof/check.rs:878` | floors of the suite `== 2` | 1063 (joined row) |
| `run/inputs.rs` | names a version other than 1, 2, 3 already | 666 (test at 3's lines) |
| `proof/run_cmd.rs` `check_choice` | compares version and parameters already | 646 (needs the flag) |

## 2. Red before code

`red-1.log`, run under the lock on 29 December 08:47, tests of the commit "before the code" over the code of `52b06114`: 39 tests fail (4 in `--lib proof::check`, 19 in `proof-check`, 16 in `proof-core`), each for the behaviour that is missing (messages in the log).

Green from the start, because the behaviour was there or is about what must not happen; each needs a plant instead:
`below_version_3_no_line_names_a_late_fee_or_a_total_of_fees` (1054), `below_version_3_neither_v24_nor_v25_is_evaluated_or_skipped` (1057), `at_version_2_a_fee_byte_breaks_v13_alone_and_is_named_as_reserved` (1058, 1059), `v13_leaves_the_fee_bytes_out_…`, `at_version_2_the_five_bits_belong_to_the_sum_that_waits`, `every_command_names_the_unknown_version_of_a_manifest_with_the_lines_of_version_3` (666).
The digest at version 3 (585) stands in a test that was red for another line.

## 3. After the code

Commits `53a390c8` (tests), `b3b57077` (code), `fc2f1f37` (the `compare` half of 1059, green when written), `4efdd490` (markers).
Not a test in the repository: `generate --world fees`, `mutate` with one of each of the 45 kinds, `run --check-invariants --keep-images all`, `check`, `compare --epochs all`, seeds 1, 2 and 3. All held: 0 violations, streams equal to the oracle, 14100, 7800 and 7400 cents of fees not on a statement at the end.

## 4. Plants

`plants.tsv`: number, line, defect, tests that went red. 75 planted by hand-written replacement and taken out again, 75 caught, 0 missed. Each ran only against the target that holds the line's tests (`--lib proof::check`, `--test proof-check`, or `--test proof-core` with the filters `fees::` and `versions::`), not against the whole leg.
A line about versions 2 and 3 was planted at version 3; at version 2 it rests on the tests that existed.
PROOF-201 asks for a test per invariant: V24 and V25 have plants 74 and 75, V1 to V23 rest on their older tests and on those of the version 3 forms.

## 5. Left open

- 1063, 1064, 1175 stay `[ ]`: they need the fixtures `fees` and `hostile-fees`, which stand on `cc/v3-compare`. That branch was not merged here.
- The rules lines cited by the new tests (RULES-STMT-063, 064, 075, 101, 103, 106 to 108; RULES-INV-*) are not in this lane's list; their markers were not touched.
- `gym/card-year/README.md` in the section "What was not attacked": the sentence of `cc/v3-world` (`81b74598`), that `check`, `run --check-invariants` and `report` do not follow version 3 and that no flag makes a version 3 stream, is wrong once this branch is merged. `cc/v3-compare` (`63055cc5`) changes it too. Not edited here.
- `src/proof/rundir.rs` is in neither lane's file list; `default_name` was changed for line 004.
