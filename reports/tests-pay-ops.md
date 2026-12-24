# Inspection: failing tests of payments lane `ops`

Worktree `~/projects/nanocrick-pay-ops`, working tree against `29dc0dd`. Six test files changed, one new
(`gym/card-year/tests/ops/payments.rs`); nothing under `src/`.

## Counts
- Run once, after clearing the crate's fingerprints: 125 tests, 101 passed, 24 failed, 0 ignored, no compile error.
  33 are new (24 fail, 9 pass); the 92 older ones pass. 19 failures stop at the `todo!()` in `src/wire/record.rs:49`,
  5 at an assertion in `payments.rs` (lines 268, 311, 328, 341, 355). The author's numbers are right.
- Lines in scope: 29. Lines with no test that could fail: 0. Lines without a version-1 side: 0.
- **BLOCKING 0. NON-BLOCKING 6. Forks: none new** (one ruled fork confirmed).

## BLOCKING
None.

## The order of the checks of a PAYMENT
There can be no test that fails when two checks are swapped, and none is missing. `rules-design.md` §3.4: "All failures
share reason 11, so their order cannot be observed." WIRE-068 to 070, 073, 074 and 129 to 133 all say `dlq_reason = 11`
and `dlq_op_index = 0`; `card.edge` returns `REJECT` and writes nothing. A record that fails two checks carries reason 11,
index 0, whichever comes first. What can be tested is that each check is there, and each has inputs that only it refuses:

| Check | Inputs that only this check refuses |
|---|---|
| CRC_PRESENT, time, amount, `secondary_value` | `failing()`: one field broken each, against an accepted record |
| WIRE-130, `domain_id` is a LEDGER slot | slots 11 to 220 with `account_slot = domain - 5`; slot 5 with 0; `A`, `2A+1`, `2A+2`, `3A`, `4A` in two worlds; in the engine (5, 0) and (11, 6) |
| WIRE-131, `account_slot + A = domain_id` | each of slots 6 to 10 against account slots 0 to 221 and values that agree only in 16 or 31 bits; (9, 3) in the engine |
| WIRE-132 | 65,535 refused, all of 0 to 65,534 accepted |
| WIRE-133 | each bit of payload bytes 6 to 63 alone |

So the mutant that removes exactly the first address condition fails
`a_payment_to_a_slot_that_is_no_ledger_slot_is_rejected_also_when_its_account_slot_agrees`,
`of_all_addresses_and_account_slots_exactly_one_pair_per_account_is_accepted`, `a_payment_that_fails_any_one_check_...`
and `in_the_engine_a_payment_reaches_...`. That holds only if the code has no third test on `account_slot` alone
(`engine-design.md` §3.1). No test can see such a third test; it is a point for the code inspection.
A 32-bit wrap of `account_slot + A` cannot change a verdict while WIRE-130 is in place (for a LEDGER slot the wrapped
equation has the one solution `domain - A`). It shows as an overflow panic in the debug build, which the tests provoke.

## NON-BLOCKING
1. **An existing test will fail once the code is written, and the author did not announce it.**
   `declarations.rs`, `neither_an_operator_nor_a_function_it_calls_names_a_way_to_allocate` (OPS-031) allows only the
   calls listed in `CORE_CALLS` and `WIRE_CALLS`. `LedgerSlot(` and `PaymentPayload(` are not listed and not matched by
   its search of `layout.rs`, so the natural implementation of `card.network` and `card.edge` breaks it; so does any
   further `wire` function. No list permits a change to this test. Fix: allow, before the code is written, exactly the
   added view names in `CORE_CALLS`, and any new `wire` function in `WIRE_CALLS` (whose bodies the test scans); nothing
   removed.
2. **19 of the 24 failures stop in another lane's stub**, before the behaviour under test. Once lane `wire` is merged and
   `ops` is still unwritten, three will pass by my reading of the operators: `card_issuer_drops_category_code_5_...`
   (the issuer already drops it), `at_version_2_no_operator_depends_...` and `no_operator_panics_..._at_version_2`. All
   three are guards and can fail (below). The lane cannot turn green before `wire` is merged. Fix: merge `wire`, run
   once before writing code, and expect 21 failures.
3. **`a_direct_call_with_a_payment_that_fails_a_check_...` (OPS-047) hardly meets a full window.** Its broken records
   carry number 7; its slots `[0xFF; 64]` and `[0x7F; 64]` have `payment_next` 65,535 and 32,639, so there the payment
   is not taken, and the zero slot has window 0. `window as i64 + i64::MAX` with a plain `+` would seldom or never be
   reached here. `no_operator_panics_..._at_version_2` does reach it (number 65,534 on `[0x80; 64]` and `[0x7F; 64]` with
   amounts `i64::MAX`, `-1`, `i64::MIN`) and cites OPS-047 too, so the line is covered. Fix: add the slot
   `with_payments(&[0xFF; 64], (1 << 48) - 1, 0)`.
4. **`no_operator_treats_a_record_of_another_category_differently_...` (OPS-044)** collects verdicts per kind but asserts
   only their sum, which is a count of records. Fix: for `card.edge` ask for some `PASS` and some `REJECT`, for
   `card.issuer` some `EMIT` and some `DROP`.
5. **Stale words in `network.rs`:** `card_network_passes_every_record_and_changes_no_slot_byte` and its comment "the slice
   writes none of them" are now true at version 1 only. The two other such tests got a comment; this one did not.
6. The version-2 twin for `card.issuer` (OPS-035, 036) uses one slot, an open AUTH slot; the version-1 test also uses a
   random one. Fix: add `any_slot`.

## The nine new tests that already pass
| Test | Can it fail once the operators act at `R = 2`? |
|---|---|
| `a_direct_call_with_a_payment_that_fails_a_check_...` | Yes: a checked conversion of a negative amount, or a write outside 32 to 39. See 3 |
| `a_direct_call_with_number_65_535_...` | Yes: `saturating_add` leaves 65,535; a plain `m + 1` in `u16` panics in the debug build |
| `card_network_passes_a_payment_on_and_leaves_its_scratch_byte_...` | Yes: numbers 0 (not taken) and 1 (taken), all 256 values found |
| `card_network_changes_no_slot_byte_for_any_category_code_but_5_...` | Yes: each other code on a record the zero slot would take; catches a comparison of the low byte |
| `at_version_1_card_network_called_directly_...` | Yes: fails if `R` is ignored; 0, 7 and 65,534 would be taken |
| `a_record_of_no_known_kind_is_dropped_by_card_issuer_...` | Yes: `EMIT`, a slot write or a panic for an unknown code |
| `no_operator_treats_a_record_of_another_category_...` | Yes: compares two operators built for `R = 1` and `R = 2`; version 1 is pinned by the older tests |
| `version_1_rejects_category_code_5_...` | Yes: fails if `R` is ignored; its first inputs are valid version-2 payments |
| `in_the_engine_at_version_1_every_payment_is_a_dead_letter_...` | Yes: the same, with bytes, reason and table |

The first two pass today only because `card.network` does nothing, as the author says. None would let through a wrong
implementation of the thing it is there to guard.

## Check 9: changes to existing tests
- `edge.rs`, `issuer.rs`: one comment and added citations each. No assertion changed. Both are on the list of
  `tests-affected.md` and both have a version-2 twin.
- `obligations.rs`, `pipeline.rs`: items made `pub`. `mixed` has a new arm guarded by `w.r == 2`; the guard draws no
  random number, so the version-1 stream is the same record for record.
- `support.rs`: `World::new` still builds `R = 1`. `any_record` picks from the same four kinds at `R = 1` with the same
  number of draws, so the old tests see the old inputs. The rest is new helpers.
- `ops.rs`: the module entry. Nothing was weakened, re-pinned, ignored or deleted.

## Check 10: the version-1 side
| Lines at `R = 2` | What fails if the behaviour also happens at `R = 1` |
|---|---|
| OPS-046, 049; WIRE-130 to 134 | `version_1_rejects_category_code_5_...` (OPS-038, WIRE-129): valid payments, foreign fields, 20,000 random records; older `every_category_code_but_1_to_4_is_rejected` |
| OPS-039, 041, 045, 047; AUTH-049 to 051, 053, 054 | `at_version_1_card_network_called_directly_...` (OPS-040) and the engine test at version 1 |
| AUTH-052, dead-letter bytes | the engine test at version 1: 12 dead letters, input bytes kept, reason 11, index 0, no LEDGER slot changed |
| OPS-042, 043 | one test runs both versions |

## Coverage and fidelity
Every id of the dispatch is cited in `payments.rs` by a test that exercises it: OPS-006, 007, 014, 030, 038 to 047, 049;
AUTH-048 to 054; WIRE-070, 129 to 134. All cited ids exist. OPS-048 belongs to lane `run`.
What `card.network` writes is checked on whole 64-byte slots: 40,000 random cases, exact values, wrap at 48 bits with the
other bytes at `0xA5`, amounts 1 and 99,999,999, numbers equal to, one below and one above `payment_next`, and pairs that
compare differently by their low byte. The `Bench` helper refuses any write outside the mask, in the record and in the
neighbouring slots.

## Forks
None new. Number 65,535 on a direct call: I read the lines as the ruling does. `engine-design.md` §3.2 also says it is
specified "not what it writes inside", and that `payment_next` wraps modulo 2^16. The test is as tight as that permits.

## Recomputed and found right
- Known payment record: 128 bytes, CRC `0x97B2CDEF`, time 1,832,351,400 s = epoch day 21,207, inside the test's range.
- 43 × 99,999,999 = 4,299,999,957. 65,535 × 99,999,999 = 6,553,499,934,465. The four wraps at 2^48: 20, 0, 99,999,998,
  2^48 - 1.
- Window sums 3,012 / 1,005 / 2,001 / 69,243 / 2,010 / 0 with next numbers 6, 6, 2, 65,535, 7, 6; 100 + 2 × 10 = 120.
- Engine stream: 7 refused and 7 other records alternate; account 0 holds 500 + 99,999,999 = 100,000,499 and next 4;
  account 1 holds 10,000 and next 1; 12 payments at version 1.
- Id plan of the small world (LEDGER 6 to 10, 221 slots); the crowded world has 4,294,967,293 slots, within the limit.
- Expected values are typed or come from `taken_in`, a model in the test file; none come from `wire` or the oracle.

## Independence and house rules
Seeds are fixed; each engine run has its own directory under `target/tmp`; no clock, network, floating point or hash map;
no real names; no performance number.

## Where I looked hardest, and what I did not do
Hardest: the address conditions, the nine passing tests, overflow on direct calls, the version-1 streams.
Not done: no mutant was run (the "can it fail" judgements are from reading); no release build, so wrapping is judged for
debug only; the settlement side and OPS-048 were not looked at.
