"""Errors of my own in the documents (copy auth2). For each: does openings_prose.py, the examples run of the author, or my own example reader notice?"""
import subprocess, sys, os
H = os.path.dirname(os.path.abspath(__file__)); D = H + '/auth3/docs/intent/gym/card-year/'; O = H + '/auth3/gym/card-year/third-model/openings'
DE, SP, EX, PR, WO, EN, DC = 'rules/account-openings-design.md', 'rules/account-openings-specs.md', 'rules/account-openings-examples.md', 'proof/proof-design.md', 'world/world-design.md', 'engine/engine-design.md', 'decisions/account-openings.md'
M = [
 (DE, 'in 1,835 of the pairs 22', 'in 1,836 of the pairs 22'),
 (DE, '| 10 Jan | 20 | 11 | 20 Jan | 10 |', '| 10 Jan | 20 | 11 | 20 Jan | 11 |'),
 (DE, '| R6 | `open_to_buy` 50,000 | 90,000 |', '| R6 | `open_to_buy` 50,000 | 90,001 |'),
 (PR, '| C5, epoch 12 | — | slot 3, `opening_day` | 12 | 14 |', '| C5, epoch 12 | — | slot 3, `opening_day` | 12 | 15 |'),
 (EX, '| 12 Jan 00:00 | 3 | 0 | 1 | 10,000 | 0 | 0 | 0 | 0 | 40,000 |\n| 6 Feb', '| 12 Jan 00:00 | 3 | 0 | 1 | 10,000 | 0 | 0 | 0 | 0 | 40,001 |\n| 6 Feb'),
]
run = lambda *a: subprocess.run([sys.executable, *a], cwd=O, capture_output=True, text=True, env={**os.environ, 'PYTHONDONTWRITEBYTECODE': '1'})
for f, old, new in M:
    p = D + f; s = open(p, encoding='utf-8').read()
    if s.count(old) != 1: print('NOT PLANTED', s.count(old), f, old, flush=True); continue
    open(p, 'w', encoding='utf-8').write(s.replace(old, new))
    try:
        r = run('openings_prose.py'); a = 'prose rc %d' % r.returncode + ('' if r.returncode == 0 else ' ' + '; '.join(l for l in r.stdout.splitlines() if ': ' in l and not l.endswith('right'))[:140] + r.stderr[-80:].replace('\n', ' '))
        b = ''
        if f == EX: r = run('openings_check.py', 'examples'); b = 'examples rc %d' % r.returncode
    finally: open(p, 'w', encoding='utf-8').write(s)
    print('NOTICED' if 'rc 1' in a + b else 'silent ', '|', f.split('/')[-1], '|', new[:90], '|', a, b, flush=True)
