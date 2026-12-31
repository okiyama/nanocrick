#!/usr/bin/env python3
"""Own random streams for rules version 12.  random_v12.py STREAMS SEED [--author DIR(tokens)]
A stream of random_v10 (late, forged, bursts, repeats, disorder) gets CREDENTIAL records and numbers.  Checked: the invariants at every barrier;
a restart from the table at every barrier; the author's two models after every control record, with restarts; 10 against 12 without a number
(TOKEN-004); and, by a judge that compares two runs of this model at 12 and uses nothing of the author's: a request that is refused for its number
(9, 10, a late virtual card's 7) leaves behind what the same request with a wrong issuer leaves, code apart."""
import sys, random, collections, struct, os, argparse
from multiprocessing import Pool
from cardrules import *
from cardrules.records import *
from cardrules import front, cred
from cardrules.model import Slot
import random_v10 as v10, random_v6 as v6
U = v6.U; CRC = crc; TOP = 99_999_999
def credential(p, a, c, act, ts, k=0, mo=0, shop=0, lim=TOP):
    r = bytearray(account_open(p, a, ts, 1000, 15)); r[20] = 12; r[24:32] = struct.pack('<q', lim); r[32:40] = struct.pack('<Q', cred.number(c, a, p.I)); r[64:128] = struct.pack('<BBBBI', act, k, mo, 0, shop) + bytes(56); seal(r); return bytes(r)
def forge(r, z):
    g = bytearray(r); k = z.randrange(9)
    if k == 0: g[32] ^= 1
    elif k == 1: g[64] = z.choice((0, 3))
    elif k == 2: g[65] = z.choice((0, 8, g[65] ^ 4))
    elif k == 3: g[66] = 128 + z.randrange(128)
    elif k == 4: g[67 + z.choice((0, 5, 60))] = 1
    elif k == 5: g[68:72] = struct.pack('<I', 1 << 20)
    elif k == 6: g[24:32] = struct.pack('<q', z.choice((0, -1, TOP + 1, TOP - 1)))
    elif k == 7: g[16:20] = struct.pack('<I', U(g, 16, 4) + 1)
    else: g[32:40] = bytes(8)
    seal(g); return bytes(g)
MODE = {1: [(2, 1)], 2: [(5, 0)], 3: [(6, 0), (6, 2), (6, 5)], 4: [(4, 0), (5, 0), (6, 0), (6, 5)]}
def relabel(r, z, mode, res):
    """The same leg shown in this mode; its evidence is made again, right or wrong as it was."""
    m, e = mode; g = bytearray(present(None, r, m, e))
    if res == 3:
        if g[85] & 1: g[88 + z.randrange(8)] ^= 1 << z.randrange(8)
        else: g[85] |= 1; g[88:96] = z.randbytes(8)
    seal(g); return bytes(g)
def make(seed):
    p, recs, tags = v10.make(seed); z = random.Random(f'v12 {seed}'); issued = {}; out = []; told = {}; sent = []
    share = z.choice((0, .5, .8, 1)); m0 = z.choice(((0,), (0, 1), (0, 1, 2), (1, 5, 127))); churn = z.choice((.01, .04, .1)); lose = z.random() < .5; shops = (7, 9, 1 << 20 | 7)
    first = lambda ts: civil_month(ts // DAY_NS) - civil_month(p.START_DAY)
    def new(a, c, ts):
        k = z.choice((1, 2, 3) if c < 3 else (4, 5, 6, 7)); q = credential(p, a, c, 1, ts, k, z.choice(m0), z.choice(shops[:2]) if k in (2, 6, 7) else 0, z.choice((1, 100, 5000, 20000, 60000, TOP)) if c == 3 else TOP)
        issued.setdefault((a, c), q); return q
    gap = None; begun = False
    for r in recs:
        cat = U(r, 20, 2); ts = U(r, 8, 8)
        if r[22] == TICK and lose and first(ts) > (0 if gap is None else gap):        # the first TICKs of a month are sometimes lost: the clock is behind the requests
            if z.random() < .85: tags['TICK of a new month lost'] += 1; continue
            gap = first(ts)
        if share and not begun and r[22] == 1 and cat in (1, 2):
            begun = True
            for a in range(p.A):
                for c in (1, 2, 3):
                    if z.random() < .7: out.append(new(a, c, ts))
        if share and r[22] == 1 and z.random() < churn and p.START_DAY * DAY_NS <= ts < (p.START_DAY + p.DAYS) * DAY_NS:
            a, c = z.randrange(p.A), z.randint(1, 3); w = z.random()
            q = new(a, c, ts) if w < .55 else credential(p, a, c, 2, ts)
            if z.random() < .12: q = forge(q, z); tags['forged CREDENTIAL'] += 1
            out.append(q)
            if w > .85: out.append(new(a, c, ts)); tags['end and new issue at once'] += 1
        if v10.leg(bytes(r[:84] + bytes(44))) or (r[22] == 1 and cat in (2, 3) and U(r, 40, 4) == CRC(r) and 1 <= U(r, 64, 4) <= p.A and not front.malformed(r)):
            app = U(r, 68, 4); a = U(r, 64, 4) - 1; s = random.Random(told.setdefault(app, z.randrange(1 << 60)))
            if 0 <= a < p.A and not front.malformed(r) and s.random() < share:
                c = s.choice((1, 2, 3, 3)); res = front.result(r); g = bytearray(r); i = issued.get((a, c)); mode = None
                if i:
                    k = i[65]; mode = s.choice(MODE[min(k, 4)]) if s.random() < .85 else s.choice(v10.HONEST)
                    if k in (2, 6, 7) and s.random() < .8: g[72:76] = i[68:72]
                    if c == 3 and s.random() < .5: L = U(i, 24, 8); g[24:32] = struct.pack('<q', max(1, min(TOP, s.choice((L, L + 1, L // 2, L // 3)))))
                w = cred.number(c, a, p.I)
                if s.random() < .03: w = s.choice((w + 1, cred.number(c, (a + 1) % max(2, p.A), p.I), w - 10 ** 15, 1 << 63)); tags['bad number'] += 1
                g[32:40] = struct.pack('<Q', w); r = relabel(g, s, mode or (r[84], r[85] >> 1 << 1 | (r[85] & 1)) if mode or not front.malformed(r) else (3, 0), res); tags['legs with a number'] += 1
                if z.random() < .02: g = bytearray(r); g[32:40] = bytes(8) if z.random() < .5 else struct.pack('<Q', cred.number(1 + c % 3, a, p.I)); seal(g); r = bytes(g); tags['number exchanged, value kept'] += 1
        out.append(r)
    return p, v6.number(out), tags
def civil_month(d):
    from cardrules.model import civil
    y, m, _ = civil(d); return 12 * y + m
def theirs(p, d, R=12):
    list(v10.theirs(p, os.path.join(d, '..', 'front-of-path')))
    if d not in sys.path: sys.path.insert(0, d)
    import tokens_a, tokens_b
    f = dict(A=p.A, START_DAY=p.START_DAY, DAYS=p.DAYS, N=p.N, I=p.I, R=R, RUN_TAG=p.RUN_TAG, LATE_FEE_FIRST=p.LATE_FEE_FIRST, LATE_FEE_REPEAT=p.LATE_FEE_REPEAT, HOLD_DAYS=p.HOLD_DAYS)
    s = dict(STANDIN_TIMER_MS=p.STANDIN_TIMER_MS, STANDIN_MAX_AMOUNT=p.STANDIN_MAX_AMOUNT, STANDIN_DAY_SUM=p.STANDIN_DAY_SUM, STANDIN_DAY_COUNT=p.STANDIN_DAY_COUNT)
    g = dict(a=p.A, start_day=p.START_DAY, days=p.DAYS, n=p.N, issuers=p.I, rules_version=R, run_tag=p.RUN_TAG, late_fee_first=p.LATE_FEE_FIRST, late_fee_repeat=p.LATE_FEE_REPEAT, hold_days=p.HOLD_DAYS)
    yield 'a', lambda: tokens_a.Model(**f, **s)
    yield 'b', lambda: tokens_b.Card(tokens_b.Params(**g, **{k.lower(): v for k, v in s.items()}))
class Dated(Model):
    """The misreading the brief names: the date of the request ends the number."""
    def _decide12(m, a, n, x, issuer, b, answer, refused):
        s = m.auth(a); c = cred.class_of(U(b, 32, 8), a, m.p.I)
        if c:
            w = getattr(s, cred.FIELD[c])
            if cred.state(w) == 1 and cred.month(w) < m.month_of(U(b, 8, 8)):
                setattr(s, cred.FIELD[c], w & ~24 | 16); super()._decide12(a, n, x, issuer, b, answer, refused); setattr(s, cred.FIELD[c], w); return
        super()._decide12(a, n, x, issuer, b, answer, refused)
def noted(m, a, n, x, issuer, b, answer, refused, c):
    """What this request meets, before it is applied."""
    s = m.auth(a); k = cred.class_of(U(b, 32, 8), a, m.p.I); i = n - s.window_base; late = answer > m.p.STANDIN_TIMER_MS
    if not k: return
    w = getattr(s, cred.FIELD[k]); t = 'card' if k == 3 else 'token'; L = 'late' if late else 'in time'
    c[f'{t} {L}'] += 1; c[f'{t} state {cred.state(w)}'] += 1
    if i > 15: c[f'{t} beyond the log, {L}'] += 1
    if i < 0: c[f'{t} behind the window'] += 1
    if 0 <= i < 16 and s.decision_log >> 4 * i & 15: c[f'{t} repeated decide'] += 1; c['card repeat with the limit used'] += k == 3 and s.card_left < x
    if n < s.network_next: c[f'{t} overtaken'] += 1
    if s.status == 0: c[f'{t} account not open'] += 1
    if cred.state(w) == 1 and cred.month(w) < m.month_of(U(b, 8, 8)): c['month over by the date, not by a step'] += 1
    if refused: c[f'{t} forged'] += 1
def one(job):
    seed, d = job; p, recs, tags = make(seed); c = collections.Counter(tags); msg = []
    m = Model(12, p); ck = Checker(); ctl = []; bad = set()
    P0 = p.approval(0, 0); moved = {}; seq = 0
    for r in recs:
        ok = r[22] == 1 and U(r, 40, 4) == CRC(r); cat = U(r, 20, 2)
        watch = ok and cat == 2 and 1 <= U(r, 64, 4) <= p.A and P0 <= U(r, 68, 4) < p.slot_count and U(r, 68, 4) - P0 - p.N * (U(r, 64, 4) - 1) in range(p.N)
        if watch:
            a = U(r, 64, 4) - 1; n = U(r, 68, 4) - P0 - p.N * a; pre = bytes(m.table); e0 = len(m.egress)
            if not front.malformed(r): noted(m, a, n, U(r, 24, 8), U(r, 78, 2), r, U(r, 80, 4), front.result(r) == 3, c)
        o = m.apply(r)
        if watch and o == 'accepted':
            s = m.auth(a); q = Slot(pre, p.auth(a), 'AUTH', 12); i = n - q.window_base; k = cred.class_of(U(r, 32, 8), a, p.I); late = U(r, 80, 4) > p.STANDIN_TIMER_MS
            got = (s.decision_log >> 4 * i & 15) if 0 <= i < 16 and not q.decision_log >> 4 * i & 15 else None
            if got: c[f'code {got} by ' + ('the card itself', 'a token', 'a token', 'a virtual card')[k] + (', late' if late else ', in time')] += 1
            if got in (9, 10) or got == 7 and k == 3:                         # own judge: the same request with a wrong issuer, from the same table
                g = bytearray(r); g[78:80] = struct.pack('<H', 60000); seal(g); x = Model(12, p, ()); x.table = bytearray(pre); x.last_epoch = m.last_epoch; x.apply(bytes(g))
                y = bytearray(m.table); o_ = 64 * p.auth(a) + 16; v = int.from_bytes(y[o_:o_ + 8], 'little'); y[o_:o_ + 8] = (v & ~(15 << 4 * i) | 4 << 4 * i).to_bytes(8, 'little')
                c['refusals held against a wrong issuer'] += 1
                if bytes(y) != bytes(x.table) or len(m.egress) != e0: msg.append((seed, 'a refusal for the number leaves something else', got))
        if o == 'checkpoint': bad |= {x[0] for x in ck.check(m)}
        if r[22] in (TICK, CHECKPOINT): ctl.append(bytes(m.table))
    o = v6.out(m); c.update(streams=1, records=len(recs), barriers=m.last_epoch)
    if bad: msg.append((seed, 'invariants', sorted(bad)))
    m2, ctl2, _ = v6.play(p, recs, 12, restart=True)
    if ctl2 != ctl or v6.out(m2) != o: msg.append((seed, 'restart differs'))
    x = Dated(12, p); ctl3 = []; ck = Checker(); bad3 = set()
    for r in recs:
        g = x.apply(r)
        if r[22] in (TICK, CHECKPOINT): ctl3.append(bytes(x.table))
        if g == 'checkpoint': bad3 |= {y[0] for y in ck.check(x)}
    if ctl3 != ctl: c['STREAMS where the misreading "date ends the number" shows'] += 1; c['   of these with an invariant violated'] += bool(bad3)
    for name, mk in theirs(p, d) if d else ():
        for restart in (False, True):
            x = mk(); i = 0; diff = None; eg, dl = [], []
            for r in recs:
                e = x.epoch if name == 'a' else x.ckpt; x.push(r)
                if r[22] in (TICK, CHECKPOINT):
                    if v6.whole(x) != ctl[i] and diff is None: diff = i
                    i += 1
                e2 = x.epoch if name == 'a' else x.ckpt
                if restart and r[22] == CHECKPOINT and e2 != e: t = v6.whole(x); eg += x.egress; dl += x.dlq; x = mk().load(t, e2)
            if diff is not None or (v6.whole(x), b''.join(eg + x.egress), b''.join(dl + x.dlq)) != o: msg.append((seed, 'differs from tokens_' + name, restart, diff))
    src = v10.make(seed)[1]; x, y = v6.play(p, src, 12), v6.play(p, src, 10)               # TOKEN-004
    if x[1] != y[1] or v6.out(x[0]) != v6.out(y[0]): msg.append((seed, '10 and 12 differ without a number'))
    return c, msg
if __name__ == '__main__':
    q = argparse.ArgumentParser(); q.add_argument('n', type=int); q.add_argument('seed', type=int); q.add_argument('--author'); a = q.parse_args(); tot = collections.Counter(); bad = []
    with Pool(1) as pool:
        for c, m in pool.imap_unordered(one, [(s, a.author) for s in range(a.seed, a.seed + a.n)], 1): tot += c; bad += m
    for k, v in sorted(tot.items()): print(f'{k:62} {v}')
    print(len(bad), 'faults'); [print('  ', b) for b in bad[:20]]
