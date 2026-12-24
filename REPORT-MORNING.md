# The card year: the morning of 24 December 2026

Written while the work runs, so that a cut-off leaves a true account. **State: 09:22 CST** (Windows host clock).
The night's report is `REPORT.md` in this folder; this page continues it.

## In short

You asked for the looser reading of `NC-CORE-RT-083` and for as much more as fits. The morning did three things.

1. **It attacked the landed third from outside**, with fifteen agents who had no part in building it, two models of
   the rules written blind in Python, and one reader of the engine's unsafe code. **No digest claim fell.** Eighteen
   other things did (B-072 to B-089, `gym/card-year/BREAKS.md`), one of them serious and in the engine.
2. **It is repairing them**, and is attacking what `proof-design.md` §13.2 lists as never attacked.
3. **It started the late fee** (rules version 3), and wrote decision drafts for five areas that are not built.

The worst finding, **B-072, is in the engine: both savepoints can be lost.** A process that is killed, or whose
last sync fails, just before the end of a commit, and that starts again, overwrites the only image that is safely
on the disk. If the power goes during that next commit, no valid savepoint is left. I reproduced it on the bare engine
(`repros/b072-both-images/`). It needs a loss of power as well as a kill, so `kill -9` alone does not show it.

## Where things are

| Branch | What it holds | On GitHub |
|---|---|---|
| `main` (ext4) | the night's result, `18e4c5e` | no, waits for you |
| `cc/card-year` | the ruling on `NC-CORE-RT-083`, the eighteen breaks, and what is merged below | yes |
| `cc/m-<name>` | one branch per piece of work of this morning | yes |

**Merged into `cc/card-year` so far:** nothing but documents (09:22).

## What held, with numbers

Nobody could make a finished run print a wrong digest by killing it, and nobody made the pipeline and a model of the
rules disagree.

- **The year equals the oracle at all 367 savepoints**, every slot, and both output files (mine, `morning/year-all.log`).
  The night had compared thirteen of the 367.
- **Kills from outside:** 716 `kill -9` over the year, and 5,295 over January, the short stream and the payments world in
  567 rounds. Every run ended in the right digest.
- **Two models in Python**, written by two agents who saw only the text of the rules: no difference from the pipeline in
  any stream compared, among them January at 32 savepoints, the year at its last savepoint and by root hash at all 367,
  and more than 2,000 random or damaged streams. 98 deliberate misreadings of the rules were tried on the models; 93 were exposed
  by the comparison.
- **Damage:** 18,350 single flipped bits in files of a run directory, 725 larger damages, 4,623 injected failures of a
  system call, 200 pairs of runs in one directory, 5,983 combinations of partition, batch and ring size: a right digest or a
  refusal, apart from the breaks listed.
- **Worlds:** 579 other seeds and parameter sets, 188 constructed payment cases, 112 constructed authorization cases, and
  about 6,000 mutated or random streams.

**The caveat:** the disk was overloaded, so most of these runs had `fsync` replaced by nothing. They speak about
process kills and wrong bytes, not about power.

## The eighteen breaks

| Break | What | Where | State |
|---|---|---|---|
| B-072 | Both savepoints lost after a kill and then a loss of power | engine | repair proposed, `cc/m-prop-first-commit` |
| B-073 | A kill run fails when it is repeated after its parent was killed | card year | being repaired |
| B-074 | A run prints a digest over files that changed while it was alive | card year | being repaired |
| B-075 | `export` takes an older epoch without a word when the newest image is damaged | card year | being repaired |
| B-076 | `export` destroys files that are not its own | card year | being repaired |
| B-077 to B-079 | Refused commands leave files; `--fresh` deletes what no run made; links and pipes in a run directory | card year | being repaired |
| B-080 to B-082 | Closed output says nothing; a refused thread panics (engine); too little memory aborts | both | being repaired |
| B-083, B-084 | A changed digit in the manifest is not noticed; `generate` writes over a finished run | card year | being repaired |
| B-085, B-089 | `check` says "violations 0" about less than it was given; `report summary` ignores `--account` | card year | being repaired |
| B-086, B-087 | A kill suite fails on a slow machine; a typing mistake deletes evidence | harness | being repaired |
| B-088 | Safe Rust reaches undefined behaviour through `StateTable` | engine | decision draft, `cc/m-prop-sound-table` |

## Engine proposals, for you to rule on

I changed no engine file on `cc/card-year`. Each proposal is a branch of its own with design, tests and code.

| Branch | Proposal | State at 09:22 |
|---|---|---|
| `cc/m-prop-first-commit` | B-072: a commit whose target file the store does not know goes through a temporary file and a rename | design inspected, tests being written |
| `cc/m-prop-restore` | B-012: refuse every image with epoch 0 | code done, being inspected |
| `cc/m-prop-sinks` | B-010, B-063: sync the directory of an output file, and refuse for good after a failed sync | code done, being inspected |
| `cc/m-prop-tickdirty` | B-047: the tick handler marks the pages it changed instead of the whole table | design done, tests being written |
| `cc/m-prop-sound-table` | B-088: what it would cost to make the table's API sound | decision draft only |

The tick proposal in figures: a commit of the year writes 32,219 pages today, 12,640 if only chunks with a changed hash
are written, and **1,027 if the handler marks what it changes**, with the same digest each time. On the quiet
machine the year took 75 seconds, 35 and 13 (one run each; later runs shared the machine).

## Decision drafts for areas that are not built

One page each, with options, a recommendation and questions to you, under
`docs/intent/gym/card-year/decisions/` on `cc/m-sk-stand-in`, `cc/m-sk-mid-year-rule`, `cc/m-sk-approval-life`,
`cc/m-sk-interest` and `cc/m-sk-disputes`. Nothing is built from them.

## Something you should know about your machine

- (One item about this machine is left out of the public copy.)
- **C: is losing space while we write**, although the virtual disk does not grow: from 88 to 65 GB in twenty minutes. It
  stopped when I stopped a benchmark that wrote 175 MB/s. Windows' shadow copies or its page file (20 GB) may be the cause; I
  could not tell which from here.
- Crash dumps of the engine's aborts are in `C:\Users\Julian\AppData\Local\Temp\wsl-crashes` (398 MB). Those named
  `card-year` come from my red team.
