MERGE

Inspection of `cc/v3-pipe` at `1f516f54` against `01bd6217`. Clone, plants and logs of this inspection:
`/tmp/claude-1000/s/932045526554/scratchpad/insp3b.XNv3/` (`plants.py`, `result.py`, `logs/`; it does not survive a restart).

## Blocking findings

None.

## Other findings, by weight

1. **`card-year check` reports false breaks at version 3, it does not only miss some.** `src/proof/check.rs:276` (`!= 2`) and `:285-288`
   (`match … { 2 => …, _ => 0 }`) take `payments` and `cycle_payments` as 0 at version 3, and `:314` does so for V3. So V2, V3 and V4
   fail on images in which a payment has been credited. Seen: the stream `payments` under a manifest turned into version 3 by hand gives 1,098
   lines `failed: V2`, 877 of V3 and 396 of V4 in one `card-year run --check-invariants` and one `check`. Lines 276 and 285 are not in the
   author's list, because they do not test `== 2`. The proof lane has to change them. The full list stands below.
2. **`card-year run` accepts a version 3 manifest that states no fee amounts, and runs it with both at 0.** That is how the run of finding 1
   was made: `rules_version = 3`, the payment lines removed, the identity computed anew. The world's reader gives `Rules::Unknown(3)`, `check_lines`
   (`src/run/inputs.rs`) lets 3 through, and `run_constants` falls into `_ => (0, 0)`. The reader is the world lane's and the lines about it
   (WIRE-143, ENGINE-RUN-144, 147) are open, so no marked line is broken, and the merge of that lane should end it: check it then. Until
   then the author's sentence that nothing runs `card-year run` at version 3 holds for generated manifests only. A `run_constants` that names
   `V1 | V2(_)` and refuses the rest would not depend on the reader.
3. **The look-back of the late fee is untested from cycle 13 on** (RULES-SETTLE-069, ENGINE-SETTLE-080). A plant that looks back five
   cycles instead of six once `cycles_closed` is above 12 passes `wire`, `ops`, `settle` and `run-assemble`.
   `tests/settle/fees.rs:620` runs `v` over `1..=12`. The code is right there (it does not depend on the size of `v`), and the line is
   defended for `v <= 12`, so this does not block. Wish: `v` up to at least 20.
4. **`tests/alloc.rs` runs versions 1 and 2 only.** At version 3 the hot path is held by the source scans alone. I added five streams of
   version 3 in a clone (`payments`, `hostile-payments`, `calendar`, and two of them with the payment numbers exchanged in pairs; 27 to 168 fees on
   statements, up to 69 accounts with owed numbers at the end): 0 allocations in all four shapes. The code is right, the test is missing.
5. `tests/ops/payments.rs` keeps some tests of lines that now say "2 or higher" at version 2 only (for example
   `an_account_can_make_65_535_payments…`, `a_direct_call_with_number_65_535…`, `card_issuer_drops_category_code_5…`). Each such
   line has another test at version 3 (`tests/ops/overtaken.rs`), and plants that work at version 3 only are caught there (Q50, Q52, Q57).
6. Test names that say less than the test does: `no_data_record_at_version_2_changes_what_only_a_tick_may_change` also runs version 3;
   `every_account_of_a_loaded_table_is_credited_with_all_48_bits…` runs version 3 through `tick_at_2_and_3`, where it is 43 bits.
7. `mutants.txt` has no mutant of a rule of version 3 (owed numbers, late fee, look-back, 43 bits). No tool runs version 3 yet; the
   proof lane needs them.
8. ENGINE-RUN-113 is among the lines left `[ ]` without a reason that has to do with version 3. It was open at the base, its two tests in
   `tests/run-start.rs` pass, and the diff touches neither. Not this lane's.

## Code against text

Read line by line: `ops/network.rs`, `settle/settlement.rs`, `wire/{layout,plan,consts,record}.rs`, `run/constants.rs` against
rules-design §4.4, §4.5, §5.6, §6.1, §6.4 to §6.6, §10.3, §10.4 and engine-design §3.2, §4.1, §4.3, §5.1. No difference found.

Worked by hand through `take_in`, `owed_after`, `take_owed` and the settlement step:

| Case | By the code | Page |
|---|---|---|
| T2 | 6 on an empty slot: 6 passed over, n = 5, owed 31, next 7. 5: 7 − 5 = 2, bit 0, owed 30. 1: 6, bit 4, owed 14. 0: 7, out of reach, lost. Window 7,000 | equal |
| T3a / T3b | 9: 31, next 10. 15 passes over 5: 31, next 16; 10 is 6 below, bit 4: 15. 16 passes over 6: 31, next 17; 10 is 7 below: lost | equal |
| T5 | 0: 0. 2: (0 << 2) + 1 = 1. 5: (1 << 3) + 3 = 11. 1: bit 3, 3. 4: bit 0, 2. 3: bit 1, 0. Window 63,000 | equal |
| T6b | 25 Jan 00:00: 1,000 < 6,000, mark, fee min(3,000, 6,000), balance 602,000. 01:00: 6,000 credited, 596,000, mark and fee stay. S1: minimum 5,960 + 3,000 = 8,960; next fee 4,100, end 600,100 | equal |
| T11 | 65,534: 31, next 65,535, no overflow. 65,533: 30. 65,529: bit 4, 14. 65,528: lost | equal |
| F0, F1 | fee 3,000, S1 603,000 with minimum 6,030 + 3,000 = 9,030; repeat 4,100, S2 607,100 with minimum 10,171; repeat, end 611,200 | equal |

The constants of all of T1 to T12, F21 and F22 in `tests/settle/overtaken.rs` and `fees.rs` were compared with the page by eye: equal.

## Versions 1 and 2

- `git diff 01bd6217 1f516f54` is empty for `gym/card-year/fixtures`, `crates`, `conformance`, `gym/card-year/oracle`, `gym/card-year/src/world`.
- Pins green on the unplanted clone: `proof-matrix` 87, `proof-core` 230, `world-gen` 23, `world-mutate` 7, `world-params` 95 (3 ignored).
- By reading: mask of 48 bits at version 2, no fee field read or written, amounts 0; `store_u48` now follows a load of the same bytes.
- Plants that let version 3 into version 2 are caught: 43 bits (P13), late payments taken (T3), late fees (T4), amounts judged (T5).

## Tests changed in step A

None was bent to the code. The hour range `2..4*24` is forced (cycle day 28 closes in the TICK of hour 96); the rows `bits` and
`payments_owed` follow from WIRE-104 and 148. `tick_at_2_and_3` clears bits 43 to 47 and the fee bytes on two copies before it compares
versions 2 and 3; that is the premise of WIRE-145 and 146 (no number owed) and it hides nothing they forbid. The run under test
still works on the uncleared table, and `tests/settle/overtaken.rs` runs version 3 with the bits set.

## Hot path

Read: no allocation and no forbidden call in the new code. Commit `121a99e0` is a real fix, not a way round the scan: `.min`, `checked_sub`
and `.filter` became plain comparisons, and the field name `repeat`, which the word list forbids, moved behind `LateFees::amount`,
two lines in `wire/plan.rs` that return one of two `u16`. None of the replaced calls allocated either; the scan did not know them.
`LateFees::amount` itself is called by settlement only, whose scan reads words and not calls into `wire`; I read it.

## Call sites in `src/proof`, `mutants.txt`

- `digest.rs:93`, `check.rs:266` and `:434` differ by the version argument alone. At version 2 it selects 48 bits, as before.
- All 52 `find` texts of `mutants.txt` stand exactly once in the sources. The four re-spelled entries (`M-PAY-WINDOW-KEPT`,
  `M-PAY-WINDOW-32-BITS`, `M-PAY-LATE-CLEARS-MARK`, `M-PAY-NO-PERCENTAGE`) make the defect their comment names. At version 3
  `M-PAY-NO-PERCENTAGE` would also drop the fee from the minimum; it is run at version 2 only.

## What `src/proof` and its surroundings still need at version 3

The author's thirteen places are right: `digest.rs:133`, `:332`; `check.rs:169`, `:265`, `:314`, `:588`, `:650`, `:878`; `report_cmd.rs:108`;
`rundir.rs:79`; `kills.rs:304`; `measure/section.rs:290`; `compare/payments/tests.rs:1049`. The list is not complete. To add:

- `check.rs:276` and `:285-288`: see finding 1.
- `check.rs`, `minimum_payment` (`:339`) knows no late fee: V19 fails on each statement with a fee whose 1% counts.
- V2, V3, V4: the terms `late_fee` and `cycle_late_fee`. V24 and V25: missing. V5 and V13 follow `fields`/`reserved` and need nothing.
- V22: `stream_notes` (`check.rs:650` on) takes a payment only above the highest number, and `arrived_payments` judges no `payments_owed`.
  It also sets `payment_next` from the *last* payment taken, which is wrong once a payment is taken out of turn; it must be the highest.
- `check.rs:710-715`, `fixtures.rs:16` and `:85-90`, `compare.rs:771`, `compare/worlds.rs:79`, `matrix.rs:101-103`, `determinism.rs:37`,
  `kills.rs:67`: lists of streams and kinds without one of version 3; `mutation_kinds(3)` is empty (`world/request.rs:63`).
- `compare/payments.rs:62` gives run constants with both amounts 0, while `:72` writes a manifest with `Rules::of(rules_version)`, which is
  `Unknown` for 3 here and will carry the default amounts later. A stream taken to version 3 with `at_version(3)` would then be run with one pair and
  judged with the other.
- `compare.rs:643` names a differing byte by `byte_name`, which gives `payments_window` for bytes 32 to 37 also when only `payments_owed` differs.
- `digest.rs`: no line for fees. `report_cmd.rs:108`: no fee on a statement, no owed numbers on a ledger.
- `cli.rs:35`, `:183-187`: no `fees` world, no flags for the amounts, version 3 refused.
- World lane, at this base: `check.rs:142`, `:479` (`!= 2`), `manifest.rs:180`, `:246`, `mutate/edit.rs:166`, `params.rs:402`, `:411`, `:455`, `:517`,
  `:596`, `generate.rs:297`.
- `tests/alloc.rs`: streams of version 3. `mutants.txt`: mutants of version 3.

## Plants

One at a time in a clone; each run is `wire`, `ops`, `settle`, `run-assemble` under the machine lock. Unplanted: 85, 137, 152, 25 passed.

Lines whose tests were never seen red. In each case the named test failed:

| Plant | Line | Failed |
|---|---|---|
| A1 amounts cut to 16 bits in `run_constants` | RUN-149 | `a_manifest_with_a_late_fee_amount_above_65535…` alone |
| A2 amounts swapped | RUN-200 | `assemble_hands_the_amounts…` and the one above |
| A3 fee only for an account this process has settled something for | ENGINE-SETTLE-084 | `a_run_resumed_after_a_fee…`, `a_run_stopped_at_any_checkpoint…` |
| A4 repeat amount decided from the memory of the process | ENGINE-SETTLE-085 | `a_run_resumed_after_a_fee…`, `assemble_hands…` |
| A5 version 3 always scans | ENGINE-SETTLE-086 | `a_step_visits_the_same_approvals…`, `over_wild_streams…` |

The brief says RULES-SETTLE-084 to 086; those are the examples F6 to F8. The lines meant are ENGINE-SETTLE-084 to 086.

Repeated from the author, all caught (number of failed tests): credits 48 bits (12), reach of six (8), mark below number 0 (26), a late credit takes
the mark back (9), looks back seven (3).

My own, caught unless said otherwise:

- Owed numbers: marks in the operator's memory (6, among them the restart test), five passed over mark four (7), taking clears the older marks (11)
  or the newer ones (11), late payment not added to the window (19), window saturates at 43 bits (2), carry reaches the marks (3), an ignored TICK
  clears them (2), a close clears them (7), byte 37 not declared as owned (37, among them the three-stage engine tests).
- Fee: **looks back five from cycle 13 on: missed**, looks back in account 0 (5), leaves out the last statement (17), a mark without a fee counts as a fee (5),
  cap from the first statement (10), cap in 16 bits (2), repeat amount 0 becomes the first (3), mark only with a fee (19), fee above the floor (6), fee
  stays after the close (12), fee counted as a purchase (26), open-to-buy without the fee (37), no fee on the last statement of the range (37), no fee in
  December and on 1 January (2).
- Order and sums at version 3: credit after the closes (13), all due tests before the closes (4), credits compared (4) or added (6) in 32 bits, an equal credit is
  missed (13), credit only for open accounts (7).
- Intake at version 3: number 65,535 accepted (5), reserved bytes (4), `account_slot` (5) or the LEDGER range (4) unchecked, payment passed on by
  `card.issuer` (7), next number saturates (2), no payment before the first statement (49).
- Parameters: 65,535 refused (7), version 4 accepted (5), wrong name in the refusal (3), 43 bits at version 2 (5).
- Batch for lines that no plant above had touched: open-to-buy capped at the limit (13), `cycle_payments` kept at a close (9), a step clears `payment_next` (33),
  a credit after the last close kept out of the cycle (8), code 5 unknown at version 3 (55), number 65,534 refused (5); at version 2: late payment
  taken (1), late fees (7), amounts judged (2).

Together 60 plants: 5 on the lines never seen red, 5 repeated, 50 my own. 59 caught, 1 missed.

## Markers

- The two `-specs.md` files change in 186 lines, each from `[ ]` to `[x]` and in no other character: 141 rules, 45 engine.
- Every one of the 186 is cited by a test of the pipeline outside the oracle.
- For 184 of the 186 a test that cites the line failed under at least one plant, most of which act at version 3 only.
  The other two are WIRE-105 and WIRE-128, layouts, whose tests compare each field with a table at version 3; read, and they would fail.
- Read test against line, about 50: AUTH-055 to 074, WIRE-104, 126, 145 to 149, SETTLE-069 to 076, 091 to 093, STMT-057 to 062, 102, 104, 105,
  ENGINE-OPS-039, 041, 045, 047, 051 to 054, ENGINE-SETTLE-080 to 086, RUN-149, 200.
- Marked lines that no test defends: none found. SETTLE-069 and ENGINE-SETTLE-080 are defended up to cycle 12 only (finding 3).
- Left `[ ]`: 32 lines (25 rules, 7 engine). Rightly open: statement as text, manifest and identity at version 3, the checker. RUN-113: finding 8.

## What I ran

- Unplanted, under the lock, exit 0: `alloc` 5 (1 ignored), `ops` 137, `proof-core` 230, `proof-matrix` 87, `run-assemble` 25, `run-start` 109
  (1 ignored), `settle` 152, `wire` 85, `world-gen` 23, `world-mutate` 7, `world-params` 95 (3 ignored).
- 60 plants as above. No suspend in the kernel log.
- The allocation test with streams of version 3 (finding 4), and the program on a version 3 manifest made by hand (findings 1 and 2), in the clone.
- The author's leg, not rerun: `leg.log` names `1f516f54`, exit 0, 36 results that add up to 2,637 passed, 0 failed, 17 ignored. `names.py` over the two logs
  gives `names.txt` again: no test green at the base is red or gone, 69 red ones are green, 37 names are new.

## Not verified

- Nothing was compared with the oracle at version 3, and no version 3 manifest with fee amounts can be
  written or read on this branch, so `card-year run` with a fee was not seen. The fee was seen through `assemble` only.
- Release build, the attack suites, `kill -9`, the mutants themselves (I read `mutants-respelled.log` and did not rerun it).
- That the plants of the author other than the five repeated are caught.
