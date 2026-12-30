#!/usr/bin/env python3
"""The set `standin` through my model with the lines of the fix round (792f11d5).  world2_v6.py DIR
WORLD-536 (a clearing written here from its request: bytes 0 to 15, zero after), WORLD-537 (the W14 rule), WORLD-538 (kind 20 on every request it may
choose), WORLD-059, -127 and -171 on the sets of versions 1 to 5, PROOF-186 and PROOF-1376 at every barrier, and WORLD-491."""
import sys, struct, collections
sys.path.insert(0, sys.argv[1])
import standin_world as w
from cardrules import *
from cardrules.records import *
U = lambda b, i, n: int.from_bytes(b[i:i + n], 'little'); cat = lambda r: U(r, 20, 2) if r[22] == 1 else None
def w14(recs, width):
    """(clearings reported, clearings): nearest earlier request, earlier in time, same amount, same payload bytes 0..width, the only clearing of it."""
    near = {}; used = set(); bad = 0; n = 0
    for i, r in enumerate(recs):
        if cat(r) in (2, 3): near[U(r, 68, 4)] = (i, r)
        if cat(r) == 4:
            n += 1; q = near.get(U(r, 68, 4))
            ok = q and U(q[1], 8, 8) < U(r, 8, 8) and q[1][24:32] == r[24:32] and q[1][64:64 + width] == r[64:64 + width] and (U(r, 68, 4)) not in used
            used.add(U(r, 68, 4)); bad += not ok
    return bad, n
recs, par, *_ = w.generate(w.standin); p = Params(**{k: v for k, v in par.items() if k != 'R'}); req = {}; mine = []
for r in recs:
    if cat(r) == 2: req.setdefault(U(r, 68, 4), r)
    if cat(r) == 4:
        b = bytearray(r); q = req[U(r, 68, 4)]; b[24:32] = q[24:32]; b[64:80] = q[64:80]; b[80:128] = bytes(48); seal(b); r = bytes(b)
    mine.append(r)
late = sum(cat(r) == 4 and any(req[U(r, 68, 4)][80:84]) for r in mine)
print('WORLD-536: my stream equals the author\'s', mine == list(recs), '; clearings', sum(cat(r) == 4 for r in mine), ', of a request with an answer time above 0:', late)
print('WORLD-537: clearings reported (16 bytes)', w14(mine, 16), '; with the old rule (64 bytes)', w14(mine, 64))
m = Model(6, p); ck = Checker(); ck.well_formed = True; bad = set(); old = new = nb = 0
aps = lambda m: [m.slot(p.approval(a, n)) for a in range(p.A) for n in range(p.N)]
for r in mine:
    if m.apply(r) == 'checkpoint':
        nb += 1; bad |= {x[0] for x in ck.check(m)}
        old += bool(m.world.recon_breaks or m.world.ticks_ignored); new += any(q.flags and (q.response != 6 or q.flags != 1) for q in aps(m))
print('dead letters', len(m.dead), '; barriers', nb, '; my invariants', sorted(bad) or 'none violated', '; PROOF-186 (counts only at 6) reports at', old, '; PROOF-1376 reports at', new, '; (response, flags) at the end', dict(collections.Counter((q.response, q.flags) for q in aps(m) if q.flags)))
s = m.slot; print('9.8, right values: AUTH 1', s(1).standin_sum, s(1).standin_count, '; 997:', s(997).k, 'response', s(997).response, 'state', s(997).state, 'amount', s(997).request_amount, '; 83:', s(83).k, 'response', s(83).response, 'state', s(83).state, 'flags', s(83).flags)
named = {U(r, 68, 4) for r in mine if cat(r) == 4}; ends = [i for i, r in enumerate(mine) if r[22] == TICK]
tg = [i for i, r in enumerate(mine) if cat(r) == 2 and U(r, 68, 4) not in named and i < ends[-2]]
def orphan(i, width):
    j = next(j for j in ends if j > i); b = bytearray(mine[i]); b[64 + width:] = bytes(64 - width); b[8:16] = mine[j][8:16]; b[16:20] = b[68:72]; b[20] = 4; seal(b); return j, bytes(b)
for width in (16, 64):
    ins = collections.defaultdict(list); x = Model(6, p)
    for i in tg: j, b = orphan(i, width); ins[j].append(b)
    for i, r in enumerate(mine):
        x.apply(r)
        for b in ins[i]: x.apply(b)
    fl = collections.Counter((q.response, q.state, q.flags) for i in tg for q in [x.slot(U(mine[i], 68, 4))])
    print('WORLD-538: all', len(tg), 'orphans at once, payload bytes', width, ': dead letters', len(x.dead), '; (response, state, flags) of the targets', dict(sorted(fl.items())))
seen = collections.Counter(); m = Model(6, p); log = lambda s: [s.decision_log >> 4 * i & 15 for i in range(16)]
for r in mine:
    if cat(r) == 2 and U(r, 80, 4) > p.STANDIN_TIMER_MS:
        i = U(r, 64, 4); q = m.slot(i); x = U(r, 24, 8); over = (x > p.STANDIN_MAX_AMOUNT, q.standin_sum + x > p.STANDIN_DAY_SUM, q.standin_count + 1 > p.STANDIN_DAY_COUNT); d0 = log(q)
        m.apply(r); seen[over] += log(m.slot(i)).count(7) > d0.count(7)
    else: m.apply(r)
print('WORLD-491: declined by the network, limits passed (amount, sum, count):', {k: v for k, v in seen.items() if v})
o = w.old
for name in ('SLICE', 'fees', 'expiry', 'limits'):
    q = getattr(o, name, None)
    try: out = o.generate(q)
    except Exception as e: print('set', name, 'not generated here', repr(e)[:80]); continue
    rs = out[0]; print('version', q.get('R'), 'set', name, 'records', len(rs), '; request or clearing with payload bytes 16 to 63 not zero:', sum(cat(r) in (2, 3, 4) and any(r[80:]) for r in rs), '; W14 with 64 bytes', w14(rs, 64), 'with 16', w14(rs, 16))
