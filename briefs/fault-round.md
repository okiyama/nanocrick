# Fix round: the fault suites (`sim`, `power`, `barriers`)

Read `~/projects/card-year-run/briefs/lane-rules.md` first; it binds you (file headers, `@spec`, commit line, what
you may touch). Then read the inspection you are answering, completely:
`~/projects/card-year-run/reports/code-faults.md`. Your dispatch message says which of its findings are yours.

## What this is
The card year (`gym/card-year`, docs in `docs/intent/gym/card-year/`) is a showpiece whose first selling point is
that it survives crashes and storage faults. Three suites attack that: `sim` (injected storage faults), `power`
(a model of power loss: what was not synced may be lost) and `barriers` (kills and tears at every call of a commit
and of a restore). An independent inspector planted defects in the engine and in the suites and found that **the
suites can pass while a restart is wrong**. A claim nobody tried to break does not count as holding, so these
holes get closed now, or stated plainly where closing them is too much for tonight.

## How to work (Linked-Intent Development, binding)
1. **The line first.** Where a finding says a requirement line is too narrow, change the line in
   `docs/intent/gym/card-year/proof/proof-specs.md` (ids are stable: reword in place, never reuse or renumber) or add
   a new one from the block of ids your dispatch gives you, and the design text in `proof-design.md` that it
   follows from (§6 for the suites, §13 for what they do not show). Docs read as if written fresh today: no
   history, no "now", no "previously".
2. **Then the attack, seen to fail.** For each hole: show that the suite as it stands passes with the defect
   planted, write the attack, show that it fails with the defect planted and passes without. The inspector's
   plants are in `~/projects/card-year-run/scratch/code-faults/plants.py` and `plants2.py` (they patch files of the
   engine and of the suites); apply a plant only as an uncommitted change in your own worktree and revert it with
   `git checkout -- <file>` before anything else. Never commit a plant. No change to `crates/` is committed at all.
3. **`@spec` annotations** on the test that exercises a line and at the entry point of the code that implements it.
4. **A reading that the lines leave open** is not yours to settle silently: take the reading that is cheaper to
   reverse, mark the place with `// FORK:` and name it in your reply.
5. Before the commit: `git diff --stat` shows only your lane's files, `src/proof/scale.rs` (your suite's rows
   only) and the two proof documents.

## Machine
- `export CARGO_BUILD_JOBS=3 CARGO_PROFILE_DEV_DEBUG=0`. Other agents share the machine; the disk is the scarce thing.
- Run your own test targets, not the whole package, until the end; then once `cargo test -p nc-gym-card` whole
  (about ten minutes) for the reply.
- One release build is yours (`cargo build --release -p nc-gym-card`), for `card-year attack <suite> --scale
  fast` and `--scale release`. `--scale long` only if your dispatch says so.
- `rm -rf target/tmp` after every reported run. Never copy a `target/`.
- The time: `~/projects/card-year-run/tools/now.sh`. **Stop at 04:00 CST with whatever is done and committed**; a
  finished half with the rest stated is worth more than everything half done.

## Reply (at most 300 words)
Commit id and branch. Per finding: fixed (with the count of the planted defect before and after), stated as a
limit (where), or left (why). Lines added or reworded. The suite's counts at `fast` and `release` now, and its
wall time. Other lanes' files touched. Any `FORK:`. Any finding about the engine itself, with a seed or command.
