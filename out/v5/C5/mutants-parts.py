#!/usr/bin/env python3
"""mutants-parts.py LIST PARTS OUTDIR : cuts gym/card-year/mutants/mutants.txt into PARTS lists of whole entries, in the
order of the list, each with the list's heading comment. Writes OUTDIR/part-<k>.txt and OUTDIR/part-<k>.ids, and fails
unless the parts together hold every entry of the list once and in its order."""
import sys, re, os
path, parts, out = sys.argv[1], int(sys.argv[2]), sys.argv[3]
text = open(path).read()
blocks = text.rstrip('\n').split('\n\n')
is_entry = lambda b: sum(1 for l in b.split('\n') if l.startswith('mutant ')) == 1
first = next(i for i, b in enumerate(blocks) if is_entry(b))
head, entries = blocks[:first], blocks[first:]
assert all(is_entry(b) for b in entries), 'a block after the heading is no single entry'
assert '\n\n'.join(head + entries) + '\n' == text, 'the list is not its blocks joined'
ids = [re.search(r'^mutant (\S+)$', b, re.M).group(1) for b in entries]
assert len(set(ids)) == len(ids)
os.makedirs(out, exist_ok=True)
size = -(-len(entries) // parts)
seen = []
for k in range(parts):
    chunk = entries[k * size:(k + 1) * size]
    open(f'{out}/part-{k + 1}.txt', 'w').write('\n\n'.join(head + chunk) + '\n')
    open(f'{out}/part-{k + 1}.ids', 'w').write(''.join(i + '\n' for i in ids[k * size:(k + 1) * size]))
    seen += ids[k * size:(k + 1) * size]
assert seen == ids
print(f'{len(ids)} mutants in {parts} parts of at most {size}')
