"""Second look, blocking 1: is any row of the two tables passed over?  For every row of proof 19.7 and design 10: the
examples it names are looked up by my own reading of the cell, the named misreading is played over ALL examples with a
stream or a table, and then the cell is given an example that does not break it: rate_prose.finders has to say so."""
import sys, re; D = sys.argv[1]; sys.path.insert(0, D)
import rate_prose as rp, rate_check as rc, rate_examples as ex
low = lambda s: s[0].lower() + s[1:]
def raw(text, head):
    out = []
    for l in text[text.index(head):].split('\n')[2:]:
        if not l.startswith('|'): break
        out.append(l)
    return out
names = {w[0] for w in rc.W}; allx = [s.split(':')[0] for s in ex.sections()]
for doc, head in ((rp.PROOF19, '| Mutant | Caught by |'), (rp.DESIGN, '| Wrong program | What finds it |')):
    mine = raw(doc, head); theirs = rp.rows(doc, head); assert len(mine) == len(theirs); quiet = []; wrong = []; hits = {}
    for l, (what, by) in zip(mine, theirs):
        w = low(what); assert w in names, w
        first = re.findall(r'\bT\d+', by)[0]; aimed = 'aimed' in by
        assert rp.finders(w, by) == [] or wrong.append((w, rp.finders(w, by))) is None
        b = [e for e in allx if rp.broken(w, e)]; hits[w] = b
        no = next((e for e in allx if e not in b), None)
        if no and not rp.finders(w, re.sub(r'\bT\d+(-aimed)?', no, by, count=1)): quiet.append((w, no))
        if not rp.finders(w, by.replace('T', 'X')): quiet.append((w, 'no example named'))
        if not aimed and first not in b: wrong.append((w, first))
        print(f'{w}: names {re.findall(r"T[0-9]+(?:-aimed)?", by)}, broken by {len(b)}: {" ".join(b[:9])}', flush=True)
    print(head, len(mine), 'rows; named finder does not find:', wrong, '; a wrong finder is not noticed:', quiet, flush=True)
