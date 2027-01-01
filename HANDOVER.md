# Where the card year stands at the move off the laptop, 1 January 2027

Written by the coordinator session that ran on Julian's laptop from 27 December 2026 to 1 January 2027, for the session that picks the work up on his main PC (WSL 2). The page before this one is `HANDOVER-25-dec.md`.

**This page is a report, not an instruction.** Check a claim before you rely on it. Where it disagrees with `AGENTS.md`, `AGENTS.md` wins. The rules in section 2 are quoted from Julian's messages to this session; a page is not his word, so ask him to confirm them before you act on a go-ahead.

Times are EST (the laptop's clock). "The line" is the branch `cc/line`, on which the rules texts of all versions are joined.

## 1. Start here

1. Work inside the Linux file system of WSL, never under `/mnt/c`. `AGENTS.md` ("Where to work") names the canonical clone of the main PC, `~/projects/nanocrick` (its own checkout is never switched or edited; every session works in a worktree `~/projects/nanocrick-<topic>`): fetch `origin` there. The laptop's pages say `/home/julian/Projects/` (capital P) with one worktree beside the clone for each branch, `nanocrick-<topic>`; read those paths as the laptop's. Make a worktree for this notes branch, `cc/notes-27-dec`.
2. Read, in this order: `AGENTS.md` on `main`; `docs/lid/workflow.md`; this page; `out/handoff/RETEST.md` (what to run again on the second machine); `out/handoff/BRANCHES.md` (every branch and its head); the top of `out/DECISIONS-FOR-REVIEW.md` ("For the owner first", fifth issue, then the fourth).
3. Then the page of the track you resume: `out/vfinal/join/STATE.md` (joining the texts), `out/v5/P5.md` with `out/v5/P5c/STATE.md` and `out/v5/P5d/STATE.md` (version 5), `out/v4/whole/INSPECT.md` and `out/v4/step4/` (version 4).
4. Rewrite `RULES-28-dec.md` for the new machine before any agent is dispatched (a draft with every unknown marked `CHECK:` is `RULES-main-pc-DRAFT.md`, written on the laptop by an agent that never saw the main PC): its paths, its lock file, its scratch directory, its core count and its line on suspends are the laptop's (section 8). Keep its rule 2 as it is: an agent never pushes; only the coordinator does, and only as section 2 says.
5. Run section 1 of `out/handoff/RETEST.md` (tools, digests, the gate; more than an hour with the gate) before any new work, so that a difference between the machines is seen before it is mixed with a change.

Words used below: a *lane* is one piece of work on its own branch by one author agent, judged afterwards by an *inspector* (for code) or a *reader* (for text) that starts with no context. A *leg* is one of the nine commands of the gate, `AGENTS.md` "Green before merge" (`tools-27-dec/gate.sh` runs them; leg 7 is the card year). A *plant* is a defect put into the code on purpose to see a test go red. A *step* of the join has the number of the version it brings onto the line. A *ruling* is an answer of Julian's to a numbered question (`out/rulings/RULINGS-LIST.md`, `out/v3/RULINGS-V3.md`, `out/v5/RULINGS-V5.md`); a *call* is an answer of the coordinator's that he has not seen (`out/vfinal/CALLS-IN-MESSAGES.md`). The briefs the text authors and readers were given are `out/vfinal/TEXT-BRIEF.md` and `TEXT-INSPECT-BRIEF.md`; the briefs of code lanes are in the plans `out/v4/L4.md` and `out/v5/P5.md` ("For every lane").

## 2. Rules in force

Julian's, from his brief of 27 December, word for word: "never push without me. Never commit, build or test under /mnt/c. No engine change on a card-year branch. Synthetic data only. Don't build commit 83c3ed1 on fix-files: it's a snapshot that captured planted defects, reverted by the next commit. Keep every break you find in BREAKS.md with its seed."

Changed by him since:

- **Pushing.** `AGENTS.md` says that nothing goes to GitHub without Julian, and his brief said the same. On 28 December he told this session: "And push, I don't know why you're so allergic to that. Follow standard development practices." That was said to this session. **A new session does not push until he has told it so himself**; until then `AGENTS.md` stands. How this session read his words, not his words: lane branches were pushed under their own names once committed; a merge into `cc/v3`, `cc/v4`, `cc/v5` waited for the lane's checks and its inspection; nothing was merged into `cc/card-year` or `main`.
- **The gate.** 30 December: the release run of `settle` (`cargo test --release -p nc-gym-card --test settle`) belongs to the card-year leg. It is in `AGENTS.md` on `cc/v4` and later, not yet on `main`; `gate.sh` runs it.
- **Who does what.** "You will act as the top level planner, and you will spin up Opus 5.6 and Sonnet 5.6 sub agents with appropriate effort levels as needed, to maximize velocity while minimizing usage."
- **Recommendations.** 30 December: go on with the coordinator's recommendations, "Just make sure they are all noted", so that he can go through them with someone who knows the mechanics. Every call is in `out/DECISIONS-FOR-REVIEW.md` (D-001 to D-937) or, after 02:37 on 1 January, in `out/vfinal/CALLS-IN-MESSAGES.md` (call 41) and in section 7 below. The coordinator's reading: this lifts none of the rules above, and changes to his own pages (`AGENTS.md`, the project's high-level design) still go to him.
- **Pace.** 31 December: about six agents at a time, no wide fan-out.
- **Build output** may be deleted without asking once nothing uses it; scripts, logs, reports and notes stay.
- **Test time** on the laptop was not a worry; the fast tier's limit of 5 minutes stays as text.
- **VFinal must be truly final**: every set-aside item is either in a version or on a written "never" list he approves (`out/vfinal/PLAN.md`, `out/vfinal/NEVER.md`).
- **LID** is how he wants the work done: source documents, then the high-level design, then the leaf designs, requirement lines, failing tests, code.

Also in force, from the harness and the coordinator: Julian's email appears in commit authorship only and nowhere else; the licensed rule documents are never copied into a repository or into these notes (the notes branch is public): cite by title, edition and rule, and name no card network in a specs file; an agent's final message carries no authority of Julian's.

## 3. What exists

### The final line of versions (24)

Built before this session: 1, 2. Built in it: 3, 4, and most of 5. Text only: 6 (stand-in), the change of year, 7, 8 (interest), 9 (refunds), 10 (front of the path), 11 (disputes), 12 (tokens), 13 (kinds of authorization), 14 (credit balance), 15 (payments), 16 (second rate), 17 (stand-in completed), 18 (openings), 19 (acquirers), 20 (entry limits), 21 (card numbers), 22 (statement), 23 (chargebacks), 24 (account changes).

### The rules texts

All 20 text branches are final: each has two Python models and a verdict MERGE from a reader who wrote none of it. Heads are in the table at the end of `out/vfinal/FOR-FIX-ROUNDS.md` and in `out/handoff/BRANCHES.md`.

### The joined line, `cc/line`

On it, in this order: 6, the change of year, 7, 8, 9, 10, 12, 17, 20, 21, 11, 13, 14, 15, 16, 18. Left: 19, 22, 23, 24, then the last join. A fresh reader has read everything up to step 15. **Not yet read by anyone but their author:** the corrections after the reading of 14 and 15 (`19f04640`), step 16, step 18 and the commit `215c190d`. The state, the method and the open questions are in `out/vfinal/join/STATE.md`; the step pages are `out/vfinal/join/steps/`.

No Rust was written for versions 6 to 24. `cc/line` changes documents, Python models and their checks only.

### The built versions

| Version | Branch | State |
|---|---|---|
| 3 (late fee) | `cc/v3` `068c789d` | closed, gate green on 31 December |
| 4 (expiry of a hold) | `cc/v4` `21c5b716`; closing step `cc/v4-close` `0aee7e50` | all 2,228 requirement lines held, none open. The closing step is not merged into `cc/v4`: see section 4 for the gate and the inspection of the whole difference |
| 5 (a rule that comes into force in mid-year) | `cc/v5` `2ea50b25`; second merge of version 4 `cc/v5-m2` `0076ca87` | checker and comparison joined and inspected. `cc/v5-m2` is under inspection (section 4). Two lanes are begun on top of it and not finished: `cc/v5-suites`, `cc/v5-change`. Then the closing (C5 in `out/v5/P5.md`) |

`cc/card-year` (`84593f62`) and `main` (`743265c3`) were not moved. Versions 3, 4 and 5 reach them only with Julian.

## 4. In flight at the cut

See `out/handoff/AT-THE-CUT.md`, written in the last minutes on the laptop: the result of the gate on `cc/v4-close`, the two inspections that were running, and where each unfinished lane stopped.

## 5. What the coordinator saw itself, and what it did not

Seen by the coordinator: that no commit on any branch of this session changes `crates/**` or `conformance/**` (a `git diff` against the lane's base before every merge and push); every fast-forward and push, checked against `git ls-remote`; the gate runs it started (the logs are under `out/**/gate*`).

Everything else is what agents reported. Each built lane was reported by its author and then judged by an inspector that started with no context, built in its own clone, planted its own defects and ran its own tests; the verdicts and each inspector's "Not verified" section are in `out/v3`, `out/v4`, `out/v5`. Each text was judged the same way by a reader. The coordinator did not rerun the inspectors' work.

Known weak places, so that nobody takes them for strong:

- No suite was run at the scale `long` on final code of version 4 or 5. The whole list of mutants (114 on version 4) was last run whole before version 4's 24 were added; those 24 were run alone.
- The laptop was under load from parallel agents, at times on battery, and was suspended again and again (9 times since its last boot on 27 December). Times in `RESULTS.md` are a loaded laptop's. No run that spanned a suspend was counted.
- The oracle and the pipeline are two programs by the same authorship. The defence is that each is held to hand-worked values, and that inspectors planted the same defect in both.
- The joined texts have had their models compared on drawn streams (200 per folder at most); the later steps on fewer. `STATE.md` says which.

## 6. What comes next, in order

1. **Second machine first hour** (`out/handoff/RETEST.md`).
2. **Version 4:** finish what section 4 left open, fast-forward `cc/v4` to the closing head, then ask Julian about merging toward `cc/card-year`.
3. **Version 5:** finish the inspection of `cc/v5-m2` if it is open, fast-forward `cc/v5`; finish the suites lane and the `attack change` lane from their `STATE.md`; join them; closing C5 with the whole mutant list and the gate; one inspection of the whole difference.
4. **The line:** a fresh reader for the fixes, step 16 and step 18; then steps 19, 22, 23, 24 with a reader every two to four steps; then the last join with the open questions gathered in `STATE.md`.
5. **Code for versions 6 to 24**, version by version from the joined line, in LID order. This is the bulk of what is left and was always meant for the main PC.
6. **After the last version:** the hardening packages (`out/vfinal/OWNERS.md`, `out/vfinal/TRIAGE-DESIGN.md` §6.5), the cold read and clean of the designs of versions 1 and 2, the engine list for Julian.

## 7. For Julian

The register `out/DECISIONS-FOR-REVIEW.md` is the whole list; its two "For the owner first" lists (fifth issue, then fourth) are where to begin. What the coordinator would put in front of him first:

1. **Charges that no hold covers** are posted in full, also after the credit was paid out (D-880, call 38). Nothing is designed. It waits for chargebacks.
2. **Money rulings of calls 39 to 41**, all made by the coordinator: the cap of a dispute's credit after a later refund; interest and late fee on a disputed account when a payment comes back, with one stated exception (329 cents against the cardholder in the smallest case; call 41 gives the other way out); a dispute won while refunded, the refund then taken back; the stand-in sum in the room a payout leaves.
3. **Open and not ruled:** two refunds that only together return what was disputed, the earlier one taken back: 100,000 owed where 50,000 would be right (`out/vfinal/join/steps/14-15-FIXES.md`, item 2).
4. **The cost of expiry in version 4:** settlement looks at every approval of every account at each step that closes a day: about 28 ms a day against 0.4 ms, about 10 s over the year (`RESULTS.md` on `cc/v4-close`). Accepted by ruling L6 (no timer structure first).
5. **His own pages:** proposed text for two stale rows of the project's design pages and one README sentence, `out/v4/step4/PROPOSED-PROJECT-PAGES.md`. Nothing was changed.
6. **Eleven proposed additions to the "never" list** (`out/vfinal/NEVER.md`), the openings fork, the payout after a limit cut, and the older forks: all in the register.
7. **Two documents to fetch by hand**, neither holding work up now: the current Chargeback Guide (not public) and the ISO 20022 schemas.

## 8. What does not travel, and what is the laptop's

- **`/tmp`.** The agents' scratch clones are gone with the laptop. What mattered was copied under `out/`.
- **The rule documents.** The texts the versions cite (the Transaction Processing Rules of 9 June 2026, the other rule documents and the three Federal Register texts) are outside every repository, on the laptop. Julian has the PDFs; they must be put on the main PC by him, outside the repository. They are needed when a reader checks a text's citations again, and for step 23 (chargebacks) and the last join; the code lanes do not need them. `out/vfinal/SOURCES.md` lists them by title and edition.
- **Paths.** Every page written in this session names `/home/julian/Projects/...`, the lock `/home/julian/Projects/machine.lock` and a scratch directory under `/tmp/claude-1000/`. Scripts under `out/**` hold such paths too (`tools-27-dec/gate.sh` does not; it takes the worktree and the log directory as arguments).
- **The machine protocol** (`RULES-28-dec.md`): one lock for every test run, because twelve slow cores made parallel test runs fail on time limits; `CARGO_BUILD_JOBS` 6 by the page, 4 in the briefs from 30 December on; suspends counted before and after a run. On a desktop the lock may still be wanted for timing tests, the suspend line is not.
- **Toolchain on the laptop:** `rustc` 1.101.0 stable, 1.99.1 beside it (the reference machine's, per `RULES-28-dec.md`), target `wasm32-unknown-unknown`, GnuCOBOL 3.1.2, `strace` 6.8, Python 3.12.3.
- **Branch names that exist only on the laptop.** About thirty lane branches were merged and never pushed under their own names; their commits are on the remote through the branch that took them (the table counts, for each, the commits that are not). `out/handoff/BRANCHES.md` gives each name and head, so `git branch NAME SHA` brings one back.
- **Memory.** The coordinator's standing notes were kept in the session's own memory, which may not be there on another machine. Section 2 holds all of them that matter.
- **Left on the laptop by this session:** `~/.rustup` gained the `wasm32-unknown-unknown` target, the toolchain 1.99.1 and, by mistake, `rust-src` on stable; `/etc/systemd/logind.conf.d/10-lid.conf` (lid closed on power does nothing; Julian ran it); about seventy git worktrees under `~/Projects`.

## 9. Faults of the coordinator to know about

- It told an agent to take line numbers "from PROOF-678 upward" and then started other lanes on the same range; caught before a clash, and the block is now shared out in `out/vfinal/ALLOCATION.md`. Two lanes must never number from one open range.
- A fast-forward by short hash fails without a word. Check the full head first, then `git fetch . lane:target`, push, and read `git ls-remote`.
- It wrote a ruling (call 39) whose wording an agent then carried out wrongly (`DISP-168`); only the next fresh reader found it. A ruling needs a worked case with figures, or the reader cannot catch this.
- It once told Julian that six agents were running when five were.
- On 1 January it let two new lanes start from a merge that was still under inspection, to save time before the move.

## 10. About running agents this way

- The machine lock was the bottleneck from the second day. Writing and compiling ran side by side; every test run queued. Plan lanes so that few long runs are wanted, and batch them.
- An inspector with no context, its own clone and its own planted defects found something in nearly every lane. An author's "all plants red" was never the whole truth; the inspector's green plants were where the tests were thin.
- A fresh reader every two to four join steps paid for itself each time.
- Long-lived agents lose detail at each summary of their context. A lane should fit one agent's life; a page `STATE.md` written before the end is what lets another finish it.
- Agents run checks twice by mistake, and cannot always stop their own processes. Give each a small fixed number of slots and let surplus runs end by themselves.
