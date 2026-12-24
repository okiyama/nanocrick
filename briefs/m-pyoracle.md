# A third, independent model of the card year, in Python

## Why

The card year (`gym/card-year` in the repository `nanocrick`) is a seeded, synthetic year of US credit card
accounts run through a payment pipeline. Its main evidence of correctness is that a second program, the *oracle*,
written from the rules text alone, predicts every byte the pipeline writes. Both programs are in Rust, and both
were written by agents of one model family from one text. You write a **third** model, in Python, from the same
text, without ever seeing either program's source. Where you agree with the pipeline byte for byte, the
agreement is stronger evidence than before. Where you do not, exactly one of three things is true, and finding
out which is the point of your work: you have a bug; the text admits two readings; or the pipeline (and the
Rust oracle with it) departs from the text.

Nobody can answer questions this morning. Decide, and write down what you decided.

## What you may read, and what you may not

The checkout is `~/projects/nanocrick-card-year` (read-only for you).

**May read:** `docs/intent/gym/card-year/card-year-design.md`; `docs/intent/gym/card-year/rules/rules-design.md`
and `rules-specs.md` (the rules: these are your specification); `docs/intent/gym/card-year/proof/proof-design.md`
§3 (the digest) and §9 (what the oracle answers and what is compared); `docs/intent/gym/card-year/world/world-design.md`
only for the format of the manifest and of `ingress.bin`; `docs/intent/core/abi/abi-design.md` for the 128-byte
record and its CRC, and `docs/intent/core/state/state-design.md` only for the format of `savepoint export`;
`gym/card-year/README.md`.

**May not read, ever:** anything under `gym/card-year/src/`, `gym/card-year/oracle/`, `gym/card-year/tests/`,
`gym/card-year/mutants/`, `gym/card-year/fixtures/`, anything under `crates/` or `conformance/`, the file
`gym/card-year/BREAKS.md`, anything under `~/projects/card-year-run/` except this brief, the `tools/now.sh`
clock and your own directory. Another agent writes a second Python model next to yours: never open its directory.
If you catch yourself having read a forbidden file, say so in your report.

**May run:** the release binary `~/projects/card-year-run/redteam/bin/card-year` (run it without arguments for the
usage). `run --fixture NAME --dir D` or `run --world slice|payments|year --dir D` writes a run directory with the
manifest, `ingress.bin`, the egress and dead-letter files and the savepoint images; `run ... --keep-images all`
keeps the image of every epoch (never do that for `--world year`: 367 images of 132 MB); `export DIR --out FILE`
writes the export of the last image; `mutate` makes damaged streams; `generate` writes a stream without running
it. You may read every file these commands write: they are the data your model is compared with. You may not use
the commands `compare`, `check` or `report` to learn what the right answer is before your own program has
produced its answer for that stream; afterwards they are fair game for finding where a difference lies.

## What you build

`<your directory>/oracle.py` (Python 3.12, standard library only, integers only, no floats): reads a run
directory's manifest and `ingress.bin` and nothing else, and writes what the rules say the result is:

    oracle.py RUN_DIR --out OUT_DIR [--epochs last|all|LIST]

into `OUT_DIR`: `egress.bin`, `dlq.bin`, `export-<epoch>.bin` for each asked epoch, and on stdout their SHA-256
and the digest of proof-design §3 for the last epoch. Beside it `compare.sh RUN_DIR OUT_DIR`, which says for each
file whether it equals the pipeline's and, if not, the offset of the first differing byte, the slot or record it
lies in and the field by the rules' layout.

## How you work (the order matters)

1. Read the rules. **Before you look at any output of the pipeline**, write `FORKS.md`: every place where the
   text admits two readings or leaves a case undefined, with both readings and the one you implement.
2. Implement rules version 1, then version 2 (payments).
3. Compare, smallest stream first: the fixtures (`--fixture short`, `golden`, `hostile`, `hostile-short`,
   `payments`, `hostile-payments`, `calendar`; the usage and README name them), then `--world slice` (January,
   every epoch), then `--world payments`, then `--world year` (last epoch; it is 766,032 records and a 132 MB
   table, so mind Python's speed), then streams you damage with `mutate` (many kinds, many seeds).
4. **For every difference**, before you change a line: find the first differing byte, name its field, re-read
   the rule, and write an entry in `DISAGREEMENTS.md`: the rule (section and requirement id), your reading, what
   the pipeline wrote, and your verdict: *my bug* (the text is clear and I misread or mistyped), *two readings*
   (the text allows both; say which sentence would have to change to exclude one), or *pipeline departs from the
   text* (quote the sentence). Change your program only for *my bug*. Never make your program agree with the
   pipeline without a sentence of the rules that requires it: an agreement reached that way is worth nothing.

## Limits

Your directory is the only place you write (`~/projects/card-year-run/pyoracle-<a or b>/`, run directories
included; stay under 4 GB and delete run directories you no longer need). Nothing under `/mnt/c`, nothing in
`/tmp`, no cargo, no git command that changes anything, no sudo. At most two processes at a time. This machine's
clocks run fast: read the time with `~/projects/card-year-run/tools/now.sh`. Synthetic data only.

## What you hand back

By the time your dispatch names: a reply of at most 300 words. First a table: stream, files compared, equal or
first difference. Then the count of entries in `DISAGREEMENTS.md` by verdict, and the *two readings* and
*pipeline departs* entries in one line each. Then what you did not get to. `oracle.py`, `FORKS.md`,
`DISAGREEMENTS.md` and `compare.sh` stay in your directory.
