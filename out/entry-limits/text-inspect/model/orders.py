#!/usr/bin/env python3
"""orders.py [AUTHORDIR]: every order of the legs of one approval on a virtual card of 100 dollars, with the steps in between.
Events: D decision, R record leg, one or two charges C, each in one of four places in time (step 0, step 1, after the end of the hold, never).
The state is compared with what the approvals really use: limit - (posted + still held).  Counts by order; asks whether the amount left ever
is above what is really free, above the limit, or below it."""
import sys, itertools, collections, struct
from cardrules import *
from cardrules.records import *
from cardrules import cred
import stated_v12 as v12, random_v12 as r12
U = lambda b, i, n: int.from_bytes(b[i:i + n], "little")
P = Params(1, 21184, 31, 20, 1, 1, 3000, 4100, 1, 2000, 20000, 50000, 5, ENTRY_MAX_SWIPED=0, ENTRY_MAX_KEYED=0, ENTRY_MAX_ON_FILE=0, ENTRY_MAX_ONLINE=0, ENTRY_POINTS=0)
T0 = P.START_DAY * DAY_NS; H = 3600 * 10 ** 9
def streams():
    """(name, records).  Times: 0 in the first hour, 1 in the second, 9 two days later (HOLD_DAYS 1)."""
    slots = (0, 1, 9)
    for td, tr in itertools.product(slots, repeat=2):
        for ch in [()] + [(t, x) for t in slots for x in (40, 80, 95)] + [((t, x), (t2, x2)) for t in slots for x in (40, 95) for t2 in slots if t2 >= t for x2 in (40, 95)]:
            cs = [ch] if ch and not isinstance(ch[0], tuple) else list(ch); ev = [(td, 'D', 80), (tr, 'R', 80)] + [(t, 'C', x) for t, x in cs]
            for t_perm in set(itertools.permutations(ev)):
                if any(t_perm[i][0] > t_perm[i + 1][0] for i in range(len(t_perm) - 1)): continue
                yield t_perm
def records(ev, p=P):
    out = [account_open(p, 0, T0 - 2 * H, 99_999_999, 15), r12.credential(p, 0, 3, 1, T0 - H, 4, 0, 0, 10000), tick(T0), checkpoint(T0, 1)]; e = 2
    def one(kind, x, t, n=0):
        f = {'D': auth_decide, 'R': auth_record}.get(kind)
        return v12.leg(p, f, 0, n, t, x * 100, 'on file', 3) if f else clearing(p, 0, n, t, x * 100, merchant=77, mcc=5411)
    for hour in range(0, 24 * 6):
        for t, k, x in ev:
            if {0: 0, 1: 1, 9: 60}[t] == hour: out.append(one(k, x, T0 + hour * H + 60 * 10 ** 9))
        if hour in (0, 1, 23, 47, 60, 71, 95, 143): out += [tick(T0 + (hour + 1) * H)]
        if hour in (0, 1, 60, 143): out.append(checkpoint(T0 + (hour + 1) * H, e)); e += 1
    return out
def name(ev): return ' '.join(f'{k}{"" if k != "C" else ":" + ("lower" if x < 80 else "equal" if x == 80 else "higher")}@{ {0: "h1", 1: "h2", 9: "late"}[t]}' for t, k, x in ev)
if __name__ == '__main__':
    c = collections.Counter(); ex = {}; worst = (0, None)
    MUT = (sys.argv[2],) if len(sys.argv) > 2 else ()
    if len(sys.argv) > 1 and sys.argv[1] != '-': others = list(__import__('random_v20').theirs(P, sys.argv[1]))
    else: others = []
    for ev in streams():
        rs = records(ev); m = Model(20, P, MUT); ck = Checker(); top = 0
        ms = [mk() for _, mk in others]; same = True
        for r in rs:
            m.apply(r); left = m.auth(0).card_left; top = max(top, left)
            if r[22] == CHECKPOINT:
                v = ck.check(m); c['violations'] += bool(v) and not MUT
            for x in ms: x.push(r)
            if ms and r[22] == TICK: same &= all(__import__('random_v6').whole(x) == bytes(m.table) for x in ms)
        q = m.approval(0, 0); real = 10000 - q.hold - q.posted; d = left - real; c['streams'] += 1; c['authors differ'] += not same
        first = [k for _, k, _ in ev]; order = 'charge before the record leg' if 'C' in first and first.index('C') < first.index('R') else 'charge after the record leg' if 'C' in first else 'no charge'
        k = (order, 'exact' if d == 0 else 'too little left' if d < 0 else 'TOO MUCH left'); c[k] += 1; ex.setdefault((*k, d), name(ev)); c['above the limit at some moment'] += top > 10000
        c['left at the end above the limit'] += left > 10000
    for k, v in sorted(c.items(), key=str): print(v, k)
    for k, v in sorted(ex.items(), key=str): print(k, '|', v)

