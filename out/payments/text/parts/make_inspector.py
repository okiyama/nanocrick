"""Fills inspector.tpl. python3 make_inspector.py <scratch dir>"""
import ast, collections, os, re, subprocess, sys
H = os.path.dirname(os.path.abspath(__file__)); T = sys.argv[1]
W = '/home/julian/Projects/nanocrick-pay-text'
read = lambda n: open(os.path.join(T, n), encoding='utf-8').read()
ev, st, n, states = collections.Counter(), collections.Counter(), 0, 0
for f in ('r_eq.txt', 'r_eq2.txt'):
    s = read(f)
    last = re.findall(r'^(\d+) (\d+) (\d+)$', s, re.M)[-1]
    assert last[2] == '0', f
    n, states = n + int(last[0]), states + int(last[1])
    ev.update(ast.literal_eval(re.search(r'^events (.*)$', s, re.M)[1])); st.update(ast.literal_eval(re.search(r'^streams (.*)$', s, re.M)[1]))
rows = ['| Event | Times | Streams |', '|---|---|---|'] + [f'| {k} | {v:,} | {st[k]:,} |' for k, v in sorted(ev.items()) if v]
c = collections.Counter(); bad = 0
for f in ('r_cmp1.txt', 'r_cmp2.txt'):
    s = read(f); m = re.search(r'(\d+) streams; (\d+) differences; (\d+) violations', s)
    c['streams'] += int(m[1]); bad += int(m[2]) + int(m[3])
    c.update({k: int(v) for k, v in re.findall(r'^([\w ]+): (\d+)$', s, re.M)})
assert not bad
ex = re.findall(r'equal (\d+) of (\d+) values (\d+)', read('r_examples.txt')); assert ex[0] == ex[1] and ex[0][0] == ex[0][1]
mis = re.search(r'^(\d+) of (\d+) misreadings', read('r_mis2.txt'), re.M)
put = {
 'HEAD': subprocess.run(['git', '-C', W, 'rev-parse', '--short=8', 'HEAD'], capture_output=True, text=True).stdout.strip(),
 'EXAMPLES': f'{ex[0][0]} of {ex[0][1]} examples on both models, {int(ex[0][2]):,} hand-worked values each; 3,588 states equal to those without the returned payments',
 'RAISED': '1,214 numbers of the examples raised by one; 0 not noticed',
 'COMPARE': f"{c['streams']} streams on seeds 5000 on and 7000 on: 0 differences between the models, 0 violated invariants; {c['records']:,} records, {c['barriers']:,} barriers, a restart after every one of them in each model ({c['restarts']:,}); {c['returned']} returned payments; {c['payments refused']:,} refused payments; {c['states compared with the stream without the returned payments']:,} states compared for equality",
 'EQ': f'{n:,} aimed streams, {states:,} states: 0 differences',
 'SAME': '120 streams of versions up to 8 unchanged in the models; 5,153 tables of version 8 and 15 compared: 0 differences. 29 streams were left at the first payment above what was owed',
 'BOUND': '60 hostile streams, 0 over the bound; 100,000 after one returned payment and 150,000 after two, on a limit of 50,000',
 'MIS': 'MISROW', 'VECTORS': '128 vectors, 25,177 records, 0 differences, both models',
 'WORLD': 'without returns the 14,886 records of version 8 but for the addresses of payments; the set `returns`: 13,795 records, 397 payments, 154 returns; W24 holds; all ten floors reached, the least by 5 (too late) and 6 (held money that goes)',
 'ATTACKS': 'the ten new kinds and three of the old ones, four targets each, on eight accounts: only 79, 80 and 81 dead-letter anything; every other stray return or number is counted at its place',
 'PROSE': '63 equations, 55 examples named, 107 lines cited, 4 programs of design §13, 18 images, 53 mutant rows, 11 settings, 7 bounds, the five rows of design §7.3: 0 wrong. 216 numbers raised in the equations, 0 not noticed',
 'EVENTS': '\n'.join(rows), 'BOUNDS': subprocess.run([sys.executable, '-B', os.path.join(H, '..', 'shared_edits.py'), 'list'], capture_output=True, text=True).stdout.strip()}
put['MIS'] = open(os.path.join(H, 'misrow.txt')).read().strip()
s = open(os.path.join(H, 'inspector.tpl'), encoding='utf-8').read()
for k, v in put.items():
    assert s.count(f'@{k}@') == 1, k
    s = s.replace(f'@{k}@', v)
assert not re.search(r'@[A-Z]+@', s)
open(os.path.join(H, '..', 'FOR-INSPECTOR.md'), 'w', encoding='utf-8').write(s)
print(len(s.split('\n')), 'lines', mis and mis[0])
