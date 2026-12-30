"""mut.json (first examples that each misreading breaks) -> mutants.md. python3 make_mutants.py mut.json"""
import json, os, sys
H = os.path.dirname(os.path.abspath(__file__))
got = json.load(open(sys.argv[1]))
rows = ['| Mutant | Caught by |', '|---|---|']
for what, hits in got.items():
    assert hits, what
    by = f'P{hits[0]}, stopped and resumed, and `P5-aimed`' if 'at a restart' in what else f'P{hits[0]}'
    rows.append(f'| {what[0].upper()}{what[1:]} | {by} |')
open(H + '/mutants.md', 'w').write('\n'.join(rows) + '\n')
print(len(rows) - 2, 'mutants')
