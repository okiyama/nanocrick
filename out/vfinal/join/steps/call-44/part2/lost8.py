"""Point 8 of call 44: what the merge 495191fe did with requirement lines that its parents changed.

usage: lost8.py CLONE [HEAD_REV]

For every requirement line (an id that is in the merge base, in both parents and in the merge) the
words of the base B, of the line's side P1 (the first parent), of the text's side P2 (the second
parent, the renumbered text of version 19) and of the merge M are compared:

  class BOTH   P1 != B and P2 != B   both sides changed the line
  class TEXT   P1 == B and P2 != B   the text alone changed it
  class LINE   P1 != B and P2 == B   the line alone changed it

For each changed side the words it put in (insertions and replacements against B, as runs of words)
and the words it took out are formed. A run that a side put in and that M does not hold, or a run
that a side took out and that M still holds in the place where B had it, is printed with the class. A run that is only a list of versions
or of sections is left out when the merge names every number of it (a range counted whole).
A line of class TEXT with M == P1 is the fresh reader's class (`19-reader/lost43.py`).

Nothing is judged here: the list is read by hand. With HEAD_REV, the line as it stands there is
printed beside each entry, and entries whose lost run is there again are marked `back`.
"""
import subprocess, re, sys, difflib, collections

R = sys.argv[1]
HEAD = sys.argv[2] if len(sys.argv) > 2 else None
M = '495191fe'
D = 'docs/intent/gym/card-year'


def sh(*a):
    return subprocess.run(['git', '-C', R, *a], capture_output=True, text=True, check=True).stdout


PAT = re.compile(r'^- \[([ xD])\] \*\*(NC-GYM-CARD[A-Z0-9-]*-\d+)\*\* — (.*)$')


def lines(rev):
    d = collections.OrderedDict()
    for f in sh('ls-tree', '-r', '--name-only', rev, D).split('\n'):
        if f.endswith('.md'):
            for l in sh('show', f'{rev}:{f}').split('\n'):
                m = PAT.match(l)
                if m:
                    d.setdefault(m[2], (m[1], m[3], f))
    return d


P1, P2 = sh('rev-parse', M + '^1').strip(), sh('rev-parse', M + '^2').strip()
B = sh('merge-base', P1, P2).strip()
b, p1, p2, m = lines(B), lines(P1), lines(P2), lines(M)
h = lines(HEAD) if HEAD else None


def runs(a, c):
    """(put in, taken out) of c against a, as lists of runs of words, each with words of context"""
    a, c = a.split(), c.split()
    put, out = [], []
    for t, x, y, u, v in difflib.SequenceMatcher(None, a, c, False).get_opcodes():
        if t in ('insert', 'replace'):
            put.append(' '.join(c[u:v]))
        if t in ('delete', 'replace'):
            out.append((' '.join(a[x:y]), ' '.join(a[max(0, x - 3):y + 3])))
    return put, out


def norm(s):
    return ' '.join(s.split())


LIST = re.compile(r'^(`R` |§|that is none of |hold the numbers )?[\d§., ]*((and|or) [\d§.]+)?( other than 8 and 15| and no other\.)?[.,)]*$')


def named(text):
    """the numbers a text names, a range `a to b` counted with all between"""
    t = re.sub(r'[`,.;:()]', ' ', text.replace('§', ' '))
    got = set()
    for a, c in re.findall(r'(\d+) to (\d+)', t):
        if int(c) - int(a) < 64:
            got.update(range(int(a), int(c) + 1))
    t2 = re.sub(r'(\d+) \d+(?= |$)', lambda k: k.group(0), t)
    for w in t.split():
        if re.fullmatch(r'\d+(\.\d+)?', w):
            got.add(float(w) if '.' in w else int(w))
    return got


def only_a_list(r, tm):
    """a run that is a list of versions or sections, all of whose numbers the merge names"""
    if not LIST.match(r) or r.startswith('to '):
        return False
    return named(r) <= named(tm)


count = collections.Counter()
rows = []
for i in b:
    if i not in p1 or i not in p2 or i not in m:
        continue
    tb, t1, t2, tm = b[i][1], p1[i][1], p2[i][1], m[i][1]
    c1, c2 = t1 != tb, t2 != tb
    if not (c1 or c2):
        continue
    cls = 'BOTH' if c1 and c2 else ('TEXT' if c2 else 'LINE')
    count[cls] += 1
    found = []
    for side, ts in (('line', t1), ('text', t2)):
        if ts == tb:
            continue
        put, out = runs(tb, ts)
        for r in put:
            if norm(r) not in norm(tm) and not only_a_list(r, tm):
                found.append((side, 'put in, not in the merge', r))
        for r, ctx in out:
            if norm(ctx) in norm(tm):
                found.append((side, 'taken out, still in the merge', r))
    if found:
        count[cls + ' listed'] += 1
        if cls == 'TEXT' and tm == t1:
            count['TEXT listed, merge as the line (the reader\'s class)'] += 1
        rows.append((cls, i, found, tm == t1, tm == t2))

print('base', B[:8], 'line', P1[:8], 'text', P2[:8], 'merge', M)
print('ids in all four:', len([i for i in b if i in p1 and i in p2 and i in m]))
for k in sorted(count):
    print(f'{k}: {count[k]}')
print()
for cls, i, found, as1, as2 in rows:
    short = i.replace('NC-GYM-CARD-', '')
    print(f'## {short} [{cls}] file {m[i][2].split("/")[-1]}' + (' merge==line' if as1 else '') + (' merge==text' if as2 else ''))
    for side, what, r in found:
        back = ''
        if h is not None and i in h:
            inh = norm(r) in norm(h[i][1])
            if what.startswith('put') and inh:
                back = '  [back at head]'
            if what.startswith('taken') and not inh:
                back = '  [gone at head]'
        print(f'   {side}: {what}: «{r[:300]}»{back}')
    if '-w' in sys.argv:
        print('   M :', m[i][1][:150])
    if '-v' in sys.argv:
        print('   B :', b[i][1]); print('   P1:', p1[i][1]); print('   P2:', p2[i][1]); print('   M :', m[i][1])
    print()
