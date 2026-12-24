# Addendum for inspections of the payments code (rules version 2)

Read `inspect-code.md` first; everything there holds, with these changes and additions.

## Where things are, for this wave
- The code is on the side branch `cc/card-year-pay`, worktree `~/projects/nanocrick-card-year-pay` (**read only**; work is
  merged into it while you read). Your dispatch names the commit. Make your copy from that worktree:
  `mkdir -p ~/projects/card-year-run/scratch/code-pay-<part> && cd ~/projects/nanocrick-card-year-pay && git archive <commit> | tar -x -C ~/projects/card-year-run/scratch/code-pay-<part>`
- What the wave changed in your part: `git -C ~/projects/nanocrick-card-year-pay diff 1216ab9 <commit> -- <your files>`
  (1216ab9 is the commit the wave started from; the same range also holds fix rounds of version 1 that were merged in).
- The documents of the wave are on that branch: `docs/intent/gym/card-year/`. Each leaf's design has the payments
  written into it; the requirement lines that begin "Where the rules version is 2" are the wave's.

## What the wave is
The rules got a second version, selected by the manifest line `rules_version` (`R`). At `R = 2` a fifth data record
kind, PAYMENT, credits an account; the statement gains a minimum payment and a past-due mark; there are invariants
V19 to V23, a world set `payments` and a re-tuned `year`. At `R = 1` nothing may change.

## Three checks on top of the brief's
- **A. Version 1 keeps every byte.** Find a way in which code of this wave changes what a version-1 run does:
  a byte of a slot, of egress, of the dead letters, of a manifest, of a printed text, an exit code, a draw of the
  generator. A branch on `R` that is missing on one path, a new field written unconditionally, a default that became
  2, a helper shared by both versions whose behaviour moved. The committed goldens and texts
  (`gym/card-year/fixtures/`) are the guard; say what they would not see.
- **B. Both sides of the switch.** For each behaviour behind `R = 2`: is it off at `R = 1` on every path (operators,
  settlement, checker, comparison, generator, mutation tool, commands), and is the version taken from the manifest
  and nowhere else (no global, no environment, no flag that outlives its command)?
- **C. Sums and bounds of the new money fields.** `payments_window` (48 bits, LEDGER 32..38), `payment_next` (16
  bits), `cycle_payments` (64), `minimum_due` (32), `payments` on the statement (64), `posted_balance` now going
  negative. For each `+`, `-`, comparison and narrowing on them: the bound the rules give
  (`65,535 × 99,999,999` per account), what happens at it, debug against release.

## Machine
`export CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0` before every cargo command; build only the test targets you need
(`cargo test -p nc-gym-card --test <name>`, `--lib <filter>`), never the whole package more than once; no release
build unless your dispatch grants one; `rm -rf target/tmp` after each run and the whole `target/` when you are done
(keep your tests). The disk is the scarce thing tonight. The time: `~/projects/card-year-run/tools/now.sh`.
**Hand in by the time your dispatch names**, with what you have: a short true report beats a long late one.

## Report
File named in your dispatch, at most 160 lines: counts first (lines in scope: as written / differs / not found;
BLOCKING / NON-BLOCKING / FORK; shown / suspected), then each finding with file and line, what you ran, and the
smallest fix. Reply to the dispatcher in at most 150 words.
