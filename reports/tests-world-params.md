# Inspection of the failing tests: lane `world-params`

## Counts
- Requirement lines in scope: 61 (16 parameters, 26 manifest, 19 files). With no test: 0. With at least one test that runs now: 17. Only ignored tests: 44.
- Test functions: 71 (51 in `tests/world-params.rs`, one of them a child-process helper; 17 in `files/tests.rs`; 3 in `params/tests.rs`).
- Run: 19 fail, all on `todo!()`; 0 pass; 52 ignored (51 for sibling lanes, 1 helper); 0 compile errors.
- **BLOCKING 0. NON-BLOCKING 10 (N1 and N2 should be fixed before the implementation starts). Forks 3.**

No test contradicts its requirement line or either ruling. Hard-coded values recomputed: all right.

## BLOCKING
None.

## NON-BLOCKING

**N1. Parser: tests list damaged texts, but none tests the property (WORLD-097, WORLD-221).** A parser without the "write again and compare" step passes every listed case and still accepts non-canonical text. `a_manifest_with_a_number_seed_hash_or_date_in_another_form_is_exit_65` and its neighbours would let these through (Rust behaviour marked * checked with a small program):
- `+` in a table cell: `limit_bands = +40:50000:150000,…`, also `hour_weights`, `categories`, `activity_classes`, `clearing_lag_weights`. `"+40".parse::<u32>()` is `Ok(40)`*. The sign is tried on scalar lines only.
- `+` in hexadecimal: `ingress_sha256` with a pair `0d` written `+d` (`u8::from_str_radix("+5", 16)` is `Ok(5)`*), `seed = +…` with 16 characters*. No sign is tried on any hexadecimal value.
- A `u32` line read as `u64` and cut: `accounts = 4294968296` (2^32 + 1000). The only overflow tried in the reader is 2^64.
- Leading zeros in `categories`, `activity_classes`, `clearing_lag_weights` (the reader tests try `limit_bands` and `hour_weights`).
- Derived lines: `base_ingress_sha256` in any wrong form (never tried); `mutation_seed` in upper case or with `+` (only a short one is tried); `mutation = drop_leg:02`, `drop_leg:+2`, `drop_leg:2:3`; `applied = drop_leg:00:1500`, `drop_leg:0:+1500`, a fourth column.
- White space, CR LF, a missing final LF and unknown lines are tried on the `well-formed` text only, never on a mutated or edited one.

An implementation that does the round-trip comparison refuses all of these. One hazard remains even then: **a panic instead of exit 65**. A 64-byte hash value holding a two-byte character at an odd offset panics when the text is sliced in pairs (`&text[2*i..2*i+2]`*, the form of the test file's own `unhex`). The one multi-byte case in a value of the well-formed text is in `accounts`.

Smallest fix, one test: for each of the three base texts and every byte offset, delete the byte, and insert or substitute each of `+ - 0 1 a F space TAB CR LF , : NUL` and a two-byte character. Assert that `Manifest::parse` returns, and that the result is either exit 65 or a manifest whose `to_bytes()` equals the input. Add the 2^32 + value case for each `u32` line.

**N2. `WorldParams::set` has the same hole, and no round trip behind it (WORLD-201).** `MALFORMED` tries `+` for `accounts` and `limit_step` only. An implementation that accepts `set("limit_bands", "+40:1:2")`, `set("hour_weights", "+1,…")` or `set("seed", "+341524459454152")` passes. Fix: add to `MALFORMED` `"+40:1:2"`, `"40:+1:2"`, `"60:+300"`, `"5411:+30:500:20000"`, `"+1"` for both weight lists, `"+341524459454152"` for `seed`, and a multi-byte value for `seed`.

**N3. The write order is tested on the helpers, never on `generate`, `mutate` or `manifest_for_edited` (WORLD-079, 080, 081, 082).** `no_manifest_file_exists_under_any_name_before_the_stream_is_renamed_and_its_directory_synced` calls `write_stream` and then `write_manifest` itself, so the order is the test's own. What it does prove is that `StreamWriter` touches no manifest and has synced the directory when `finish` returns. A `generate` that bypasses the seam, or creates the manifest early and removes it on failure, passes; so does one that ignores a failed sync. The need for `FileFacts` before a manifest makes the wrong order unlikely. `world-design.md` §5.4 promises "a test can record their order and let any one of them fail". Fix (coordinator, lanes world-gen and world-mutate): a crate-private form of each function that takes `&mut dyn Files`, and one test of each with the recorder.

**N4. `OsFiles` with a `sync` that does nothing passes.** `the_file_system_behind_the_seam_…` can only see that `sync()` returns `Ok`. For `sync_dir` it sees an error for a missing directory, so an existence check passes too. No simple test can show durability: read these two bodies after the implementation (`File::sync_all` on the file and on the opened directory).

**N5. A finished target with leftover temporary files is not tried (WORLD-089).** "shall change no file in that directory" while a manifest stands there. A `generate` that first clears `ingress.bin.tmp` and `ingress.manifest.tmp`, tempting because of the ruling on WORLD-208, passes all tests. Fix: put both leftovers into the directory in `generate_again_succeeds_…` and into one case of `generate_refuses_a_target_…`, and compare snapshots as those tests already do.

**N6. Applications with a repeated number (WORLD-217).** `applied = drop_leg:0:1500` and `applied = drop_leg:0:1200` under a count of 2 is not tried. A reader that checks count and non-descending order accepts it, and it survives the round trip. Fix: one more row in the table of `a_manifest_with_mutation_or_applied_lines_that_no_request_produces_is_exit_65`.

**N7. Identity is tested for the printed `well-formed` manifest only (WORLD-105, 221).** `identity` that leaves out the derivation lines passes. Fix: in `a_derived_manifest_continues_…`, also assert `manifest.identity() == sha256(text)`.

**N8. The ignored tests are the lane's real gate.** 44 of 61 lines have no live test, among them 23 of the 26 "Manifest" lines (all but 101, 104 and 215). At stop 2 the lane can look green with no parser line exercised. The 29 tests marked "needs lane wire" must be un-ignored and run as soon as `wire` is merged, before this lane's code is accepted.

**N9. One ignore reason is incomplete.** `a_base_file_of_mutate_is_exit_66_…` says "wire, world-mutate". `mutate` judges the request first, and `MutationRequest::canonical` is a `todo!()` of world-gen.

**N10. A trap in the recorder, not an error.** `RecorderFile::write` panics (`expect("written before it is renamed")`) when a buffered writer is dropped, and so flushed, after its file was removed or renamed. The implementer must flush or discard the buffer first. That is right for real files too.

## Forks
1. **Which name a refusal carries when one value breaks two rules (WORLD-005).** `REFUSED` has `candidates_per_day = 0` with the default classes. That also puts every rate outside `0 … 1000·Q`, and `activity_classes` comes earlier in the parameter order. Reading A (the test): the message must name `candidates_per_day`. Reading B: naming the first refused parameter in line order, `activity_classes`, also satisfies the line. Likewise `(burst_size_max − 1) · burst_gap_max_s > 86400` must name `burst_gap_max_s` in the test (the design has the bound in that row); naming only `burst_size_max` is defensible.
2. **`manifest_for_edited` failing at the last directory sync (WORLD-208, 234).** The shared `write_manifest` must, by `a_failure_at_any_step_of_the_manifest_…`, remove `ingress.manifest` when `sync_dir` fails after the rename. Reading A (the test, through the shared helper): this holds for edited streams too, so the older manifest, already replaced, and the new one are both gone. Reading B: 208 names only `generate` and `mutate`, and 234 speaks only of failures before the rename, so for edited streams the new manifest may stay.
3. **"Its error message shall name the directory" (WORLD-086).** Reading A (the tests): the message holds the path exactly as passed in (`dir.to_str()`). Reading B: another form of the path, such as the canonicalised one, names it too.

## Coverage: lines with only ignored tests, by what they wait for
- `wire` alone is enough for at least one test of each (32): 007-012, 198, 077, 080, 081, 085-089, 212, 090-097, 099, 100, 105, 214, 216, 218, 219, 221.
- `world-gen` (9): 003, 006, 199, 200, 209, 098, 102, 103, 220. `wire` and `world-gen` (1): 217.
- `world-gen` and the oracle lanes (2): 213, 222.
- Live now (17): 001, 002, 004, 005, 201, 076, 078, 079, 082, 083, 084, 208, 210, 211, 101, 104, 215.

## The two rulings
1. WORLD-212: `a_manifest_whose_versions_counts_or_slot_plan_do_not_add_up_is_read_as_it_stands`, `a_target_with_the_requested_stream_is_done_…` and `generate_again_succeeds_…` agree with the ruling. No test asks for a refusal of a count that does not add up.
2. WORLD-208: `a_failure_at_any_step_of_the_stream_…` puts an old `ingress.manifest.tmp` and `ingress.bin.tmp` in place and wants both gone after a failure at each of the six steps, `create_dir` included. `an_abandoned_stream_…` and the manifest test agree.

## Recomputed and found right
- `SLICE_MANIFEST` equals the block of §6.1 byte for byte (1,342 bytes). SHA-256: `a2da5c64d2e904dbdb296c92de9fc20db6baf87cac294cb31644be7e5d8a37fb`. The tests compute this hash and do not hard-code it.
- Its sums: record kinds to 81,955; × 128 = 10,490,240; approved + declined = 30,131; clearings + beyond range = 20,734; 745 TICKs. The `ingress_sha256` itself cannot be recomputed before the generator exists.
- All day numbers: 10,956, 10,957, 11,016, 11,020, 21,184, 21,214, 21,215, 21,242, 21,243, 21,244, 21,549, 21,550, 47,481, 47,482. 3,660 days from 2028-01-01 end on 2038-01-07, 121 months.
- Slot counts: 259,001; 2,062,001; 4,294,901,761; 2^32; 2^32 + 1; the overflow case. `2^32 − 1` itself cannot be reached by any accepted parameters, so the missing test at exactly the limit is no gap.
- `REFUSED` (75 rows, read one by one): each row is outside §2.1 or §2.2; four have no text form, as the `- 4` in the reader test says. `ACCEPTED`: every row is inside.
- `small()`: 14 requests per account, 42 in all, 5 TICKs, 3 CHECKPOINTs, 28 approvals by the stub; the busy world makes 66,240 attempts.
- 35 integer lines × 6 changed forms = 210, above the asserted 180. Lengths of the malformed seeds and hashes are as intended.
- The offsets in the test's `class` (20 and 22) match `WireRecord`; the order of `RecordKind::ALL` matches the counts expected.

## House rules and independence
All cited ids exist. No floating point, clock type, hash map or brand name found. Scratch directories lie under `target/` with distinct names; no test depends on another's order. File times and inodes are only compared for equality. "Unreadable" is made with directories, not permissions, so it also holds for root.

## Where I looked hardest, and what I did not check
Hardest: the parser tests, `REFUSED`/`ACCEPTED`, the recorder and the failure tests. Not checked: that the ignored tests pass with a correct implementation (none exists; I read them against the design only); the statistical claim in `the_expected_approvals_are_…` that some of the 280 requests are declined (likely with limits of 100 to 300 dollars, not computed); the tests of sibling lanes.
