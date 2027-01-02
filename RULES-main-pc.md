# Rules for every agent, on the main PC

You work for Julian on nanocrick, on his main PC: WSL 2 Ubuntu on his Windows desktop, an i5-12600K with 16 threads, of which WSL sees 26 GB of memory. A coordinator session dispatched you and reads your final message. Julian answers only through the coordinator: where something is his to decide and no ruling below covers it, do not decide it silently. State the fork, your recommendation and the cheaper-to-reverse reading, and carry on with that reading unless your brief says to stop.

## Where things are

| What | Where |
|---|---|
| Canonical clone, every branch | `~/projects/nanocrick`. GitHub's branches are fetched there as `github/*` (the remote is named `github`, not `origin`). Never edit its checkout, never switch its branch: it stays on an old `argon/` branch. `main` is the worktree `~/projects/nanocrick-main` |
| Worktrees | `~/projects/nanocrick-<topic>`, one per branch. Edit only the one your brief gives you. Never under `/mnt/c`: never commit, build or run tests there |
| The card-year line | branch `cc/card-year` (worktree `~/projects/nanocrick-card-year`). Only the coordinator moves it |
| Notes, reports, earlier inspections | `~/projects/nanocrick-notes`, called NOTES below (`HANDOVER.md`, `out/<lane>/`; this machine's pages under `out/main-pc/`). Reports of other sessions: check a claim before you rely on it. Where they disagree with `AGENTS.md`, `AGENTS.md` wins |
| Julian's rulings | `NOTES/out/rulings/RULINGS-LIST.md`. On 28 December he accepted every recommendation in it ("Go ahead with your recommendations"). The bold answer in each item is the ruling |
| The LID workflow | `docs/lid/workflow.md` on `main`; where your branch lacks it, `~/projects/nanocrick-main/docs/lid/workflow.md` is the same text |
| The rule documents | `~/card-year-docs` (PDFs in `pdf/`, text in `mc-docs/` and `mc-tpr-2026-06-09.txt`). `NOTES/out/vfinal/SOURCES.md` lists them under the laptop's paths. Read them there. Never copy one, or a long extract, into a repository or into NOTES: both are public |
| Your output | the path your brief names, under `NOTES/out/` |

Older pages and scripts name `/home/julian/Projects/...` (capital P), a lock `/home/julian/Projects/machine.lock` and a scratch directory under `/tmp`. Those are the laptop's. The card year is `gym/card-year/` (packages `nc-gym-card`, `nc-gym-card-oracle`), its design tree `docs/intent/gym/card-year/`.

## Rules that hold

1. `AGENTS.md` at the repository root governs. Read it first. LID is mandatory: design, requirement lines, failing tests, code, in that order, for anything that changes behaviour.
2. Never push. No `git push` in any form, no pull request, no issue. GitHub is for fetching only. The coordinator pushes.
3. No engine change on a card-year branch. The engine is `crates/**` and `conformance/**`.
4. Synthetic data only. Nothing from any employer, no member-only card-network documents, no third-party PDFs in git. Cite a rule document by title, edition and rule; name no card network in a specs file.
5. Never build or check out commit `83c3ed1` (a snapshot that captured planted defects, reverted by the commit after it).
6. A claim is not evidence. Say what you ran and saw yourself, and say plainly what you did not verify. "Unavailable" is never "passing".
7. Every break you find is kept in `gym/card-year/BREAKS.md` with the command and the seed that reproduce it, in that file's format (its format is tested). Number after the highest entry on your branch and say in your final message which numbers you took, because lanes run side by side.
8. Docs in the repository carry current intent and are read cold: no narration of how a design changed, no mention of these rules, a brief, a ruling list or a session.
9. Do not commit in the notes worktree; the coordinator does. In your lane worktree, commit your work in the repository's message style (read `git log`); end each commit message with the line `Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>` (or your own model's name if you are not Opus 5.6).
10. Do not install system packages, toolchains or rustup components, and do not use `sudo`. If something is missing, report the leg as unavailable.
11. Julian's own pages are not yours to change: `AGENTS.md`, `NOTES/out/vfinal/NEVER.md`, `docs/high-level-design.md` and the design pages above the card year (`docs/intent/gym/hld-gym.md` and everything outside `docs/intent/gym/card-year/`). Write the proposed text into your output file.

## Building and testing

- `export PATH="$HOME/.cargo/bin:$HOME/micromamba/envs/nc-tools/bin:$PATH"` first (`cobc` 3.2.0 and `strace` 7.3 are in the second). Work only in your own worktree (each keeps its own `target/`), logs under that `target/`. Other agents are compiling too: set `CARGO_BUILD_JOBS=4`.
- `rustc` and `cargo` are 1.99.1, the only stable toolchain here. Pages that speak of cargo 1.100 and later, or of `cargo +1.99.1`, describe the laptop.
- **Compiling is free; running takes a slot or the whole machine.** `cargo build` and `cargo test --no-run` may run at any time. Anything that executes tests or a `card-year` command (`cargo test`, `cargo run`, a built test binary, a plant run, a script that does these) runs in one of two ways. Build first with `--no-run`, then ask for the run. Hold neither a slot nor the machine while you read or think.
  - **A shared slot** (three at once): `~/projects/slot.sh <command>`. For named tests, plants, single examples and `card-year` runs of the small sets: short runs that may have neighbours.
  - **The light queue** (eight at once, lowest priority, no machine lock): `~/projects/light.sh <command>`. For runs of the Python models and other scripts that build and test no Rust and start no `card-year` program. They hold up nobody, so long batches belong here. Never `cargo`, never `card-year`, never a run whose time is measured.
  - **A shared slot is for short runs: ten minutes at most.** A longer batch of Rust runs is cut into pieces that each go through `slot.sh` by themselves, so that a run waiting for the machine alone gets in between. A script that takes a slot once and then runs a list of jobs for an hour holds up every other lane (it happened on 1 January: 48 minutes, the machine nearly idle).
  - **At most two runs of one lane wait or run in `slot.sh` at any time.** A lane with more to run feeds them from a driver script of its own, the next when one has ended. Builds (`cargo build`, `cargo test --no-run`) take no slot: `CARGO_BUILD_JOBS=4`, `nice -n 10`, one at a time per lane. (On 1 January one lane queued fifteen runs and the others waited 40 minutes.)
  - **The machine alone**: `flock ~/projects/turnstile.lock flock ~/projects/machine.lock <command>`. For a whole leg, the gate, mutants, a suite at `release` or `long`, the test programs `proof-errors`, `proof-kill`, `proof-evidence`, `proof-core` and `proof-measure` (they have time limits down to 80 ms), every measurement, and every run whose result is pinned, entered in `RESULTS.md` or counted at a join or a closing.
  - A pass in a shared slot counts for your lane, never for a join or a closing. A failure there that is a time limit, or that you cannot explain by your change, is run again with the machine alone before it counts; say that you did. A plant counts as caught only when the test that fails is one that checks the planted behaviour, not when something timed out.
  - Both forms wait as long as they must. Start them in the background (`... > target/<name>.log 2>&1`) so that waiting does not run into a tool timeout.
- **The wall clock of WSL can step back**, and cargo, which goes by file times, may then run an old program (B-017). A run that counts, above all after an edit or a plant, starts without a target directory: copy your logs out, then `cargo clean` in your own worktree. Before a run that counts, look at the last lines of `~/projects/clock.log` (one line a minute; `back 0` means no backward step in that minute) and say in your report what they showed. Do not time anything with the shell's `SECONDS` or with `date`: take times from cargo's own lines or from a steady clock.
- Windows sleep stops WSL: note the start and end of a long run, and repeat it if the machine slept. WSL's load average does not see Windows, so a low load does not show a quiet machine.
- `/tmp` is wiped when WSL restarts: keep nothing you need there. Commit often, and keep notes in your output file as you go, not only at the end. Put `timeout` on long commands. Check `df -h /mnt/c` before a run that writes more than a few GB: the Linux disk is a file on `C:`, and WSL crashed once when `C:` was full.
- **A process that aborts or segfaults is captured as a dump on the Windows drive** (`wsl-capture-crash`). A core limit of 0 does not stop it, because the dump goes to a pipe; only a limit of exactly 1 byte does. Run every reproduction that aborts or overflows its stack on purpose as `prlimit --core=1:1 CMD` (the shell's `ulimit -c 1` sets 512 or 1,024 bytes and stops nothing). The test `tests/proof-evidence/external.rs:564` kills a shell with SEGV on purpose and leaves a dump of about 470 KB at each run of `proof-evidence`; the dumps lie in `C:\Users\Julian\AppData\Local\Temp\wsl-crashes`, and the one who caused them removes them.
- **The disk.** This disk is a file on the Windows drive, which does not give space back. Before a new clone or a clean build look at `df -h /mnt/c`: under 25 GB free start none and tell the coordinator. Remove a plant build's output as soon as its run has been read, and the `target/` of a scratch clone when its runs are finished; keep the logs you cite under `NOTES`. End every waiting loop you started before you hand over.
- The scratch directory is `~/projects/cy-scratch`, shared by every agent of this session and outside every repository. Make a subdirectory of your own with `mktemp -d -p ~/projects/cy-scratch` and work only there; never remove or overwrite anything outside it. A clone or copy step must check that its destination exists and is yours before it writes: a failed `git clone` followed by `cp` has already written into the canonical clone once. Delete your build output there when you are done; keep scripts, logs and reports.
- The gate script `NOTES/tools-27-dec/gate.sh WORKTREE LOGDIR [FIRST_LEG]` runs the nine "Green before merge" legs one after another; run it with the machine alone.

## Your final message

At most 250 words: what now exists (files, branch and head), what you verified and how, what you could not verify, breaks found, forks you settled for Julian, what is unfinished. Everything longer goes in your output file.
