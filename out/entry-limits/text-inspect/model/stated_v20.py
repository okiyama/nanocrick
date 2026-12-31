#!/usr/bin/env python3
"""E01 to E45 of entry-limits-examples.md, value by value, with the inspector's model.  stated_v20.py FILE"""
import sys, re, struct
import stated_v6 as v6, stated_v12 as v12, stated_v10 as v10
from cardrules import *
from cardrules import cred
from cardrules.records import *
num = v6.num
ENTRY = dict(ENTRY_MAX_SWIPED=50000, ENTRY_MAX_KEYED=20000, ENTRY_MAX_ON_FILE=100000, ENTRY_MAX_ONLINE=50000, ENTRY_POINTS=100)
def recs(p, t, w):
    w = w.replace('`', '')
    m = re.match(r'(requests|CLEARINGs) (\d+) to (\d+): account (\d), ([\d,]*\d) each(?:, (.*))?$', w)
    if m:
        out = []
        for n in range(int(m[2]), int(m[3]) + 1):
            out += OLD(p, t, f'request: account {m[4]}, request {n}, {m[5]}, {m[6]}' if m[1] == 'requests' else f'CLEARING account {m[4]}, request {n}, {m[5]}')
        return out
    w = w.replace('chip without a value', 'chip WITHOUT')
    if 'chip WITHOUT' in w:
        out = []
        for b in OLD(p, t, w.replace('chip WITHOUT', 'chip')): b = bytearray(b); b[85] = 0; b[88:96] = bytes(8); seal(b); out.append(bytes(b))
        return out
    return OLD(p, t, w)
OLD = v12.recs
def load(text):
    v6.recs = recs; v12.OLD = v10.recs; base = dict(v6.BASE); v6.BASE.update(ENTRY); out = []
    try:
        for name, title, body in re.findall(r'^### (E\d\d)\. (.*?)\n(.*?)(?=^#+ |\Z)', text, re.M | re.S):
            if name in ('E13', 'E35'): continue
            nm, ti, p, R, ev = v6.load(text=f'### S01. {title}\n{body}')[0]; out.append((name, ti, p, R if re.search(r'`R = ', body) else 20, ev))
    finally: v6.BASE.clear(); v6.BASE.update(base)
    return out
def leg(*a, **k): return v12.leg(*a, **k)
def pair(r1, r2, make=Model, mutate=()):
    """One request with both reasons; returns (code, points used)."""
    s = {r1, r2}; d = dict(v6.BASE, **ENTRY)
    if 'ceiling' in s: d['ENTRY_MAX_ON_FILE'] = 50
    p = Params(**d); m = make(20, p); T = lambda k: v6.when('31 Dec 23:10') + k; T30 = v6.when('1 Jan 09:30'); q = []
    if 'not open' not in s: q.append(account_open(p, 0, T(0), 50 if 'funds' in s else 100000, 15))
    if 'request limit' in s: q.append(limit_set(p, 0, T(1), 1))
    card = 'card number' in s or 'control' in s
    if card: q.append(v12.credential(p, 0, T(2), 1, 3, 4, 0, 50 if 'control' in s else 99_999_999, 9))
    if 'card number' in s: q.append(v12.credential(p, 0, T(3), 2, 3))
    n = 0
    if 'points' in s:                                  # used up by requests with a limit not yet reached: many claims beyond ... one of 100 points
        # 100 points: ten of 99,999 cents swiped are above ceilings; use on-file ceiling when free, else swiped 49,999 (5 points) x 20
        for k in range(20): q.append(leg(p, auth_decide, 0, n, T30, 49999, 'swipe')); n += 1
    if 'request limit' in s and 'points' not in s: q.append(leg(p, auth_decide, 0, n, T30, 100, 'chip')); n += 1
    if 'overtaken' in s: q.append(leg(p, auth_decide, 0, 19, T30, 100, 'chip'))
    return p, m, q, s, card
def e13(text, make=Model):
    n = 0; bad = []; body = v12.sec_(text, 'E13'); parts = body.split('The points that the request uses')
    codes, pts = [list(v6.rows(x)) for x in parts]; T30 = v6.when('1 Jan 09:30')
    for rc, rp in zip(codes[1:], pts[1:]):
        assert rc[0] == rp[0]
        for col, want, wp in zip(codes[0][1:], rc[1:], rp[1:]):
            s = {rc[0], col}; tok = 'token' in s; n += 2
            if want == '—':
                if not (tok and s & {'card number', 'control'}): bad.append(('E13', rc[0], col, 'dash'))
                continue
            d = dict(v6.BASE, **ENTRY)
            if 'ceiling' in s: d['ENTRY_MAX_ON_FILE'] = 50
            p = Params(**d); m = make(20, p); T = lambda k: v6.when('31 Dec 23:10') + k; q = []
            card = bool(s & {'card number', 'control'})
            if 'not open' not in s: q.append(account_open(p, 0, T(0), 50 if 'funds' in s else 100000, 15))
            if 'request limit' in s: q.append(limit_set(p, 0, T(1), 1))
            if card: q.append(v12.credential(p, 0, T(2), 1, 3, 4, 0, 50 if 'control' in s else 99_999_999, 9))
            if 'card number' in s: q.append(v12.credential(p, 0, T(3), 2, 3))
            for x in q: assert m.apply(x) == 'accepted'
            a = m.auth(0)
            # the state each reason needs, written straight into the slot (the reasons are about the state, not about how it came)
            if 'points' in s: a.entry_points = 100
            if 'request limit' in s: a.cycle_requests = 1; a.limit_next = 1; a.window_next = a.network_next = 1
            if 'overtaken' in s: a.network_next = a.window_next = 5
            k = 1 if 'request limit' in s else 0
            w = 'on file' ; c = 1 if tok else 3 if card else 0
            b = bytearray(leg(p, auth_decide, 0, k, T30, 100, w, c, iss=2 if 'route' in s else 1))
            if 'presentation' in s: b[85] = 1; b[88:96] = bytes(range(8)); seal(b)
            p0 = a.entry_points; assert m.apply(bytes(b)) == 'accepted'
            g = a.decision_log >> 4 * k & 15, a.entry_points - p0
            if g != (int(want), int(wp)): bad.append(('E13', rc[0], col, (want, wp), g))
    return n, bad
def e35(text, make=Model):
    n = 0; bad = []
    for v, want in v6.rows(v12.sec_(text, 'E35')):
        if v == 'Value': continue
        d = dict(v6.BASE, **ENTRY); R = 20
        for k, x in re.findall(r'`(\w+) = ([\d,]+)`', v):
            if k == 'R': R = num(x)
            else: d[k] = num(x)
        try: make(R, Params(**d)); g = 'accepted'
        except Refused: g = 'refused'
        n += 1
        if g != want: bad.append(('E35', v, want, g))
    return n, bad
class Every(Model):
    """Checks every invariant after every record, not at barriers alone."""
    def apply(m, b):
        r = super().apply(b)
        if not hasattr(m, 'ck'): m.ck = Checker()
        v = m.ck.check(m)
        if v: VIOL.add(tuple(sorted({x[0] for x in v})))
        return r
VIOL = set()
def judge(text, make=Model, mutate=()):
    tot = 0; bad = []; exs = load(text)
    for ex in exs: n, b = v6.work(ex, mutate, make); tot += n; bad += b
    for f in (e13, e35): n, b = f(text, make); tot += n; bad += b
    return len(exs) + 2, tot, bad
if __name__ == '__main__':
    text = open(sys.argv[1]).read(); k, tot, bad = judge(text); print(k, 'examples,', tot, 'comparisons,', len(bad), 'differ'); [print('  ', b) for b in bad[:40]]
    k, tot, bad = judge(text, Every); print('invariants after every record: violated', VIOL, len(bad))
