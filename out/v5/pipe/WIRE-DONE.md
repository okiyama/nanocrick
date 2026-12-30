# Rules version 5 in the wire format is done

**Commit:** `d02f46f6` on branch `cc/v5-pipe`, worktree `/home/julian/Projects/nanocrick-v5-pipe`, on base `c4abb633`. The world lane can start from it.

**The whole card-year leg at this commit:** `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast`, under the machine lock, 2026-12-29 22:48:26 to 23:02:15, no suspend in the run: 40 targets, 2,919 passed, 0 failed, 17 ignored. Eight of the 2,919 are new tests in `tests/wire.rs`. The log is `target/logs/leg-wire-2.log` in the worktree.

## What exists now

- `RULES_VERSIONS` is `1..=5`. `RunConstants::new` accepts version 5 with the terms of version 4.
- `RecordKind::LimitSet`, `category_code` 6, known at version 5 only. `RecordKind::all(5)` has six kinds.
- `record::limit_set(sequence_id, timestamp_ns, account_slot, limit)` builds the record. The known answer of LIMIT-011 passes.
- `REQUEST_LIMITS`, `1..=65_535`.
- `response::DECLINED_LIMIT`, 5, with its name.
- AUTH has `request_limit`, `cycle_requests` and `limit_next` at bytes 40, 42 and 44 from version 5 on. The other slot kinds are at 5 what they are at 4.

## Arms left for the world lane

No manifest of version 5 reaches these arms today. `Rules::of(5)` is still `Unknown(5)`; the reader accepts such a manifest and `run_constants` refuses it with `CARD-E-MANIFEST`.

| Place | What stands there |
|---|---|
| `src/world/params.rs`, `Rules::of` | gives `Unknown(5)`; there is no `Rules::V5` |
| `src/world/manifest.rs`, `RecordCounts::add` | a `LIMIT_SET` is counted with `other` |
| `src/world/check.rs`, the step over the records | does nothing for a `LIMIT_SET` |
| `src/world/check.rs`, `count` | counts it with `other` |
| `src/world/check.rs`, `is_addressed_right` | real already: it wants an AUTH slot |
| `src/world/check.rs`, `order` | returns, as for a record of no kind |
| `src/world/check.rs`, `fields_are_right` | false, so W3 refuses the record |
| `src/world/mutate/targets.rs`, `message` | `None`: no mutation finds a `LIMIT_SET` |

## Tests with 5 as the unknown version

Four tests turned red when version 5 became known, all of them in the list A4 of `FOR-BUILDERS.md`. These now use 6: `tests/run-start.rs` (three places), `tests/run-assemble.rs` (`UNKNOWN`, and the partition `2,2` that is a good one at version 5), `tests/proof-core/versions.rs` (all places), `src/run/inputs/tests.rs` and `tests/wire.rs`.

These still use 5, are green, and belong to the lane that brings `Rules::V5`: `tests/world-params/pay.rs`, `fees.rs` and `holds.rs`, `tests/world-check/holds.rs` and `payments.rs`, and `src/world/mutate/tests/payments.rs`. The files under `oracle/` belong to the oracle lane.

## Not in this commit

`card.edge` refuses a `LIMIT_SET` at every version, and no operator or settlement step knows the limit. That is step 2a, on the same branch after this commit.
