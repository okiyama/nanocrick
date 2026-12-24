Counts: 99 lines in scope (PROOF-301..341, 495..508, 750..753, 359..382, 515, 516, 403..409, and 413..416, 524, 525, 741): 96 as written, 1 differs, 0 not found, 2 read as FORK. BLOCKING 1, NON-BLOCKING 10, FORK 2. Shown 8 (B1, N1 to N5, N7, N10), by reading 3 (N6, N8, N9), suspected 3.

Commit `1d54da5`. "As written" is a verdict by reading the code; what was also run is named below. Own tests: `scratch/code-engine-attacks/gym/card-year/tests/insp-engine-attacks.rs`; planted defects: `scratch/code-engine-attacks/w/plant.py`, results in `w/plant.out`.

## BLOCKING

**B1. An error in one case ends the suites `external` and `mutants` without a report.** Shown.
- Line: PROOF-741, "If a case of a suite ends with an error, then the suite shall count it as failed and run its other cases" (design §1.3 says the same). The line exempts no suite.
- Where: `src/proof/external.rs`, `run_all` (`let mut result = run(case, &dir)?`) and `external` (`reference_run(..)?`); `src/proof/mutants.rs`, `run_mutants` (`try_mutant(m, copy, cargo)?`).
- Shown by `h_an_error_in_one_run_must_not_end_the_suite`: `made ["hostile-1"]; Err(ProofError { exit: 65, .. "epochs.tsv: line 7 is malformed" })`, 1 of 4 runs made. By `g_an_error_on_one_mutant_must_not_end_the_suite`: `tried ["M-EDGE-ADDRESS", "M-NETWORK-ROUTE"] of 28; result Err(ProofError { exit: 74, .. })`. The fate of the first mutant, already judged, is lost.
- Consequence: the command exits with the code of the error and not 1, with no counts and no failed case. For `external` the errors that take this path (`Epochs::read` refusing a malformed `epochs.tsv` after a kill, an image that cannot be read) are what a kill suite exists to find. It cannot turn a failure into a pass. This is B-022 again, in the two suites its fix did not reach.
- The test `the_directory_of_a_run_that_an_error_ended_is_kept` requires the present behaviour (exit 74), so it has to change with the code.
- Also: on this path `mutants_of` leaves the copy with its `target` on disk (shown, `f_copy_left_when_cargo_errs`: `copy left: true`). The next run of the suite removes it.
- Smallest fix: in `run_all`, turn `Err(e)` into a `RunResult` with one failure and keep the directory; in `run_mutants`, push `Fate::Broken(e)` and go on. `attack_cmd::failed_case` exists for this.

## NON-BLOCKING

**N1. The verdict of `attack mutants` that production uses is not tested; the one that is tested, production never calls.** Shown. This answers the dispatch's question about a runner that treats "build failed" as killed.
- `MutantRun::exit_code` (`mutants.rs`) carries the `@spec` of PROOF-371, 375, 376, 377, 382 and 515, and the tests hold it to them. No production code calls it. `mutants_of` works out pass and fail a second time, and the command tests reach that code only with killed and survived mutants and a failing baseline.
- Planted in `mutants_of`, each run against `proof-evidence` (the ignored tests and two slow `attack` tests of `tiers.rs` left out):
  - `Fate::Broken(_)` counts as killed: 85 passed, 0 failed.
  - `Fate::KilledElsewhere(_)` counts as killed: 85 passed, 0 failed.
  - The result of the `silent` test is ignored (PROOF-382): 85 passed, 0 failed. (Its first run had one failure, the unrelated flaky test of N2.)
- With the first defect built in, the command over a one-entry list whose fragment is missing printed `M-ONE broken: its fragment occurs 0 times`, then `suite mutants, scale release: passed`, exit 0. The unchanged binary exits 1.
- The same defect planted in `judge` (compile error = killed) is caught by two tests.
- Fix: let `mutants_of` take its verdict from one function that the tests also use, or add command tests with a broken, a killed-elsewhere and a not-silent mutant. Move the annotations to the entry point that runs.

**N2. `a_revision_is_twelve_digits_with_a_plus_for_a_changed_tree` is flaky.** Shown: 1 failure in 150 runs alone on unchanged source, and 1 in a full run. `tests/proof-evidence/evidence.rs:249`: left `a216e19dc894`, right `a216e19dc894+`. After file `a` changes from `1` to `2`, `git status` sometimes reports no change, so `revision` leaves out the `+` (PROOF-401). `BREAKS.md` has no entry for it, and its own rule asks for one. Suspected cause: same size, and file times that Git takes for unchanged on a clock that steps back (B-017). If so, `RESULTS.md` could name a clean revision for a changed tree in the same rare case.

**N3. The process side of `attack external` has no test in the fast tier.** Shown. `Processes`, `reference_run` and `external` are reached only by `the_suite_passes_over_real_processes`, which is `#[ignore]`d. Two defects planted in `Processes` passed all 85 tests: invalid images reported as "nothing on disk", and the exit status of the last life ignored. Fix: one test of `Processes::on_disk` over two damaged images, and one of `finish` over a binary that exits 1.

**N4. The time limit of a mutant can be outlasted and leaves processes behind.** Shown with a scripted cargo. `run_limited` kills one process group, and the harness starts every life in a group of its own. A child in another group that holds the output open kept a 1 s limit waiting 15 s; one with its output redirected was still running after the limit had been reported. A mutant that hangs a life can therefore leave that life running beside the next mutants. The code is `conformance/runner/src/cell.rs`, outside this part.

**N5. Four engine entries are not tied to the case that shows them.** Shown.
- `judge.rs` marks only B-001 to B-004 with `shows`. PROOF-315 and 317 (B-006), 326 (B-007), 328 (B-008) and 339 (B-009) are plain `raw`, so when the engine is fixed their failure does not say that the entry is stale.
- The test of the table asks for a superset, so a wrong extra tie passes: PROOF-339 marked as showing B-004 was not among the failures it caused (planted together with three other defects; only the tests of two of those failed).
- `ENGINE_BREAKS` names attacks as text and is joined neither to `CASES` nor to `reproduces`.
- Nothing checks a `Reproduce` field: with `--case n1` changed to `--case no-such-case` and `shows B-002` to `shows B-777` in `BREAKS.md`, `check_breaks`, `missing_breaks` and `check_ids` all returned nothing.
- Fix: mark the four, compare the table with equality, and check that each `--case` in `BREAKS.md` is an id of `CASES`.

**N6. A half that failed still prints "shows B-002 of BREAKS.md".** By reading: `judge::halves` adds the entry whatever the verdict, and a test requires it. The line then says `FAILED ... shows B-002`. Say "does not show" there.

**N7. `surviving_mutants` cannot read the style `BREAKS.md` uses.** Shown: over the committed file it returns `["**M-RUN-NO-IMAGE**", "**Order", "**A", "**Defects", "**A"]`. A survivor listed in that bold style would be reported as not listed (PROOF-409). If the asterisks were trimmed, M-RUN-NO-IMAGE, which is killed, would count as a listed survivor. Fix: trim `*` and keep killed mutants out of the bullets.

**N8. The floors of `external` hardly bind.** By reading, `scale.rs:107-109`: 4, 4 and 1 for the whole suite of 40 kills. The four finishing lives alone reach the first. One case of ten kills evaluated each of the three 10 times. A floor per case would notice a suite that stopped checking after kills.

**N9. A run time stands in `BREAKS.md`** ("release build, 1,241 s on a busy machine", *Surviving mutants*). The house rule allows no performance number in a document but `RESULTS.md`.

**N10. `attack mutants` works only inside a Git repository, and says so in no useful way.** Shown. `--case M-DIGEST-LENGTHS` in a `git archive` export (no repository above it) spent 17 minutes on the baseline and ended with exit 1: `the unmutated copy does not pass ... every_measurement_is_made_over_a_small_stream_and_written_with_its_conditions, proof::measure::tests::the_platform_of_this_machine_can_be_read_for_a_relative_and_for_a_linked_directory`. Run alone, the second test fails with `git rev-parse --show-toplevel: fatal: not a git repository` and passes once a repository is there; I take the first to have the same cause and did not run it alone. The copy leaves out `.git`, so in the worktree those tests find the outer repository. The suite reports only the names of the failed tests, not why they failed, and the closing line reads `required to pass, found 0 failed cases`. Fix: check for a repository before copying, and print the first panic of a failed baseline.

## Suspected, not shown

- **A mutant counts as killed when its named test fails for a reason of the machine** (full disk, a life's time limit under load). `test_end` sees only `FAILED`; a scripted "No space left on device" gave `Failed(["guards_one"])`. Two entries name whole kill suites as their test. The baseline passes first, which lowers the risk. Printing the first panic line of a killed mutant would let a reader check. Not shown with a real mutant.
- **`forget_builds` looks one level deep** (`target/<profile>/.fingerprint`). With `CARGO_BUILD_TARGET` set, the fingerprints lie one level lower and are kept, so after a clock step an old program could answer for a mutant. Not run.
- **A panic in one engine case ends the whole suite**: `pool::run_cases` resumes it, and the functions of `edit.rs` panic on a stream they do not expect. With the fixed fixture `short` no input reaches it.

## FORK

- **PROOF-413**, "a suite other than `external` ... shall run its cases on more than one thread". `mutants` runs its cases one at a time. Reading 1: the line binds `mutants` too. Reading 2: `mutants` is exempt, as a comment in `tiers.rs` says. The code took reading 2; the line does not say it.
- **PROOF-361**, "if a kill finds the life already ended, ... not count it, remove every file ..., and draw another". Reading 1: ended in any way. Reading 2: ended with exit 0; any other end is a failure. The code took reading 2 and keeps the directory. It is the stricter one.

## The questions of the dispatch

1. **Raw halves.** All of N1 to N12 require the outcome itself, and every one that documents a success requires `Ok` from the engine, so a refusal, a crash or an error of the case fails it. The defect of the thirteenth attack, (a), is not in these twelve. For (b): in `n5-older` the raw and the guarded result would be the same without the damage, because the newest image is resumed either way. That is the claim of the line, and `both_halves_of_every_attack_find_the_directory_changed_as_the_attack_says_and_in_nothing_else` checks the damage from the files, for every in-process case.
   By hand (`life --stop-at-epoch 5`, edit with Python, `life --raw`, then `run`):
   - N2 flip in egress: raw exit 0, record 111 alone differs from the reference; `run` exit 0 with another digest.
   - N2 zeros: raw exit 0, damage stays; `run` exit 0 with another digest.
   - N4 images deleted: raw exit 0 with the reference's sinks; `run` exit 65 `CARD-E-IMAGES-LOST`.
   - N5, newer image deleted: both exit 0, reference output.
   - N7 egress cut to 100 records: both exit 65 `NC-E-SINK-SHORT`.
   - N10: raw exit 0 with 222 of 419 egress records.
   For the two refusals of `run` (N4, N7), names and bytes of all files but the lock files were the same before and after.
2. **Guarded halves.** Snapshots hold every file below the directory by name and bytes, images and lock files included; only a new, empty lock file is allowed. An empty directory left behind would not be seen. "Every file" is required for N1, N6, N12 and N11(a); the sinks only for N4 and N7; nothing for N8, because PROOF-322 and 324 name no files. I found no attack caught by an earlier check: the edited manifests carry the right length and hash, and code names, failed-check names or the lock file are required. N1 and N6 share one code name, and the suite does not tell which of its causes refused.
3. **BREAKS.md.** The commands of B-001 to B-004 and B-006 to B-009 ran in a debug build and printed the quoted lines, as did the variants the entries name. The line quoted in B-010 from `attack power --scale fast` came out word for word. B-005 and B-012 say that no command shows them. B-011 names an old revision and was not run. B-005 and B-011 are not of class `engine`. Removing any entry that PROOF-407 asks for is noticed; B-012 is not in that list.
4. **`attack external`.** The parent starts `card-year run` in its own process group, sleeps the seeded delay and sends SIGKILL to the group. Whether the kill landed is read from the wait status (signal 9), so a kill after the end is not counted, and one that never lands fails after 100 draws. A kill before the first commit counts, but each run needs at least one after it. At the end one more life must exit 0 with the digest of the uninterrupted run. `--case hostile-1` ran: 10 of 10 landed, 6 further draws did not, passed.
5. **Mutants runner.** Killed only if the named test itself fails, its process dies after it began, or the limit ends it. Compile error, missing or repeated fragment, a test that does not exist or is ignored: broken. Replacement equal to fragment: refused when the list is read, exit 65. Named tests must pass without the mutant first, under the same limit. A mutant in a file outside the test's target ends as survived or killed elsewhere, both exit 1. The copy has its own `target` and is removed unless a mutant survived or an error ended the suite (B1).

`attack engine --scale fast` ran once: 30 cases passed, 0 failed.

## Where I looked hardest, and what I did not check

Hardest: `cases.rs`, `judge.rs`, `mutants.rs`, `external.rs`, and the tests that hold them. Not checked: `write_measurements` and `rerun.sh` beyond reading; the bodies of about half the tests in `proof-attacks.rs`; `attack external` over `dense`; the whole mutants suite; release builds. No test of mine covers the raw halves of N1, N3, N6, N8, N9, N11 and N12 beyond running the suite's own cases.

The one mutant I tried on the real workspace never got past the baseline (N10), so I have seen no real mutant of the list killed; the runner over real cargo was seen only through its own test with small packages. That aborted run did show that the copy was removed.
