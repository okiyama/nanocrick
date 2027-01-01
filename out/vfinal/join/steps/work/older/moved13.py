"""Base 8836746e, cc/v13-text and the joined line: which ids moved, which are double, whose bounds differ.
python3 moved.py [rev of the joined line]

Likeness finds the first and the last line of an area that moved. Between them every line moved with the others, also one whose
old number now has a sentence of version 6 that is more like it."""
import collections, difflib, re, subprocess, sys
W = '/tmp/claude-1000/s/932045526554/scratchpad/join/line13'
OFF = {'ENGINE-OPS': 32, 'ENGINE-TICK': 22, 'ENGINE-SETTLE': 22, 'ENGINE-RUN': 43, 'PROOF': 133, 'WORLD': 126}


def git(*a): return subprocess.run(['git', '-C', W, *a], capture_output=True, text=True, check=True).stdout


def table(rev):
    return {m[1]: m[2] for p in git('ls-tree', '-r', '--name-only', rev, 'docs/intent/gym/card-year').split() if p.endswith('-specs.md')
            for m in re.finditer(r'^- \[.\] \*\*NC-GYM-CARD-([A-Z-]+-\d+)\*\* — (.*)$', git('show', f'{rev}:{p}'), re.M)}


def like(x, y): return difflib.SequenceMatcher(None, x.split(), y.split(), autojunk=False).ratio() if x and y else 0


def bound(s): return (re.search(r'(?:`R`|rules version[^,]{0,20}?) is ([^,]{1,60}),', s) or [0, '-'])[1]


base, mine, line = table('8836746e'), table('e26ff640'), table(sys.argv[1] if sys.argv[1:] else '30b58cd5')
there, moved, numbers = {}, {}, collections.defaultdict(list)
for i in base:
    area, n = i.rsplit('-', 1)
    if area in OFF and like(base[i], line.get(f'{area}-{int(n) + OFF[area]:03d}')) > like(base[i], line.get(i)):
        numbers[area].append(int(n))
for area, ns in numbers.items():
    moved[area] = range(min(ns), max(ns) + 1)
for i in base:
    area, n = i.rsplit('-', 1)
    there[i] = f'{area}-{int(n) + OFF[area]:03d}' if int(n) in moved.get(area, ()) else i
for area, ns in moved.items():
    ids = [f'{area}-{n:03d}' for n in ns]
    print('moved', area, ns[0], 'to', ns[-1], '+', OFF[area], len(ns), 'lines; likeness decided otherwise:', *sorted(set(ns) - set(numbers[area])) or ['none'],
          '; not on the joined line:', *[i for i in ids if there[i] not in line] or ['none'])
changed = [i for i in base if mine[i] != base[i]]
print(len(changed), 'changed by version 13;', sum(there[i] != i for i in changed), 'of them moved;',
      sum(line.get(there[i]) != base[i] for i in changed), 'changed on the joined line too')
print('pairs:', *(f'{i} -> {there[i]}' for i in changed if there[i] != i), sep='\n  ')
new = [i for i in mine if i not in base]
cited = collections.defaultdict(list)
for i in new:
    for x in re.findall(r'(?:ENGINE-[A-Z]+|PROOF|WORLD)-\d+', mine[i]):
        if there.get(x, x) != x:
            cited[x].append(i)
print('moved ids that new lines cite:', *(f'{x} -> {there[x]}, in {" ".join(v)}' for x, v in sorted(cited.items())), sep='\n  ')
print(len(new), 'new ids of version 13, double:', *sorted(i for i in new if i in line))
for i in changed:
    if re.search('to 12|12 or lower', mine[i]) and not re.search('to 12|12 or lower', base[i]):
        t = line.get(there[i], '')
        print(i, there[i] if there[i] != i else '', '| mine', bound(mine[i]), '| joined line', bound(t), '' if t == base[i] else '| text differs')
