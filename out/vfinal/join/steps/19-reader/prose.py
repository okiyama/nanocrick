"""Paragraphs, table rows and example lines of every .md under docs/intent/gym/card-year that both sides of the merge changed:
a line of a parent that is neither in the merge nor in the common base as it was, and lines that stand twice.   python3 prose.py <clone>"""
import subprocess, sys, collections, difflib
R = sys.argv[1]; D = 'docs/intent/gym/card-year'
sh = lambda *a: subprocess.run(['git', '-C', R, *a], capture_output=True, text=True).stdout
O, T, N = '7d935085', '9c187223', '495191fe'
B = sh('merge-base', O, T).strip()
fs = [f for f in sh('ls-tree', '-r', '--name-only', N, D).split() if f.endswith('.md')]
tot = collections.Counter()
for f in fs:
    b, o, t, n = (collections.Counter(l for l in sh('show', '%s:%s' % (v, f)).split('\n') if l.strip() and not l.startswith('- [')) for v in (B, O, T, N))
    lost_o = [l for l in o if l not in n]; add_t = [l for l in t if l not in b]
    lost_t = [l for l in add_t if l not in n]; neither = [l for l in n if l not in o and l not in t]
    twice = [l for l in n if n[l] > max(o[l], t[l], 1) and len(l) > 60]
    tot.update(files=1, lost_line=len(lost_o), lost_text=len(lost_t), new=len(neither), twice=len(twice))
    if lost_o or lost_t or twice:
        print('##', f, 'line lost/changed', len(lost_o), 'text lost/changed', len(lost_t), 'in neither', len(neither), 'twice', len(twice))
        for l in lost_o + lost_t:
            m = difflib.get_close_matches(l, neither + (list(t) if l in lost_o else list(o)), 1, .55) if len(l) < 4000 else [1]
            if not m: print('   NO HEIR', 'line' if l in lost_o else 'text', l[:300])
        for l in twice: print('   TWICE', l[:160])
print(dict(tot))
