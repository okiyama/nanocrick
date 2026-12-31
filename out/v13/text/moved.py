"""Base 8836746e, cc/v13-text and the joined line: which ids moved, which are double, whose bounds differ. python3 moved.py [rev of the joined line]"""
import collections, difflib, re, subprocess, sys
W = '/home/julian/Projects/nanocrick-v13-text'
OFF = {'ENGINE-OPS': 32, 'ENGINE-TICK': 22, 'ENGINE-SETTLE': 22, 'ENGINE-RUN': 43, 'PROOF': 133, 'WORLD': 126}


def git(*a): return subprocess.run(['git', '-C', W, *a], capture_output=True, text=True, check=True).stdout


def table(rev):
    return {m[1]: m[2] for p in git('ls-tree', '-r', '--name-only', rev, 'docs/intent/gym/card-year').split() if p.endswith('-specs.md')
            for m in re.finditer(r'^- \[.\] \*\*NC-GYM-CARD-([A-Z-]+-\d+)\*\* — (.*)$', git('show', f'{rev}:{p}'), re.M)}


def like(x, y): return difflib.SequenceMatcher(None, x.split(), y.split(), autojunk=False).ratio() if x and y else 0


def bound(s): return (re.search(r'(?:`R`|rules version[^,]{0,20}?) is ([^,]{1,60}),', s) or [0, '-'])[1]


base, mine, line = table('8836746e'), table('cc/v13-text'), table(sys.argv[1] if sys.argv[1:] else '19c16cfe')
there, moved = {}, collections.defaultdict(list)
for i, text in base.items():
    area, n = i.rsplit('-', 1)
    j = f'{area}-{int(n) + OFF.get(area, 0):03d}'
    there[i] = j if like(text, line.get(j)) > like(text, line.get(i)) else i
    if there[i] != i:
        moved[area].append(int(n))
for area, ns in moved.items():
    print('moved', area, min(ns), 'to', max(ns), '+', OFF[area], len(ns), 'lines; not judged so:', *sorted(set(range(min(ns), max(ns) + 1)) - set(ns)))
changed = [i for i in base if mine[i] != base[i]]
print(len(changed), 'changed by version 13;', sum(there[i] != i for i in changed), 'of them moved;',
      sum(line.get(there[i]) != base[i] for i in changed), 'changed on the joined line too')
new = [i for i in mine if i not in base]
print(len(new), 'new ids of version 13, double:', *sorted(i for i in new if i in line))
for i in changed:
    if re.search('to 12|12 or lower', mine[i]) and not re.search('to 12|12 or lower', base[i]):
        t = line.get(there[i], '')
        print(i, there[i] if there[i] != i else '', '| mine', bound(mine[i]), '| joined line', bound(t), '' if t == base[i] else '| text differs')
