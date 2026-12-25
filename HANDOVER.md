# Where the chat session's work stands, 25 December 2026, 17:05 UTC

A session in Julian's Claude chat picked the card year up from the morning session's `HANDOVER.md` (branch `notes/card-year-run`) in a cloud workspace: two cores, native Linux, no connection to Julian's machine. It ran for forty minutes in the night with up to 32 subagents, was stopped, and ran again from 12:05 to 17:05 UTC with about twelve. Everything is on branches named `claude/<lane>` and in this notes branch. Nothing was merged into `cc/card-year` or `main`, and no engine proposal was merged into anything.

Reports are under `out/<lane>/`. `RULES.md`, `LANES.md` and `briefs/` are what the agents were given; paths in them are from the cloud workspace (`/home/claude/nc/…`).

## What the coordinator ran and saw itself

| What | Result on this machine |
|---|---|
| `cc/card-year` at `71529fc`: January | digest `fd486ba3d5e1e12f6c7e3750eb740aa0ccbf00f7e0b1a9a6d5596273088d193c`, the README's; `check` 0 violations; `compare --epochs all` equal at 32 epochs |
| `cc/card-year` at `71529fc`: the year | digest `4f32e07e6f866edc9e0ec0c2e7a9d6a91f726f7eab20d75e895f5bb7fe63335c`, the one in `RESULTS.md`; 182 seconds |
| `claude/card-year-next` at `f37b083`, release build: January, the year, the year under `--kill-seed 7` | the same two digests; `check` 0 violations on January; the year 187 seconds; the year under kills 416 seconds with the digest of the uninterrupted year |
| The two Python models of each provisional rules text | agree with each other on 150 to 375 random streams and on all 240 saved vectors, per area (stand-in, interest, disputes, approval life, mid-year rule) |
| The mid-year rule's `judge.py` and the second inspector's three attack scripts | every judge case as wanted; none of the attacks passes any more |

Everything else below is what agents reported. The coordinator did not rerun it.

## The integrated branch: `claude/card-year-next` at `f37b083`

`cc/card-year` plus four lanes of the morning's landing queue, each finished, inspected by a zero-context agent and merged in order:

| Lane | Head | Verdict | What it adds |
|---|---|---|---|
| oracle-year | `ec4e531` | MERGE | The year compared with the oracle at all 367 savepoints (one seed has saved output; the other two of the claimed three were not rerun) |
| fix-files | `5e53c8f` | MERGE | B-074, B-077, B-078, B-079, and a new break: a sink cut short under a run that then died gave a wrong digest with exit 0 (B-093, refused now) |
| fix-life | `f778f98` | MERGE | B-073, B-086, B-087, B-091, and a flaky test (B-094) |
| io-errors | `928b9a2` | MERGE | The repair of B-092 shown complete for the sinks in the memory model; a new break left open, B-095 |

The integrator reports the whole card-year suite on the head, run alone: 2,477 passed, 17 ignored, exit 0, as a user without root's file-permission override (two tests fail as plain root on this machine).

Open on this branch: B-095 (after a `--fresh` whose directory sync failed, a power cut can bring back an old image; the restart refuses and another `--fresh` recovers; the inspector found it wider than first recorded). B-074 and B-093 read "mitigated". 34 requirement lines from io-errors are still `[ ]`. Nobody has inspected the merged tree as a whole. Not run: the workspace gate of `AGENTS.md`, clippy, rustfmt, the ignored tests, scales release and long.

Not in it:

- **fix-export** (`claude/fix-export` at `5dae018`): refused three times by three inspectors (`out/fix-export/INSPECT.md`, `INSPECT-2.md`, `INSPECT-3.md`). Each found a way for `export --out` to replace a file a run needs, one level past the last repair. The third says the path walk is now right for every kind of step and names two findings closable by text: a `DIR` that the outer run itself names (`export outer/images --out outer/images/epoch-1.img` replaces the kept image, exit 0, against line 1009), and a claim about bind-mounted directories that is too strong. The lane's new mount test fails, instead of skipping, where `unshare` is refused.
- **kills-v2, barriers-v2, attacks-v2, sim-v2**: not worked on. Their morning heads are on `cc/m-*`.

## Engine proposals, for Julian to rule on

| Branch, head | State |
|---|---|
| `claude/prop-first-commit` `c2087f2` | The repair of B-072. A zero-context inspector reproduced the break on the old engine and not on the proposal and judged the repair right (`out/prop-first-commit/INSPECT.md`). Two stale card-year tests were corrected afterwards; no single complete `proof-sim` run exists at the head. To take it means accepting: a restart needs room for three images (with room for two it fails with ENOSPC at every start, images untouched); a later directory sync is relied on to cover a failed one, which the inspector reasons holds on journalled ext4, XFS, btrfs and F2FS and not on ext2, FAT, FUSE or 9p; `CommitStats::truncated` is removed. No real power cut was used |
| `claude/prop-tickdirty` `b80ec5c` | Untested snapshot of document changes only. Not continued |
| `prop-restore`, `prop-sinks` | Not inspected: both inspections were cut off twice. The branches are the morning's `cc/m-prop-restore` and `cc/m-prop-sinks` |

## Rules for the areas that are not built

Five provisional rules texts, each built on its decision draft's recommended option. Julian has not ruled on any. Each went through: an author, a zero-context inspector, blind readers where marked, two models written blind from the requirement lines by two different models, and a fold of all findings back into the text. Each branch carries, under `gym/card-year/third-model/<area>/`, the two models, a seeded stream generator and 240 test vectors.

| Area | Branch, head | Examples | Notes |
|---|---|---|---|
| Stand-in | `claude/sk-stand-in` `73c6fcf` | 53 | Inspector: 0 blocking. Both models matched all 45 first examples before the fold |
| Interest | `claude/sk-interest` `2893348` | 53 | 3 blocking closed. One rate per account, so 12 CFR 1026.53 is not exercised |
| Disputes | `claude/sk-disputes` `e54ee8e` | 54 | 3 blocking closed, one of them a gap against 12 CFR 1026.13(e)(1) found by the inspector and both models: a fee on a fee survived a fully upheld dispute |
| Approval life | `claude/sk-approval-life` `2d4b60e` | 65 | 2 blocking closed. Departs from the draft: a posted part does not renew a hold. The source for that, Mastercard rules 2.8 to 2.10, was read only through a summarising reader |
| Mid-year rule | `claude/sk-mid-year-rule` `5835ebf` | 40 and more | Inspected twice and corrected twice. The second inspector built comparisons that passed without showing the claim; those are now rejected. Two forgeries still pass and are named in the design: the savepoint header holds no rules version, so "version 3 ran" is attested and not observed |

After each fold, the same agent had edited the text and both models, so the models are not independent on the lines that changed, and no corrected text has had a fresh inspection except the mid-year rule's first correction. The provisional answers and every fork settled without Julian are in each area's design under "Provisional answers" and in `out/sk-<area>/REPORT.md`.

Numbers collide between these texts, because they were written side by side: response code 5 (stand-in, mid-year rule), rules version 4 (all five take it), record kind 6, requirement ids. They must be renumbered when one lands.

Three decision drafts for areas that had none: `claude/sk-front-of-path` `463002b`, `claude/sk-wire-edge` `453bcc7`, `claude/sk-tokens-vcn` `d3dcc9c`. Each ends in three questions.

## Sources

`claude/rules-cite-fixes` at `1fcc25b`: the corrections from two audits of every source citation in rules versions 1 to 3 (`out/cite-regz/`, `out/cite-other/`), documents only, and `docs/intent/gym/card-year/decisions/regulation-z-gaps.md` with seven questions where being true to Regulation Z would change behaviour. On the late fee: the printed text gives safe-harbour amounts, the 2024 rule was stayed on 10 May 2024 and vacated on 15 April 2025, and no official text since states the amounts in force.

## The cold read

`out/cold-reader/REPORT.md`: twenty items from an agent of a different model that had seen none of the work. First among them: the README says all suites passed while B-072 is open and unnamed there, and its recorded evidence was 31 commits behind the head.

## Lost or never started

The six red teams of the night were stopped with no report (`out/rt-*` holds their tools and logs). `a6-oracle` (`claude/a6-oracle` `237f4ec`, the Rust oracle for the late fee) is an unfinished pair of commits. The late-fee pipeline, the full `AGENTS.md` gate on this machine and a second pass over the three new decision drafts were never started.

## A fault of the coordinator's to know about

Commit `83c3ed1` on `claude/fix-files` is a snapshot taken at the night's stop that captured twelve planted defects from a test in progress. `a05ac84` reverts it, and an inspector confirmed nothing survives at the head. Do not build `83c3ed1`.

## About running agents this way

The session allowed at most 32 agents at once. Its worker process restarted twice, once at 32 agents and once at two. On two cores, test suites that take minutes on Julian's machine took close to an hour, and the disk filled once from build output.
