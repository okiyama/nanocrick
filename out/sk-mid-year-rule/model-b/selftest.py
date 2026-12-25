import model as m, checker
from model import record, u, DAY_NS

P = dict(A=2, START_DAY=21184, DAYS=91, N=40, I=4, R=4, RUN_TAG=7)
H = 3_600 * 10**9
T0 = 21184 * DAY_NS
C = m.Card(**P)


def op(a=0, limit=1_000_000, day=1, ts=T0 - H):
    return record(1, ts, 1 + a, 1, pv=limit, payload=bytes([day]))


def lim(v, a=0, **kw):
    return record(2, kw.pop('ts', T0 + H), 1 + a, 6, pv=v, **kw)


def leg(cat, n, amt=100, a=0, issuer=None, ts=T0 + H):
    ap = C.appr(a, n)
    pl = b''.join(v.to_bytes(k, 'little') for v, k in
                  ((1 + a, 4), (ap, 4), (5, 4), (5411, 2), (issuer if issuer else 1 + a % 4, 2)))
    return record(3, ts, 1 + a if cat == 2 else ap, cat, pv=amt, payload=pl)


def dec(n, **kw):
    return leg(2, n, **kw)


def tick(t):
    return record(0, t, status=0xFC, layout=0)


def cp(e):
    return record(e, T0, status=0xFF, layout=0)


def go(recs, **kw):
    c = m.Card(**dict(P, **kw))
    out = [c.push(r) for r in recs]
    return c, out


def f(c, a=0):
    return tuple(c.g(1 + a, off, 2) for off in (40, 42, 44))


n_pass = 0


def eq(name, got, want):
    global n_pass
    assert got == want, (name, got, want)
    n_pass += 1


ka = lim(2, ts=1_833_526_800_000_000_000)
ka = record(12, 1_833_526_800_000_000_000, 1, 6, pv=2)
eq('158 bytes', ka.hex(), '0c0000000000000000a02800e9fe7119' '01000000060001a00200000000000000'
   '0000000000000000c9f7d75101000000' + '00' * 80)
eq('158 crc', u(ka, 40, 4), 0x51D7F7C9)
c, o = go([lim(2)]); eq('set closed account', f(c), (2, 0, 0))
c, o = go([lim(2), lim(9)]); eq('second set ignored', f(c), (2, 0, 0))
eq('r3 dlq', go([lim(2)], R=3)[1][0], ('dlq', 11, 0))
eq('r1 dlq', go([lim(2)], R=1)[1][0], ('dlq', 11, 0))
eq('zero', go([lim(0)])[1][0], ('dlq', 11, 0))
eq('65536', go([lim(65536)])[1][0], ('dlq', 11, 0))
eq('negative', go([lim(-1)])[1][0], ('dlq', 11, 0))
eq('65535', f(go([lim(65535)])[0]), (65535, 0, 0))
eq('payload', go([lim(1, payload=b'\x01')])[1][0], ('dlq', 11, 0))
eq('sv', go([lim(1, sv=1)])[1][0], ('dlq', 11, 0))
eq('not auth', go([record(2, T0, 3, 6, pv=1)])[1][0], ('dlq', 11, 0))
eq('slot range', go([record(2, T0, 10**6, 6, pv=1)])[1][0], ('dlq', 8, 0xFF))
eq('no crc', go([lim(1, flags=0)])[1][0], ('dlq', 11, 0))
c, o = go([op(), dec(0)]); eq('no limit', (f(c), o[1]), ((0, 0, 0), ('code', 1)))
c, o = go([op(), lim(1), dec(0), dec(1)]); eq('refused', (o[3], f(c)), (('code', 5), (1, 1, 2)))
eq('holds unchanged', (c.g(1, 28, 4), len(c.egress)), (100, 1))
eq('log', c.g(1, 16, 8), 0x51)
c, o = go([op(), lim(2), dec(5), dec(3)]); eq('lower n', (o[3], f(c)), (('code', 5), (2, 1, 6)))
c, o = go([op(), lim(2), dec(0), dec(0)]); eq('resend', (o[3][0], f(c)), ('taken', (2, 1, 1)))
c, o = go([op(), dec(0), lim(2), dec(0)]); eq('old resend counted', f(c), (2, 1, 1))
c, o = go([op(), lim(2), dec(20)]); eq('beyond', (o[2], f(c), c.g(1, 4, 2)), (('beyond', True), (2, 1, 21), 21))
c, o = go([op(), lim(1), dec(0, issuer=3), dec(1)]); eq('no route counts', (o[2], o[3]), (('code', 4), ('code', 5)))
c, o = go([op(), lim(1), dec(0), dec(1, issuer=3)]); eq('refused no route', o[3], ('code', 4))
c, o = go([lim(1), dec(0), dec(1)]); eq('closed', (o[1], o[2]), (('code', 3), ('code', 3)))
c, o = go([op(limit=1), lim(1), dec(0, amt=9), dec(1, amt=9)]); eq('funds then limit', (o[2], o[3]), (('code', 2), ('code', 5)))
base = [op(), tick(T0), lim(1), dec(0), dec(1), leg(3, 0), leg(3, 1), tick(T0 + 2 * H), cp(1)]
c, o = go(base)
eq('responses', (c.g(c.appr(0, 0), 49, 1), c.g(c.appr(0, 1), 49, 1)), (1, 5))
eq('declined', (c.g(c.appr(0, 1), 48, 1), c.g(c.appr(0, 1), 52, 4), c.g(c.ledger(0), 8, 8)), (3, 0, 100))
eq('tick keeps', f(c), (1, 1, 2))
c, o = go(base + [tick(T0 - H)]); eq('ignored tick', f(c), (1, 1, 2))
c, o = go(base + [tick(T0 + DAY_NS)]); eq('close resets', f(c), (1, 0, 2))
c, o = go(base + [tick(T0 + DAY_NS), dec(2)]); eq('next cycle', o[-1], ('code', 1))
c, o = go([tick(T0), lim(1), dec(0), tick(T0 + DAY_NS)]); eq('closed account keeps count', f(c), (1, 1, 1))
eq('invariants', checker.check_stream(P, base + [tick(T0 + DAY_NS), cp(2), dec(2), cp(3)]), set())
# switch
s = [op(), tick(T0), cp(1), lim(1), dec(0), leg(3, 0), cp(2), dec(1), tick(T0 + DAY_NS), cp(3)]
full = m.run(P, s)
ch = m.changed_run(dict(P, R=3), s, {1: 4})
eq('early switch', (ch.table, ch.egress, ch.dlq, ch.barriers), (full.table, full.egress, full.dlq, full.barriers))
late = m.changed_run(dict(P, R=3), s, {2: 4})
eq('late switch differs', (late.table != full.table, len(late.dlq), len(full.dlq)), (True, 1, 0))
eq('offer no stop', m.offer_r3_until(P, s, None), False)
eq('offer ok', m.offer_r3_until(P, s, 1), True)
eq('offer after set', m.offer_r3_until(P, s, 2), False)
eq('offer no such epoch', m.offer_r3_until(P, s, 9), False)
# K1
k1 = [op(), lim(2), cp(1), dec(0), cp(2)]
eq('K1 table', f(m.changed_run(dict(P, R=3), k1, {1: 4})), (0, 0, 0))
print(n_pass, 'passed')
