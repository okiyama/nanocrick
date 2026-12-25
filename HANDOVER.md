# Where the chat session's night stands, 25 December 2026, 04:35 UTC

A session in Julian's Claude chat picked the card year up from `HANDOVER.md` of the morning session (branch `notes/card-year-run`) in a cloud workspace: two cores, native Linux, no connection to Julian's machine. It ran for about forty minutes with up to 32 subagents, was stopped, and was then told to close up and push. Everything it produced is on branches named `claude/<lane>` and in this notes branch. Nothing was merged into `cc/card-year` or `main`.

## What the coordinator ran and saw itself

On `cc/card-year` at `71529fc`, built here with rustc 1.97.0:

| Command | Result on this machine |
|---|---|
| `card-year run --dir …` (January) | digest `fd486ba3d5e1e12f6c7e3750eb740aa0ccbf00f7e0b1a9a6d5596273088d193c`, the README's |
| `card-year check`, `card-year compare --epochs all` on that run | 0 violations; equal at all 32 epochs |
| `card-year run --world year --dir …` | digest `4f32e07e6f866edc9e0ec0c2e7a9d6a91f726f7eab20d75e895f5bb7fe63335c`, the one in `RESULTS.md`; 182 seconds |

So the digests of January and of the year are the same on a second machine and a second kernel. The year under `--kill-seed 7` and the card year's test suite were started here and did not finish before the stop.

Everything below this line is what agents reported or left behind. The coordinator did not rerun it.

## Finished and handed back, not inspected

| Lane | Branch, head | What it is |
|---|---|---|
| cite-regz | report only, `out/cite-regz/` | Every Regulation Z citation in rules versions 1 to 3 checked at eCFR: 42 citations, 34 supported, 7 where the rules claim more than the clause, 1 contradicted, 8 obligations missing |
| cite-other | report only, `out/cite-other/` | Every other citation, the source registry and the five decision drafts: 50 supported, 5 claim more, 6 contradicted, 1 not found, 1 could not be opened |
| sk-front-of-path | `claude/sk-front-of-path` `463002b` | Decision draft: how deep to model card, terminal and checkout |
| sk-wire-edge | `claude/sk-wire-edge` `453bcc7` | Decision draft: the card year's records against ISO 20022 and ISO 8583 |
| sk-tokens-vcn | `claude/sk-tokens-vcn` `d3dcc9c` | Decision draft: tokens and virtual card numbers |
| sk-mid-year-rule | `claude/sk-mid-year-rule` `9c153bb` | Provisional rules text: design, 63 requirement lines, 40 examples |
| sk-interest | `claude/sk-interest` `c81e1c9` | Provisional rules text: design, 65 requirement lines, 47 examples |
| sk-disputes | `claude/sk-disputes` `07c2ef0` | Provisional rules text: design, 80 requirement lines, examples |
| sk-stand-in | `claude/sk-stand-in` `658499a` | Provisional rules text: design, 87 requirement lines, 45 examples |
| sk-approval-life | `claude/sk-approval-life` `2495dcf` | Provisional rules text: design, 118 requirement lines, 52 examples |

The five rules texts are built on each decision draft's recommended option. Julian has not ruled on any of them. Each has `REPORT.md` and `FOR-INSPECTOR.md` under `out/sk-<area>/`, with the provisional answers and the forks the author settled.

Blind readers finished for the mid-year rule (two), interest (two) and disputes (one): `out/sk-<area>/blind-reader-*.md`. Their findings are not folded into the texts.

## Stopped in the middle

A head marked WIP is a snapshot of an agent's uncommitted work, taken at the stop. It was not built or tested as it stands.

| Lane | Branch, head | State |
|---|---|---|
| oracle-year | `claude/oracle-year` `2577401` WIP | Card-year line merged in by the agent; more in work |
| fix-export | `claude/fix-export` `8f8c95c` WIP | In work |
| fix-files | `claude/fix-files` `83c3ed1` WIP | In work |
| fix-life | `claude/fix-life` `7207b38` | Two commits by the agent; its full test run was killed at the stop |
| io-errors | `claude/io-errors` `58853de` WIP | In work |
| prop-first-commit | `claude/prop-first-commit` `27c2523` WIP | Code for the repair of B-072 in work; engine proposal, for Julian to rule on |
| prop-tickdirty | `claude/prop-tickdirty` `b80ec5c` WIP | One commit and document changes; engine proposal |
| a6-oracle | `claude/a6-oracle` `237f4ec` | Two commits on the Rust oracle for the late fee; unfinished |
| rules-cite-fixes | `claude/rules-cite-fixes` `b7313a4` | One commit of corrections from the two audits; unfinished, and the list of behaviour questions for Julian was not written |

Stopped with no result: the inspections of `prop-restore` and `prop-sinks` (cut off a second time; their scratch worktrees held planted defects and were not pushed); six red teams (`out/rt-*` holds their tools and logs, no reports, and none had reported a break); the cold read of the design against the HLD; the inspectors of the five rules texts; the blind models of the rules texts (`out/sk-<area>/model-a`, `model-b`: unscored drafts).

Never started: the finishers for kills-v2, barriers-v2, attacks-v2 and sim-v2; the late-fee pipeline; the integration of the landing queue; the full gate of `AGENTS.md` on this machine.

## What to look at first

1. **The late-fee cap.** The Regulation Z audit says the rules text of version 3 misstates what 12 CFR 1026.52(b) caps late fees at. Nobody has confirmed the auditor's reading or what is in force after the court case on the 2024 rule.
2. **Approval life.** The second audit reads the public Mastercard rules (2.8, 2.9) as saying that a posted part does not renew a hold. The rules author took that reading, against the decision draft. Both read the manual through a summarising reader.
3. **Disputes.** 12 CFR 1026.13(e)(1): a dispute resolved for the cardholder also credits related charges, here the late fee. The author read the clause at eCFR and carried it.
4. **Interest.** Both blind readers found the same contradiction: after a late statement cut, one line counts 50 days and another 52.
5. **Numbers that collide between the provisional texts.** Response code 5 (stand-in and mid-year rule), rules version 4 (interest, disputes, mid-year rule and approval life all take it), record kind 6, and requirement ids. They were written side by side and must be renumbered when one lands.

## To go on

`RULES.md`, `LANES.md` and `briefs/` here are what the agents were given; paths in them are from the cloud workspace (`/home/claude/nc/…`). For a lane, give a new agent its branch, its `out/<lane>/` folder and the brief for its role. The landing order of the morning's handover still stands: oracle-year, fix-export, fix-files, fix-life, then kills-v2, barriers-v2, attacks-v2, io-errors.

Two things about running many agents this way: the session allowed at most 32 at once, and at that number, on two cores, its worker process restarted once and cut every agent off mid-step.
