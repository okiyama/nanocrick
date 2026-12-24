# Inspection of the failing tests, lane `world-mutate`

Subject: `gym/card-year/src/world/mutate/{fixture,tests}.rs` and `gym/card-year/src/world/edited/tests.rs` in `~/projects/nanocrick-cy-world-mutate` (branch `cc/cy-world-mutate`, uncommitted).

## Counts
- 69 tests (62 mutate, 7 edited): 58 fail, 0 pass, 11 ignored. It compiles. All failures are a `todo!()` in this lane's own files (`mutate.rs:109, 131, 142`, `edited.rs:30, 55`).
- 77 lines in scope (WORLD-130 to -197, -226 to -234): every one is cited by at least one test.
- The prediction, kind by kind against §8.3: 33 of 33 right.
- BLOCKING: 0. NON-BLOCKING: 9. Forks: 0.

## BLOCKING
None.

## NON-BLOCKING
1. **WORLD-165, WORLD-168 to -170: the only bases have `C = 1`.** `small` and `wide` both lie within January 2028, so a slot formula with one statement slot per account written in, `f = 1 + 3A` instead of `1 + 2A + A × C`, passes every test. It would be wrong on any stream over more than one month. Fix: a third base that crosses a month end (for example two days from 2028-01-31; the builder's `START`, `1 + 3 * accounts` and `statements_per_account: 1` need the parameter), with `wrong_slot_kind` and `request_number_foreign` compared exactly.
2. **WORLD-158: the choice among several `split_by_checkpoint` targets is never compared.** `small` has one target (16). `wide` has nine, but no test compares the kind's exact result there: they check touches, CRCs, and equality between runs. An implementation that lists wrong targets beyond the first would pass. Fix: a base of three days or more in finding 1, with the target list written out.
3. **WORLD-138: no mutation seed above 65,261 (`0xFEED`) is used for a draw or a manifest.** An implementation that cuts `mutation_seed` to 32 bits passes. Fix: add `u64::MAX` and one seed with only high bits set to `one_application`.
4. **WORLD-229: a finished target is only asked for again with the kinds in the same order.** `is_requested` documents that its request is "in table order", so a `mutate` that passes the caller's list on uncanonicalised would refuse its own finished stream with 64, or return a manifest whose `request` is not in table order (§11). `mutate_writes_stream_and_manifest_...` sends a turned request, but to a fresh directory, and discards the returned manifest. Fix: in `a_finished_target_is_left_alone_...`, repeat the call with the kinds reversed and require `Ok(first)`.
5. **WORLD-231, `the_target_of_an_application_does_not_depend_on_what_later_draws_give`: tests something near the line.** It shows that the draws of application 0 do not shift application 1, which is the keying of WORLD-138. The line is about an application's own later draws: kinds 16, 18 and 19 must not lose a target because the slot drawn afterwards belongs to a touched message. That is exercised by `requests_of_several_kinds_and_counts_...` (by my count, 119 applications of kind 19 there draw a slot of an already touched request). Fix: cite 231 on that test too.
6. **WORLD-191, -192: the edited stream is only read from a slice**, which always fills the buffer. A counter that takes each `read` for a whole record would pass and miscount with a reader that returns short reads. Fix: one case with a reader that gives 1 to 100 bytes at a time.
7. **WORLD-234: only injected write failures are tried here.** "Fails before it renames" also covers a missing or unreadable `ingress.bin` (66, 74). This lane has no test that the older manifest then stays. The lane `world-params` has a test of 66 and 74 for this function; I did not check whether it looks at an older manifest.
8. **`#[ignore]` reasons are incomplete, and some tests that need sibling lanes are not ignored.** The seven `mutate` tests marked `needs lane world-params`, and those for `world-check` and `oracle`, also need what `mutate` itself calls (`wire`, `world-gen`). The non-ignored tests that go through `mutate_records` need the same. Known to the dispatcher; the first real run of fixtures and prediction happens after the merge, so a failure then must be read as a possible test error too.
9. **`a_position_is_...` and `records_are_counted_...` add little.** The exact comparison in `agrees` already covers `applied` and `counts` for every kind. Harmless.

Lines whose only tests are ignored: 132, 135, 147, 188, 189, 227, 228, 230, 234 (wait for `world-params`), 151 (`world-check`), 232 (`oracle`). Of 131 and 229 only the comparison of manifests (`is_requested`) runs without it.

## Forks
None found. The ruling on an unparseable target manifest (65) is what `the_base_is_judged_before_the_target_...` expects, and agrees with WORLD-084 and §5.4.

## The prediction against §8.3
Targets: I derived the target list of every kind from the records by the design's words, in a separate Python model, and got the lists in `targets(k)`, touched partners included. Edits, by reading:

| Kinds | Read and found right |
|---|---|
| 1 to 3 | leg draw `below(legs)`, made for one leg too; copy directly after itself; copy of the message after the next TICK and before a CHECKPOINT there; removal by `below(2)` |
| 4, 5 | contents and CRC unchanged; partner is the next request or clearing in the base, only if later; equal timestamps (9 and 11) excluded; legs stay together |
| 6, 7 | last request of each window even when a clearing follows (16, 29); 6 lands before the CHECKPOINT, 7 behind it; last window excluded in 7 only |
| 8 to 11 | bit `v`, or `v + 1` from 352; no reseal; first TICK and last CHECKPOINT excluded; 11 zeroes flags and CRC |
| 12, 13, 15, 22 | offers and their order; all legs in 12 and 22, the drawn leg in 13 and 15; `OPEN_NS − 1`, `END_NS`, `slot_count = 112`; resealed |
| 14 | AUTH: `f = 1, z = 3`; APPROVAL: `f = 10, z = 102`; `below(112 − z)` |
| 16, 19 | `below(A − 1)` skipping `a`; 16 changes only `domain_id` of `AUTH_DECIDE`; 19 changes `approval_slot` twice and the `AUTH_RECORD` address, not `account_slot` |
| 17, 18 | `n − 1`; `n + 16 + below(16)`, eligible while `n + 31 < 34`; 17 touches the previous request, 18 only its own |
| 20 | not cleared in the base, not in the last window; stamped with the TICK's base time; request's `sequence_id`, amount, payload; counted as a clearing |
| 21 | directly before the named request; touches both |
| 23 to 28, 30 | values, offers and order; second draw only for the scratch byte; 30 excludes first TICK and last CHECKPOINT; resealed |
| 29 | unchanged copy after the next TICK; last CHECKPOINT excluded |
| 31, 32 | both legs, `(issuer mod 65,535) + 1`; `1 + below(100)`, eligible up to `MAX_AMOUNT − 100` (99,999,899 in, 99,999,900 out) |
| 33 | an opening removed |

Also right: the key (concern 9, kind, application, rooted in the mutation seed), the first draw over the targets eligible at that moment in stream order, touching a message as a whole, markers not touched, and the order within a gap.

## Recomputed, and right
With the same model, independent of the tests' tables:
- Layout of `small`: 35 records at the positions its comment gives.
- 300 seeds reach every target of every kind, and every offer of every kind whose draw picks from a list; all 16 jumps of kind 18; all 16 scratch bytes; 95 of the 100 raises of kind 32.
- 12,000 seeds of kinds 8 to 10 reach exactly the 1,023 bits other than 352.
- The 3,000 mixed requests: 2,215 met, 785 refused (the test asks for more than 300 of each). Every pair of kinds occurs in a request that is met; each kind occurs in at least 70.
- The gap test: up to 7 records in one gap (it asks for 4).
- `[(21,5),(31,3)]`, `[(2,13),(9,6)]`, `[(7,1),(10,2)]` and `[(9,6),(20,2)]` can always be met; `[(21,5),(31,4)]` and `[(21,5),(32,1)]` never.
- `wide(8)`: 857 records, 40 TICKs besides the first, 10 CHECKPOINTs besides the last. All 33 kinds fit for all 100 seeds, and the "exhausted" request for all 20.

By hand: the counts of the damaged 20 records in `file_counts_take_...` (1, 3, 3, 2, 4, 2, 1, 4), the lengths 2,617 and 2,687, the counts for kinds 20, 29 and 33, and the `BREAKS` table against the column "Breaks". By argument, not by running: `small` is well formed by W1 to W16, its parameters are ones the manifest reader accepts, each kind breaks its named properties on `small` for counts 1 and 2, and all kinds together on `wide(8)` reach reasons 1 to 11.

## Can they fail, hostile inputs, independence, house rules
- The per-kind tests compare every byte of the stream, the `applied` entries and the counts. The CRCs come from the engine's `record_crc32`, not from this lane's code.
- Present: too many applications, count `u32::MAX`, one account, issuer 65,535, equal timestamps, a missing, cut, emptied and flipped stream, a target equal to the base, an empty stream, 127 stray bytes, each file operation failing in turn.
- Each test uses its own directory under `target/world-mutate-tests`; no clock, network or order dependence. Two `cargo test` runs in one worktree at once would share those directories.
- No forbidden name, float, `unsafe`, brand or performance number. Every cited id exists. Lane headers present.

## Looked hardest at, and not checked
- Hardest: the 33 targets and edits, eligibility across kinds, the order of insertions, seed coverage.
- Not checked: I wrote no Rust implementation, so that all tests pass together is a judgement. My model covers targets, draws and offers, not record bytes; the byte edits were checked by reading. I read other lanes' tests only to see who covers `mutate` for the group "Files and durability" (`world-params` does) and WORLD-206 (`world-gen` does).
