# Inspection of the failing tests, lane `proof-schedule`

Subject: `gym/card-year/tests/proof-schedule.rs` in `~/projects/nanocrick-cy-proof-schedule` (branch `cc/cy-proof-schedule`, uncommitted).

## Counts
- 44 tests: 40 fail, 0 pass, 4 ignored ("needs lane proof-kill"). It compiles. All 40 fail on a `todo!()` in `schedule.rs` or `plan.rs`; none on an assertion.
- Every requirement line in scope is cited by at least one test. Lines whose **only** test is ignored: 089, 125, 436, 437, 454, 455.
- BLOCKING: 2. NON-BLOCKING: 9. Forks: 5.
- No hard-coded expected value is wrong. I wrote an implementation of my own from §5.3 and §5.4 in a scratch copy: all 40 pass with it, so the tests are consistent and satisfiable.

## BLOCKING

**B1. Ruling 2 (a plan that does not fit its class's row is a usage error), NC-GYM-CARD-PROOF-119.**
- `a_plan_is_read_into_the_values_it_names`, lines 642 to 644, parses `{class}:1:2:3@...` for all six classes and expects `Cut::Bytes(3)`. For `restore`, `source` and `tick` the row of §5.4 says the cut is `-`, so these three must be exit 64.
- `a_text_outside_the_grammar_is_a_usage_error` has no case for the ruling: a parser that accepts all misfits passes it.
- Smallest fix:
  - Lines 642 to 644: use a fitting cut for each class: `-` (`Cut::Whole`) for `restore`, `source`, `tick`; `3` for `commit`, `egress`, `dlq`.
  - Add to the list `kills` of the second test: `restore:1:2:3`, `source:1:2:3`, `tick:1:2:3`, `egress:1:2:-`, `dlq:1:2:-`.
- No other test has to change. With a strict parser the test above is the only one of the 40 that fails. All plans in the ignored tests fit their rows.

**B2. NC-GYM-CARD-PROOF-094 has no test that can fail for the behaviour it states.** "The kill schedule shall count as targets of the class `tick` only TICK records that pass host validation."
- `a_tick_that_host_validation_rejects_is_no_target` hands over a `Timeline.ticks` from which the rejected TICK has already been removed. No test gives a rejected TICK to anything.
- Wrong implementation that passes: the code that fills `Timeline.ticks` takes every record with the status of a TICK. A `tick` kill planned at a rejected TICK never lands, and a correct engine fails the run.
- The lane's brief says the TICKs come in as plain data, so the filter belongs to whoever builds the `Timeline`: `parent.rs`, lane `proof-kill` (its `StreamFacts.ticks`). At the time of reading, no test in that worktree cites 094, and 094 is not in that lane's scope.
- Smallest fix: assign 094 to `proof-kill` as well, with one test that reads a stream holding a TICK with a bad CRC, or one that host validation rejects otherwise, and asserts that its position is not in `ticks`. Keep the present test for the planning half.

## NON-BLOCKING
The first two should be fixed before the code is written. For each I ran the wrong implementation and all 40 tests passed.

1. **Torn header cut above 128 (PROOF-098, PROOF-438).** The tests stop at `c = 128`; the line says `c >= 128`.
   - Passing wrong implementations: `c == 128` instead of `>=`; slicing `header[c..]` without a guard, which panics for `c > 128`; a creation commit whose header cut at 129 or more counts as installed.
   - This case occurs. A header write is a `write_at` of 4,096 bytes, and `attack barriers` tears every `write_at` at half its length and one byte short (PROOF-154): cuts 2,048 and 4,095. An explicit plan can ask for it too.
   - Fix: add cuts 129, 2048 and `PAGE - 1` to the three torn-header tests. Expected: `g` in place (cached and rewrite), `g - 1` for a creation.
2. **The tail's fill seed (PROOF-101).** `tail_bytes` is tried with `fill_seed: 0` only and at most 32 bytes.
   - Passing wrong implementations: `SplitMix64::new(0)` whatever the seed; zeros after byte 32.
   - Fix: one case with a non-zero seed, egress 488 and DLQ 511, checking the last bytes of both.
   - That the parent really appends the tails, for the first life too, is tested nowhere in this file. It belongs to `proof-kill` (`append_tail`), which does not cite 101.
3. **`evidence_that_names_no_call_of_the_planned_commit_is_an_error` asserts more than PROOF-444 says.** The line does not speak of an error; only the stub's comment does. No correct engine makes the sequences tried (I checked them against `savepoint.rs`), so it cannot fail one. What the parent does with the error is open (fork F4).
4. **The name `sync_header` is not pinned.** The tests use the constant `CLOSING_SYNC`, so any value passes. Ruling 1 fixes the name, so assert the literal once. The design needs the name too: §5.2 says the field `call` holds the "Method name" and lists `header` as the only exception.
5. **The `sync_data` of a creation commit also follows a header write.** The tests expect it to be called `sync_data` there (survivor `g - 1`), which fits ruling 1 ("in a commit in place"). If the probe named it `sync_header`, `predicted_survivor` would return an error for a correct engine. Tell `proof-kill`.
6. **Two functions for one rule.** `schedule::drawn_cut` says the probe and the parent both use it; the `proof-kill` worktree has its own stub `probe::resolve_cut`. One should call the other.
7. **`a_seeded_run_lands_where_planned_...` (ignored) may compare a value with itself.** For a seeded `commit` kill, `l.plan` is resolved, probably from `evidence.write`, and the test then compares its cut with `evidence.write`. It is a real check for `egress` and `dlq` only. Fix: compare with `drawn_cut` of the plan as drawn.
8. **`a_schedule_derived_twice_...` compares a pure function with itself.** It fails only for hidden state. The line count and the last line are real checks, and PROOF-126 is really held by the 13 known answers.
9. **Small gaps:**
   - Overflow past `2^64 - 1` is tried for epoch, index and `~`, but not for a plain cut or for topology and tail numbers.
   - `with_finish` is not tried with a `finish` in the middle or with an empty list.
   - Hand-made evidence of sink kills has `write: None`, while the ignored test unwraps it as `Some`.
   - The tests for 090 and 092 cannot show the exact instant ("after the records are in the buffer", "has returned"); that needs a probe test.

## The coordinator's rulings against the tests
1. `sync_header`: the tests agree. All three kinds are checked call by call: 13 calls with the installing call 11 for a rewrite, 11 calls with 9 for a cached commit, 11 calls with 9 for a creation. See 4 and 5 above.
2. Misfit plans: the tests disagree; B1.
3. "drew" is the class of `d0 mod 16`: the tests agree, for a fallback, for `R = 0` (seed 7, life 3: a `source` plan with `Commit` drawn) and in the printed list. Returning the substituted class fails 2 tests.
4. The call is printed for `commit` and `restore` only: the tests agree, with `source`, `egress` and `tick` lines shown without a call.

## Forks
- **F1. `after` together with a cut (PROOF-119, PROOF-122).** Does `commit:3:after:57` or `commit:3:after:~5` fit the row "bytes written of a torn `write_at` ... else `-`"? (a) No, there is no write: exit 64. (b) Yes, the grammar has it. Also, an explicit `commit:50:15:57` that lands past the end: is it listed as `after:-`, listed as `after:57`, or not landed because no write was torn? The tests try only drawn cuts and `-` there.
- **F2. Upper bound of a sink cut (PROOF-119).** "Bytes written of that record": is `egress:4:120:128`, or `:500`, (a) a misfit and exit 64, or (b) a plan that cannot land, exit 1? No test.
- **F3. The finishing line and `given` (PROOF-120).** The line says every kill list line's comment "shall give the class drawn and the survivor". The design prints `# life 5: finish` with neither, and `given` for an explicit plan. The tests follow the design. The lane rules say the spec line holds where the two differ, so the line needs an exception.
- **F4. Evidence that names an impossible call.** (a) The kill did not land. (b) It landed and a check failed. PROOF-128 lists phase, epoch, ordinal and byte count, not the call. The tests only ask for an `Err`.
- **F5. Epoch in the evidence of a `restore` kill.** §5.2: "that of the last epoch restored or committed, 0 for none". In a kill at call 0 of a restore, nothing has been restored in this life, so (a) it is 0. §5.5 requires the plan's epoch, so (b) it is the epoch being restored. The tests use (b) in `a_restore_kill_leaves_the_epoch_being_restored` and in the model. Under (a) the parent would call every kill in a restore above epoch 0 not landed. Tell `proof-kill`.

## Recomputed, and right
With a Python script written from §5.3 alone, not from the tests:
- The eleven draws for (0, 0), (1, 1) and (2^64-1, 2^64-1): all 33 values.
- All 13 plans of `a_seed_a_life_and_a_survivor_...`: text and class drawn.
- All nine windows `w`; `2^64 - 1` mod 7 = 1, giving epoch 12.
- The 32 bytes of the tail stream for seed 0.

By hand:
- Intervals of the test's timeline; remainders of `2^64 - 1` by 16, 20, 128, 10; `2^63 - 1` by 129 (127) and by 1,000 (807).
- Survivors of all torn headers at every cut 0 to 128: cached epoch 4 over 2 installs from 126, cached 5 over 3 from 128, rewrite of 4 from 127, rewrite of 3 from 128.

Against the engine (`savepoint.rs`, `restore.rs`, `pipeline/exec.rs`):
- The three commit sequences, the installing calls at lines 959 and 1038, both `sync_data` calls, zeros after the two `set_len`, and `g - 2` in the file otherwise.
- The kind of all nine (target, survivor) pairs. Example: epoch 3 from survivor 0 or 1 is cached; from survivor 2 it is a rewrite.
- Restores of 17, 15 and 10 calls. Default topology: batch 4096, ring 1024.

## Can they fail?
I ran 23 altered implementations, each rebuilt.
- 14 were caught, among them: kills left off by one either way, window without its lower clamp, old header taken from `g - 1`, rewrite treated as cached, header modulus 128, wrong survivor at END_OF_STREAM, survivor taken from before the life, a `+` accepted in a number, a call printed for a `tick` kill, and the strict parser of B1.
- 9 passed: three behind item 1, two behind item 2, the renamed constant (item 4), an explicit cut kept on `after` (F1), and two that turned out to be equal in effect to the original and are no gap.

Off by one in the kills left is caught by the 13 known answers only; do not thin that table.

## House rules and independence
No floating point, clock, hash map or real name. No test depends on order, network or files outside `target/`; the ignored tests use a directory each. All cited ids exist.

## Where I looked hardest, and what I did not check
- Hardest: survivor rules and torn headers, the window formula, the plan grammar.
- Not checked: the four ignored tests were read, not run, since they need the probe and the parent. The fixture `short` was taken from the design (epoch ids 1 to 9). I read `proof-kill`'s worktree only for the points named above, while that lane was still working in it.
