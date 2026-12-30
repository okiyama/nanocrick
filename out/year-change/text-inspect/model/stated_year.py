#!/usr/bin/env python3
"""Works J01 to J27 of year-change-examples.md value by value.  stated_year.py [FILE]"""
import sys, re, struct
import stated_v6 as S
from yearmodel import *
FILE = '/home/julian/Projects/nanocrick-year-change-text/docs/intent/gym/card-year/rules/year-change-examples.md'
num = S.num
def egress(v):
    v = v.replace('requests ', '').replace('request ', ''); out = []
    if v == 'nothing': return out
    for x in v.split(', '):
        m = re.fullmatch(r'(\d+)(?: to (\d+))?(?: of account (\d))?', x); out += [(int(m[3] or 0), n) for n in range(int(m[1]), int(m[2] or m[1]) + 1)]
    return out
def load(file=FILE, text=None):
    text = text or open(file).read(); res = []
    for name, title, body in re.findall(r'^### (J\d\d)\. (.*?)\n(.*?)(?=^#+ |\Z)', text, re.M | re.S):
        if name > 'J26': continue
        d = dict(S.BASE); d['RUN_TAG'] = 2; PR, R = 5, 6
        m = re.search(r'^Parameters that differ: (.*?)\.(?: |$)', body, re.M)
        for k, v in re.findall(r'`(\w+) = ([\d,]+)`', m[1]) if m else []:
            if k == 'R': R = num(v)
            elif k == 'PRIOR_R': PR = num(v)
            else: d[k] = num(v)
        p = Params(**d); only = 'Only the TICKs listed' in body; rows = list(S.rows(body)); ev = []; k = 0
        ends = [S.when(w.strip('*')) for w, _, _ in rows if w not in ('When', '—')]
        if not only:
            for t in range(p.START_DAY * DAY_NS, max(ends) + 1, S.H): ev.append((t, 0, k, 'rec', [tick(t)], None)); k += 1
        last = 0
        for w, r, o in rows:
            if w == 'When': continue
            st = w.startswith('**'); w = w.strip('*'); k += 1
            if w == '—': ev.append((last, 1, k, 'kill', None, None)); continue
            t = S.when(w); at = max(t, last); last = at
            if st: ev.append((at, 1, k, 'state', o, None))
            elif r == 'TICK': ev.append((at, 1, k, 'rec', [tick(t)], o))
            elif r.startswith('CHECKPOINT'): ev.append((at, 1, k, 'rec', [checkpoint(t, int(r.split()[-1]))], o))
            else: ev.append((at, 1, k, 'rec', S.recs(p, t, r), o))
        ev.sort(key=lambda e: e[:3]); res.append((name, title, p, PR, R, ev))
    return res
def work(ex, mutate=(), make=Year, check=True):
    name, _, p, PR, R, ev = ex; y = make(PR, R, p, 1, 1, mutate); n = 0; bad = []; ck = YearChecker(); saved = None
    for t, _, _, k, x, o in ev:
        if k == 'kill': y.m.last_epoch = saved[1]; y.m.egress = saved[2][:]; y.m.dead = saved[3][:]; y.restart(saved[0]); y.stretch = saved[4]; continue
        if k == 'state':
            eg = None; parts = []
            for q in x.split('; '):
                if q.startswith('egress so far: '): eg = egress(q[15:])
                else: parts.append(q)
            want, _ = S.slot_checks(p, '; '.join(parts)) if parts else ([], None)
            for i, kind, f, v in want:
                s = y.m.slot(i); n += 2
                if s.k != kind: bad.append((name, i, kind, s.k)); continue
                if getattr(s, f) != v: bad.append((name, t % DAY_NS // S.H, kind, i, f, 'text', v, 'model', getattr(s, f)))
            if eg is not None:
                got = [divmod(struct.unpack_from('<I', e, 68)[0] - p.approval(0, 0), p.N) for e in y.m.egress]; n += 1
                if got != eg: bad.append((name, 'egress', eg, got))
            continue
        for j, b in enumerate(x):
            e0 = len(y.m.egress); g0 = y.m.world.ticks_ignored
            r = y.apply(b)
            if r in ('E', 'checkpoint'):
                if check and r != 'E':
                    v = ck.check(y.m, y)
                    if v: bad.append((name, 'invariant', v))
                if r == 'E': r = 'checkpoint'
                saved = (bytes(y.m.table), y.m.last_epoch, y.m.egress[:], y.m.dead[:], y.stretch)
            if o is None: continue
            n += 1; em = len(y.m.egress) > e0; o2 = o.replace('**', '').strip()
            if o2 == 'emitted': ok = r == 'accepted' and em == (b[20] == 2)
            elif o2 == 'dropped': ok = r == 'accepted' and not em
            elif o2.startswith('dead letter'): ok = r == ('dead', int(o2.split()[-1]))
            elif o2 == 'commits': ok = r == 'checkpoint'
            elif o2 == 'effective': ok = r == 'tick' and y.m.world.ticks_ignored == g0
            elif o2 == 'ignored': ok = r == 'tick' and y.m.world.ticks_ignored == g0 + 1
            else: raise SystemExit('outcome ' + o)
            if not ok: bad.append((name, 'outcome', o2, r, em))
    if check:
        v = ck.check(y.m, y)
        if v: bad.append((name, 'invariant at the end', v))
    return n, bad
def j27(text):
    body = re.search(r'^### J27\..*?(?=^## )', text, re.M | re.S)[0]; n = 0; bad = []
    for v, run in S.rows(body):
        if v == 'Value': continue
        d = dict(S.BASE); d['RUN_TAG'] = 2; PR, R, E, T = 5, 6, 1, 1
        for k, x in re.findall(r'`(\w+) = ([\d,]+)`', v):
            x = num(x)
            if k == 'R': R = x
            elif k == 'PRIOR_R': PR = x
            elif k == 'PRIOR_TAG': T = x
            elif k == 'CHANGE_EPOCH': E = x
            else: d[k] = x
        try: Year(PR, R, Params(**d), E, T); got = 'accepted'
        except Refused: got = 'refused'
        n += 1
        if not run.startswith(got): bad.append((v, run, got))
    return n, bad
if __name__ == '__main__':
    f = sys.argv[1] if len(sys.argv) > 1 else FILE; text = open(f).read(); tot = 0; bad = []; exs = load(text=text)
    for ex in exs: n, b = work(ex); tot += n; bad += b
    n, b = j27(text); print(len(exs) + 1, 'examples', tot + n, 'comparisons', len(bad + b), 'differ'); [print('  ', x) for x in bad + b]
    for mu in ('y-never', 'y-every tick', 'y-effective only', 'y-open only', 'y-to base'):
        print(mu, 'noticed by', [ex[0] for ex in exs if work(ex, (mu,), check=False)[1]], '; by invariants alone', [ex[0] for ex in exs if any('invariant' in str(b[1]) for b in work(ex, (mu,))[1])])
