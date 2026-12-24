# Inspection: failing tests of lane `proof-fixtures` (rules version 2)

Worktree `~/projects/nanocrick-pay-proof-fixtures`, working tree against `29dc0dd`. Files read: `tests/proof-matrix/payments.rs`
(new, 596 lines), `tests/proof-matrix.rs`, `src/proof/{fixtures,matrix,determinism}.rs`. Short name below: `payments.rs`.

## Counts
- Requirement lines in scope: 26. With no test citing them: 0. BLOCKING: 2. Non-blocking: 8. Forks: 1.
- Test run (once): 74 tests, 57 pass, 7 fail, 10 ignored; the author's numbers are right. Of the 7, 4 stop on `todo!()`
  and 3 on an assertion of the behaviour. No compile error.
- Lines whose behaviour in the real fixture is tested only by ignored tests: 627 to 636 and 663. For 629 to 634, 636 and 663 the
  reader is also tested on scenes, and that runs. For 627, 628 and 635 nothing runs yet.
- Existing tests changed by the diff: none. `fixtures/` is untouched by the diff (`git status` and `git diff 29dc0dd` are clean there).

## BLOCKING

### B1. The reader of payments never recognises a real PAYMENT (PROOF-630, 631, 632, 636)
`payments.rs:252`, function `paid`: `if record.status_flag != 0 || record.category_code != RecordKind::Payment.code() { return None; }`
A valid data record has `status_flag = 0x01`: rules design §3.1, table, "| 22 | u8 | `status_flag` | `0x01` | TICK `0xFC` ..."; §3.3 check 2
dead-letters every value outside `0x01, 0x02, 0xEE, 0xFC, 0xFE, 0xFF`, so 0 as well; `status::NORMAL` is `0x01`, and `wire/record.rs::data` sets it.
So `paid` answers `None` for every payment a generator can write, and `Some` only for one that the host dead-letters.
- Hidden today: the scenes build payments with `payment_to` (`payments.rs:380`) from `WireRecord::zeroed()`, status 0. They pass.
- What it does later: once un-ignored, `payments_has_payments_on_both_sides_of_a_due_day_and_of_a_cut`,
  `payments_has_two_payments_in_one_window_...` and `hostile_payments_has_a_dead_lettered_payment_and_an_overtaken_one` fail whatever
  the fixture holds. Their message says "its parameters or its seed change, never the floor", which sends the next reader to
  tune the world for a fault of the test.
- Smallest fix: `record.status_flag != nc_abi::status::NORMAL` in `paid`, and `status_flag: nc_abi::status::NORMAL` in `payment_to`.
  Add one scene line: a payment with status 0 is seen by nobody.
- Found by reading; not demonstrated by a run, since no real version-2 stream can be made yet.

### B2. Two more existing version-1 tests contradict the new names; the author listed neither (PROOF-247 to 249, 240, 241)
The ruling covers six tests. These two break as soon as `NAMES` and `streams` gain the version-2 entries, which the lane's
own tests `both_streams_of_version_two_are_in_the_list_of_names` and `the_matrix_runs_over_hostile_payments_...` demand:
- `the_fixtures_are_built_over_the_slice_of_the_world_leaf_and_their_parameters_are_accepted` (`proof-matrix.rs:298`) loops over all
  `NAMES`: `fixture(&name).unwrap()` must equal `fixture_over(&WorldParams::slice(), &name)`. For `payments` the first reaches
  `WorldParams::payments()` (`todo!()` until `world-params`), and the second is `None` if `fixture_over` keeps its meaning.
- `every_stream_a_suite_names_is_a_fixture` (`proof-matrix.rs:727`) calls `named(name)`, that is `fixture_over(&slice(), name)`, for each
  stream of both suites; it panics "no fixture hostile-payments".
Without a ruling the implementer must either edit unlisted version-1 tests or make `fixture_over(slice, "payments")` ignore its argument.
Smallest fix: in the first, `NAMES.iter().filter(|n| !payments::OF_VERSION_TWO.contains(n))` (the ignored test
`the_fixtures_of_version_two_are_built_over_the_set_payments_of_the_world_leaf` covers the other two); in the second, take
`payments::over_payments(name)` for the names of version 2 and `named(name)` for the rest. Both need the dispatcher's leave.

## The six tests of the ruling: smallest change for each
Order of the literals: that of the table in proof design §3, version-1 entries in their present order.

| Test | Cites | Smallest change |
|---|---|---|
| `each_scale_of_the_matrix_adds_streams_to_the_one_before` | 170, 171, 172 | fast `+ "hostile-payments"` after `dense`; release `+ "payments", "hostile-payments"` after `dense-hostile`; long the same, then `slice`. Add 618, 619 to its `@spec` |
| `the_matrix_passes_at_the_fast_scale_in_memory_and_through_the_binary` | 167, 168, 169, 170, 173 | the three factors `3` become `4` (80 cells, 4 counts, 12 processes) |
| `a_stream_of_the_matrix_that_ends_with_an_error_fails_its_cases_and_the_others_are_tried` | 415, 416, 741 | `3 * per_stream` becomes `4 * per_stream`; its comment stays true |
| `each_scale_of_determinism_adds_a_stream_to_the_one_before` | 239, 240, 241 | `+ "payments"` after `hostile-short` at every scale. Add 617 |
| `determinism_passes_at_the_fast_scale` | 237, 238, 239, 478 | `"runs-agree", 2` becomes `3` |
| `a_case_of_determinism_that_ends_with_an_error_fails_and_the_others_run` | 415, 416, 741 | `(4, 1)` becomes `(5, 1)` |

**Do the lines need rewording? As I read them, no.** 170 to 172 and 239 to 241 say "shall run over ..." and never "only"; 618, 619
and 617 stand beside them as further lines, and all are true together. The exact lists are the tests' own. 167, 168, 169, 173, 237,
238, 478, 415, 416 and 741 name no list of streams that changes. If the wave's rule 9(a) wants a reworded line for each changed
test, only 170 to 172 and 239 to 241 are candidates; a named exception in `tests-affected.md` serves as well.

**Consequence for landing.** After the change, the four that run a suite (rows 2, 3, 5, 6), and also
`the_matrix_without_write_golden_leaves_the_committed_goldens_alone` (`proof-matrix.rs:624`, expects exit 0 of `attack matrix --scale fast`),
run a version-2 stream and cannot pass until the world, wire, ops, settle and run lanes are merged. The lane rules ask for a green
`--test proof-matrix` at STOP 2. Ignoring these five would switch off version-1 guards. Decide the merge order, or that these five are
red until then, before giving the go.

## Other rulings against the documents
- `calendar` not here: agrees with §9.3 and PROOF-612 to 615. The dispatch still lists it under "What you build".
- PROOF-631, the statement directly before: agrees with §3 and is what `cuts_the_next` reads (`windows(2)`, minimum of the first).
- PROOF-663, minimum above 0: agrees with §3 ("Only statements that ask for a minimum above 0 count"). `(1..2_500)` pins it.
- PROOF-630, own account: pinned by the scene that pays account 1.

## The floor's reader, condition by condition
Scenes compare with an exact set, so each also fails on a situation found too much.
- 629: equal, one cent less, 1 cent, nothing, one cent more, wrong day on both sides. A minimum of 0 with no credit gives the
  empty set, so a reader that counts such a statement fails. Right.
- 663: 2,501; 2,499 of 2,499; rejects 2,500 of 2,500, 2,500 of 250,000, 2,499 of 2,600 and 0 of 0. Right.
- 630, 631, 632: each of the four steps, its neighbours, the first cut, the other account, a statement that asks for nothing. Right but for B1.
- 633, 634: -1 against 0; each of the two marks alone. 636: seven cases, right but for B1.

## NON-BLOCKING
1. **Missing scene (631).** Both statements of the "asks for nothing" scene have a minimum of 0. A reader that asks whether *any* statement, or
   the one being cut, has a minimum above 0 passes all scenes. Add: first minimum 0, second 2,500, payment in the second's cut step and the
   step after: nothing found. The present reader is right.
2. **Missing scene (634).** "its export shall hold": `barriers` always carry `past_due` 0, so a reader of the barriers' ledger marks would
   pass. Add a barrier with the mark and an export without it. The present reader is right.
3. **Missing scene (629).** No scene has a due test with two statements cut, so "the last statement" is not pinned.
4. **`a_kind_under_the_prefix_of_the_other_version_names_no_fixture` runs now but may need lane `world-params`.** It calls
   `fixture("hostile-payments-duplicate_leg")`. An implementation that passes `WorldParams::payments()` on before it has judged the name hits
   that `todo!()`, here and for every unknown fixture name. Say in the go: judge the name first.
5. **`no_source_file_of_the_program_names_a_committed_text` (656)** misses a name put together at run time (`format!("{x}.txt")`). It does fail
   for a literal. With `writing_the_goldens_changes_the_five_files_...` this is enough.
6. **635** accepts any dead letter with category 5 and reason 11. Reason 11 is given only after the host checks passed, so that is a PAYMENT. Fine.
7. **639**: `entries(Golden::root())` covers `hostile-payments-<kind>` too; the `expectation` loop names only the two streams. Fine.
8. **Scene dates** (cut 21,190, due 21,212) are not dates the rules would give together. The reader does not depend on it.

## Can the nine that pass today fail?
Yes, each: the four `the_floor_...` and `a_payment_is_overtaken_...` test complete helpers in the test file (and pass over B1, because scene and
reader share the mistake); `the_streams_of_version_one_stay_...` fails on any reordering or loss; `no_fixture_of_version_two_...` on a new directory or
a third committed name; `writing_the_goldens_...` if `write_agreed` clears the directory or writes a text; `no_source_file_...` on a literal name.

## The ten ignored tests, read as if they ran
- `a_cell_and_a_process_...`: the three case ids exist at their scales (`2,1/b1/r1/v1` at fast; `1,2/b7/r2/v1` in the full matrix only). Right.
- `two_processes_over_payments_agree`: id and assertion name match `determinism.rs`. Right.
- `the_fixtures_of_version_two_...`, 627, 628, 629, 663: right. 628 checks the range, 29 February and three closes on one account.
- 630 with 631, 632 to 634, 635 with 636: wrong through B1, otherwise right. 633 and 634 share a test with 632, so they go red with it.

## Both sides of the switch
No line in scope begins "Where the rules version is 2". The version-1 side is held by `the_streams_of_version_one_stay_...`,
`every_mutation_kind_has_a_fixture_...` (252), `hostile_and_hostile_short_apply_...` (250, 251), `golden_and_short_hold_...` (257) and the committed goldens and texts.

## Fork
- **F1 (617).** The line gives no scale. Reading A: every scale (design §3 table, column `fast`; what the test pins). Reading B: a scale is left to the
  implementer. The table settles it for A; the line could say so.

## Recomputed and right
2028-01-01 = 21,184; 2028-03-06 = 21,249, 66 days; 250,100 / 100 = 2,501; 250,000 / 100 = 2,500; 33 kinds of version 1, 45 of version 2, 12 of version 2
alone; 20 and 60 cells, 3 processes per stream; `texts-from.txt` names an existing commit whose `gym/card-year/src` does not contain the word "payment".

## Where I looked hardest, and what I did not check
Hardest: `paid`, `situations`, the scenes, and which existing tests read `NAMES` or `streams`. Not checked: whether the set `payments` reaches the
floor (no generator yet); the lanes that own `kills`, `invariants` and `oracle` over the new fixtures; the oracle's own acceptance of a PAYMENT, which 636 relies on.
