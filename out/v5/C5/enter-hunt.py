#!/usr/bin/env python3
"""enter-hunt.py CLONE FIXCOMMIT : puts the fifteen entries of the break hunt (B-112 to B-126, drafts in
~/projects/cy-scratch/c5.zBDt/hunt/entries-*.md) before *Surviving mutants* of CLONE/gym/card-year/BREAKS.md and names the
open ones in *Open breaks* of README.md."""
import sys, os, re
clone, fix = sys.argv[1], sys.argv[2]
H = os.path.expanduser('~/projects/cy-scratch/c5.zBDt/hunt/')
parts = [open(H + n).read().strip('\n') for n in ('entries-engine-1.md', 'entries-engine-2.md', 'entries-cy.md', 'entries-engine-3.md')]
text = '\n\n'.join(parts) + '\n\n'
ids = re.findall(r'^## (B-\d+) ', text, re.M)
assert ids == ['B-%d' % n for n in range(112, 127)], ids
assert text.count('FIXCOMMIT') == 1
text = text.replace('FIXCOMMIT', fix)
p = clone + '/gym/card-year/BREAKS.md'
s = open(p).read()
mark = '## Surviving mutants\n'
assert s.count(mark) == 1 and 'B-112' not in s
open(p, 'w').write(s.replace(mark, text + mark))

p = clone + '/gym/card-year/README.md'
s = open(p).read()
def sub(old, new):
    global s
    assert s.count(old) == 1, old
    s = s.replace(old, new)
sub('''- **B-037**: a wrong count of one kind in a manifest, under a recomputed identity, passes `check-stream`.
''', '''- **B-037**: a wrong count of one kind in a manifest, under a recomputed identity, passes `check-stream`.
- **B-121**: `compare --epochs all` and a kill run fail over a run directory whose `ingress.bin` is a symbolic link with a relative target.
- **B-122**: `check` compares the judged savepoint with the other savepoint file alone when a kept image of that file's epoch differs from it, and passes. No run leaves such a directory.
- **B-123, B-124**: a link that leads nowhere at the latest kept image, or a stray name in `images/` that reads as a number, ends `check` with exit 66 and no judgement.
''')
sub('''and one in the place of an output file `compare`. `run` refuses such files, and every command that reads `epochs.tsv` refuses one of that name.
''', '''and one in the place of an output file `compare`. So does one given to `check` as `--previous`, as the image or as `--manifest` (B-125). `run` refuses such files, and every command that reads `epochs.tsv` refuses one of that name.
''')
engine_last = re.search(r'^- \*\*B-047:.*\n', s, re.M).group(0)
sub(engine_last, engine_last + '''- **B-112, B-113, B-119**: in `nc-ingest`, which the card year does not use: one JSONL line of 20,000 nested brackets aborts it; a `transcode` that fails while it publishes has already replaced `--out`; and one flipped bit in a Parquet footer makes it panic, or drop rows with exit 0.
- **B-114, B-115, B-116, B-117, B-126**: in `nc-rust` called by hand, which the card year does not do: it reads nothing from a pipe and reports success; `savepoint export` writes through a link at `OUT.tmp` into a savepoint image; one path given for two of its files destroys one of them; memory that is refused aborts it without a stop line; and an export beside a run that commits can find no valid savepoint.
- **B-118**: after a loss of power the ingress sidecars can be gone while the savepoint that names their bytes survives, where they lie in another directory. Shown on a model of lost directory entries.
''')
open(p, 'w').write(s)
print('entered', len(ids), 'entries')
