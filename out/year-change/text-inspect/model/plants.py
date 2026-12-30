"""Own errors, one at a time, in a copy of the author's scripts; which of his checks notices.  python3 plants.py > out"""
import os, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__)); Y = os.path.join(HERE, 't' + sys.argv[1] + '/gym/card-year/third-model/year-change')
A, B, D, I, W = 'change_a.py', 'change_b.py', 'change_dirs.py', 'change_invariants.py', 'change_world.py'
P = [
 ('A: also 4 to 6 is a pair', A, 'PAIRS = ((4, 5), (5, 6)) ', 'PAIRS = ((4, 5), (5, 6), (4, 6)) '),
 ('A: a start from the image of E still applies the old rules', A, 'self.enter(epoch >= self.E)', 'self.enter(epoch > self.E)'),
 ('A: a dropped request of the stretch is not counted against the request limit', A, '        self.limit_test(s, n)  ', '        pass  '),
 ('A: late begins at the timer itself, in the stretch', A, 'u(r, 80, 4) > self.TIMER', 'u(r, 80, 4) >= self.TIMER'),
 ('A: the number may fall in the stretch', A, 'max(s.network_next, n + 1)', 'n + 1'),
 ('A: an unrouted late repeat is answered by the network', A, 'u(r, 78, 2) == 1 + a % self.I and ', ''),
 ('A: a wrong tag pair is accepted', A, ' or PRIOR_TAG == RUN_TAG', ''),
 ('A: levels to at least window_next (the same rule)', A, 'self.auth(a).network_next = self.auth(a).window_next', 'self.auth(a).network_next = max(self.auth(a).network_next, self.auth(a).window_next)'),
 ('A: log entry 15 counts as beyond the log', A, 'or i > 15 or', 'or i > 14 or'),
 ('B: the clerk keeps the books after 4 to 5 too', B, "        self.now = self.new\n        self.books = self.p.prior_version == 5", "        self.now = self.new\n        self.books = True"),
 ('B: one approval more than the count allows', B, 'count < p.standin_day_count', 'count <= p.standin_day_count'),
 ('B: the sum must stay below its limit', B, 'total + x <= p.standin_day_sum', 'total + x < p.standin_day_sum'),
 ('B: a rejected TICK levels', B, 'if rec[22] == 0xFC and len(self.dlq) == dead:', 'if rec[22] == 0xFC:'),
 ('B: a rejected request moves the network', B, '            if len(self.dlq) == dead:\n                c.s(h, 32, 7, word)', '            c.s(h, 32, 7, word)'),
 ('B: turns at the first CHECKPOINT at or after E', B, 'if before < c.ckpt == self.p.change_epoch:', 'if before < c.ckpt >= self.p.change_epoch:'),
 ('dirs: a start does not compare issuers', D, 'any(f[k] != m[k] for k in COMMON)', "any(f[k] != m[k] for k in COMMON if k != 'issuers')"),
 ('dirs: a start does not hash the first records', D, " or sha(data[:128 * k]) != m['change_sha256']", ''),
 ('dirs: a start does not compare the dead letters', D, "for n in ('egress', 'dlq')):\n        raise", "for n in ('egress',)):\n        raise"),
 ('dirs: equal tags are accepted', D, " or tag(d['first.manifest']) == own", ''),
 ('dirs: the image of E may have another position', D, " and k == int(m['change_records'])", ''),
 ('dirs: succeed asks for a closed barrier from 4 to 5 too', D, "or R == 6 and not closed(im['slots']", "or not closed(im['slots']"),
 ('dirs: a stream needs no CHECKPOINT after the TICK', D, 'return any(q[22] == 0xFF and u(q, 0, 8) > E for q in recs[at + 1 + i:])', 'return True'),
 ('dirs: the epoch of record change_records is not compared', D, " or u(recs[k - 1], 0, 8) != E", ''),
 ('invariants: no bound in the stretch', I, 'if m.auth(a).network_next > m.auth(a).window_next', 'if False'),
 ('invariants: the table at E is judged with the newer rules', I, 'old = m.PRIOR_R and m.second and m.epoch == m.E', 'old = False'),
 ('world: a limit may stand the day before E', W, "if p['R'] == 5 and p['limit_first'] * DAY + p['start'] * DAY < at:", "if False:"),
 ('world: a request at the instant of E has no answer time', W, 'if t >= at else', 'if t > at else'),
]
def run(*c, t=900):
    r = subprocess.run(['nice', '-n', '15', sys.executable, *c], cwd=Y, capture_output=True, text=True, timeout=t); return r.returncode != 0
for name, f, old, new in P[2 + int(sys.argv[1])::2]:
    path = os.path.join(Y, f); keep = open(path, encoding='utf-8').read()
    if old is None: old = next(l for l in keep.splitlines() if l.startswith('COMMON')); new = old.replace("'issuers', ", '').replace(", 'issuers'", '')
    if keep.count(old) != 1 or old == new: print('??', name, keep.count(old), old[:90], flush=True); continue
    open(path, 'w', encoding='utf-8').write(keep.replace(old, new))
    try:
        by = []
        for n, c in (('examples', ('change_check.py', 'examples')), ('compare 40', ('change_check.py', 'compare', '40')), ('vectors', ('change_check.py', 'vectors')), ('facts', ('change_docs.py', 'facts'))):
            if (n == 'facts') == (f == W) and (f != D or n == 'examples') and run(*c): by = [n]; break
    finally: open(path, 'w', encoding='utf-8').write(keep)
    print('noticed by ' + ', '.join(by) if by else 'NOT NOTICED', '|', name, flush=True)
