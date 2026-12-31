#!/usr/bin/env python3
"""Own random streams for rules version 19.  random_v19.py N SEED [--right] [--author DIR] [--procs N]
Requests, parts, reversals, limits, payments and refunds are those of my version 9 streams; each approval gets a merchant and each record a bank. Aimed (without --right):
request through A and charge through B and the other way; parts through A and B in one step and in two; the same part through the wrong bank first, last, after expiry; a reversal and a refund through B
and then through A; a refund naming another merchant than its purchase; an AUTH_RECORD naming another merchant than the AUTH_DECIDE, through a wrong bank, late or never; banks 0, Q + 1, 65,535; merchants 0
and 2^32 - 1; records addressed to PARTY slots; other payload bytes damaged beside the bank.
Per stream: my invariants (with VQ9, mine) at every barrier; a restart at every barrier; with --right: version 9 on the same records without the bank, slot for slot (ACQUIRER-006) and ACQUIRER-053;
with --author: both models of the author."""
import sys, random, collections, struct, argparse
sys.dont_write_bytecode = True
from multiprocessing import Pool
from cardrules import *
from cardrules.records import *
import random_v9 as r9
U = r9.U; out = r9.out; KIND = (2, 3, 4, 8, 11)
def crc_ok(r): return int.from_bytes(r[40:44], 'little') == crc(r)
def make(seed, right=False):
    p9, recs, tags = r9.make(seed); z = random.Random(f'v19 mine {seed}'); Q = z.choice((1, 2, 2, 3, 3, 3, 5, 7, 40)); I = z.choice((p9.I, 1, 2, 3))
    recs = recs if I == p9.I else [reissue(p9, I, r) for r in recs]
    p = Params(p9.A, p9.START_DAY, p9.DAYS, p9.N, I, p9.RUN_TAG, p9.LATE_FEE_FIRST, p9.LATE_FEE_REPEAT, p9.HOLD_DAYS, p9.F, Q)
    pool = z.choice(([0, 1, 2, 3], [77, 78, 79], [0, 4294967295, 4294967294], [z.randrange(2 ** 32) for _ in range(6)])); shop = {}
    stray = 0 if right else z.choice((.1, .25, .5)); new = []; late = []; n = 0
    def name(r, m): b = bytearray(r); b[72:76] = struct.pack('<I', m); return b
    wrong = lambda m: z.choice([b for b in (0, Q + 1, 65535, *range(1, min(Q, 9) + 1)) if b != p.bank(m)])
    end = U(recs[-1], 8, 8)
    for r in recs:
        while late and z.random() < .1: new.append(late.pop(0))
        k = U(r, 20, 2)
        if r[22] != 1 or k not in KIND or not crc_ok(r): new.append(r); continue
        ap = U(r, 68, 4); m = shop.setdefault(ap, z.choice(pool)) if ap else z.choice(pool); good = through(p, name(r, m))
        if z.random() >= stray: new.append(good); continue
        w = z.randrange(10); bad = through(p, name(r, m), wrong(m)); m2 = z.choice(pool + [(m + 1) % 2 ** 32]); other = through(p, name(r, m2))
        if w == 0: new.append(bad); tags[f'{k} wrong bank only'] += 1
        elif w == 1: new += [bad, good]; tags[f'{k} wrong then right'] += 1
        elif w == 2: new += [good, bad]; tags[f'{k} right then wrong'] += 1
        elif w == 3: new.append(bad); late.append(good); tags[f'{k} wrong, right much later'] += 1
        elif w == 4: new.append(other); tags[f'{k} other merchant'] += p.bank(m2) != p.bank(m)
        elif w == 5: new += [other, good]; tags[f'{k} other merchant, then the true one'] += 1
        elif w == 6 and k == 3: late.append(good); tags['record late'] += 1
        elif w == 7 and k == 3: tags['record never'] += 1
        elif w == 8 and k in (4, 8, 11):                    # to a bank's slot
            b = bytearray(good); d = z.randrange(p.slots(9), p.slots(19) + 1); b[16:20] = struct.pack('<I', d); k == 11 or b.__setitem__(slice(68, 72), struct.pack('<I', d)); seal(b); new += [bytes(b), good]; tags['to a PARTY slot'] += 1
        elif w == 9: b = bytearray(good); o = z.choice((98, 99, 102, 103, 127, 82, 101)); b[o] ^= z.choice((1, 128)); seal(b); new += [bytes(b), good]; tags['byte beside'] += 1
        else: new.append(good)
    new = new[:-1] + late + new[-1:]
    if right: new = [r for r in new if r[22] != 1 or U(r, 16, 4) < p.slots(9)]      # the condition of ACQUIRER-006
    return p, new, tags
def reissue(p, I, r):
    """the same record for a run with I issuers: right stays right, wrong wrong"""
    if r[22] != 1 or U(r, 20, 2) not in KIND or not crc_ok(r): return r
    a = U(r, 64, 4) - 1
    if not 0 <= a < p.A: return r
    b = bytearray(r); iss = U(r, 78, 2); b[78:80] = struct.pack('<H', 1 + a % I if iss == 1 + a % p.I else 60000); seal(b); return bytes(b)
def bare(r):
    if r[22] in (1, 2) and U(r, 20, 2) in KIND and r[44] & 1 and crc_ok(r): r = bytearray(r); r[100:102] = bytes(2); seal(r); return bytes(r)
    return r
def play(R, p, recs, check=False, every=False, mutate=()):
    m = Model(R, p, mutate); ctl = []; bad = {}; ck = Checker(); n = 0
    for r in recs:
        o = m.apply(r)
        if r[22] in (TICK, CHECKPOINT): ctl.append(bytes(m.table))
        if o == 'checkpoint':
            n += 1
            if check:
                for x in ck.check(m): bad.setdefault(x[0], (n, x))
            if every: m = resume(m, R)
    return m, ctl, bad, n
def theirs(p, recs, d):
    for q in (d, d + '/../refunds', d + '/../approval-parts', d + '/../mid-year-rule', d + '/../approval-life'):
        if q not in sys.path: sys.path.append(q)
    import acquirers_check as ac
    par = dict(R=19, Q=p.Q, F=p.F, A=p.A, START_DAY=p.START_DAY, DAYS=p.DAYS, N=p.N, I=p.I, RUN_TAG=p.RUN_TAG, LATE_FEE_FIRST=p.LATE_FEE_FIRST, LATE_FEE_REPEAT=p.LATE_FEE_REPEAT, HOLD_DAYS=p.HOLD_DAYS)
    for name, mk in (('a', ac.new_a), ('b', ac.new_b)):
        m = mk(par); ctl = []
        for r in recs:
            m.push(r)
            if r[22] in (TICK, CHECKPOINT): ctl.append(bytes(ac.table(m)))
        yield name, ctl, (bytes(ac.table(m)), b''.join(bytes(x) for x in m.egress), b''.join(bytes(x) for x in m.dlq)), ac.judged(par, recs)
def one(job):
    seed, d, right = job; p, recs, tags = make(seed, right); c = collections.Counter(tags); msg = []
    m, ctl, bad, n = play(19, p, recs, check=True); c.update(streams=1, records=len(recs), barriers=n, dead=len(m.dead))
    if bad: msg.append((seed, 'invariants', bad))
    x = play(19, p, recs, every=True)
    if x[1] != ctl or out(x[0]) != out(m): msg.append((seed, 'restart at every barrier'))
    for a in range(p.A):
        for k in range(p.N):
            q = m.approval(a, k); c['posted'] += q.posted > 0; c['posted to unassigned'] += q.acquirer == p.Q + 1; c['of these, record came later'] += q.acquirer == p.Q + 1 and q.legs & 1; c['code 4'] += q.response == 4
        for k in range(p.F): r = m.refund(a, k); c['refund credited'] += r.state; c['refund marked'] += r.wrong_bank; c['refund booked elsewhere than its purchase'] += bool(r.state and r.approval_slot and m.slot(r.approval_slot).acquirer not in (0, p.bank(r.merchant)))
    c['acquirer below 0'] += sum(m.party(p.I + k).position < 0 for k in range(p.Q))
    if right:
        size = p.slots(9) * 64; y = play(9, p, [bare(r) for r in recs])
        def f(t):
            t = bytearray(t[:size])
            for i in range(p.approval(0, 0), p.slot_count): t[64 * i + 40:64 * i + 42] = bytes(2)
            return bytes(t)
        if [f(t) for t in ctl] != y[1]: msg.append((seed, 'ACQUIRER-006 table'))
        if [bare(e) for e in m.egress] != y[0].egress: msg.append((seed, 'ACQUIRER-006 egress'))
        if len(m.dead) != len(y[0].dead) or any(a[45:48] != b[45:48] for a, b in zip(m.dead, y[0].dead)): msg.append((seed, 'ACQUIRER-006 dead'))
        c['streams with a posting'] += any(m.party(k).position for k in range(p.I + p.Q))
    if d:
        for name, ctl2, o, bad2 in theirs(p, recs, d):
            i = next((i for i, (x, y) in enumerate(zip(ctl, ctl2)) if x != y), None)
            if i is not None or o != out(m): msg.append((seed, f'differs from acquirers_{name}', i))
            if bad2: msg.append((seed, 'their invariants', bad2))
    return c, msg
def main(fn=one):
    q = argparse.ArgumentParser(); q.add_argument('n', type=int); q.add_argument('seed', type=int); q.add_argument('--author'); q.add_argument('--right', action='store_true'); q.add_argument('--procs', type=int, default=3); a = q.parse_args()
    tot = collections.Counter(); bad = []
    with Pool(a.procs) as pool:
        for c, m in pool.imap_unordered(fn, [(s, a.author, a.right) for s in range(a.seed, a.seed + a.n)], 2):
            tot += c; bad += m
            if tot['streams'] % 50 == 0: print(tot['streams'], len(bad), flush=True)
    for k, v in sorted(tot.items(), key=lambda t: str(t[0])): print(f'{k:46} {v}')
    print(len(bad), 'faults'); [print('  ', b) for b in bad[:20]]
if __name__ == '__main__': main()
