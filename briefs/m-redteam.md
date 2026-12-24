# Red team: break the card year from the outside

You are one of about fifteen agents attacking a finished piece of software this morning. Each has one surface.
Your dispatch names yours and your id. Nobody can answer questions; decide and write down what you decided.

## The target

`card-year` is a command-line program in the repository `nanocrick` (Rust). It runs a seeded, synthetic year of
US credit card accounts through a payment pipeline on a small stream engine, and makes strong claims:

1. A run prints a digest (SHA-256 over the egress file, the dead-letter file and the export of the final state).
   The same stream always gives the same digest, in every topology, also when the process is killed any number
   of times and restarted (`--kill-seed`, or `kill -9` from outside followed by the same `run` command).
2. An independent oracle (`compare`) predicts every byte; the invariant checker (`check`) finds no violation on a
   generated stream.
3. A command that refuses its input changes no file, exits non-zero with a named code, and never prints a digest,
   "equal" or "violations 0" for data that is damaged or does not belong together.
4. No input makes it panic, hang or die of a signal: the rules define an outcome for every stream.

Read first, in this order: `~/projects/nanocrick-card-year/gym/card-year/README.md` (whole), then the titles and
status lines of `~/projects/nanocrick-card-year/gym/card-year/BREAKS.md` (`grep -n "^## B-\|^- Status" BREAKS.md`):
71 breaks are known. An **open** or **mitigated** known break is not news; a new variant of one is.
Designs, if you want to aim: `~/projects/nanocrick-card-year/docs/intent/gym/card-year/` (parent
`card-year-design.md`; `proof/proof-design.md` §2 commands and exit codes, §13.2 what was never attacked;
`rules/rules-design.md` §3 and §4 record and slot bytes; `world/world-design.md` parameters, manifest, mutations).
You may read the source (`gym/card-year/src/`) to find weak places.

## Rules of engagement

- The binary: `~/projects/card-year-run/redteam/bin/card-year` (release build of the head under attack). Do not
  build anything with cargo unless your dispatch says so.
- Your scratch: `~/projects/card-year-run/redteam/<your id>/`. Every run directory, script and file you make is
  there. Write nowhere else: not in the repository, not in another agent's directory, nothing under `/mnt/c`,
  nothing in `/tmp`. Never use sudo. Kill only processes you started, by their process ids.
- The repository and every worktree under `~/projects/nanocrick*` are read-only for you. No git command that
  changes anything.
- At most **two** processes of yours run at a time; start heavy loops with `nice -n 5`. Disk: stay under 3 GB and
  delete run directories you no longer need as you go. The year (`--world year`) makes about 250 MB per run
  directory and takes about a minute; never give it `--keep-images all`.
- Time: this machine's clocks run fast and jump. Read the time with `~/projects/card-year-run/tools/now.sh`
  (host clock). Your dispatch gives the time by which you hand back. Put `timeout` on anything that could hang.
- Synthetic data only. No real bank, network or brand names in anything you write.

## What counts

A **break** is one of: a command exits 0 and prints a digest, `equal` or `violations 0` for data that is wrong,
damaged or mismatched; one stream giving two digests; a killed or failed run that the same `run` command cannot
bring to the reference digest; a panic (exit 101), an abort, death by a signal or a hang where a refusal was due;
a refusal that changed or removed a file; pipeline and oracle disagreeing on any stream; an invariant violation on
a generated stream; a sentence in the README or the usage text that the program contradicts.

Report a break only if you reproduced it **twice from an empty directory**. Give the exact commands, shortest
first, with every seed and parameter, what you expected and what you saw (exit code, the lines printed). Then
shrink it: fewer records, fewer steps.

Things that held are results too: say what you tried and how often (counts), so that the claim can be called
attacked. Say plainly what you did not get to.

## What you hand back

1. A file `~/projects/card-year-run/reports/redteam-<your id>.md`: every attack tried (command or script, count,
   outcome), every break in the form above, and your scripts' paths.
2. A reply of at most 250 words: breaks first (one line each: what is wrong, the shortest command), then what
   held with counts, then what you did not try. No preamble.
