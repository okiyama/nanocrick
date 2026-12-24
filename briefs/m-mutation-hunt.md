# Mutation hunt: which behaviour of the card year does no test hold?

## Why

The card year (`gym/card-year` in the repository `nanocrick`: a seeded, synthetic year of US credit card
accounts on a small stream engine) has about 2,270 tests and nine attack suites. Last night's worst finding was
tests and suites that could not fail. A list of 52 planted defects exists (`gym/card-year/mutants/mutants.txt`,
run by `card-year attack mutants`); every one of them is killed by the test it names. That list is a sample
chosen by the people who wrote the tests. You are the other half: you plant defects **they did not think of**,
in the part your dispatch names, and find the ones that survive. A surviving defect is a behaviour that nothing
holds. Nobody can answer questions; decide and write down what you decided.

## Where you work

- Make your own copy of the head: `mkdir -p ~/projects/card-year-run/mutants/<your id> && cd ~/projects/nanocrick-card-year && git archive cc/card-year | tar -x -C ~/projects/card-year-run/mutants/<your id>`.
  Edit, build and test only there. Never in a worktree under `~/projects/nanocrick*`, never under `/mnt/c`,
  nothing in `/tmp`, no git command that changes anything, no sudo.
- `export CARGO_BUILD_JOBS=3 CARGO_PROFILE_DEV_DEBUG=0;` before every cargo command; one cargo command at a
  time. The machine is shared by thirty agents. Durations from `/proc/uptime`; the time of day from
  `~/projects/card-year-run/tools/now.sh` (this machine's clocks run fast and step back: before a test run
  whose result you record, `rm -rf target/*/.fingerprint/nc-gym-card-*`, or cargo may run a stale binary and
  report a defect as survived that it never compiled).
- When you are done, delete your copy's `target/` (several GB) and say so.

## Read first

`gym/card-year/README.md`; the design of your part under `docs/intent/gym/card-year/` (your dispatch names the
sections) and its requirement lines; the source files of your part; `gym/card-year/mutants/mutants.txt` (so
that you do not repeat the 52); which test targets exist (`ls gym/card-year/tests`, and the unit tests inside
`src/`).

## The loop

1. **Baseline.** Build once and run the test targets of your part unchanged; they must pass. Note the time.
2. **Plant one defect** in a source file of your part: a change of one or a few lines that makes the program
   do something the requirement lines forbid. Good defects are the ones a tired programmer makes: `<` for `<=`
   at a limit or a cut-off; a day or a cycle off by one; the wrong one of two neighbouring fields; a branch
   that never runs; two steps in the other order; a sum that saturates where the rules say it wraps, or
   wraps where they say it cannot; a narrowing cast; a check dropped on one of two paths; a refusal that still
   changes a file; a count that starts at 1; an error swallowed. Not: a defect that cannot compile, one that
   changes nothing observable, or one that breaks everything at once (the first test kills it and you learn
   nothing).
3. **Run what should catch it**, cheapest first: the unit tests of the module (`cargo test -p nc-gym-card --lib <module path>`),
   then the integration target or targets of the part (`cargo test -p nc-gym-card --test <target>`), then the
   targets of the attack suites that claim the behaviour (`proof-compare`, `proof-check`, `proof-matrix`, ...).
   The first failing test **kills** the defect: record its name and go on. Remove the defect (keep a patch
   file of each one in `patches/`).
4. **Survivors.** A defect that passed everything in step 3 is a candidate. Keep its patch. When you have a few,
   apply them **all together** and run the whole package once (`cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast`,
   which takes fifteen minutes or more on this machine; do this at most twice). If everything passes, all of
   them survive the whole gate. If something fails, find out which of them it killed.
5. For every survivor write down: the patch; what the program now does wrong, with an input that shows it (a
   stream, a command line, a run directory state); which requirement line says otherwise (the id), or that
   **no line says it** (that is a second finding, about the design); and the test that should exist, in one
   sentence.

Aim for thirty defects or more in your part, spread over its files, weighted toward the lines where money, a
date, a limit, a refusal or a count is decided.

## What you hand back

By the time your dispatch names: a file `~/projects/card-year-run/reports/m-mutants-<your id>.md` with a table
of every defect (file and line, the change in a few words, killed by which test, or SURVIVED and at which
stage) and a section per survivor as in step 5; your patches stay in your directory. A reply of at most 200
words: defects planted, killed, survived; each survivor in one line; what you did not get to.
