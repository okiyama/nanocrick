#!/usr/bin/env python3
"""The whole card-year leg for the named plants: for each, apply it to a clean tree, clean both crates, compile (no lock),
run the leg under the machine lock, restore. Uses the plants of plants.py."""
import subprocess, sys, time, re
names = sys.argv[1:]; sys.argv = ['plants.py', 'none']
exec(open(__file__.replace('leg.py', 'plants.py')).read().split("names = [n for n in PLANTS")[0])
LEG = ['cargo', 'test', '-p', 'nc-gym-card', '-p', 'nc-gym-card-oracle', '--no-fail-fast']
for name in names:
    saved = {}
    assert git('status', '--porcelain') == ''
    subprocess.run(['cargo', 'clean', '-p', 'nc-gym-card', '-p', 'nc-gym-card-oracle'], cwd=R, env=ENV, check=True, capture_output=True)
    try:
        for f, old, new in PLANTS[name][1]:
            t = open(CY + f).read(); saved.setdefault(f, t); assert t.count(old) == 1
            open(CY + f, 'w').write(t.replace(old, new))
        c = subprocess.run(LEG + ['--no-run'], cwd=R, env=ENV, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        open(f'{LOG}/{name}.LEG-build.log', 'w').write(c.stdout)
        if c.returncode: print(name, 'LEG DOES NOT BUILD', flush=True); continue
        with open(f'{LOG}/{name}.LEG.log', 'w') as o:
            rc = subprocess.run(['flock', '/home/julian/projects/turnstile.lock', 'flock', '/home/julian/projects/machine.lock', 'timeout', '3h', *LEG], cwd=R, env=ENV, stdout=o, stderr=subprocess.STDOUT).returncode
        out = open(f'{LOG}/{name}.LEG.log', errors='replace').read()
        secs = sum(float(x) for x in re.findall(r'finished in ([\d.]+)s', out))
        print(f'{name} LEG exit {rc}, compiled:', re.findall(r'Compiling (nc-gym\S+)', c.stdout), 'programs', len(re.findall('^test result', out, re.M)),
              'passed', sum(map(int, re.findall(r'(\d+) passed', out))), 'test seconds', round(secs), 'FAILED', sorted(set(re.findall(r'^test (\S+) .*FAILED', out, re.M))), flush=True)
    finally:
        for f, t in saved.items(): open(CY + f, 'w').write(t)
        assert git('status', '--porcelain') == ''
