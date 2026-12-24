# Inspection of the failing tests: lane `run-assemble`

## Counts
- Requirement lines in the two groups: 42 (21 and 21). With at least one citing test: 42. Without: 0.
- Tests: 47 (32 unit, 15 integration). Now: 26 fail, 20 ignored, 1 passes. No compile error.
- BLOCKING: 0. NON-BLOCKING: 9, of which N1 to N3 are holes in the `check_images` guard that a wrong implementation passed when I tried it. **Fix N1 to N3 before the implementation is written.**
- Forks: 1.

## How this was checked
Besides running the lane's tests in the worktree, I copied the worktree to a scratch directory, wrote a throw-away implementation of this lane there, removed the `ignore` marks and ran the tests against it and against wrong variants. Nothing in the lane's worktree was changed except its `target/`.
- The 32 unit tests, including the 6 ignored for `wire`, all pass against a straightforward correct implementation. So they are satisfiable and consistent with each other and with both rulings.
- Of the 15 integration tests, 11 pass, including 10 of the 14 ignored ones. For these I stubbed the sibling lanes minimally (loose operators, a settlement that only writes the tag, a non-canonical manifest text), so this shows that the fixtures hold together, not that the sibling lanes will satisfy them.
- 4 did not run: `the_run_tag_of_a_manifest_comes_from_the_hash_of_its_file` (needs the parser) and the three tests of `start`. I checked those by reading only.

Wrong variants of `check_images`:

| Variant | Result |
|---|---|
| offset 0 not refused, `offset.saturating_sub(1)` used instead | **survives all tests (N1)** |
| one image valid and the other file damaged: returns `Valid` without judging the valid one | **survives all tests (N2)** |
| an error of `Storage::exists` treated as "file absent" | **survives all tests (N3)** |
| two valid images of one epoch refused as foreign | survives all tests (N4) |
| tags judged only after both images passed the other checks | caught by the RUN-109 test |
| profile judged after the barrier record | caught by the RUN-110 fault test |

"Survives all tests" means the 32 unit tests and the 11 integration tests that ran; the 3 tests of `start` and the parser test could not run.

## BLOCKING
None. No test asserts something its line does not say, and every line has a test that can fail.

## NON-BLOCKING

**N1. RUN-052, "has an `ingress_record_offset` of 0": the zero clause is not isolated.**
Tests: `an_image_at_offset_zero_is_foreign_and_so_is_one_past_the_end_of_the_ingress`, `the_older_of_two_valid_images_is_judged_like_the_newer`, `slot_count_profile_and_barrier_record_are_checked_before_the_tag`, and `an_image(16, 0, barrier, tag)` in `check_images_answers_for_the_manifest_...`.
Every offset-0 image has a barrier time (0, 3,000, or `at + 1`) that is not the time of record 0. An implementation that reads record 0 for offset 0 refuses them for the barrier time: the right error for the wrong reason. It would return `Valid` for an image with offset 0 and the time of record 0.
Smallest fix: in the first test, add `alone(Image { offset: 0, barrier: 1_000, ..OLDER }, None) == Foreign`.

**N2. RUN-050 to RUN-055: no test has a valid foreign image beside a damaged file.**
`images_that_belong_...` has the run's own image beside a damaged one. `alone` has one file only. The two-image refusal tests have two valid files. Missing is the most natural resume attack: the newer image torn, the older one from another stream. The engine would fall back on exactly that image.
Smallest fix: for each `spoiled(OLDER)`, in both file orders, beside `Image { slot_count: 14, ..OLDER }` and beside `Image { barrier: 3_001, ..OLDER }`, expect `Foreign`. These need no other lane. With the `wire` tests, add a wrong tag (`Foreign`) and tag 0 (`Untagged`).

**N3. RUN-062: a failing `Storage::exists` is never tried.**
`Broken` has `Open`, `Len` and `Read`; `Disk::exists` always succeeds. `exists(..).unwrap_or(false)` turns an unreadable image into an absent one, and the check into `Absent` or a judgement of the other image alone. The engine itself calls `exists` and maps its error to `NC-E-IO`.
Smallest fix: let `Broken::Open` also trip in `Disk::exists`. An implementation that never calls `exists` still meets the failing `open`.

**N4. RUN-108: two valid images of the same epoch that both belong to the run are not tested.**
Design §5.4 lets them pass and leaves the refusal to the engine (`NC-E-INVARIANT`, exit 70; RUN-074). An implementation that refuses or skips one of them passes.
Fix: `Case::images(OLDER, OLDER)` is `Valid`; one of them with a wrong tag is `Foreign` in either position (both need `wire`).

**N5. RUN-108 / RUN-053: every ingress record of the unit tests is a CHECKPOINT.**
The lines compare `timestamp_ns` only. An implementation that also demands `status_flag = CHECKPOINT` refuses more than the lines say and passes. Fix: make one barrier record of the fixture another status, or state in the design that the engine's restore alone checks this.

**N6. RUN-109 with the second ruling** (`sp.a` judged completely first) is tested with an `sp.a` that fails on `slot_count`, the first check. The stronger case is an `sp.a` that fails on the last check, the tag, while the source fails for `sp.b`. The variant "tags last" is caught today only by a test ignored for `wire`. Fix: add `Case::images(Image { tag: 0, ..OLDER }, NEWER)` with `Fault::Pull(5, "NC-E-IO")`, expecting `Untagged` (needs `wire`).

**N7. RUN-060: the message "and no other" claims more than is checked.** `pulled` records positions of calls, not buffer lengths; a pull into a buffer of 1,000 records passes. Record `(position, buf.len())`, or drop the words.

**N8. RUN-018: "open" is only half tested.** The directory listing shows created files, and the simulator's log shows operations of the given `Storage`. A direct `std::fs::File::open` of an existing file by `assemble` would pass. Acceptable; the test name promises more than it shows.

**N9. RUN-056 is tested by the literal words** "run directory" and "started over from the first record". They follow the line closely, but the implementer must use exactly these words.

## Lines whose every test is ignored
| Line | Waits for |
|---|---|
| RUN-002, 003, 098 | wire, world-params (the wider tests also ops, settle) |
| RUN-019, 100 | wire, world-params, ops |
| RUN-054, 055, 056, 057, 060, 108 | wire (unit tests) |
| RUN-017 | wire, world-params, ops, settle, run-start |
| RUN-063, 112 | wire, world-params, run-start |

So until `wire` lands, nothing in this lane shows that `check_images` compares the tag at all, or that it ever returns `Valid`. The 6 unit tests ignored for `wire` read only the tag, so they must be un-ignored as soon as `wire` is merged, before the lane is called done. RUN-017, 063 and 112 describe `start`; that this lane does not implement them is accepted.

## Failing for the right reason
- All 26 failures are the `todo!()` of `build_with`, `tag_of_identity` or `judge_pair`.
- The one test that passes, `no_parameter_but_the_manifest_or_the_run_directory_carries_a_run_constant` (RUN-004), compares the source text of finished signatures and structs. That is legitimate: it fails when a parameter or field is added. It reads `options.rs` and `start.rs` of lane `run-start`; the later skeleton commit `50ffacc` does not change the text it compares.
- `parameters_the_rules_refuse_give_the_manifest_error` cites no line and says so. It rests on the doc comment of `run_constants`. The design says that `assemble` checks no range, which it does not contradict.

## Fork
**F1. RUN-058, "shall read each existing savepoint image file exactly once".** Reading A: the content is read once; `exists` and `len` are free. Reading B: one `open` and one gap-free pass from front to back. The test takes B: exactly one `Open(Read)`, contiguous `ReadAt`s that sum to the file length. It excludes an implementation that reads the slots first and the header after, each byte once. B is the stricter reading and harmless; no change is needed unless the coordinator wants A.

The two rulings are followed: `NC-E-INPUT-TRUNCATED` from `seek` and from `pull` are both tested as `Foreign`, and `sp.a` before `sp.b` in both directions (but see N6).

## Recomputed and found right
- 21,184 is 2028-01-01. 31 days from 2028-01-31 end on 2028-03-01 and touch 3 months. Slot counts 16 and 22.
- Id plan for `A = 3, C = 1, N = 2`: AUTH 1 to 3, LEDGER 4 to 6, STATEMENT 7 to 9, APPROVAL 10 to 15; account 2 has approvals 14 and 15 and issuer 1, account 1 has issuer 2.
- The expected egress `[6, 8]` and dead letters `[2, 3, 4, 9]` against `rules-design.md` §3.4, §5.2 and §5.3, including both ends of the accepted time range.
- `PRINTED` is byte for byte the manifest of `world-design.md` §6.1, and the first 8 bytes of its SHA-256 read little-endian are `0xdb04e9d2645cdaa2`.
- The parameters of `manifest()` lie within `world-design.md` §2.1 and §2.2, and the reader judges no counts, so the `start` fixtures should parse.
- `records_in` of 5, 8 and 9 and the stop reasons for `stop_at_epoch`; the engine's defaults (batch 4,096, ring 1,024).
- Images are built with the engine's own `savepoint::image` and are valid, so each refusal test, N1 apart, fails exactly the check it names.

## Independence and house rules
- Files only under `CARGO_TARGET_TMPDIR`, one directory per test. No network, wall-clock reading, `HashMap`, `HashSet` or floating point. No real names, no performance figures. All cited ids exist.
- The ring test has a 20-second bound that only a wrong pipeline reaches. The 11 `assemble` unit tests passed in 40 consecutive runs.

## Where I looked hardest, and what I did not check
Hardest: which wrong `check_images` still passes, and the fixtures of the ignored tests.
Not checked: the three `start` tests and the parser test against running code; the ignored tests against real sibling lanes; wrong variants of `assemble` (judged by reading only); release builds.
