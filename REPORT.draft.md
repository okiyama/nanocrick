# The card year: report of the night of 23 to 24 December 2026 (DRAFT, kept current through the night)

Branch `cc/card-year` (pushed to `github`), integration worktree `~/projects/nanocrick-card-year`.
Payments (rules version 2) on side branch `cc/card-year-pay`. `main` state: see "Main".
Logs: `~/projects/card-year-run/CHECKPOINTS.md` (hourly), `RULINGS.md` (every decision as it was made),
`reports/` (every inspector's report).

## 1. What works (each sentence says how it was checked)

- [fill at the end from the final runs; numbers below are from the night, on a busy machine]
- January slice (1,000 accounts, 81,955 records, 32 barriers): one command, digest `fd486ba3…193c`; the same
  digest after 25 seeded kills (`run --kill-seed 7`); equal to the independent oracle at all 32 barriers and in
  both sinks (`compare --epochs all`); invariants hold on the final image (`check`).
- The year at rules version 1 (783,880 records, 367 barriers, 132 MB of state): digest `1083f38d…9321`, the same
  after 25 seeded kills; equal to the oracle at the last barrier and in both sinks; invariants on the final image.
- Kill suites over real processes: `kills` 154 / 2,008 / 10,310 kills at fast / release / long; `barriers` (a
  SIGKILL at every storage call of every commit and restore) 659 / 4,883 kills at fast / release; `external` (a
  second program kills from outside) 40 kills. Every planned kill landed, every survivor was the predicted one.
- Storage faults and power loss on simulated storage: `sim` 323 / 1,469 / 5,031 cases, `power` 1,684 / 3,274 /
  27,748 cases; no failure, no engine finding.
- Topology matrix: 60 cells each of `golden` and `hostile` agree with each other, with the committed goldens and
  with the oracle.
- Mutants: 25 of 26 killed at first run; the survivor (M-RUN-NO-IMAGE) showed a real hole in a test and is fixed
  [re-run pending].
- Tests: [final count] pass from a forced rebuild.

## 2. What does not work, or is not shown

- [fill]
- Rules version 1 has no payments: in the year four requests in five are declined for funds from February on.
  Payments are rules version 2: [state at the end].
- Performance: the year takes minutes because any tick handler makes the engine rewrite the whole table at every
  commit. [spike numbers]. No engine change was merged.
- Open breaks: B-003 (altered committed sinks are not detected by the engine), B-013 (another program exchanging
  the stream or images during the start checks gets past them).

## 3. Engine findings (details and reproductions in gym/card-year/BREAKS.md)

- B-001, B-002, B-004 … B-010, B-012: [one line each at the end]
- Any tick handler marks the whole table dirty (crates/nanocrick-core/src/pipeline/exec.rs): every commit after a
  TICK is a full rewrite and rehash.

## 4. What was never attacked, or attacked only weakly

- Another program changing files while a command runs (B-013 is the known case; no suite tries others).
- Power loss only as a model (simulated storage that drops unsynced data); no real power cut, no real disk
  failure. Directory-entry durability is modelled only as far as `nc-dst` models it. [check faults report]
- The directory lock was tried on ext4 only.
- `barriers` at scale `long` never ran against real processes.
- Exhaustive barrier kills run under the default topology only.
- The invariants V1 to V18 cannot see: a statement cut a day late, a due date a month late, a swapped decline
  code, the purchase count, `settled_s`, the merchant, a credit limit exceeded on a short stream (the oracle
  comparison sees all of them). V6's stated limit. `window_base` / `window_next` are bounded by no invariant.
  Undefined state and response codes are not forbidden by any invariant.
- Invariants at every commit (`run --check-invariants`) overstated what they checked until [fix]; before that
  only the final image of the slice and the year was judged by `check`.
- The no-allocation claim for operators and the tick handler rests on a source scan and one inspector's counting
  allocator, not on a test in the gate.
- `RUN_TAG` is derived by one function shared by pipeline and oracle.
- The oracle suite runs over sinks in memory; file sinks are covered by `compare DIR` and the goldens.
- The year under kills ran once per seed (seed 7); under the fault simulator it never ran (small streams only).
- Tables no stream produces (damaged ones) are partly outside the rules: `cycles_closed` above `C`, a `past_due`
  byte other than 0 and 1; behaviour there is unspecified and untested by design.
- [mutation kinds, world inspection findings]
- Anything not run on a quiet machine: [list]

## 5. Decisions made for you (alternative turned down in brackets)

### Scope and order
- Thin slice first (January, 1,000 accounts), attacked before widening; then payments; then the year [breadth first].
- Widening order after the slice: payments, full year and scale, stand-in, life of an approval, rest of the
  account, mid-year rule change, disputes, tokens, front of the path [the handoff's order].
- Payments were built on a side branch with a merge condition (version 1 keeps every byte; all green; attacked)
  [build on the main integration branch].
- No engine change tonight; engine findings are recorded, worked around in the card year where needed, and one is
  measured on a throwaway branch [fix the engine as we go].
- The six Flink items stay parked (as instructed).

### Architecture
- Sub-HLD `NC-GYM-CARD` over four leaves (rules, engine, world, proof) [one LLD].
- Intake as three operators plus settlement in a tick handler [everything in operators].
- Approval slots are a block of N per account [hashing; one slot per approval allocated on demand].
- A static, seeded stream with a reference model in the loop [a live generator reacting to egress].
- Binding of a run to its stream by `RUN_TAG` (first 8 bytes of the manifest's SHA-256) written to the WORLD slot;
  an untagged or foreign image is refused (exit 65); `RUN_TAG` has no default.
- Run constants come only from the manifest.
- An independent oracle crate with no dependencies, written by two agents from the rules text alone, meeting at
  `apply_tick`; the proof leaf owns its interface.
- Digest = SHA-256 over egress, dead letters and export.
- Two lock files (command lock, run lock) plus a directory lock; only `start` resolves the path.
- Only CHECKPOINT commits; EOF never commits (engine rule kept).
- Settlement period 3,600 s (house rule).
- A kill is "the call takes effect, then death" at call boundaries, plus torn writes inside calls where planned.

### Rules (house rules adopted or changed: see rules-design Decisions table)
- [list from HOUSE-RULES adoption: fill from the rules leaf's table]
- Payments: switch = rules version R in the manifest [a yes/no parameter]; minimum = greater of 25.00 and 1% of
  the new balance, capped at the balance; a payment number not above the highest taken has no effect; day of
  receipt = the settlement step that ends the payment's window; a late payment does not clear the mark; a missed
  amount is not added to the next minimum; the due test runs before the cycle close; intake in `card.network`.
- `year` re-tuned to about 95% approvals [keep the slice's rates: 49% approved even with payments].

### Process
- Inspector at every phase stop: a zero-context Opus subagent (your standing answer). For the payments wave the
  design and the requirement lines of each leaf were inspected in one stop, plus one cross-leaf audit
  [separate stops]. One lane (proof-sim) reworked tests and wrote code in one step; it compensated with 18
  deliberately wrong versions.
- Floors of every attack suite at half the counts measured in real runs [exact counts; or 1].
- A suite case that ends in an error is a failed case, exit 1 [pass the error's code through].
- Third-party documents stay outside the repository; the repository records title, version, link, SHA-256.
- Pushed only `cc/card-year` to a remote I added (`github`), as the kickoff said to push regularly
  [AGENTS.md says nothing is pushed without you: your kickoff overrode it for tonight].
- [more: see RULINGS.md; the final report lists every ruling]

## 6. Things you should look at yourself

- Capability flag: no flag row exists for this model at this effort, so check tenet/goal conflicts and
  under-captured decisions yourself (LID asks me to say this once).
- HLD tenet tensions: [list]
- The handoff unpack overwrote README.md in the Windows checkout (/mnt/c): [state]; a stray file
  `gym/fraud-velocity/--out` exists on main.
- Whether TICK handlers suffice or a windows library is due.
- Cost per 1,000 transactions beside the $2 yardstick: [from RESULTS].
- Sources that could not be fetched (403): iso20022.org pages, one Mastercard PDF, iso.org; not retried.
  The Gemini report in the handoff was read only in part.
- The machine's wall clock steps backwards under load (B-017): cargo may run stale binaries; `tools/verify.sh`
  and `rerun.sh` clear fingerprints first.

## 7. Main
- [moved or not, and why]

## Notes gathered since 02:00 (to work into the sections above at the end)

- **Payments (rules version 2), evidence so far:** every lane stopped after its tests for a zero-context inspection
  (9 blocking test gaps found and closed before code). Four zero-context code inspections of the merged wave:
  - money path (wire, operators, settlement): 0 blocking; the inspector's own model, written from the rules text, matched
    the pipeline byte for byte (table at every TICK, egress, dead letters) on 800 random streams at both versions
    across partitions (`reports/code-pay-intake.md`, test kept at `scratch/code-pay-intake/.../inspect_pay.rs`).
  - invariant checker: 0 blocking; own evaluator agreed on 12,000 random tables (each damaged 12 times) and 10,000
    payment streams; one suspected panic turned out real and is fixed (9f5c7d0, PROOF-754).
  - world: 0 blocking; 120 random worlds with mutations and 39 named fixtures byte-equal before and after the wave.
  - commands and fixtures: 1 blocking (`compare` removed its scratch before refusing; fixed 5ef3058).
  - payment cases P0 to P21: hand table recomputed by an inspector (62 values); 48 cases of `attack oracle --scale
    fast` pass through the binary and the oracle.
  - first whole runs of `payments` (67 epochs) and `hostile-payments` (65 epochs): oracle agrees at every barrier,
    checker V1 to V23 silent. Year at version 2: 94.7 % approved (version 1: 19 %).
- **Settlement visits only addressed approvals** (722b0b4, side branch): slice 256,000 visits per TICK before, mean
  2,269 after; slice digest unchanged in four topologies; debug builds compare every indexed step with the full scan.
  My run of the whole year at both versions with that comparison compiled into an optimized build: [result].
  Zero-context inspection: [result].
- **Engine finding confirmed on the real engine (B-012, attack N13):** an image whose header says epoch 0, with its
  offset moved, is resumed without a barrier check: resumed at record 814 (cursor 803), exit success, 418 of 419
  approvals in egress.
- **Fault suites could pass with a broken restart** (inspection by planted defects): `barriers` half closed in
  f0bd9c4 (fast 415 cases / 827 kills; release 2,749 / 5,495); `power`/`sim` half: [result]. Inspection: [result].
- **Clock:** raw monotonic = host (1.00002); adjusted monotonic 1.0998 per host second all night; wall stepped back
  every ~40 s. `measure` uses raw; RESULTS.md states both (PROOF-755). All other printed seconds tonight are 10 % long.
- **Pushed:** `cc/card-year` and, from 02:29, `cc/card-year-pay` (so the payments work is not only on this disk).
- **Not done, decided:** storage-fault suites at rules version 2; per-version floors on kills; a reference run of the
  year for the kill suite; the simulation's judge naming skipped invariants.
- **Still unpinned / stated limits:** PROOF-660's guard is a word scan; `--case` runs of `invariants` have no floors.

## Notes gathered 02:35-02:55

- Whole package at a8a6235 (side branch with the settlement index, forced rebuild, debug build so the cross-check
  ran inside every pipeline test): 2,160 passed, 1 failed (the mutants list's fragment test), 11 ignored. The failing
  test passes on 78e6c60 (95 passed in `proof-evidence`). Coherence at 78e6c60: 1,612 requirement lines, each cited by
  a test; 1,472 cited by code.
- Whole year with the cross-check in an optimized binary (722b0b4): rules version 1 (new `year` parameters) digest
  `b194cb30…e4a3`; version 2 `4f32e07e…335c`; both exit 0, both equal the oracle at barrier 367 and over both sinks.
  Version 2 year: 766,032 records, 367 epochs, 8,785 ticks; 252,812 requests: 239,448 approved, 12,671 declined for
  funds, 693 unlogged; 12,000 statements; 1,535,315,938 cents of payments credited, 0 waiting; 1,679 minimums missed.
- January with invariants at every commit, release binary of cc4ff10: exit 0 in 15 s at load 75, "checked 32 of 32
  epochs", "skipped V18 (evaluated at 31)", digest `fd486ba3…193c`.
- The debug build of the side head prints the January digest `fd486ba3…193c` (105 s at load 130), with the
  cross-check active.
- Landing order (sub-HLD §6): area 1 (the slice) and area 2 (payments and the minimum payment) landed with their
  attacks; of area 3 the year 2028 for 1,000 accounts runs and was attacked under one schedule of 100 kills
  [result], "more accounts" and "growth until memory or time runs out" were not done; areas 4 to 10 not started.
- Never attacked, new: WORLD-227's order for a PAYMENT naming an unopened account has no test; `measure`'s results
  file is replaced without a lock against `attack --record` (N9); the year's digest is held by no test (too long for
  `cargo test`), only by RESULTS.md and the `long` kill case's oracle comparison.
- The README's two digests are held by a test now (PROOF-757).

## Notes gathered 02:55-03:05

- **Pre-wave year on the new code:** the year with the parameters it had before the payments work, at rules version
  1, run by 722b0b4 with the settlement cross-check compiled in: manifest byte-equal to the pre-wave one, digest
  `1083f38d…9321`, the pre-wave digest. Version 1 keeps every byte over 783,880 records.
- **Year at rules version 2 under 100 seeded kills** (`card-year attack kills --scale long --case year-seed-716`,
  release binary of cc4ff10): passed in 1,060 s at load 70 to 90. 100 of 100 kills landed (42 commit, 18 restore,
  16 source, 12 egress, 12 tick; 2 drawn for the dead-letter sink landed as source kills because the year has no
  dead letters), survivor as predicted 100 of 100, digest and epochs equal the reference, killed run equal to the
  oracle at the last barrier and in both sinks. The reference run is not compared with the oracle.
- **Year at rules version 2 with the invariants evaluated at every commit** (`run --world year
  --check-invariants`): exit 0 in 516 s at load 70 to 90, "checked 367 of 367 epochs", "skipped V18 (evaluated at 366),
  V23 (evaluated at 366)", digest `4f32e07e…335c`.
- **Suites inspection (zero-context):** nothing blocking. The plant "a restart zeroes the uncredited payments of every
  slot" fails exactly one case, `P2-uncredited`; nothing else at `fast` or among the version-2 cases at `release` sees
  it. Fix rounds for N1 to N4 and N6 in work.
- **Power and simulation fix round (625261e, `cc/cy-power2`), author's numbers:** `power` now 4,161 cases at `fast`
  and 8,181 at `release` (was 1,684 / 3,274), over a stream with dead letters, with restarted runs cut through their
  first commit; plants "no dead-letter sync" 552 / 1,211 failed cases (0 before), "no dead-letter sync after a restart"
  66 / 141 (0 before); counts must match a baseline; tears, cuts and stalls counted by effect. No engine fault found.
  Not attacked: a second power cut after a first one. Inspection due 03:40.
- `measure` fix round merged (e5033a8): `rerun.sh` rebuilds the whole release profile and compiles the revision and
  compiler into the program; the result names the program's revision and says when the working tree differs.

## Notes gathered 03:05-03:15

- Three zero-context code inspections of version-1 attack suites that had never been inspected:
  - `barriers` fix round: everything closed stayed closed under the inspector's own plants. Old gap confirmed: **a
    file sink that syncs nothing passes `barriers` and every engine test** (no kill can lose what the kernel holds).
  - `matrix`/`determinism`: **the matrix could pass having run one topology 60 times** (plants: topology flags ignored
    in memory, or validated and then dropped: every test binary run stayed green). The code does pass the topology
    on, by reading; nothing would have noticed if it stopped. Also: `--record --case` recorded a pass of the whole
    suite; `--write-golden` could leave half-rewritten goldens. Digest as written; no clock, process id or address
    reaches an output byte.
  - engine attacks / `external` / mutants runner: no raw half passes on a refusal or unapplied damage; the commands
    of B-001 to B-010 print what BREAKS.md quotes. But: an error in one case ended `external` and `mutants` without
    a report; **the pass/fail decision of `attack mutants` used in production was not the one the tests held** (a
    planted "broken counts as killed" passed 85 tests and made the command exit 0 on a broken mutant).
- Never attacked, new: children of a killed `attack` live on and may write into the next run's scratch paths; a
  cell in memory has no time limit; `determinism` repeats only the one-stage topology; `--write-golden` takes no
  lock; the time limit of a mutant can be outlasted; floors of `external` hardly bind.
- 03:11: the version-2 year killed from outside (SIGKILL at unplanned moments, seed 31, cc4ff10 release binary): 4 kills landed
  (after 58 s, 17 s, 19 s, 27 s of a life; the fifth life finished before its kill), final digest 4f32e07e…335c, `check` exit 0,
  `compare --epochs last` exit 0. (`tools/extkill-year.sh`, outside the repository.)
- Settlement index inspection (`reports/code-pay-settle-index.md`): BLOCKING 0. The author's claim held: 1,200 hostile streams
  against the full scan (release), 4,516 kills landed, 35 mutated streams against the oracle at every epoch, 0 allocations.
  Follow-up dispatched for N1 (the debug check tests the list, not the visits), N2, N3, N5. Fork F1 (does the handler satisfy the
  engine's line NC-CORE-RT-083 for every table or for the tables its stream produces): tonight reading B, the design's; the line
  belongs to the engine segment, so its owner (Julian) decides.
- 03:12: the two ignored tests that judge the generated year (WORLD-307: 90 to 97 % of requests approved; WORLD-308: every month
  holds a request declined for funds) pass at b7b12c5: `cargo test -p nc-gym-card --test world-params -- --ignored scale_release`
  → 2 passed, 1,523 s (debug build, loaded machine, adjusted clock). The gate does not run them. Decision: mark both lines `[x]`
  and say in the report that only an ignored test holds them.
- Gate rehearsal (e1aee6f, load 77-130): one engine test failed, `nc-conformance --test crash`
  `a_crash_run_past_the_time_limit_fails_with_a_timeout_reason` ("FAIL: timeout after 1 s": the test sets a 1 s limit and expects 29
  checks to time out; under load an earlier step ran into the limit). To re-run alone on a quieter machine.

## Notes gathered 03:15-03:25

- **Whole card-year package from a fresh build at 78e6c60** (side branch; second verification worktree): `cargo test -p nc-gym-card
  -p nc-gym-card-oracle --no-fail-fast` exit 0, **2,196 passed, 0 failed, 11 ignored**, 1,144 s raw at load 55 to 130.
- **Mutants, real run** (author's run at 8bbba11 = the list merged on the side branch; `card-year attack mutants`, debug build):
  exit 0, **52 killed, 0 survived, 0 broken**, none by a time limit, none "killed elsewhere"; 3,216 s (adjusted clock) at load 50 to
  60; peak disk 3.7 GB. Not re-run by me. The run's output does not say which test killed which mutant.
  Two defects an inspector planted by hand are not in the list: a restart that zeroes `payments_window` (caught by case
  `P2-uncredited` only) and the settlement index's ignored-TICK variant (caught by one test).
- Settlement follow-up merged (95b65ef → 155d063): debug builds also assert after each indexed step that nothing it should have
  settled is left due; the inspector's planted miss now panics in the step that missed (author's line: "approval slot 66 is still
  due after the visits of the TICK of timestamp 1830304800000000000"). The call is pinned by a source scan only.
- Proof-core round step 1 merged (aeebdc7): `--record` with `--case` is refused (64, PROOF-820); a panicking case of `oracle`
  (compare) and `invariants` (check) is a failed case (PROOF-821); the other suites wait for step 2.
- 03:20: fix rounds merged on the side branch (head 3a9a688, pushed): kills (2e7ded1: the aimed kill of the uncredited payment lands
  before the next record; floors count both rules versions: fast 80/11/76/33/4), barriers follow-up (a1b4a2d, d4777d0), engine
  attacks (81a374b: an error ends one run of `external`, not the suite; B-006 to B-009 tied to their cases; every `--case` in a
  Reproduce field of BREAKS.md is checked), settlement debug check (95b65ef), proof-core step 1 (aeebdc7).
  Coherence at 3a9a688: 1,639 requirement lines, each cited by a test; 1,494 by code.
- **A test now sees the real sync calls** (`gym/card-year/tests/sync-calls.rs`, d4777d0): the test binary defines `fdatasync` and
  `fsync`, notes each call's file and makes the system call; over two lives of `hostile-short` it asserts the exact sequence
  (directory once both sinks exist; per epoch egress, dead letters, image; directory after each image creation; both sinks at the
  end). Author's plants: a `FileSink::sync` that does nothing fails it (as do DLQ-only, image and directory plants). My repeat of
  the first plant (03:20, in the round's worktree, engine file restored afterwards): unplanted 1 passed; planted FAILED, the sequence
  holds no `egress.bin` and no `dlq.bin`; with the plant `cargo test -p nanocrick-core` still passes, 164 passed, 0 failed. Linux x86-64 and AArch64 only (AArch64 untested). The engine's own tests still pass with that plant.
- Gate rehearsal at e1aee6f, non-card part, load 77 to 130: workspace tests without the card year 620 passed, 1 failed (the
  load-sensitive conformance test above), 4 ignored, 1,303 s; `nc-cli --features fault-inject` 42 passed, 299 s; quickstart exit 0;
  `cargo publish --workspace --dry-run` exit 0, 29 s, 361 MB; target 8.0 GB.
- The engine conformance test that failed in the rehearsal passes alone, 3 of 3, at load 22 to 33 (34 s each):
  `cargo test -p nc-conformance --test crash a_crash_run_past_the_time_limit_fails_with_a_timeout_reason`. So: sensitive to heavy
  load (it sets a 1 s limit), not broken by the branch. Worth telling Julian: an engine test that fails at load 77 and above.

## Notes gathered 03:25-03:40

- Side head 6b6158d (pushed at d9a20f6): all fix rounds merged but the power follow-up. Since 852a2a4: the cold reader's two
  document commits (19 edits; seven requirement lines given one reading each, with Decisions rows: PROOF-413, 361, 457, 117, 458,
  045, 013), BREAKS.md second pass (71 entries: harness 49, engine 12, card year 9, oracle 1; fixed 45, mitigated 13, open 11, not
  reproduced 2; B-069 to B-071 open until the power follow-up), the scan fix for PROOF-412 (46ca402), proof-core step 2 (a6f6ca8,
  86ede47): a panicking case is a failed case in every suite; `--record` with `--case` refused; PROOF-013 test names `timed-life`.
- My test run on 852a2a4 (lib 771, proof-sim 112, proof-matrix 83, proof-evidence, proof-attacks 90, proof-barriers 5, sync-calls 1,
  run-start 89, run-assemble 25, proof-core 148, proof-kill 12): all passed but one scan test, which a merge had broken
  (`tiers::cargo_test_runs_each_suite_of_the_fast_tier…` missed `sim` and `power`, whose calls the power round had moved into a
  helper); fixed in 46ca402, then proof-evidence 109 passed, 0 failed.
- BREAKS.md format and Reproduce checks pass on the new text (`--test proof-evidence`, `--test proof-attacks` 90 passed).
- Cold reader's open items, not fixed: no test covers the `checked`, `skipped` and `kept` lines that PROOF-045 lets differ
  between a resumed and an uninterrupted run (the tests strip only `start`).
- Scale probe, 100,000 accounts (release 3a9a688, loaded machine): 6,544,635 records, table 1.66 GB; run 125.6 s, RSS 4.76 GB,
  directory 5.8 GB; `check` 32 clean barriers, 0 violations; oracle equal at the last barrier and over both sinks (134 s, RSS
  7.4 GB); 12 seeded kills: exit 0 in 540 s, same digest `0e205dbc…51b9` (RSS 6.9 GB). 10,000 accounts: 652,778 records, run 8.9 s, RSS 482 MB, oracle equal, 12 kills 47 s same
  digest. The disk image did not grow during the probe.
- Year compared with the oracle at twelve month-end savepoints (mine; release 3a9a688, `run --world year --keep-images
  32,61,92,122,153,183,214,245,275,306,336,367`, then `compare --epochs` the same list): run exit 0, 121 s raw, digest
  `4f32e07e…335c`; compare exit 0, 105 s raw, "epochs compared: 12", "egress and dead letters are equal over their whole length".
  Output in `scratch/year12/`. The savepoints between month ends were not compared (January's 32 all are, in the slice).
- C: free rose to 91.5 GB at 03:46 without my doing (vhdx still 197.5 GB): something on the Windows side freed 8 GB.
- Whole package from a forced rebuild at 6b6158d (mine, in the verify worktree, loaded machine): exit 0, 2,258 passed, 0 failed,
  10 ignored, 661 s raw (`scratch/pay-full6.out`).
- Power follow-up merged 03:48 (95d8264), docs rows 4fab066. Author's figures at `fast`: restarted runs cut to the end: plant fails
  461 cases; no DLQ sync / no egress sync with several stages: 1,080 / 2,088 cases fail; DLQ made durable by the model: count of
  lost DLQ records 0, suite fails; flip not written: 2 cases fail; no tails: 12; 65 of 156 tears show. Unmodified engine, 0 failed:
  `power` 5,701 cases at fast, 11,261 at release; `sim` 323 / 1,469. `long` not run.
- Verifier of the fault suites' follow-up (zero context, `reports/verify-power.md`, 04:05): 8 of 8 findings closed, each with a
  plant of its own written from the report's text; under the plants `attack power` fails 1,045 and 2,041 cases (no DLQ / no egress
  sync with several stages), 461 (no DLQ sync in later commits of a restarted run), the unmet floor "DLQ records lost", `attack sim`
  2 cases (flip not written), 12 (no tails), unmet shares for null tears; shortened call lists and logs fail the suites. Unplanted:
  `sim` 323 passed, `power` 5,701 passed. Limits: `sim` alone passes the two DLQ-sync plants; partitions compared by method and path
  only; two sub-plants are caught by one test each and not by the suite; only `fast` under plants.
- Rehearsal with release 4fab066 (mine): January `fd486ba3…193c` plain (7 s) and under `--kill-seed 7` (10 s); `check`, `compare
  --epochs all`, `report statements` exit 0; payments `9d2750f6…f962` plain and under kills.
- Year rehearsal with release 4fab066 (mine, 8 pinned cores, loaded machine): `run --world year` exit 0, 216 s raw, digest
  `4f32e07e…335c`; `run --world year --kill-seed 7` exit 0, 344 s raw, 25 lives killed (restore, egress, source, commit, tick; each
  life in another topology, batch and ring size), same digest; `check` 367 clean barriers, 0 violations, 23 invariants + 4 counts
  evaluated; `compare --epochs last` equal, both sinks equal over their whole length (94 s); summary: APPROVED 239,448,
  DECLINED_FUNDS 12,671, UNLOGGED 693 (a request beyond the sixteen log entries of its window; counts as declined), 12,000
  statements, payments 1,535,315,938 cents credited, minimums 1,679 missed. Outputs in `scratch/rehearsal/`.
- All nine suites at `release` on 4fab066 (mine, dry run, 8 pinned cores): passed; kills 98 cases / 2,265 kills (786 commit, 505
  restore, 448 source, 256 egress, 233 tick, 37 dlq), 52 s; barriers 2,749 cases (232 commit kills, 2,749 restore kills, 2,514 torn
  writes), 226 s; power 11,261 cases (8,120 cuts + 3,141 controls), 27 s; sim 1,469, 6 s; matrix 378 cells, 14 s; oracle 95, 22 s;
  invariants 51, 13 s; determinism 7, 4 s; engine 32, 18 s.
- `attack kills --scale long` on 4fab066 (mine, dry run, 8 pinned cores, loaded machine, `scratch/attack-long-kills.out`): passed,
  421 cases, 10,667 kills landed (3,602 commit, 2,406 restore, 2,281 source, 1,069 egress, 1,086 tick, 223 dlq), digest equals
  the reference in 421 of 421, survivor as predicted 10,667 times, killed run equals the oracle 2 of 2, reference equals the oracle
  8 of 8; 1,164 s raw. It holds the year under 100 kills. First time the long scale of this suite ran whole.
- Whole package from a forced rebuild at 94db8ea (mine): exit 0, 2,266 passed, 0 failed, 10 ignored, 847 s raw (`scratch/pay-full7.out`).
- Verifier of the other fix rounds (`reports/verify-fixes.md`, 03:47-04:22): 33 findings, 28 closed (all 6 blocking), 3 read only,
  2 not closed (matrix N2: no test holds that a missing golden fails the case; matrix N8: determinism only in the default topology).
  Weak places S1-S4 stated in §13.2. Accident in the shared scratch folder (the other verifier's backup file overwritten); that copy
  equals its commit afterwards (my diff).
- 04:23: `cc/card-year` fast-forwarded to 94db8ea (payments in), both branches pushed.
