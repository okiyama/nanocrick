# Cold reader: every requirement id of the four card-year spec files, its marker, and whether any .rs/.sh/.toml
# file under gym/card-year cites it. Usage: python3 -I idcheck.py <worktree root>
import re, os, sys, collections
root = sys.argv[1]
ids = collections.OrderedDict()
for leaf in ['rules', 'engine', 'world', 'proof']:
    p = os.path.join(root, f'docs/intent/gym/card-year/{leaf}/{leaf}-specs.md')
    for line in open(p, encoding='utf-8'):
        m = re.match(r'- \[(.)\] \*\*(NC-GYM-CARD-[A-Z]+-(?:[A-Z]+-)?\d+)\*\*', line)
        if m:
            ids[m.group(2)] = (leaf, m.group(1))
print('requirement lines:', len(ids))
print('by leaf and marker:', dict(collections.Counter(ids.values())))
blob = []
for d, _, files in os.walk(os.path.join(root, 'gym/card-year')):
    for f in files:
        if f.endswith(('.rs', '.sh', '.toml')):
            blob.append(open(os.path.join(d, f), encoding='utf-8', errors='replace').read())
cited = set(re.findall(r'NC-GYM-CARD-[A-Z]+-(?:[A-Z]+-)?\d+', '\n'.join(blob)))
print('ids cited nowhere in gym/card-year:', [i for i in ids if i not in cited])
