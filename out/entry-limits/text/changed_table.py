"""Turns the output of shared_edits.py list into the table of FOR-INSPECTOR.md."""
import difflib, re, sys
t = open(sys.argv[1]).read()
last = None
for i, mark, a, b in re.findall(r'^NC-GYM-CARD-(\S+) \[(.)\]\n  - (.*)\n  \+ (.*)$', t, re.M):
    leaf = {'RULES-TOKEN': 'rules/tokens-specs.md', 'RULES-LIMIT': 'rules/mid-year-rule-specs.md', 'RULES-STANDIN': 'rules/stand-in-specs.md', 'RULES-FRONT': 'rules/front-of-path-specs.md', 'RULES': 'rules/rules-specs.md', 'ENGINE': 'engine/engine-specs.md', 'WORLD': 'world/world-specs.md', 'PROOF': 'proof/proof-specs.md'}
    f = leaf.get('-'.join(i.split('-')[:2])) or leaf[i.split('-')[0]]
    if f != last:
        print('\n### %s\n\n| Line | Marker | Before | After |\n|---|---|---|---|' % f)
        last = f
    x, y = a.split(' '), b.split(' ')
    bef, aft = [], []
    for op, p, q, r, s in difflib.SequenceMatcher(None, x, y, autojunk=False).get_opcodes():
        if op != 'equal':
            lo, hi = 1 if p else 0, 1
            bef.append(' '.join(x[max(0, p - 1):q + 1])); aft.append(' '.join(y[max(0, r - 1):s + 1]))
    print('| %s | [%s] | %s | %s |' % (i, mark, ' ... '.join(bef), ' ... '.join(aft)))
