#!/usr/bin/env python3
"""The author's 54 planted misreadings on my own streams and on the worked examples: which show, which invariants of the text name the wrong table, and
whether one of the checks of cheap_v13.py does.  misread_v13.py AUTHOR_DIR STREAMS [PART OF]"""
import sys, collections
sys.dont_write_bytecode = True
from random_v13 import *
from cheap_v13 import cheap, snap
import stated_v13 as st, re
U = lambda b, i, n: int.from_bytes(b[i:i + n], "little")
D = sys.argv[1]; sys.path.insert(0, D); import kinds_check as kc
n = int(sys.argv[2]); part_, of = (int(sys.argv[3]), int(sys.argv[4])) if len(sys.argv) > 3 else (0, 1)
def cases():
    for name, title, body in st.examples(open(st.FILE).read()):
        if name not in 'E3 E8 E11 E12 E13 W1 W5 W6 W15 W18 W24 X1 Q1'.split(): continue
        run = re.search(r'^Run: (.*)$', body, re.M)[1]; R, p, cyc, lim = st.params(run)
        if R == 13: yield name, p, [e[2] for e in st.stream(p, run, body, cyc, lim)]
    for s in range(50_000, 50_000 + n): p, r, _ = make(s); yield s, p, r
def play(m, recs, step=lambda b: 0):
    ctl = []
    for r in recs:
        m.push(r) if hasattr(m, 'push') else m.apply(r)
        if r[22] in (TICK, CHECKPOINT): ctl.append(bytes(kc.table(m)) if hasattr(m, 'push') else bytes(m.table))
    return ctl, m.egress if hasattr(m, 'push') else m.egress, m.dlq if hasattr(m, 'push') else m.dead
def judge(p, recs, make_other=None):
    """invariants on the tables of the other program, with the notes of my model on the same records"""
    m = Model(13, p); o = make_other(par(13, p)) if make_other else None; ck = Checker(); bad = set(); old = None; dec = {}
    for r in recs:
        out_ = m.apply(r)
        if r[22] == 1 and U(r, 20, 2) == 2 and out_ == 'accepted': dec.setdefault(64 * U(r, 68, 4), U(r, 24, 8))
        if o: o.push(r)
        if out_ == 'checkpoint':
            if o: keep = m.table, m.egress; m.table = bytearray(kc.table(o)); m.egress = o.egress
            try: bad |= {x[0] for x in ck.check(m)} | cheap(m, old, dec); old = snap(m)
            except Exception as e: bad.add('crash ' + type(e).__name__)
            if o: m.table, m.egress = keep
    return bad
if __name__ == '__main__':
    cs = []
    for name, p, recs in cases():
        g = play(Model(13, p), recs); b = judge(p, recs); cs.append((name, p, recs, g))
        if b: print('RIGHT TABLE', name, sorted(b), flush=True)
    print(len(cs), 'cases ready', flush=True); silent = []; cured = []
    for what, *pairs in kc.W[part_::of][int(sys.argv[5]) if len(sys.argv) > 5 else 0:]:
        mod = kc.plant(pairs); mk = lambda d: kc.new_b(d, mod); shown = []; found = collections.Counter(); j = 0
        for name, p, recs, g in cs:
            try: x = play(mk(par(13, p)), recs); hit = x[0] != g[0] or x[1] != g[1] or x[2] != g[2]
            except kc.BROKEN: hit = True
            if not hit: continue
            shown.append(name)
            if j < 14:
                j += 1
                try: found.update(judge(p, recs, mk))
                except kc.BROKEN: found['crash'] += 1
        v = {k: c for k, c in found.items() if not re.match(r'C\d', k)}; c = {k: x for k, x in found.items() if re.match(r'C\d', k)}
        if not v: silent.append(what); cured += [what] if c else []
        print(f"{sum(isinstance(s, int) for s in shown):3} streams, {sum(isinstance(s, str) for s in shown):2} examples | {what} | text: {v or 'SILENT'} | cheap: {c or '-'}", flush=True)
    print(len(silent), 'silent;', len(cured), 'of them named by a cheap check'); print(*('  not named: ' + s for s in silent if s not in cured), sep='\n')
