# End game checklist (mine; written 03:31 host clock; tick items as done)

Clock: `tools/now.sh`. Stop starting new work 06:27; done 07:27. Disk: `tools/disk.sh` at every step
(stops at 70 / 55 / 45 GB free on C:).

## A. Last merges into `cc/card-year-pay` (side worktree `~/projects/nanocrick-card-year-pay`)

- [ ] proof-core step 2 + addition (`cc/pay-core2`, a6f6ca8 + one more commit; agent ae749dc091b764327, due 04:05)
- [ ] cold reader round 2 (`cc/pay-docs4`; agent a8cc4f65b9ebdae07, due 04:00): seven lines reworded, Decisions rows
- [ ] power and simulation follow-up (`cc/cy-power2`; agent abb23108e77468e27, due 04:25): B2, B1, B3, B4, N3, N4, N1
      then BREAKS B-069 to B-071 (open, from code-power2 B1 to B4) get Fix/Guard lines (by hand or BREAKS agent
      a8d346a5a5f26cff6); proof-design Decisions row "Which restarted runs lose power" must agree.
- [ ] BREAKS.md: copy `scratch/breaks3/merged.md` over `gym/card-year/BREAKS.md` (3-way merged, placeholders filled);
      then `cargo test -p nc-gym-card --test proof-evidence --test proof-attacks` (format and Reproduce checks).
- [ ] after each: `cargo check -p nc-gym-card --all-targets`; `python3 tools/coherence.py <wt> --missing`; push.
- [ ] remove worktrees with targets: pay-core2, pay-docs4, pay-matrix2, cy-power2, cy-proof-evidence
      (`tools/remove-pay-worktree.sh`, `tools/remove-worktree.sh`), and `scratch/code-power2`, the scratchpad `power2/`.

## B. Freeze (target 04:45-04:55)

- [ ] `python3 tools/flip.py ~/projects/nanocrick-card-year-pay --apply`; then by hand WORLD-307 and WORLD-308 to `[x]`
      (ruled 03:20); commit "card year: requirement markers"; coherence again.
- [ ] HLD row P7 and gym sub-HLD row still true? (`docs/high-level-design.md`, `docs/intent/gym/hld-gym.md`)
- [ ] README: step 5 says both year commands end in the digest RESULTS.md states; README digests pinned by test.
- [ ] whole package from a forced rebuild on the frozen head F (verify worktree `~/projects/nanocrick-cy-verify`,
      `git checkout --detach F`, `rm -rf target/debug/.fingerprint` or use gate.sh --clean later):
      `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast` → 0 failed.
- [ ] **payments merge**: `git -C ~/projects/nanocrick-card-year merge --ff-only cc/card-year-pay`; push both branches.

## C. Rehearsal with the final binary (release build in the integration worktree)

- [ ] `attack all --scale fast --record` → nine suites passed; rows in RESULTS.md "Attack runs" (commit with RESULTS).
- [ ] `run --world year --dir …` and `run --world year --kill-seed 7 --dir …`: both print the same digest
      (expect 4f32e07e6f866edc9e0ec0c2e7a9d6a91f726f7eab20d75e895f5bb7fe63335c); `run` (January) fd486ba3…193c;
      `run --world payments` 9d2750f6…f962.
- [ ] two `attack engine --case` commands from BREAKS (n13-moved, n1) print what the entries quote.

## D. Measurement, quiet machine (nothing else running; all agents finished)

- [ ] integration worktree clean and committed; `bash gym/card-year/rerun.sh` (slice), then
      `bash gym/card-year/rerun.sh --world year --runs 1`; each waits for load ≤ 1.00 (up to 600 s), exits 2 otherwise.
- [ ] commit `gym/card-year/RESULTS.md` (the revision in the result must have no `+`; if the commit of RESULTS itself
      is the only change, that is what the tool expects: check its wording). Push.

## E. Final gate (serial, clean build, quiet machine): `tools/gate.sh <worktree> scratch/gate-final --clean`

- Workspace: `cargo test --workspace`; `cargo test -p nc-cli --features fault-inject`;
  `cargo run -p nanocrick --example quickstart`; `cargo publish --workspace --dry-run --target-dir <new empty dir>`
  (first `ls ~/.cargo/registry/src/-*/nanocrick-*` must be empty); card year:
  `cargo test -p nc-gym-card -p nc-gym-card-oracle`.
- Rehearsal durations at load 77+: non-card tests 1,303 s, fault-inject 299 s, publish 29 s; card package 1,144 s.
- Known: `nc-conformance --test crash a_crash_run_past_the_time_limit…` fails at load 77+, passes alone.
- [ ] GATE GREEN → `git -C ~/projects/nanocrick-main status` clean and `main` still 58b6b62 →
      `git -C ~/projects/nanocrick-main merge --ff-only cc/card-year`; mirror the Windows checkout:
      `git -C /mnt/c/Users/Julian/Projects/nanocrick fetch ~/projects/nanocrick main` then
      `git -C /mnt/c/Users/Julian/Projects/nanocrick update-ref refs/heads/main FETCH_HEAD 58b6b62…` (old value checked).
      **Do not push `main`.** If not surely green: `main` stays, say so.
- [ ] push `cc/card-year` and `cc/card-year-pay`.

## F. Report (by 07:27)

- [ ] `REPORT.md` from the skeleton + `report-parts/` (never-attacked.md, for-you.md, where.md, decisions-shortlist.md)
      + `REPORT.draft.md` notes + RESULTS.md + BREAKS counts. Fill every TODO; `grep -n TODO REPORT.md` must be empty.
- [ ] `DECISIONS.md` = `report-parts/decisions.md` without its "Sources disagree" section, plus rulings after 03:30
      (RULINGS.md from line 634).
- [ ] Checkpoint 10 (≈04:30), 11 (≈05:30), final checkpoint; LANES.md final state.
- [ ] remove remaining worktrees and targets (keep integration worktree and `nanocrick-main`); final disk reading.
- [ ] one pointer memory (where the report and logs are); nothing else.
- [ ] final chat message: what works / what does not / what broke / never attacked / main / where.

## Facts to carry

- Year v2: 766,032 records, 367 epochs, 8,785 ticks, digest 4f32e07e…335c. January v1: 81,955 records, 32 barriers,
  fd486ba3…193c. Payments world: 9d2750f6…f962. Pre-wave year v1 (old parameters): 1083f38d…9321.
- Probe (loaded machine, release 3a9a688, January at year parameters, 256 approval slots per account):
  10,000 accounts: 652,778 records, run 8.9 s, RSS 482 MB, 12 kills 47 s, oracle equal at last barrier.
  100,000 accounts: 6,544,635 records, table 1.66 GB, run 125.6 s, RSS 4.76 GB, directory 5.8 GB, check ok,
  oracle equal at the last barrier (134 s, RSS 7.4 GB); kill run: see `scratch/scale/probe-100000.out`.
- Mutants: 52 killed of 52 (author's run, 8bbba11). Whole package 78e6c60: 2,196 passed, 0 failed, 11 ignored.
- Coherence at 852a2a4: 1,660 requirement lines, all cited by a test, 1,516 by code.
TODO after measurement: Decisions row for PROOF-821 (stream preparation is not a case) in proof-design.md, same commit as RESULTS.md
