#!/usr/bin/env python3
"""mutrun.py BASE FROM TO: damaged streams of `card-year mutate`; seed s picks kinds and counts. Keeps differences."""
import os, random, re, shutil, subprocess, sys
here = os.path.dirname(os.path.abspath(__file__)); os.chdir(here)
binary = os.path.expanduser('~/projects/card-year-run/redteam/bin/card-year')
base, first, last = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
version = 2 if 'rules_version = 2' in open(base + '/ingress.manifest').read() else 1
kinds = re.findall(r'^mutation = (\w+):', open('runs/hostile-payments/ingress.manifest').read(), re.M)
assert len(kinds) == 45
kinds = kinds if version == 2 else kinds[:33]
name = os.path.basename(base)
for s in range(first, last + 1):
    rng = random.Random(f'{name}-{s}')
    chosen = {k: rng.randrange(1, 7) for k in kinds} if s % 3 == 0 else {k: rng.randrange(1, 13) for k in rng.sample(kinds, rng.randrange(1, 9))}
    d, x = f'runs/mu-{name}-{s}', f'out/mu-{name}-{s}'
    for p in (d, x): shutil.rmtree(p, ignore_errors=True)
    while True:
        args = [f'--mutation={k}:{n}' for k, n in chosen.items()]
        cmd = [binary, 'mutate', '--from', base, '--dir', d]
        for k, n in chosen.items(): cmd += ['--mutation', f'{k}:{n}']
        p = subprocess.run(cmd + ['--mutation-seed', f'{s:016x}'], capture_output=True, text=True)
        if p.returncode == 0: break
        if p.returncode != 64 or all(n == 1 for n in chosen.values()):
            print(name, s, 'MUTATE', p.returncode, p.stderr.strip()[:200], flush=True); break
        chosen = {k: max(1, n // 2) for k, n in chosen.items()}          # too few eligible targets
    if p.returncode: continue
    run = subprocess.run([binary, 'run', '--dir', d, '--keep-images', 'all'], capture_output=True, text=True)
    mod = subprocess.run([sys.executable, 'oracle.py', d, '--out', x, '--epochs', 'all'], capture_output=True, text=True)
    cmp_ = subprocess.run(['./compare.sh', d, x], capture_output=True, text=True)
    ok = run.returncode == 0 and mod.returncode == 0 and cmp_.returncode == 0
    line = [l for l in cmp_.stdout.splitlines() if l.startswith('exports')]
    print(name, s, 'equal' if ok else f'LOOK run={run.returncode} {run.stderr.strip()[-200:]} model={mod.returncode}',
          *line, f'kinds {len(chosen)} edits {sum(chosen.values())}', flush=True)
    if ok:
        for p in (d, x): shutil.rmtree(p)
    else:
        open(x + '.cmp', 'w').write(cmp_.stdout + cmp_.stderr + mod.stderr)
