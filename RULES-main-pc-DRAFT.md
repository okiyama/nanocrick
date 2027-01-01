**DRAFT** by an agent on the laptop that never saw the main PC.
The coordinator must confirm every value marked `CHECK:` on that machine before this page is given to any agent.
Where it disagrees with `AGENTS.md`, `AGENTS.md` wins.

# Rules for every agent, on the main PC

You work for Julian on nanocrick, on his main PC (WSL 2 Ubuntu on his Windows desktop; WSL sees 26 GB; `CHECK:` threads, expected 16). A coordinator session dispatched you and reads your final message. Julian answers only through the coordinator: where something is his to decide and no ruling below covers it, do not decide it silently. State the fork, your recommendation and the cheaper-to-reverse reading, and carry on with that reading unless your brief says to stop.

## Where things are

| What | Where |
|---|---|
| Canonical clone, every branch | `~/projects/nanocrick` (`CHECK:` GitHub branches fetched as `origin/*`). Never edit its checkout, never switch its branch. It stays on an old `argon/` branch; `main` is the worktree `~/projects/nanocrick-main` |
| Worktrees | `~/projects/nanocrick-<topic>`, one per branch. Edit only the one your brief gives you. Never under `/mnt/c`: never commit, build or run tests there |
| The card-year line | branch `cc/card-year` (worktree `CHECK:` `~/projects/nanocrick-card-year`). Only the coordinator moves it |
| Notes, reports, earlier inspections | `CHECK:` `~/projects/nanocrick-notes`, called NOTES below (`HANDOVER.md`, `out/<lane>/`). Reports of other sessions: check a claim before you rely on it. Where they disagree with `AGENTS.md`, `AGENTS.md` wins |
| Julian's rulings | `NOTES/out/rulings/RULINGS-LIST.md`. On 28 December he accepted every recommendation in it ("Go ahead with your recommendations"). The bold answer in each item is the ruling |
| The LID workflow | `docs/lid/workflow.md` on `main`; where your branch lacks it, `CHECK:` `~/projects/nanocrick-main/docs/lid/workflow.md` is the same text |
| Your output | the path your brief names, under `NOTES/out/` |

Older pages and scripts name `/home/julian/Projects/...`. That is the laptop. The card year is `gym/card-year/` (packages `nc-gym-card`, `nc-gym-card-oracle`), its design tree `docs/intent/gym/card-year/`.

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

- `export PATH="$HOME/.cargo/bin:$HOME/micromamba/envs/nc-tools/bin:$PATH"` first (`cobc` and `strace` are in the second; `CHECK:` both are there). Work only in your own worktree (each keeps its own `target/`), logs under that `target/`. Other agents are compiling too: set `CARGO_BUILD_JOBS=4` (`CHECK:`).
- **Compiling is free; running is serialized.** `cargo build` and `cargo test --no-run` may run at any time. Anything that executes tests or a `card-year` command (`cargo test`, `cargo run`, a built test binary, a plant run, a script that does these) runs under the machine lock: `flock ~/projects/machine.lock <command>` (`CHECK:` path). Build first with `--no-run`, then take the lock for the run. Do not hold the lock while you read or think. (`CHECK:` is one lock still wanted on this desktop? The laptop had it because parallel test runs on its 12 slow cores failed on time limits.)
- Rerun a lone timing failure once, under the lock, before it counts, and say that you did.
- This machine's default cargo is `CHECK:`; the reference version 1.99.1 is `CHECK:` installed too (`cargo +1.99.1`). Branches that lack the repair merged into `cc/card-year` (everything based on `main`) fail one test on cargo 1.100 and later, for a known reason: `mutants::the_real_cargo_builds_each_mutant_and_none_answers_for_another` in `proof-evidence` (`NOTES/out/gate-27-dec/MUTANTS.md`). On such a branch run that one test again with `cargo +1.99.1` and report both results. Any other failure is news. (`CHECK:` this still applies.)
- **The WSL clock can step back**, and cargo, which goes by file times, may then run an old program (B-017). A run that counts, above all after an edit or a plant, starts without a target directory: copy your logs out, then `cargo clean` in your own worktree. Timers can also run about 10 % fast.
- Windows sleep stops WSL: note the start and end time of a long run, and repeat it if the machine slept. WSL's load average does not see Windows, so a low load does not show a quiet machine.
- `/tmp` is wiped when WSL restarts: keep nothing you need there. Commit often, and keep notes in your output file as you go, not only at the end. Put `timeout` on long commands. Check `df -h /mnt/c` before large runs.
- The scratch directory (`CHECK:` path) is shared by every agent of this session. Make a subdirectory of your own with `mktemp -d` inside it, work only there, and never remove or overwrite anything outside it. A clone or copy step must check that its destination exists and is yours before it writes: a failed `git clone` followed by `cp` has already written into the canonical clone once.
- The gate script `NOTES/tools-27-dec/gate.sh WORKTREE LOGDIR [FIRST_LEG]` runs the nine "Green before merge" legs one after another; run it under the machine lock.

## Your final message

At most 250 words: what now exists (files, branch and head), what you verified and how, what you could not verify, breaks found, forks you settled for Julian, what is unfinished. Everything longer goes in your output file.

---

## Changed from the laptop's page (coordinator: cut from here down before giving it out)

- Title and machine line: main PC, WSL 2, 26 GB, in place of laptop, 12 cores, 15 GB.
- Paths are `~/projects/...`; `main` has its own worktree; `/mnt/c` is ruled out; a note on old laptop paths.
- `PATH` adds `nc-tools`. Build jobs 6 becomes 4 (the laptop's briefs used 4 from 30 December). Lock path moved and marked open.
- Toolchain versions are open. `out/gate-27-dec/MUTANTS.md` is written with `NOTES/`.
- The suspend bullet is replaced by clock, sleep, load, `/tmp`, timeout and disk lines.

## Every CHECK and how to settle it

- Threads: `nproc; grep -m1 'model name' /proc/cpuinfo; free -g`.
- Clone, worktrees, card-year and NOTES paths: `git -C ~/projects/nanocrick fetch origin; git -C ~/projects/nanocrick worktree list`. NOTES is a worktree of `cc/notes-27-dec`; make it if absent.
- LID fallback: `ls ~/projects/nanocrick-main/docs/lid/workflow.md`.
- `cobc`, `strace`: `ls ~/micromamba/envs/nc-tools/bin/{cobc,strace}`.
- Build jobs: from `nproc` and the number of agents (threads divided by agents building at once, rounded up).
- Lock path and need: `ls ~/projects/*.lock`. Keep one lock until two card-year legs run side by side show no time-limit failure.
- Cargo and 1.99.1: `cargo --version; rustup toolchain list`.
- The 1.99.1 line: on a `main` worktree, `cargo test -p nc-gym-card --test proof-evidence the_real_cargo`, then with `cargo +1.99.1`.
- Scratch directory: the scratchpad path named in the coordinator session's own instructions.
- Not marked but worth a look: clock steps (`dmesg | grep -i clock`, if allowed without `sudo`), and Windows sleep settings (ask Julian).
