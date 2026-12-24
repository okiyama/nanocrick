# Inspection of the failing tests: lane `run-start`

State judged: worktree `~/projects/nanocrick-cy-run-start`, HEAD f49ca35 (tree clean); `tests/run-start.rs` as of 23:12:38
(1,494 lines; it changed once while I was reading), unit tests as of 23:06 to 23:11.

## Counts

- 105 tests: 69 run, 36 ignored (35 wait for sibling lanes, 1 is the helper process of other tests).
- Run result: 69 fail, 0 pass, no compile error. 67 fail on a `todo!()` in this lane's own files; 2 fail on an
  assertion about a child process that itself met a `todo!()`. All for the right reason.
- 96 requirement lines in scope (the six groups of the lane's brief, plus RUN-063 and RUN-112): 68 have a test that
  runs now, 27 only ignored tests, 1 (RUN-112) is cited by no test here; its test is in lane `run-assemble`.
- **BLOCKING: 0. NON-BLOCKING: 9. Forks: 3.**
- N1 is not blocking by the brief's definition, but it leaves one of the four demonstrated breaks unguarded.
  Fix it before the implementation starts.

Lines covered only by ignored tests: RUN-025, 028, 035, 037, 063, 064, 065, 068 to 074, 079, 092, 096, 117 to 119,
121 to 127. RUN-035 and 037 wait for `world-params`; the rest for `world-params, run-assemble, ops, settle`.

## BLOCKING

None.

## NON-BLOCKING, most important first

**N1. A forged far-forward epoch can come out as `Pass`; two comparisons are tested in one direction only.**
- RUN-086: "If `Expected::last_epoch` is given and **differs** from `last_epoch`". Every test has found < expected:
  6/5 and 5/3 in `outcome/tests.rs`, 4/3 in `expected_values_are_compared_with_the_plain_files...`, 77/3 in the helper.
  Wrong `judge` that passes them all: `report.last_epoch < expected`. A jump to 2^63 gives found > expected, which is
  exactly the case §5.5 relies on ("the expected last epoch exposes the jump in every case").
- RUN-088: every test has found > expected (4 against 2, 0 and 3; 1 against 0). Wrong `judge` that passes them all:
  `facts.dead_letters > expected`. A run that lost dead letters then passes.
- RUN-087, RUN-081 and RUN-082 are tested in both directions, by one record each.
- No test in the lane contains a forged epoch at all.
- Smallest fix, in `each_expected_value_that_is_not_met...`: add `last_epoch: Some(4)` (found 5) and
  `dead_letters: Some(5)` (found 4).
- Also add one whole run: `good_stream()` with record 8 replaced by
  `control(CHECKPOINT, 1 << 63, START_NS + HOUR_NS)`. By my reading of the engine, without expectations the verdict is
  `Fail[LastCommit 13/9]`, and `records_dlq` is 2. With `last_epoch: Some(3)` it is
  `Fail[LastCommit 13/9, LastEpoch 3/2^63]`. This also holds the choice of the newest image to unsigned comparison.

**N2. The ruling "read only the files a requested check needs" is pinned at one corner.**
`files_that_no_check_of_the_run_needs_are_not_read` uses a stop epoch with no expectation. Wrong `read_end_facts` that
passes: "stop epoch and nothing expected: read nothing; otherwise read everything". Fix: add cases
(a) full run, `NONE`, both sinks absent, a valid image: Ok;
(b) stop epoch, only `egress_records` given, `dlq.bin` absent and `sp.a` a directory: Ok; (c) the mirror for
`dead_letters`; (d) stop epoch, only `last_epoch` given, sinks absent: Ok.

**N3. The ruling "an input path that is a directory fails to open, before the manifest is judged" is not pinned as an
order.** `an_input_that_exists_and_cannot_be_opened_as_a_file_is_an_io_error` makes `ingress.bin` a directory beside a
*good* manifest. A `check_inputs` that judges the manifest first and meets the directory at step 5 also gives `NC-E-IO`.
(Today it would panic in the manifest reader's `todo!()`; after the merge it passes.) Fix: in the `ingress.bin` cases
also write `b"no manifest at all"` to `ingress.manifest` and still require `NC-E-IO`.

**N4. RUN-112: a single missing sink is never checked for "changes nothing".** Here
`a_missing_egress_file_is_reported_before...` removes both sinks, through `refused` (whole-directory comparison). The
single-sink cases are in `run-assemble.rs`, whose `refusal_of_start` compares only code and exit code: a `start` that
refuses for `dlq.bin` after it has created or opened something passes. Fix: one test here that removes only `dlq.bin`,
goes through `refused` and cites RUN-112; add RUN-112 to the both-missing test too.

**N5. The lock on the less common exits.** Release is asserted after every refusal (`refused`), every engine error
(`engine_refuses`), every wrapper error and a successful run. It is not asserted after `NC-E-IO` from the end checks
(`a_sink_that_vanishes...`), after the settlement panic (`a_panic_of_settlement...`), or after a wrapper that panics
through `start`. One `drop(lock_dir(&dir).unwrap())` in the first two closes them. With `DirLock` unlocking in `Drop`
the risk is small.

**N6. RUN-025, "until it returns".** `the_lock_is_held_at_every_call...` probes at each wrapper and engine call. A `start`
that drops the lock after the engine returns and before the end checks passes. I see no cheap test; hold the
implementation to one `DirLock` binding that lives to the end of the function.

**N7. RUN-068, "the options its caller gave".** Only `batch_size` and `stop_at_epoch` are seen to reach the engine. A
`start` that drops `partition`, `ring_capacity` or `verify_ownership` passes every test, since results do not depend on
them. Unlikely while `start` passes `options` straight to `assemble`; check it when reading the code.

**N8. RUN-135 is a source scan.** `validating_options_touches_no_file` looks for five words in the body of `validate`; a
helper called from it escapes. Acceptable, because `validate` receives no path.

**N9. Tests stricter than the lines, for the implementer to know.** Messages must contain `partition`, `batch_size`,
`ring_capacity` or `stop_at_epoch` and none of the other three; `ingress.manifest` or `ingress.bin`; both lengths and
not `SHA-256` on a length mismatch; `SHA-256` on a hash mismatch; the sink or image name on a failed read. These lines
share code names, so the message is the only way to see RUN-045's order, and §5.4 says the first failure decides the
message. Two unit tests cite RUN-137 but call `check_stream`, which returns no manifest; the line itself is covered by
the ignored `check_inputs_returns_the_parsed_manifest...`.

## The dispatch's four questions

**(a) Right error for the wrong reason, or in the wrong order.** Every adjacent pair of RUN-045 that can occur has a test
in which both checks would fail. Where the two share a code name the message separates them. The locked-directory test
has every later check failing too. A refusal that called a wrapper, left a file or kept the lock fails in `refused`.
Remaining holes: N3, N4.

**(b) "Changes nothing".** Yes: `snapshot` reads every entry's name and full bytes before and after, so lengths, new files
and removed files show. The only permitted difference is a new, empty `lock`, which must be there. `check_inputs` must
not leave even that. The late-refusal test includes a stale `sp.a.tmp`, which the engine's restore deletes, so a `start`
that reached the engine is caught. Symbolic links and directories are compared by name only. Exception: N4.

**(c) The lock.** A second `lock_dir` and a second `start` in the same process, a child process holding the lock, a child
killed inside `start`, and a plain `try_lock` and `try_lock_shared` from outside are all tested. `let _ = lock_dir(dir)?`
(dropped at once) is caught, but only by the ignored `the_lock_is_held_at_every_call...`. Gaps: N5, N6.

**(d) End checks.** A run that stops early cannot pass: all three other stop reasons are tested, and
`an_end_of_stream_in_the_middle...` covers the fresh and the resumed run. Off by one is caught for records read, last
commit and egress records in both directions; for last epoch and dead letters in one direction only (N1).

**The handle-copy test can fail.** `dropping_the_lock_releases_it_while_a_copy_of_its_handle_is_still_open` holds a
`try_clone` of the handle, which shares the `flock`. I ran the two variants in a scratch program: without a `Drop` that
unlocks, the next `try_lock` gives `WouldBlock`, so the test would fail; with `unlock()` in `Drop` it succeeds. The test
pins the explicit unlock, deterministically and without a child process. The team's reasoning is right.

## Forks

- **F1, RUN-112/RUN-044, "does not exist" for a sink that is a symbolic link.**
  `an_image_or_a_sink_that_cannot_be_looked_at...` makes the sink a link to itself and requires `NC-E-IO` with no wrapper
  called. Reading 1 (the test's): step 8 follows links. Reading 2: step 8 asks as `FsStorage::exists` does, without
  following; the link exists, step 8 passes, and the engine fails later with wrappers already called. A dangling link
  separates them too (`CARD-E-SINK-MISSING` or passed on to the engine) and is untested.
- **F2, RUN-026, "when `start` returns".** Reading 1: outcomes and errors only. Reading 2: also a panic that unwinds out of
  `start`. No test chooses (N5).
- **F3, `RULES-WIRE-116`, "if no `RUN_TAG` is given".** The test reads it as "the directory has no
  manifest" and requires `NC-E-INPUT-MISSING`. The other reading, a constructor or call without a tag, is not `start`'s to
  test, since the tag has no other way in. I think the test is right; it is listed because the exclusion is silent.

## Recomputed and found right

- 2028-01-01 is day 21,184. `slot_count` 15 = 1 + 2 x (2 + 1 + 4); first approval slot 7; account, approval and issuer
  numbers of both requests.
- `good_stream`: 14 records, commit offsets 4, 9, 13, three epochs, two approvals (sequence ids 100, 101), one dead letter
  with reason 1. Record fields, payload offsets and time range agree with `rules-design.md` §3.1 to §3.4.
- Expected verdicts: rejected last CHECKPOINT 13/9 with 2 dead letters; early END_OF_STREAM 15/10 and 14/9, the same on
  resume (9 + 1); only CHECKPOINT rejected: required 2, `NoImage`; finished run again: epoch 3, record 13, one record in.
- `corrupt_tick` writes `window_base` (AUTH bytes 2..4) = 9 above `window_next` = 1, the bound of TICK-011.
- The nine parameter edits are all outside `rules-design.md` §2.1 or its slot limit, and each replaces exactly one line.
- Exit codes against §5.6; the engine's restore calls (`seek(off-1)`, one pull, `seek(off)`) against the observer's tests;
  commits go to `sp.a` first; `NC-E-USAGE` for a low stop epoch comes after the restore.
- `// @spec` ids all exist. No floating point, clock, `HashMap`/`HashSet`, brand name or performance number. Directories
  are under `target/`, one name per test, so order and parallel runs do not matter.

## Where I looked hardest, and what I did not check

Hardest: the refusal helpers, `judge` (each comparison against one-sided and off-by-one variants), the fixtures of the
ignored tests, the lock tests. I read the ignored tests against the design and the engine's source; none has run, so
their fixtures are checked by hand only. The wrong implementations named above were reasoned from the test inputs, not
built. Not checked: the manifest fixture against a working parser (the reader is still `todo!()`), the `check_images`
group (lane `run-assemble`), and that lane's tests beyond those for RUN-017, 063 and 112.
