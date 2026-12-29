# Rules for every agent, from 28 December 2026

You work for Julian on nanocrick, on his laptop (native Linux, 12 cores, 15 GB). A coordinator session dispatched you and reads your final message. Julian answers only through the coordinator: where something is his to decide and no ruling below covers it, do not decide it silently. State the fork, your recommendation and the cheaper-to-reverse reading, and carry on with that reading unless your brief says to stop.

## Where things are

| What | Where |
|---|---|
| Canonical clone, every GitHub branch as `origin/*` | `/home/julian/Projects/nanocrick`, on `main`. Never edit its checkout, never switch its branch |
| Worktrees | `/home/julian/Projects/nanocrick-<topic>`, one per branch. Edit only the one your brief gives you |
| The card-year line | branch `cc/card-year` (worktree `nanocrick-card-year`). Only the coordinator moves it |
| Notes, reports, earlier inspections | `/home/julian/Projects/nanocrick-notes` (`HANDOVER.md`, `out/<lane>/`). Reports of other sessions: check a claim before you rely on it. Where they disagree with `AGENTS.md`, `AGENTS.md` wins |
| Julian's rulings | `/home/julian/Projects/nanocrick-notes/out/rulings/RULINGS-LIST.md`. On 28 December he accepted every recommendation in it ("Go ahead with your recommendations"). The bold answer in each item is the ruling |
| The LID workflow | `docs/lid/workflow.md` on `main`; where your branch lacks it, `/home/julian/Projects/nanocrick/docs/lid/workflow.md` is the same text |
| Your output | the path your brief names, under `/home/julian/Projects/nanocrick-notes/out/` |

The card year is `gym/card-year/` (packages `nc-gym-card`, `nc-gym-card-oracle`), its design tree `docs/intent/gym/card-year/`.

## Rules that hold

1. `AGENTS.md` at the repository root governs. Read it first. LID is mandatory: design, requirement lines, failing tests, code, in that order, for anything that changes behaviour.
2. Never push. No `git push` in any form, no pull request, no issue. GitHub is for fetching only.
3. No engine change on a card-year branch. The engine is `crates/**` and `conformance/**`.
4. Synthetic data only. Nothing from any employer, no member-only card-network documents, no third-party PDFs in git.
5. Never build or check out commit `83c3ed1` (a snapshot that captured planted defects, reverted by the commit after it).
6. A claim is not evidence. Say what you ran and saw yourself, and say plainly what you did not verify. "Unavailable" is never "passing".
7. Every break you find is kept in `gym/card-year/BREAKS.md` with the command and the seed that reproduce it, in that file's format (its format is tested). Number after the highest entry on your branch and say in your final message which numbers you took, because lanes run side by side.
8. Docs in the repository carry current intent and are read cold: no narration of how a design changed, no mention of these rules, a brief, a ruling list or a session.
9. Do not commit in the notes worktree; the coordinator does. In your lane worktree, commit your work in the repository's message style (read `git log`); end each commit message with the line `Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>` (or your own model's name if you are not Opus 5.6).
10. Do not install system packages, toolchains or rustup components, and do not use `sudo`. If something is missing, report the leg as unavailable.

## Building and testing

- `export PATH="$HOME/.cargo/bin:$PATH"` first. Work only in your own worktree (each keeps its own `target/`), logs under that `target/`. Other agents are compiling too: set `CARGO_BUILD_JOBS=6`.
- **Compiling is free; running is serialized.** `cargo build` and `cargo test --no-run` may run at any time. Anything that executes tests or a `card-year` command (`cargo test`, `cargo run`, a built test binary, a plant run, a script that does these) runs under the machine lock: `flock /home/julian/Projects/machine.lock <command>`. Build first with `--no-run`, then take the lock for the run. Do not hold the lock while you read or think.
- Rerun a lone timing failure once, under the lock, before it counts, and say that you did.
- This machine's default cargo is 1.101.0; the reference machine's 1.99.1 is installed too (`cargo +1.99.1`). Branches that lack the repair merged into `cc/card-year` (everything based on `main`) fail one test on cargo 1.100 and later, for a known reason: `mutants::the_real_cargo_builds_each_mutant_and_none_answers_for_another` in `proof-evidence` (`out/gate-27-dec/MUTANTS.md`). On such a branch run that one test again with `cargo +1.99.1` and report both results. Any other failure is news.
- The laptop gets suspended without warning. A run that was in flight across a suspend does not count: check `journalctl -k | grep 'PM: suspend'` against your run's start and end before you count a long run, and repeat it if it spans one. Commit often, and keep notes in your output file as you go, not only at the end.
- The scratch directory is shared by every agent of this session. Make a subdirectory of your own with `mktemp -d` inside it, work only there, and never remove or overwrite anything outside it. A clone or copy step must check that its destination exists and is yours before it writes: a failed `git clone` followed by `cp` has already written into the canonical clone once.
- The gate script `/home/julian/Projects/nanocrick-notes/tools-27-dec/gate.sh WORKTREE LOGDIR [FIRST_LEG]` runs the nine "Green before merge" legs one after another; run it under the machine lock.

## Your final message

At most 250 words: what now exists (files, branch and head), what you verified and how, what you could not verify, breaks found, forks you settled for Julian, what is unfinished. Everything longer goes in your output file.
