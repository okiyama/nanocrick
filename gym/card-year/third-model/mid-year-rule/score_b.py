import hashlib, datetime, model_b as m
from model_b import record, u, DAY_NS

P = dict(A=2, START_DAY=21184, DAYS=60, N=32, I=4, R=4, RUN_TAG=77, LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100)
C = m.Card(**P)
H = 3600 * 10**9
START, END = C.START_NS, C.END_NS
OK = BAD = 0


def T(mon, day, h=0, mi=0, s=0, y=2028):
    days = (datetime.date(y, mon, day) - datetime.date(1970, 1, 1)).days
    return days * DAY_NS + (h * 3600 + mi * 60 + s) * 10**9


def eq(name, got, want):
    global OK, BAD
    if got == want:
        OK += 1
    else:
        BAD += 1
        print('DIFF', name, 'model', got, 'example', want)


def op(a=0, day=10, ts=None, limit=1_000_000):
    ts = T(12, 31, 23, y=2027) if ts is None else ts
    return [record(1, ts, 1 + a, 1, pv=limit, payload=bytes([day]))]


def lim(v, ts, a=0):
    return [record(12, ts, 1 + a, 6, pv=v)]


def leg(cat, n, ts, amt=1000, a=0, issuer=None):
    ap = C.appr(a, n)
    pl = b''.join(x.to_bytes(k, 'little') for x, k in
                  ((1 + a, 4), (ap, 4), (7, 4), (5411, 2), (issuer or 1 + a % 4, 2)))
    return [record(3, ts, 1 + a if cat == 2 else ap, cat, pv=amt, payload=pl)]


def dec(n, ts, **kw): return leg(2, n, ts, **kw)
def req(n, ts, **kw): return leg(2, n, ts, **kw) + leg(3, n, ts, **kw)
def clr(n, ts, amt, a=0): return leg(4, n, ts, amt=amt, a=a)


def stream(data, gap=None, extra_cp=()):
    items = []
    t = START
    while t <= END:
        if not (gap and gap[0] < t < gap[1]):
            items.append((t, 0, 'tick'))
            if t % DAY_NS == 0:
                items.append((t, 1, 'cp'))
        t += H
    items += [(x, 1, 'cp') for x in extra_cp]
    items += [(u(r, 8, 8), 2, r) for r in data]
    items.sort(key=lambda x: (x[0], x[1]))
    out, e = [], 0
    for ts, _, what in items:
        if what == 'tick':
            out.append(record(0, ts, status=0xFC, layout=0))
        elif what == 'cp':
            e += 1
            out.append(record(e, ts, status=0xFF, layout=0))
        else:
            out.append(what)
    out.append(record(0, END, status=0xFE, layout=0))
    return out


class Run:
    def __init__(self, records, P_=P, switches={}, kill=None, at_kill=None, at_switch=None):
        c = m.Card(**P_)
        self.before, self.after = {}, {}
        for r in records:
            if r[22] == 0xFC:
                self.before[u(r, 8, 8)] = bytes(c.table)
            out = c.push(r)
            if r[22] == 0xFC:
                self.after[u(r, 8, 8)] = bytes(c.table)
            if out[0] == 'barrier':
                if out[1] in switches:
                    c.R = switches[out[1]]
                    if at_switch: at_switch(c)
                if out[1] == kill:
                    d = m.Card(**dict(P_, R=c.R))
                    d.table = bytearray(c.barriers[kill])
                    d.egress, d.dlq, d.barriers, d.last_epoch = c.egress, c.dlq, c.barriers, kill
                    if at_kill: at_kill(d)
                    c = d
        self.c = c


def view(table):
    c = m.Card.__new__(m.Card)
    c.__dict__.update(C.__dict__)
    c.table = bytearray(table)
    return c


def claimed(t, a=0):
    v = view(t)
    return tuple(v.g(1 + a, o, 2) for o in (40, 42, 44))


def otb(t, a=0): return view(t).g(1 + a, 8, 8, True)
def log(t, a=0): return view(t).g(1 + a, 16, 8)
def resp(t, ns, a=0):
    v = view(t)
    return [v.g(v.appr(a, n), 49, 1) for n in ns]


def L(name, data, lg, cl, ns, rs, ob, eg, a=0, tick=None, P_=P, extra=()):
    tick = tick or T(1, 12, 11)
    r = Run(stream(list(extra) + op() + data), P_=P_)
    eq(name + ' log', hex(log(r.before[tick], a)), hex(lg))
    eq(name + ' claimed', claimed(r.after[tick], a), cl)
    eq(name + ' responses', resp(r.after[tick], ns, a), rs)
    eq(name + ' otb', otb(r.after[tick], a), ob)
    eq(name + ' egress', len(r.c.egress), eg)
    eq(name + ' dlq', len(r.c.dlq), 1 if P_['R'] == 3 else 0)
    return r, r.after[tick]


t9, t5, t6, t7 = T(1, 12, 9), T(1, 12, 10, 5), T(1, 12, 10, 6), T(1, 12, 10, 7)
three = req(0, t5) + req(1, t6) + req(2, t7)
r, t = L('L1', lim(2, t9) + three, 0x511, (2, 2, 3), [0, 1, 2], [1, 1, 5], 998000, 2)
v = view(t)
eq('L1 approvals', [(v.g(v.appr(0, n), 48, 1), v.g(v.appr(0, n), 52, 4)) for n in range(3)], [(1, 1000), (1, 1000), (3, 0)])
eq('L1 holds', v.g(3, 8, 8), 2000)
L('L2', three, 0x111, (0, 0, 0), [0, 1, 2], [1, 1, 1], 997000, 3)
L('L3', lim(2, t9) + req(0, t5, amt=2000000) + req(1, t6, issuer=2) + req(2, t7), 0x542, (2, 2, 3), [0, 1, 2], [2, 4, 5], 1000000, 0)
L('L4', lim(1, t9) + req(0, t5) + req(1, t6, amt=2000000) + req(2, t7, issuer=2), 0x451, (1, 1, 3), [0, 1, 2], [1, 5, 4], 999000, 1)
L('L5', req(0, T(1, 12, 10, 1)) + req(1, T(1, 12, 10, 2)) + lim(1, T(1, 12, 10, 3)) + req(2, T(1, 12, 10, 4)) + req(3, t6),
  0x5111, (1, 1, 4), [0, 1, 2, 3], [1, 1, 1, 5], 997000, 3)
r, t = L('L6', lim(1, t9, a=1) + req(0, t5, a=1) + req(1, t6, a=1) + op(1, 20, t7) + req(2, T(1, 12, 10, 8), a=1),
         0x533, (1, 1, 3), [0, 1, 2], [3, 3, 5], 1000000, 0, a=1)
L('L7', lim(2, t9) + req(0, t5) + dec(0, t6) + req(1, t7), 0x11, (2, 2, 2), [0, 1], [1, 1], 998000, 2)
L('L8', lim(5, t9) + req(1, t5) + req(0, t6), 0x15, (5, 1, 2), [0, 1], [5, 1], 999000, 1)
L('L9', lim(5, t9) + req(3, t5), 0x1000, (5, 1, 4), [0, 1, 2, 3], [15, 15, 15, 1], 999000, 1)
L('L10', req(0, T(1, 12, 8, 5)) + lim(1, T(1, 12, 8, 30)) + dec(0, T(1, 12, 8, 40)) + req(1, T(1, 12, 8, 50)),
  0x51, (1, 1, 2), [0, 1], [1, 5], 999000, 1, tick=T(1, 12, 9))
r, t = L('L11', lim(5, t9) + req(16, t5) + req(0, t6), 0x5, (5, 1, 17), list(range(17)), [5] + [15] * 16, 1000000, 0)
v = view(t)
eq('L11 a16', (v.g(v.appr(0, 16), 48, 1), v.g(v.appr(0, 16), 49, 1), v.g(v.appr(0, 16), 0, 1) & 1), (3, 15, 1))
eq('L11 1..15', {v.g(v.appr(0, n), 48, 1) for n in range(1, 16)}, {0})
data = lim(16, t9)
for n in range(18):
    data += req(n, T(1, 12, 10, 5 + n))
L('L12', data, 0x1111111111111111, (16, 16, 18), list(range(18)), [1] * 16 + [15, 15], 984000, 16)
L('L13', lim(65535, t9) + three, 0x111, (65535, 3, 3), [0, 1, 2], [1, 1, 1], 997000, 3)

r = Run(stream(op() + lim(2, t9) + req(0, t5) + dec(0, T(1, 12, 12, 5)) + dec(0, T(1, 15, 12, 5)) + req(1, T(1, 16, 10, 7))))
t = r.after[T(1, 16, 11)]
eq('L14', (claimed(t), otb(t), resp(t, [0, 1]), len(r.c.egress)), ((2, 2, 2), 998000, [1, 1], 2))

r = Run(stream(op() + lim(2, t9) + lim(9, T(1, 12, 9, 30)) + lim(1, T(1, 13, 9, 30)) + three))
for tk in (T(1, 12, 11), T(1, 13, 10)):
    t = r.after[tk]
    eq('L15', (claimed(t), otb(t), resp(t, [0, 1, 2]), len(r.c.egress), len(r.c.dlq)), ((2, 2, 3), 998000, [1, 1, 5], 2, 0))

r = Run(stream(op() + lim(1, t9) + req(0, t5) + req(1, t6, amt=2500) + clr(1, T(1, 12, 12, 0, 1), 2500)))
t = r.after[T(1, 12, 13)]
v = view(t)
h = v.appr(0, 1)
eq('L16 slot', (h, v.g(h, 48, 1), v.g(h, 49, 1), v.g(h, 50, 1), v.g(h, 52, 4), v.g(h, 56, 4), v.g(h, 60, 4)),
   (10, 3, 5, 1, 0, 2500, 1083600))
eq('L16 ledger', (v.g(3, 0, 8), v.g(3, 8, 8), v.g(3, 16, 8), v.g(3, 26, 2), otb(t), claimed(t)),
   (2500, 1000, 2500, 1, 996500, (1, 1, 2)))

r = Run(stream(op() + lim(2, T(1, 5, 9)) + req(0, T(1, 10, 10, 5)) + req(1, T(1, 10, 10, 6)) +
               req(2, T(1, 10, 23, 59, 59)) + req(3, T(1, 11, 0, 0, 0))))
for tk, cl, ob, rs in ((T(1, 10, 11), (2, 2, 2), 998000, [1, 1]), (T(1, 11), (2, 0, 3), 998000, [1, 1, 5]),
                       (T(1, 11, 1), (2, 1, 4), 997000, [1, 1, 5, 1])):
    t = r.after[tk]
    eq('L17', (claimed(t), otb(t), resp(t, range(len(rs)))), (cl, ob, rs))

r = Run(stream(op() + lim(1, T(1, 5, 9)) + req(0, T(1, 10, 23, 59, 59)) + req(1, T(1, 11, 0, 0, 1))))
eq('L18 a', claimed(r.after[T(1, 11)]), (1, 0, 1))
t = r.after[T(1, 11, 1)]
eq('L18 b', (claimed(t), otb(t), resp(t, [0, 1]), len(r.c.egress)), ((1, 1, 2), 998000, [1, 1], 2))

r = Run(stream(op() + lim(2, T(1, 5, 9)) + req(0, T(1, 10, 21, 5)) + req(1, T(2, 11, 21, 5)) + req(2, T(2, 12, 0, 10)),
               gap=(T(1, 10, 21), T(2, 12))))
t = r.before[T(2, 12)]
eq('L19 before', (log(t), claimed(t)), (0x11, (2, 2, 2)))
t = r.after[T(2, 12)]
v = view(t)
eq('L19 stmts', [tuple(v.g(s, o, 4) for o in (28, 32, 24)) for s in (5, 6)], [(21226, 21248, 21193), (21226, 21248, 21224)])
eq('L19 after', claimed(t), (2, 0, 2))
t = r.after[T(2, 12, 1)]
eq('L19 end', (claimed(t), otb(t), resp(t, [0, 1, 2]), len(r.c.egress)), ((2, 1, 3), 997000, [1, 1, 1], 3))

r = Run(stream(op() + op(1, 20) + lim(3, T(1, 5, 9)) + lim(3, T(1, 5, 9), a=1) + req(0, T(1, 10, 10, 5)) + req(0, T(1, 10, 10, 5), a=1)))
for tk, a0, a1 in ((T(1, 11), (3, 0, 1), (3, 1, 1)), (T(1, 21), (3, 0, 1), (3, 0, 1))):
    eq('L20', (claimed(r.after[tk]), claimed(r.after[tk], 1)), (a0, a1))

r = Run(stream(op() + lim(1, T(1, 5, 9), a=1) + req(0, T(1, 6, 10, 5), a=1) + op(1, 10, T(1, 12, 9)) +
               req(1, T(1, 12, 10, 8), a=1) + req(2, T(2, 11, 0, 10), a=1)))
eq('L21 responses', resp(r.after[T(2, 11, 1)], [0, 1, 2], 1), [3, 5, 1])
eq('L21 a', claimed(r.after[T(1, 12, 11)], 1), (1, 1, 2))
eq('L21 b', claimed(r.after[T(2, 11)], 1), (1, 0, 2))
t = r.after[T(2, 11, 1)]
eq('L21 c', (claimed(t, 1), otb(t, 1)), ((1, 1, 3), 999000))

r = Run(stream(op() + lim(1, T(2, 15, 9)) + req(0, T(2, 15, 10, 5)) + req(1, T(2, 29, 10, 5))))
t = r.c.barriers[61]
eq('L22', (resp(t, [0, 1]), claimed(t), otb(t)), ([1, 5], (1, 1, 2), 999000))

card = m.Card(**P)
ts = T(1, 12, 9)
bad = [record(1, ts, 1, 6, pv=0), record(1, ts, 1, 6, pv=65536), record(1, ts, 1, 6, pv=-1),
       record(1, ts, 1, 6, pv=2, payload=b'\1'), record(1, ts, 1, 6, pv=2, sv=1), record(1, ts, 3, 6, pv=2),
       record(1, ts, 0, 6, pv=2), record(1, T(3, 1), 1, 6, pv=2)]
eq('L23', [card.push(x) for x in bad], [('dlq', 11, 0)] * 8)
eq('L23 slots', any(card.table), False)
eq('L23 end ns', T(3, 1), END)

r, t = L('L24', lim(2, t9) + three, 0x111, (0, 0, 0), [0, 1, 2], [1, 1, 1], 997000, 3, P_=dict(P, R=3))
eq('L24 bytes', t[64 + 40:64 + 48], bytes(8))

x = record(12, 1833526800000000000, 1, 6, pv=2)
eq('L25', (x.hex(), u(x, 40, 4), T(2, 7, 9)),
   ('0c0000000000000000a02800e9fe7119' '01000000060001a00200000000000000' '0000000000000000c9f7d75101000000' + '00' * 80,
    0x51D7F7C9, 1833526800000000000))


# Year Y
def Y(limit=2, extra=(), extra_cp=()):
    d = (op() + req(0, T(1, 5, 9, 30), amt=600000) + clr(0, T(1, 5, 15, 15), 600000) + req(1, T(1, 30, 10, 5), amt=50000) +
         (lim(limit, T(2, 7, 9)) if limit else []) + req(2, T(2, 8, 10, 5)) + req(3, T(2, 8, 10, 6)) +
         req(4, T(2, 9, 10, 5)) + clr(1, T(2, 10, 12), 50000) + req(5, T(2, 12, 10, 5)) + list(extra))
    return stream(d, extra_cp=extra_cp)


def sha(t): return hashlib.sha256(t).hexdigest()


def requests_of(egress): return [(u(e, 68, 4) - 9) for e in egress]


y = Y()
eq('Y count', len(y), 1519)
w1 = Run(y)
B = w1.c.barriers
eq('W1 egress', requests_of(w1.c.egress), [0, 1, 2, 3, 5])
eq('W1 dlq', len(w1.c.dlq), 0)
t = B[11]
v = view(t)
eq('W stmt5', (v.g(5, 16, 8), v.g(5, 44, 4), v.g(5, 32, 4)), (600000, 6000, 21219))


def row(t):
    v = view(t)
    return (v.g(1, 4, 2), otb(t), claimed(t), v.g(3, 0, 8), v.g(3, 8, 8), v.g(3, 56, 1), v.g(3, 58, 2), v.g(3, 24, 2))


for e, want, h in (
        (38, (2, 347000, (0, 0, 0), 603000, 50000, 1, 3000, 1), '914c85af92c93ffdedb4188263c37ae5d45ff1e057f75ad51e78b0721afaad03'),
        (39, (2, 347000, (2, 0, 0), 603000, 50000, 1, 3000, 1), 'c28ad5e6b6703d4c40dbea53933d3a5427bfd16ceb781fddd61d60bcb6b68054'),
        (40, (4, 345000, (2, 2, 4), 603000, 52000, 1, 3000, 1), 'ad42d8b60cee51e4de947b8815dd304a08ae059f3e43a6f7500ec42b1d68f785'),
        (41, (5, 345000, (2, 2, 5), 603000, 52000, 1, 3000, 1), '24a445c2f6a2b61bb866bef314d520504f539a4bd9574d8b4bcbb06479325a60'),
        (42, (5, 345000, (2, 0, 5), 653000, 2000, 0, 0, 2), '4df694514c38b6d3dd4d1dc5be0be946b3decc2ef9f675e1e201ef040e9bf225'),
        (61, (6, 344000, (2, 1, 6), 653000, 3000, 0, 0, 2), '969a425736238725da1013bf36666820d5f99e571248cb17c084ae9b41f48ba9')):
    eq('W1 row %d' % e, row(B[e]), want)
    eq('W1 sha %d' % e, sha(B[e]), h)
v = view(B[42])
eq('W1 stmt6', tuple(v.g(6, o, n) for o, n in ((0, 8), (8, 8), (42, 2), (16, 8), (44, 4), (41, 1), (32, 4))),
   (600000, 50000, 3000, 653000, 9530, 1, 21248))
v = view(B[61])
eq('W1 appr', (v.appr(0, 4), v.g(v.appr(0, 4), 49, 1), v.g(v.appr(0, 4), 48, 1), [v.g(v.appr(0, n), 48, 1) for n in (2, 3, 5)]),
   (13, 5, 3, [1, 1, 1]))


def same(name, r, base=w1, first=1):
    eq(name + ' tables', [e for e in base.c.barriers if e >= first and r.c.barriers[e] != base.c.barriers[e]], [])
    eq(name + ' outputs', (r.c.egress == base.c.egress, r.c.dlq == base.c.dlq), (True, True))


R3 = dict(P, R=3)
w2 = Run(y, R3, {38: 4})
same('W2', w2)
for e, wb, ob, b40 in ((38, 2, 347000, bytes(8)), (40, 4, 345000, bytes.fromhex('0200020004000000'))):
    v = view(w2.c.barriers[e])
    eq('W2 auth %d' % e, (v.g(1, 2, 2), v.g(1, 4, 2), v.g(1, 8, 8), v.g(1, 24, 4), w2.c.barriers[e][104:112]), (wb, wb, ob, 1000000, b40))
for e in range(1, 38):
    same('W3 %d' % e, Run(y, R3, {e: 4}))
same('W4', Run(y, R3, {10: 4, 20: 3, 30: 4, 35: 3, 38: 4}))

y5 = Y(extra_cp=[T(1, 30, 10, 10)])
full5 = Run(y5)
w5 = Run(y5, R3, {31: 4})
same('W5', w5, full5)
for e, auth, ap, ch, h in ((31, (1, 2, 1, 50000, 400000), (1, 0, 0), 0, '0b8aa10949d83ead58b0bd7bc51fbb94730f412160da2c3e3c90baf53212ebbf'),
                           (32, (2, 2, 0, 0, 350000), (1, 1, 1), 50000, '88ecc0644f82a594da204f338b1badc3b75d99da6f6f12457311f181f04ab522')):
    t = w5.c.barriers[e]
    v = view(t)
    eq('W5 auth %d' % e, (v.g(1, 2, 2), v.g(1, 4, 2), v.g(1, 16, 8), v.g(1, 28, 4), v.g(1, 8, 8)), auth)
    eq('W5 appr %d' % e, (v.g(10, 0, 1), v.g(10, 49, 1), v.g(10, 48, 1)), ap)
    if e == 32:
        eq('W5 hold', v.g(10, 52, 4), 50000)
    eq('W5 ledger %d' % e, v.g(3, 8, 8), ch)
    eq('W5 sha %d' % e, sha(t), h)
eq('W5 last', sha(w5.c.barriers[62]), '969a425736238725da1013bf36666820d5f99e571248cb17c084ae9b41f48ba9')

w6 = Run(y, R3, {38: 4}, kill=40)
same('W6', w6)
eq('W6 claimed', claimed(w6.c.barriers[40]), (2, 2, 4))
y6 = Y(extra=dec(3, T(2, 9, 9, 10)))
w6b = Run(y6, R3, {38: 4}, kill=40)
same('W6 leg', w6b)
eq('W6 leg 41', (claimed(w6b.c.barriers[41]), sha(w6b.c.barriers[41]) == sha(B[41])), ((2, 2, 5), True))

y7 = stream(op() + lim(3, T(2, 7, 9)) + req(0, T(2, 8, 10, 5)) + req(1, T(2, 8, 10, 6)) + req(2, T(2, 9, 10, 5)) + req(3, T(2, 9, 10, 6)))
w7 = Run(y7, kill=40)
for e, cl, ob in ((40, (3, 2, 2), 998000), (41, (3, 3, 4), 997000)):
    eq('W7 %d' % e, (claimed(w7.c.barriers[e]), otb(w7.c.barriers[e])), (cl, ob))
eq('W7 resp', (resp(w7.c.barriers[41], [2, 3]), len(w7.c.egress)), ([1, 5], 3))
eq('W7 sha', sha(w7.c.barriers[61]), 'cd6650c3bdf1b4c01b66c1d1970a19a4d7de875f8d7f8ed8a85f24437823c769')

y8 = Y(extra=lim(0, T(1, 20, 9)))
full8 = Run(y8)
w8 = Run(y8, R3, {38: 4})
same('W8', w8, full8)
eq('W8 tables = W1', [e for e in B if full8.c.barriers[e] != B[e]], [])
eq('W8 outputs', (full8.c.egress == w1.c.egress, len(full8.c.dlq), u(full8.c.dlq[0], 46, 2), full8.c.dlq[0][45]), (True, 1, 11, 0))
eq('W8 offer', m.offer_r3_until(P, y8, 38), False)


def diff(name, r, first, sh, r4, eg):
    eq(name + ' first', min(e for e in B if r.c.barriers[e] != B[e]), first)
    eq(name + ' request4', resp(r.c.barriers[61], [4])[0], r4)
    eq(name + ' egress', len(r.c.egress), eg)
    if sh:
        eq(name + ' sha', sha(r.c.barriers[61]), sh)


S9 = 'b89fda8982f4d57bcb7c4cd17e430716fac15d3340bcee6a5eac98afb8c959d6'
w9 = Run(y, R3)
diff('W9', w9, 39, S9, 1, 6)
eq('W9 claimed', (claimed(w9.c.barriers[39]), len(w9.c.dlq)), ((0, 0, 0), 1))
w10 = Run(y, R3, {39: 4})
diff('W10', w10, 39, S9, 1, 6)


def zero(c): c.p(1, 42, 2, 0)


w11 = Run(y, kill=40, at_kill=zero)
diff('W11', w11, 41, 'a12bad2fb1cf2db130e5cc6ef29149b3c09f68271759c131ac05845f36bf91aa', 1, 6)
eq('W11 41', (claimed(w11.c.barriers[41]), otb(w11.c.barriers[41])), ((2, 1, 5), 344000))
same('W11 kill 42', Run(y, kill=42, at_kill=zero))
w12 = Run(y, switches={40: 3})
diff('W12', w12, 41, 'f86fd94b83cb664df98f041f594ef36a1e287bb594d716597148cc63995cd6c5', 1, 6)
eq('W12 41', (claimed(w12.c.barriers[41]), view(w12.c.barriers[41]).g(1, 4, 2)), ((2, 2, 4), 5))


def empty(c): c.table = bytearray(len(c.table))


w13 = Run(y, R3, {38: 4}, at_switch=empty)
diff('W13', w13, 39, None, 3, 2)
a1 = bytearray(w13.c.barriers[39][64:128])
eq('W13 auth', (u(a1, 40, 2), any(a1[:40]) or any(a1[42:])), (2, False))

eq('W14', [m.offer_r3_until(P, y, e) for e in (39, 62, None)], [False, False, False])

wa = Run(Y(65535))
wb = Run(Y(None), R3)
eq('W15 approvals', (requests_of(wa.c.egress), requests_of(wb.c.egress)), ([0, 1, 2, 3, 4, 5],) * 2)
eq('W15 outputs', (wa.c.egress == wb.c.egress, wa.c.dlq == wb.c.dlq), (True, True))
ta, tb = wa.c.barriers[61], wb.c.barriers[61]
eq('W15 diff bytes', sorted({(i // 64, i % 64) for i in range(len(ta)) if ta[i] != tb[i]}) and
   all(i // 64 == 1 and 40 <= i % 64 <= 45 for i in range(len(ta)) if ta[i] != tb[i]), True)
eq('W15 claimed', (claimed(ta), claimed(tb)), ((65535, 1, 6), (0, 0, 0)))
eq('W15 rest', (otb(ta), otb(tb), view(ta).g(3, 8, 8), view(tb).g(3, 8, 8)), (343000, 343000, 4000, 4000))
print('equal', OK, 'not equal', BAD)
