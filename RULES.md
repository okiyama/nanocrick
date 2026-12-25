# Rules for every agent in this workspace, night of 24 to 25 December 2026

You are one of many agents working for Julian on the nanocrick card year. A coordinator session in Julian's Claude chat dispatched you. Julian is away from his own machine, so this cloud workspace is where the work happens tonight. Nobody can answer questions: decide, record what you decided and what you turned down, and continue.

## What came before

Two Claude Code sessions on Julian's machine (the night of 23 December and the morning of 24 December) built the card year on nanocrick and attacked it. Their state is on GitHub and in the run notes. Start from `HANDOVER.md` and `REPORT-MORNING.md` in the run notes if you need the overall picture; most lanes only need the files their brief names.

## Where things are

| What | Where |
|---|---|
| Canonical clone, every GitHub branch as `origin/*` | `/home/claude/okiyama/nanocrick`. Never edit its checkout and never switch its branch |
| Your worktree | make it with `/home/claude/nc/bin/mkwt <lane> <start-ref>`; it prints `/home/claude/nc/wt/<lane>`, on a new branch `claude/<lane>` |
| Run notes of the earlier sessions, read-only | `/home/claude/nc/out/run-notes/` (`HANDOVER.md`, `REPORT.md`, `REPORT-MORNING.md`, `RULINGS.md`, `DECISIONS.md`, `reports/`, `briefs/`, `pyoracle-a/`, `pyoracle-b/`, `tools/`, `repros/`) |
| The handoff folder of 23 December (sources, house rules, falsification plan) | `/home/claude/work/handoff/card-year-handoff/` |
| Your lane's output | `/home/claude/nc/out/<lane>/`: `REPORT.md` plus evidence (logs, repro commands) |
| Your scratch space | `/home/claude/nc/scratch/<lane>/`. Not `/tmp` for anything needed later |

The card year lives in `gym/card-year/` (package `nc-gym-card`, binary `card-year`; oracle package `nc-gym-card-oracle`) with its design tree under `docs/intent/gym/card-year/`. Its current line is `origin/cc/card-year`. `origin/main` is 29 commits behind it.

## Rules that hold

1. **`AGENTS.md` at the repository root governs.** Read it first. LID applies to every code change: HLD, LLD, EARS, tests, code, in that order, each phase inspected before the next.
2. **Never push.** No `git push` in any form, no pull request, no issue. GitHub is for fetching only.
3. **No engine file changes on a card-year branch.** The engine is `crates/**` and `conformance/**`. An engine change goes only on a branch named `claude/prop-<name>`, one proposal per branch, for Julian to rule on. Nobody here merges a proposal into anything.
4. **Julian's standing answers.** The inspector for each LID phase stop is a zero-context subagent: it sees the phase's output and the documents upstream of it, and nothing of the drafting. Fix what it calls blocking before the next phase. Ambiguous readings are decided by you: prefer the reading that is cheaper to reverse, record it in the LLD's Decisions & Alternatives table, and list it in your report.
5. **What is marked "for Julian to rule on" stays unruled.** Building on a draft's recommended option is allowed only on a branch named `claude/sk-<area>`, and its first document line says: "Provisional: built on the draft's recommended option. Julian has not ruled."
6. **Synthetic data only.** Nothing from any employer. No member-only card-network specifications, including copies on document-sharing sites. Third-party PDFs stay out of git.
7. **A claim is not evidence.** Run the command yourself before you report something as passing. Say plainly what you did not verify. "Unavailable" is never "passing".
8. **Every break is kept.** A command and a seed that reproduce it go in your `REPORT.md`. Proposed `BREAKS.md` text goes in `/home/claude/nc/out/<lane>/breaks.md`, numbered `B-NEW-<lane>-<n>`; the coordinator assigns final numbers. Do not edit `gym/card-year/BREAKS.md` yourself unless your brief says so.
9. **Docs carry current intent and are read cold.** No narration of how a design changed, no reference to these rules or to a brief inside the repository.
10. **Commit your work** on your branch, with clear messages in the repository's style. Uncommitted work is lost work.

## Building and testing here

- Two cores and 7 GB of memory, shared by every agent. Rust builds are the scarce resource; reading, reasoning, git and Python are not.
- **Always run cargo through `/home/claude/nc/bin/nc-cargo <args>`**, never bare `cargo`. It queues for one of two build slots. Each worktree keeps its own `target/`.
- While iterating, run the narrowest command (`nc-cargo test -p nc-gym-card --test <name>`). Run your lane's full suite once before you report.
- Timing-sensitive tests can fail under load. Rerun a lone failure once with `/home/claude/nc/bin/nc-cargo-alone <args>` (it waits for both slots) before calling it a regression, and say that you did.
- A shell call here is cut off after ten minutes at most. A cargo command that may wait for a slot or run longer than about seven minutes must be started detached, with its output in a log file under your scratch folder (`setsid nohup /home/claude/nc/bin/nc-cargo … > LOG 2>&1 &`), and polled with short `sleep`s. Build once, then run the built test binaries.
- A card-year build from nothing takes about a minute here, and January runs in about a second. **The year takes many minutes here** (every commit rewrites the whole table and this disk is slow): run year-scale commands only if your brief or your lane's row asks for them, one at a time, detached.
- Known on this machine: January's digest is `fd486ba3d5e1e12f6c7e3750eb740aa0ccbf00f7e0b1a9a6d5596273088d193c`, the same as on Julian's machine.

## Your final message to the coordinator

At most 200 words, in this order:

1. What now exists: branch and head hash, or the files written.
2. What you verified, and the command that verified it.
3. What you could not verify.
4. Breaks found.
5. Decisions you made for Julian.
6. What is unfinished.

Everything longer goes in `/home/claude/nc/out/<lane>/REPORT.md`.
