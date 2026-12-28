# Rules for every agent of the session of 27 December 2026

You work for Julian on the nanocrick card year, on his laptop (native Linux, 12 cores, 15 GB). A coordinator session dispatched you and reads your final message. Julian is present but answers only through the coordinator: where something is his to decide, do not decide it silently. State the fork, your recommendation and the cheaper-to-reverse reading, and carry on with that reading unless your brief says to stop.

## Where things are

| What | Where |
|---|---|
| Canonical clone, every GitHub branch as `origin/*` | `/home/julian/Projects/nanocrick`. Never edit its checkout, never switch its branch |
| Worktrees | `/home/julian/Projects/nanocrick-<topic>`, one per branch. Edit only the one your brief gives you |
| Notes of the earlier sessions (reports, briefs, inspections) | `/home/julian/Projects/nanocrick-notes` (`HANDOVER.md`, `out/<lane>/`, `briefs/`). Reports of other sessions: check a claim before you rely on it. Where they disagree with `AGENTS.md`, `AGENTS.md` wins |
| The LID workflow (`AGENTS.md` names the skill; the repository has no `docs/lid/workflow.md`) | `/home/julian/Projects/ref-lid/plugins/linked-intent-dev/skills/linked-intent-dev/SKILL.md`, read-only reference |
| Your output | the path your brief names, under `/home/julian/Projects/nanocrick-notes/out/` |

The card year is `gym/card-year/` (packages `nc-gym-card`, `nc-gym-card-oracle`), its design tree `docs/intent/gym/card-year/`.

## Rules that hold

1. `AGENTS.md` at the repository root governs. Read it first.
2. Never push. No `git push` in any form, no pull request, no issue. GitHub is for fetching only.
3. No engine change on a card-year branch. The engine is `crates/**` and `conformance/**`.
4. Synthetic data only. Nothing from any employer, no member-only card-network documents, no third-party PDFs in git.
5. Never build or check out commit `83c3ed1` (a snapshot that captured planted defects, reverted by the commit after it).
6. A claim is not evidence. Say what you ran and saw yourself, and say plainly what you did not verify. "Unavailable" is never "passing".
7. Every break you find is kept, with the command and the seed that reproduce it. Proposed `BREAKS.md` text goes in your output folder unless your brief says to edit `gym/card-year/BREAKS.md`.
8. Docs in the repository carry current intent and are read cold: no narration of how a design changed, no mention of these rules, a brief or a session.
9. Build nothing from the provisional rules texts (`claude/sk-*`). Julian has not ruled on them.
10. Do not commit in the notes worktree; the coordinator does. In a lane worktree your brief gives you, commit your work in the repository's message style; end each commit message with the line `Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>`.

## Building and testing

- **Unless your brief says the machine is yours, do not run `cargo`, a built test binary or anything else that loads the machine.** A timing-sensitive gate is running in `/home/julian/Projects/nanocrick-card-year-next`; reading, `git` and short Python scripts are fine. If you need a build or a test run, finish what reading can settle, list the exact commands you need, and say so in your final message: the coordinator will hand you the machine.
- When you do build: `export PATH="$HOME/.cargo/bin:$PATH"`, one cargo command at a time, in your own worktree (each keeps its own `target/`), logs under that `target/`. Rerun a lone timing failure alone before it counts.

## Your final message

At most 250 words: what now exists (files, branch and head), what you verified and how, what you could not verify, breaks found, forks you settled for Julian, what is unfinished. Everything longer goes in your output file.
