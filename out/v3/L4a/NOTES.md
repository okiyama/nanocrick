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
