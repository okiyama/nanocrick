MERGE

Inspection of branch `cc/v4-pipe`, commits `4f817f79..e15b8f15`, on 2026-12-29. No blocking finding. One regression (finding 1) should be fixed before, or together with, the change that lets a manifest state `hold_days`. I rate it non-blocking only because no command of the program can make the input that triggers it. Whoever sees that differently should hold the merge for it: the fix is small.

All runs were made in clones under `S = /tmp/claude-1000/s/932045526554/scratchpad/insp-v4pipe-uVNS/`. The inspected worktree is unchanged (`git status` empty, head e15b8f15). The kernel log shows no suspend between 13:30 and the last run at 15:59.

## Findings

**1. Not blocking, to be fixed: `card-year run --fresh` deletes a run's results and then refuses, for a manifest of rules version 4. Introduced by this lane.**
- Seen: I made a run of the fixture `golden`, changed `rules_version = 1` to `4` in its `ingress.manifest`, recomputed the `identity` line, and called `run --dir D --fresh`. Exit 65, "HOLD_DAYS must lie in 1 ..= 3660, got 0". `sp.a`, `sp.b`, `egress.bin`, `dlq.bin`, `export.bin`, `digest.txt` and `epochs.tsv` were gone. The same commands on a build of the base `4f817f79` also exit 65 ("this program follows 1 to 3") and leave every file as it was.
- Against the text: `proof-design.md` section 2.3, "It refuses before it removes" and "A stream that could not run again keeps its old results"; the usage text says "once every check has passed". The letter of PROOF-429 still holds, because it lists `check_inputs` and `check_limits` only.
- Cause: `RULES_VERSIONS` is now `1..=4` (`gym/card-year/src/wire/consts.rs:6`), so `check_lines` (`src/run/inputs.rs:70`) lets the manifest pass. `start_over` (`src/proof/run_cmd.rs:337`) removes the results at line 345. Only afterwards does `run_constants` (`src/run/constants.rs`, `hold_days: 0`) refuse.
- Reach: `generate` and `run` refuse `--rules-version 3`, `4` and `5` (exit 64), so only a manifest edited by hand, hash included, gets here.
- Possible fix, not tried: let `check_inputs` also call `run_constants`, or refuse version 4 there until a manifest states the term; add a test that `--fresh` on such a manifest removes nothing. No test covers this today.

**2. Not blocking: the doc comment at `src/run/constants.rs:29` is no longer true.** It says that no manifest returned by the reader holds parameters the rules refuse. One of version 4 does.

**3. Not blocking: the gate never tests ENGINE-SETTLE-087.** The line speaks of builds without debug assertions. The gate's step 7 runs `cargo test` in debug only, and there my plant against it stays green. In `--release` it is red. The line holds; only a release run of `--test settle` guards it.

**4. Not blocking: versions 1 and 2 get fewer random tables in one test.** `tests/settle/index.rs:318` spreads its 160 cases over four versions instead of two, so versions 1 and 2 have 40 each instead of 80. No other test of versions 1 to 3 lost anything.

**5. Note on markers.** LIFE-027 to 033 are `[x]` for the pipeline's tables while the checker cannot judge them yet. This follows the written marker rule (the checker has its own open lines, LIFE-034 to 036), but the version 3 lines of that kind (INV-030 and others) stay `[ ]` until the checker exists. TICK-031 speaks of a `Settlement` made by `assemble`; at version 4 the tests can only use the same constructor directly.

**6. README sentence** (`gym/card-year/README.md:179`): true in effect, since no command runs version 4. Two inaccuracies: a manifest can say `rules_version = 4`, only not the term; and the oracle, which also follows version 4, is not named.

## What I ran and saw

- **Whole leg** at e15b8f15, `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast`, 14:22:10 to 14:38:23: exit 0, 2,835 passed, 0 failed, 17 ignored. This equals the author's claim. Log `S/leg.log`. No timing failure, nothing rerun.
- **`cargo test --release -p nc-gym-card --test settle`**: 202 passed, 0 failed.
- **Scope** (read from the diff): nothing under `crates`, `conformance` or the oracle, no fixture or pin of versions 1 to 3 moved. `src/proof` and `src/world` have only `hold_days: 0` added. The spec files change in markers only. No expected value of an existing test for versions 1 to 3 changed.
- **Rule against text** (read): `end_holds` and the `EXPIRED` case of `post` agree with design section 5 and the LIFE lines. Expiry runs after all approvals of an account instead of one by one; the result is the same.
- **Examples**: a script compared all of L1 to L32 and X1 with the page: 1,224 table values, 0 differences. The records agree. Statements of L16, L17 and L28 compared by eye, equal.
- **Pipeline against the oracle**, my own test `S/inv/gym/card-year/tests/cross.rs`, release build, fresh streams with seed 777: 5,302 streams with 1,283,706 records. 4,474 streams are of version 4 (1,050,342 records), and 2,304 of those have an expiry. In all 6,719 expired holds, 2,796 late clearings, 1,248 of them above the approved amount. Compared: 784,810 tables after a TICK, both sinks, 4,411 final images, and 77,235 images at a stop with a resume. **Differences in tables, images and sinks: 0.**
  - 56 streams are refused by both sides. In one, `HOLD_DAYS` and `RUN_TAG` are both 0: the pipeline names `HOLD_DAYS`, the oracle `RUN_TAG`. RUN-207 asks for `HOLD_DAYS`, so the pipeline is right. The test counts this as its one difference and therefore ends red.
  - Two earlier runs of this test reported 9,634 and 25 differences. The causes were in my test (it compared the padding of the table, and expected the name `R` where the oracle writes `rules_version`), and I corrected them.
  - The test can fail: six of eight plants give 586 to 4,425 differences. The other two (`only-open-accounts`, `two-ledger-releases`) do not show on such streams; the lane's random-table tests catch both.
- **Hot path**: `alloc` 6 passed, `sync-calls` 1 passed. An allocation planted in `end_holds`, and one in the late posting, each turn `a_step_that_ends_holds_or_posts_a_clearing_after_the_end_allocates_nothing` red, so the stream really expires holds.
- **Restarts**: two plants that keep expiry state only in memory turn 29 tests red in debug (one of them 30 in release), among them L26 and the test of TICK-032.
- **The invariant assertions can fail**: 52 corrupted barriers, each reported under the right name (V11, V18, V26 to V30). My first version of this test had a mistake and was repeated.

## Plants

37 of my own, listed in `S/plants.py`; results in `S/run-dev.log`, `S/run-rel.log`, `S/m-run.log`. 34 are red and a failing test names a fitting line. Seven were run in release, four of them against ENGINE-SETTLE-087, all four red there. Three stayed green:
- `before-confirm` (expiry before confirm and post) and `only-visited` (expiry skips the window, which is empty by then): no reachable result differs, so there is nothing to catch.
- `locks-in-end-holds` (flushes standard error once per account): no test sees a lock or a flush on this path. No line of the text forbids it in words, and this was so before the lane.

## Not verified

- The workspace, conformance and other gym steps of the gate; the lane touches none of their code.
- The fix proposed in finding 1.
- Commands at version 4 beyond their refusal, since nothing can run them. `run`, `compare`, `report` and `check` refuse with exit 65, `mutate` too; apart from finding 1 they leave all files as they were.
- The design text itself, which was not my object.

Departure from the rules: a few `card-year` calls of mine that only printed usage or refused a parameter ran outside the machine lock.
