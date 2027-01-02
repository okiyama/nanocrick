#!/usr/bin/env python3
"""gen_tables.py CLONE: prints the table of the 74 lines and the table of my plants for INSPECT.md, from lines-notes.tsv (my
reading), the @spec comments of CLONE (which tests cite a line), plants-lines.txt, plants-desc.tsv and the results in plants/."""
import re, os, sys, collections
here = os.path.dirname(os.path.abspath(__file__)); clone = sys.argv[1]
tests = collections.defaultdict(list)
for root in ['src/world', 'tests']:
    for d, _, fs in os.walk(os.path.join(clone, 'gym/card-year', root)):
        for f in sorted(fs):
            if not f.endswith('.rs') or f == 'inspect.rs': continue
            L = open(os.path.join(d, f)).read().split('\n')
            for i, l in enumerate(L):
                if '@spec' not in l: continue
                ids = [int(x) for x in re.findall(r'NC-GYM-CARD-WORLD-(\d+)', l) if 465 <= int(x) <= 538]
                if not ids: continue
                istest, name = False, None
                for j in range(i + 1, min(i + 8, len(L))):
                    if '#[test]' in L[j]: istest = True
                    m = re.search(r'fn (\w+)', L[j])
                    if m: name = m.group(1); break
                if istest:
                    for x in ids: tests[x].append(name)
res = {}
for mode in ['named', 'whole']:
    p = os.path.join(here, 'plants', mode + '.tsv')
    if os.path.exists(p):
        for l in open(p).read().splitlines():
            f = l.split('\t'); res.setdefault(f[0], {})[mode] = (int(f[1]), int(f[2]), f[3].split() if len(f) > 3 else [])
plants_of = collections.defaultdict(list); lines_of = {}
for l in open(os.path.join(here, 'plants-lines.txt')).read().splitlines():
    f = l.split(); lines_of[f[0]] = f[1:]
    for x in f[1:]: plants_of[int(x)].append(f[0])
def state(p):
    r = res.get(p, {})
    if r.get('named', (0, 0))[1] > 0: return 'noticed'
    if 'whole' in r: return 'noticed (whole programs only)' if r['whole'][1] > 0 else 'NOT NOTICED'
    return 'not run' if 'named' not in r else 'not noticed by the tests that cite the line'
print('| Line | Clauses | Tests that cite it | How I know |'); print('|---|---|---|---|')
for l in open(os.path.join(here, 'lines-notes.tsv')).read().splitlines():
    n, clauses, read = l.split('\t'); n = int(n); t = tests[n]
    ts = ('`' + t[0] + '`' + (f' and {len(t)-1} more' if len(t) > 1 else '')) if t else 'none'
    pl = '; '.join(f'{p} {state(p)}' for p in plants_of[n])
    print(f'| {n} | {clauses} | {ts} | {read}' + (f'. Plants: {pl}' if pl else '. No plant of mine') + ' |')
print('\n@@PLANTS@@\n')
print('| Plant | File | The defect | Lines | Tests run | Result | Red tests |'); print('|---|---|---|---|---|---|---|')
for l in open(os.path.join(here, 'plants-desc.tsv')).read().splitlines():
    p, f, d = l.split('\t'); r = res.get(p, {})
    ran = ' + '.join(f"{r[m][0]} {m}" for m in ['named', 'whole'] if m in r) or '-'
    reds = []
    for m in ['named', 'whole']:
        for t in r.get(m, (0, 0, []))[2]:
            t = t.split(':')[-1]
            if t not in reds: reds.append(t)
    rt = ', '.join('`' + t + '`' for t in reds[:2]) + (f' and {len(reds)-2} more' if len(reds) > 2 else '')
    print(f"| {p} | `{f}` | {d} | {' '.join(lines_of.get(p, ['-']))} | {ran} | {state(p)} | {rt} |")
