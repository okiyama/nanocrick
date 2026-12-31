"""Own streams for version 21, aimed at the hard places: a number used before the record that creates it with no commit between, ends first, second numbers, one number for two
accounts, requests that name an account, damaged and CRC-less records, rejected creations, rejected CHECKPOINTs, records behind an END_OF_STREAM."""
import random, struct, collections
from resolver21 import *
import random_v12 as r12
H = 3600 * 10 ** 9; TOP = 99_999_999
MODES = [(1, 1), (2, 1), (3, 0), (4, 0), (4, 0), (5, 0), (6, 0), (6, 5)]
def leg_(p, k, num, meant, n, t, x, mode, shop, issuer, ans, z, acct=0, dom=0):
    """k 2 or 3; `meant`: the account slot for which the value is made."""
    b = bytearray(pack(0, t, dom, k, 1, 0xA0, x, struct.pack('<IIIHHI', acct, n, shop, 5411, issuer, ans), sec=num)); b[84], b[85] = mode
    if mode[1] & 1:
        o = bytearray(b); o[64:72] = struct.pack('<II', meant, (p.approval(meant - 1, n) if n < p.N else 0) & 0xFFFFFFFF); b[88:96] = front.value(o)
    seal(b); return b
def make(seed, small=False):
    z = random.Random(f'v21 {seed}'); A = z.choice((2, 3, 4, 5)); I = z.choice((1, 1, 2, 3)); N = z.choice((3, 20, 20)) if not small else 20
    p = Params(A=A, START_DAY=21184, DAYS=z.choice((2, 31, 40)), N=N, I=I, RUN_TAG=z.choice((1, 77, 2 ** 63 + 5)), LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100, HOLD_DAYS=7, STANDIN_TIMER_MS=2000, STANDIN_MAX_AMOUNT=20000, STANDIN_DAY_SUM=50000, STANDIN_DAY_COUNT=5)
    T = collections.Counter(); D = {(a, c): cred.drawn(c, 1 + a % I, z.randrange(10 ** 8)) for a in range(A) for c in range(4)}; alt = {k: cred.drawn(k[1], 1 + k[0] % I, z.randrange(10 ** 8)) for k in D}
    KIND = {k: z.choice((1, 2, 3) if k[1] < 3 else (4, 5, 6, 7)) for k in D if k[1]}; nxt = [0] * A; out = []; epoch = 0; t = p.START_DAY * DAY_NS - 2 * H
    def cre(a, c, act, num):
        k = KIND[a, c]; pl = struct.pack('<BBBBI', 1, k, z.choice((0, 1, 3)), 0, 77 if k in (2, 6, 7) else 0) if act == 1 else struct.pack('<BBBBI', 2, 0, 0, 0, 0)
        return pack(0, t, 1 + a, 12, 1, 0xA0, z.choice((500, 40000, TOP)) if act == 1 and c == 3 else TOP, pl, sec=num)
    def opn(a, num, cyc=None): return pack(0, t, 1 + a, 1, 1, 0xA0, z.choice((60000, 100000)), bytes([cyc or z.randint(1, 28)]), sec=num)
    todo = [(a, c) for a in range(A) for c in range(4)]; z.shuffle(todo); steps = z.randint(25, 70) if small else z.randint(60, 200); eos = z.randrange(steps) if z.random() < .15 else None; made = []
    for i in range(steps):
        t += z.choice((0, 10 ** 9, 60 * 10 ** 9, 60 * 10 ** 9, H // 3)) if not (p.DAYS > 2 and z.random() < .01) else z.randint(1, 9) * DAY_NS
        w = z.random()
        if i == eos: out.append(eos_(t)); T['END_OF_STREAM inside'] += 1; continue
        if w < .16 and todo:
            a, c = todo.pop(); num = D[a, c]
            if c == 0: r = opn(a, num)
            else: r = cre(a, c, 2 if z.random() < .12 else 1, num); T['end first'] += r[64] == 2
            made.append((a, c)); out.append(r)
        elif w < .26:                                                           # hostile or repeated creations
            a, c = z.randrange(A), z.randrange(4); num = z.choice((D[a, c], alt[a, c])); k = z.randrange(7)
            if k == 0: r = opn(a, num, 29) if c == 0 else bytearray(cre(a, c, 1, num)); r = bytearray(r); (c and r.__setitem__(65, 0)); seal(r)
            elif k == 1: b = z.randrange(A); r = cre(a, c, 1, D[b, c]) if c else opn(a, D[b, 0]); T['a number of another place'] += 1
            elif k == 2 and c: r = cre(a, c, 2, num); T['end, maybe by another number'] += 1
            elif k == 3: r = bytearray(cre(a, c, 1, num) if c else opn(a, num)); r[44] = 0
            elif k == 4: r = bytearray(cre(a, c, 1, num) if c else opn(a, num)); r[z.randrange(128)] ^= 1 << z.randrange(8)
            elif k == 5: r = bytearray(cre(a, c, 1, num) if c else opn(a, num)); r[z.choice((16, 20, 32, 45, 64))] ^= 1; seal(r)
            else: r = cre(a, c, 1, num) if c else opn(a, num)
            out.append(bytes(r))
        elif w < .74:
            a, c = z.randrange(A), z.choice((0, 0, 0, 1, 2, 3)); num = D[a, c] if z.random() < .85 else z.choice((alt[a, c], cred.drawn(c, 1 + a % I, z.randrange(10 ** 8)), 0, D[a, c] + 1, 1 << 63)); n = nxt[a]
            mode = z.choice(MODES); k = KIND.get((a, c))
            if k: mode = {1: (2, 1), 2: (5, 0), 3: (6, 0)}.get(k, z.choice(((4, 0), (5, 0), (6, 5)))) if z.random() < .85 else mode
            if z.random() < .06: n = z.choice((N, N - 1, N + 5, 0, 2 ** 32 - 1))
            x = z.choice((100, 100, 700, 5000, 19999, 60000)); ans = z.choice((0, 0, 0, 2000, 2001, 2 ** 32 - 1)); iss = 1 + a % I if z.random() < .95 else 9; meant = 1 + a if z.random() < .95 else 1 + (a + 1) % A
            legs = []
            for q in (2, 3):
                num2 = num if q == 2 or z.random() < .97 else D[z.randrange(A), z.randrange(4)]; g = leg_(p, q, num2, meant, n, t, x, mode, 77 if z.random() < .9 else 78, iss, ans, z); u = z.random()
                if u < .02: g[16:20] = struct.pack('<I', z.choice((1, 1 + a, p.approval(a, 0), p.slot_count))); seal(g); T['a leg with a domain_id'] += 1
                elif u < .04: g[64:68] = struct.pack('<I', 1 + a); seal(g); T['a leg with an account_slot'] += 1
                elif u < .05: g[44] = 0; T['a leg without a CRC'] += 1
                elif u < .06: g[z.randrange(128)] ^= 1; T['a damaged leg'] += 1
                elif u < .07: g[45] = 1; seal(g)
                elif u < .08: g[84] = 0; seal(g)
                legs.append(bytes(g))
            if z.random() < .1: legs.pop(z.randrange(2))
            if z.random() < .05: legs += legs
            out += legs
            if n == nxt[a] and nxt[a] < N - 1: nxt[a] += 1
        elif w < .80:
            a = z.randrange(A); out.append(z.choice((lambda: clearing(p, a, z.randrange(N), t, 700, merchant=77, mcc=5411), lambda: advice(p, a, z.randrange(N), t, 100), lambda: limit_set(p, a, t, z.randint(1, 5)), lambda: payment(p, a, z.randrange(4), t, 500)))())
        elif w < .90: epoch += 1; out.append(checkpoint(t, epoch))
        elif w < .93: out.append(checkpoint(t, max(0, epoch - z.randrange(2)))); T['a rejected CHECKPOINT'] += 1
        elif w < .94: g = bytearray(checkpoint(t, epoch + 5)); g[40] ^= 1; out.append(bytes(g)); T['a damaged CHECKPOINT'] += 1
        elif w < .97: out.append(tick(t))
        else: a = z.randrange(A); b = bytearray(clearing(p, a, 0, t, 5)); b[32:40] = struct.pack('<Q', D[a, 0]); seal(b); out.append(bytes(b)); T['a clearing with a number'] += 1
    epoch += 6; out.append(checkpoint(t, epoch)); return p, [numbered(r, i) for i, r in enumerate(out)], T
def numbered(r, i):
    """A message number of its own for every sound data record, so that a dead letter names its record."""
    if r[22] != 1 or not r[44] & 1 or U(r, 40, 'I') != crc(r): return r
    g = bytearray(r); g[:8] = struct.pack('<Q', 1000 + i); seal(g); return bytes(g)
def eos_(t): return eos(t)
def early(p, src):
    """(number, index of the request, index of the creation) for numbers used before they are bound with no accepted CHECKPOINT between."""
    y = Year(p); first = {}; hit = []; ep = 0
    for i, b in enumerate(src):
        l0 = set(y.l.bound); o = y.push(b)
        if o == 'checkpoint': first = {}
        elif b[22] == 1 and U(b, 20, 'H') in (2, 3) and o == ('dead', 11): first.setdefault(U(b, 32, 'Q'), i)
        for v in set(y.l.bound) - l0:
            if v in first: hit.append((v, first[v], i))
    return hit
def from12(seed):
    """A stream of the version 12 inspector's generator, turned into one of version 21: every number drawn, requests without an account."""
    p, recs, tags = r12.make(seed); z = random.Random(f'conv {seed}'); D = {}; used = set(); out = []; P0 = p.approval(0, 0)
    def d(a, c):
        while (a, c) not in D:
            v = cred.drawn(c, 1 + a % p.I, z.randrange(10 ** 8))
            if v not in used: used.add(v); D[a, c] = v
        return D[a, c]
    for r in recs:
        g = bytearray(r); k = U(r, 20, 'H')
        if r[22] != 1 or U(r, 40, 'I') != crc(r) or not r[44] & 1: out.append(bytes(r)); continue
        if k == 1 and 1 <= U(r, 16, 'I') <= p.A and not U(r, 32, 'Q'): g[32:40] = struct.pack('<Q', d(U(r, 16, 'I') - 1, 0))
        elif k == 12 and 1 <= U(r, 16, 'I') <= p.A:
            c = cred.class_of(U(r, 32, 'Q'), U(r, 16, 'I') - 1, p.I)
            if c: g[32:40] = struct.pack('<Q', d(U(r, 16, 'I') - 1, c))
        elif k in (2, 3):
            a, ap = U(r, 64, 'I') - 1, U(r, 68, 'I')
            if 0 <= a < p.A and P0 + a * p.N <= ap < P0 + a * p.N + p.N and U(r, 16, 'I') == (a + 1 if k == 2 else ap):
                c = cred.class_of(U(r, 32, 'Q'), a, p.I); right = r[85] & 1 and r[88:96] == front.value(r)
                g[32:40] = struct.pack('<Q', d(a, c) if c is not None else U(r, 32, 'Q'))
                if right: g[88:96] = front.value(g)
                g[16:20] = bytes(4); g[64:72] = struct.pack('<II', 0, ap - P0 - a * p.N)
        seal(g); out.append(bytes(g))
    return p, out, tags
def twin(p, y):
    """NUMBER-027: the version 12 stream that says the same."""
    out = []; m = Year(p)
    for i, r in enumerate(y.resolved):
        g = bytearray(r); o = m.m.apply(r); k = U(r, 20, 'H')
        if isinstance(o, tuple) or r[22] != 1 or o == 'ignored after end': out.append(None if isinstance(o, tuple) else r); continue
        if k == 1: g[32:40] = bytes(8)
        elif k == 12: a = U(r, 16, 'I') - 1; g[32:40] = struct.pack('<Q', cred.number(cred.class21(U(r, 32, 'Q'), a, p.I), a, p.I))
        elif k in (2, 3):
            a = U(r, 64, 'I') - 1; c = cred.class21(U(r, 32, 'Q'), a, p.I); right = r[85] & 1 and r[88:96] == front.value(r); g[32:40] = struct.pack('<Q', cred.number(c, a, p.I) if c else 0)
            if r[85] & 1: v = front.value(g); g[88:96] = v if right else bytes([v[0] ^ 1]) + v[1:]
        seal(g); out.append(bytes(g))
    return out
