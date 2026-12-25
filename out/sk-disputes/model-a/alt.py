"""Which other readings do the examples catch? Each reading replaces one piece of model.py; score.py then runs."""
import subprocess, sys
ex = sys.argv[1]
A = {
 'U2 P(i) frozen at the due test': [("l.past_due = 1\n", "l.past_due = 1; s.__dict__.setdefault('paid', {})[a, v - 1] = l.cycle_payments\n"), ("F if P >= q", "F if s.__dict__.get('paid', {}).get((a, i), P) >= q")],
 'U3 q also takes off fees credited before it': [("X - W - Y, f)", "X - W - Y - sum(s.G(a, j) for j in range(i)), 0 if i and s.G(a, i - 1) else f)")],
 'U4 W without fees already credited': [("sum(s.st(a, j).late_fee for j in js)", "max(0, sum(s.st(a, j).late_fee for j in js) - sum(q.fee_credited for q in s.disputes(a) if q.closed_cycle <= c))")],
 'U5 only open disputes count': [("and (q.state == 1 or q.closed_cycle > c))", "and q.state == 1)")],
 'C1 verdict_s decides': [("q.resolve_by >= last", "q.verdict_s // 86400 + s.p.START_DAY - 1 <= q.resolve_by")],
 'C2 opened_day is the claim\'s day': [("s.take_in(a, k, first)", "s.take_in(a, k, s.disp(a, k).claim_s // 86400 + s.p.START_DAY - 1)")],
 'C3 only an open dispute blocks': [("for o in s.opened(a)):", "for o in s.opened(a) if o.state == 1):")],
 'C5 e > r': [("e = r\n", "e = r + 1\n")],
 'f not dropped (DISP-055)': [("0 if c in js else s.st(a, c).late_fee", "s.st(a, c).late_fee")],
 'claim order, not slot order': [("for k in range(p.D): s.take_in", "for k in sorted(range(p.D), key=lambda k: s.disp(a, k).claim_s): s.take_in")],
}
src = open('model.py').read()
import os, tempfile, shutil
for n, subs in A.items():
    d = tempfile.mkdtemp(dir='/home/claude/nc/scratch'); t = src
    for a, b in subs: assert t.count(a) == 1, (n, a, t.count(a)); t = t.replace(a, b)
    open(d + '/model.py', 'w').write(t); [shutil.copy(f, d) for f in ('scenario.py', 'score.py')]
    r = subprocess.run([sys.executable, 'score.py', ex], cwd=d, capture_output=True, text=True); shutil.rmtree(d)
    print(n, '->', [l for l in r.stdout.splitlines() if l[:1] in 'GE'] or r.stdout.splitlines()[-1:], r.stderr.strip().splitlines()[-1:])
