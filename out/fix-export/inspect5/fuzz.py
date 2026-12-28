#!/usr/bin/env python3
"""Random trees of links, no mounts, no /proc: does an export with exit 0 change what a run directory reads?
The oracle reads each run through the system before and after. Usage: fuzz.py BIN TEMPLATE SCRATCH SEED COUNT"""
import os, random, shutil, subprocess, sys, collections
B, T, S, seed, count = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2]), os.path.abspath(sys.argv[3]), int(sys.argv[4]), int(sys.argv[5])
OWN = ['ingress.bin', 'ingress.manifest', 'sp.a', 'sp.b', 'egress.bin', 'dlq.bin', 'epochs.tsv', 'digest.txt']
def small(p):
    with open(p, 'rb') as f: return f.read(4096)
def view(run):
    seen = {}
    def walk(p, chain):
        try: st = os.stat(p)
        except OSError: return
        if os.path.isdir(p):
            k = (st.st_dev, st.st_ino)
            if chain.count(k) or len(chain) > 6 or len(seen) > 4000: return
            for n in sorted(os.listdir(p)): walk(p + '/' + n, chain + [k])
        elif os.path.isfile(p): seen[p] = small(p)
    for n in OWN: walk(run + '/' + n, [])
    for n in sorted(os.listdir(run)):
        if n in ('images', 'base', 'compare.tmp') or n.startswith('kill-'): walk(run + '/' + n, [])
    return seen
stat = collections.Counter()
for i in range(count):
    r = random.Random(f'{seed}/{i}')
    shutil.rmtree(S, ignore_errors=True); os.makedirs(S); os.chdir(S)
    runs = ['d', 'o', 'o/kill-7-1/killed']
    for x in runs:
        os.makedirs(os.path.dirname(x) or '.', exist_ok=True); shutil.copytree(T, x, copy_function=os.link); os.path.exists(x + '/command.lock') and os.unlink(x + '/command.lock')
    dirs = runs + ['o/kill-7-1', 'a', 'a/b', 'cold', 'cold/x']
    for x in dirs: os.makedirs(x, exist_ok=True)
    for x in ('d/images', 'o/images', 'd/base', 'd/kill-1-1'):
        if r.random() < .4: os.makedirs(x, exist_ok=True); dirs.append(x)
    for n, x in enumerate(dirs):
        if x not in runs or r.random() < .3: open(f'{x}/f{r.randrange(3)}', 'w').write(f'precious {n}')
    links = []
    for _ in range(r.randrange(3, 12)):
        at = r.choice(dirs); name = r.choice(['images', 'base', 'compare.tmp', 'kill-1-1', 'l0', 'l1', 'l2', 'f0', 'f1', 'f2', 'dlq.bin', 'digest.txt'])
        p = f'{at}/{name}'
        if os.path.lexists(p):
            if name in ('dlq.bin', 'digest.txt') and not os.path.islink(p): os.unlink(p)
            else: continue
        to = r.choice(dirs + links + [f'{r.choice(dirs)}/f{r.randrange(3)}' for _ in range(8)])
        text = os.path.join(S, to) if r.random() < .25 else os.path.relpath(to, at)
        if r.random() < .3: text = os.path.relpath(r.choice(dirs + links), at) + '/../' + os.path.basename(to)
        os.symlink(text, p); links.append(p)
    def spell(p):
        if r.random() < .5: return p
        if r.random() < .5: return r.choice(dirs + links) + '/' + os.path.relpath(p, r.choice(dirs))
        q = r.choice(dirs); return q + '/' + os.path.relpath(p, q)
    d = spell(r.choice(runs)) if r.random() < .8 else r.choice(runs)
    if not os.path.isfile(d + '/ingress.manifest'): d = r.choice(runs)
    out = spell(r.choice(dirs + links) + '/' + r.choice(['f0', 'f1', 'f2', 'l0', 'l1', 'l2', 'images'])) if r.random() < .7 else spell(r.choice(links or ['cold/f0']))
    judged = {os.path.realpath(d): d}
    parts = out.split('/')
    for k in range(1, len(parts)):
        x = os.path.realpath('/'.join(parts[:k]) or '/')
        while x != '/':
            if os.path.isfile(x + '/ingress.manifest'): judged.setdefault(x, x)
            x = os.path.dirname(x)
    before = {k: view(v) for k, v in judged.items()}
    c = subprocess.run([B, 'export', d, '--out', out], capture_output=True, text=True, env=dict(os.environ, NC_PLANT=os.environ.get('NC_PLANT', '')))
    stat[c.returncode] += 1
    if c.returncode: continue
    dreal = os.path.realpath(d)
    for k, v in before.items():
        lost = [p for p, b in v.items() if not os.path.isfile(p) or small(p) != b]
        # line 1141: FILE in DIR, found by the other run through DIR as an entry
        if k != dreal and (os.path.realpath(os.path.dirname(out) or '.') + '/').startswith(dreal + '/'):
            spared = [p for p in lost if p.startswith(dreal + '/')]
            stat['excepted by 1141'] += bool(spared); lost = [p for p in lost if p not in spared]
        if lost:
            stat['LOST'] += 1
            if stat['LOST'] <= 5: print(f'LOST seed {seed}/{i}: export {d} --out {out}; run {k}; {lost[:3]}', flush=True)
print(seed, dict(stat))
