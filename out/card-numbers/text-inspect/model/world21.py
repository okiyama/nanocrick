"""W2 to W24 of world-design.md 7, 15.5, 16.5, 17.5 judged on the author's `resolved`, by an own reading; then the kinds of 8.3 whose edit touches what version 21 changed."""
import sys, collections, struct
T = '/tmp/claude-1000/s/932045526554/scratchpad/numbers-inspect.Ldch/tree/gym/card-year/third-model/'
sys.path[:0] = [T + 'card-numbers']
from gen21 import *
import numbers_world as nw
P = nw.resolved; recs, par, n = nw.generate(P)
p = Params(**{k: v for k, v in par.items() if k != 'R'}); D = {k: v for k, v in P.items()}
W = 10 ** 9; S0 = p.START_DAY * DAY_NS; step = P.get('period', P.get('P', 3600)) * W
def resolved(rs):
    y = Year(p); out = []
    for b in rs: y.push(b); out.append(y.resolved[-1])
    return out, y
def judge(rs, show=False):
    bad = collections.defaultdict(list); rr, y = resolved(rs); add = lambda w, i, why='': bad[w].append((i, why))
    seqs = []; ticks = [b for b in rs if b[22] == TICK]; period = (U(ticks[1], 8, 'Q') - U(ticks[0], 8, 'Q')) if len(ticks) > 1 else step; k = 0; cks = 0; last = 0; msgs = []; opens = []; req = collections.Counter(); lost = collections.Counter(); pay = collections.Counter(); reqs = {}; cleared = set(); adv = set(); lim = set(); opened = {}; mcc = {}; nums = {}; own = {}
    refused = claimed = 0
    for i, (b, r) in enumerate(zip(rs, rr)):
        t = U(b, 8, 'Q')
        if not b[44] & 1 or U(b, 40, 'I') != crc(b): add('W2', i)
        if t < last: add('W4', i)
        last = t
        if b[22] == TICK:
            if t != S0 + k * period or U(b, 0, 'Q') != k + 1: add('W5', i)
            if (t % DAY_NS == 0) != (rs[i + 1][22] == CHECKPOINT and U(rs[i + 1], 8, 'Q') == t): add('W6', i)
            k += 1; continue
        if b[22] == CHECKPOINT:
            cks += 1
            if rs[i - 1][22] != TICK or U(b, 0, 'Q') != cks: add('W6', i)
            continue
        if b[22] == EOS:
            if i != len(rs) - 1 or U(b, 0, 'Q'): add('W7', i)
            continue
        c = U(b, 20, 'H'); sv = U(b, 32, 'Q'); s = U(b, 0, 'Q')
        if b[22] != 1 or b[23] != 0xA0 or c not in (1, 2, 3, 4, 5, 6, 7, 12) or (sv == 0) == (c in (1, 2, 3, 12)) or any(b[45:64]) or b[44] != 1: add('W3', i)
        if not (S0 + (k - 1) * period <= t < S0 + k * period): add('W5', i)
        if not 1 <= U(b, 24, 'q') <= 99_999_999: add('W12', i)
        if not msgs or msgs[-1][0] != s or rs[i - 1][22] != 1: msgs.append((s, []))
        msgs[-1][1].append(i)
        if c == 1:
            opens.append(U(b, 16, 'I')); opened[U(b, 16, 'I')] = i
            if k: add('W8', i)
        elif k == 0: add('W8', i)
        if c == 5:
            a = U(b, 64, 'I'); m = U(b, 68, 'H')
            if U(b, 16, 'I') != a + p.A: add('W11', i)
            if m != pay[a]: add('W17', i)
            pay[a] += 1
        if c in (2, 3, 4, 7):
            a, ap = U(r, 64, 'I'), U(r, 68, 'I')
            if c in (2, 3) and U(r, 16, 'I') == 0:                          # finds no account: W11, W14, W15, W19, W21, W22 pass over it
                if c == 2: lost[U(r, 68, 'I')] += 1
                continue
            base = p.approval(a - 1, 0)
            if not 1 <= a <= p.A or U(r, 16, 'I') != (a if c == 2 else ap) or not base <= ap < base + p.N or U(r, 76, 'I') >> 16 != 1 + (a - 1) % p.I: add('W11', i, c)
            sh = U(r, 72, 'I'), U(r, 76, 'I') & 0xFFFF
            if mcc.setdefault(sh[0], sh[1]) != sh[1] or sh[0] >= P.get('merchants', P.get('M', 1 << 32)): add('W13', i)
            if c == 2:
                reqs.setdefault(ap, (i, r)); w = r[85]; no = front.result(r) == 3
                if not 1 <= r[84] <= 6 or w > 5 or (not w & 1 and any(r[88:96])): add('W22', i)
                refused += no
            if c == 4:
                q = reqs.get(ap)
                if not q or ap in cleared or U(q[1], 8, 'Q') >= t or q[1][24:32] != r[24:32] or q[1][64:80] != r[64:80]: add('W14', i)
                elif front.result(q[1]) == 3: add('W22', i)
                cleared.add(ap)
            if c == 7:
                q = reqs.get(ap)
                if not q or ap in adv or U(q[1], 80, 'I') <= p.STANDIN_TIMER_MS or q[1][24:32] != r[24:32]: add('W21', i)
                adv.add(ap)
        if c == 6:
            if U(b, 16, 'I') in lim or U(b, 16, 'I') not in opened: add('W20', i)
            lim.add(U(b, 16, 'I'))
        if c in (1, 12):
            a = U(b, 16, 'I'); cl = cred.class21(sv, a - 1, p.I)
            if cl is None or (cl == 0) != (c == 1): add('W24', i)
            elif c == 1 or b[64] == 1:
                if sv in nums or (a, cl) in own: add('W24', i)
                nums.setdefault(sv, a); own.setdefault((a, cl), sv)
            elif own.get((a, cl)) != sv: add('W24', i)
    for s, ix in msgs:
        g = [rs[i] for i in ix]; c = [U(b, 20, 'H') for b in g]; seqs.append(s)
        if not (len(g) == 1 and c[0] in (1, 4, 5, 6, 7, 12) or c == [2, 3] and all(g[0][x:y] == g[1][x:y] for x, y in ((8, 20), (24, 40), (64, 128)))): add('W9', ix[0], c)
        if c[0] == 2:
            q = rr[ix[0]]; d = U(q, 16, 'I'); nn = U(rs[ix[0]], 68, 'I'); early = nn == p.N - 1 and ix[-1] + 1 < len(rs) and U(rs[ix[-1] + 1], 20, 'H') == 12 and rs[ix[-1] + 1][32:40] == g[0][32:40]
            for b in g:
                v = U(b, 32, 'Q')
                if U(b, 16, 'I') or U(b, 64, 'I') or U(b, 68, 'I') >= p.N or not any(cred.class21(v, j, p.I) is not None for j in range(p.I)): add('W24', ix[0])
            if early: lost[nn] -= 1
            elif d:
                a = d
                while req[a] < nn and lost[req[a]] > 0: lost[req[a]] -= 1; req[a] += 1
                if req[a] != nn: add('W10', ix[0], (a, nn, req[a]))
                req[a] += 1
    if seqs != list(range(1, len(seqs) + 1)): add('W10', 'message numbers')
    if opens != sorted(opens) or len(opens) != p.A: add('W8', 'openings')
    if refused != n['requests_forged'] - n['requests_forged_claimed']: add('W22', 'count', (refused, n['requests_forged'], n['requests_forged_claimed']))
    if n['clearings'] != len(cleared) or n['requests'] != sum(1 for b in rs if b[22] == 1 and b[20] == 2): add('W16', 'counts')
    # W15: ranks at equal time
    rank = {1: 0, 4: 2, 2: 3, 3: 3, 5: 4, 6: 5, 7: 6, 12: 7}
    return bad, rr, y
print(P); bad, rr, y = judge(recs); print('resolved:', len(recs), 'records; broken:', {k: v[:3] for k, v in bad.items()} or 'none'); print({k: v for k, v in n.items()})
un = sum(1 for b, r in zip(recs, rr) if b[22] == 1 and b[20] == 2 and U(r, 16, 'I') == 0); print('requests without an account', un)
legs = [i for i, b in enumerate(recs) if b[22] == 1 and U(b, 20, 'H') == 2]
def put(b, o, f, *v): g = bytearray(b); struct.pack_into('<' + f, g, o, *v); seal(g); return bytes(g)
def kind(k, i, v=0):
    out = list(recs); a = U(rr[i], 64, 'I'); a = a or next(q + 1 for q in range(p.A)); nn = U(recs[i], 68, 'I'); o = 1 + a % p.A
    if k == 14: out[i] = put(out[i], 16, 'I', p.ledger(a - 1))
    if k == 15: out[i] = put(out[i], 16, 'I', p.slot_count)
    if k == 16: out[i] = put(out[i], 16, 'I', o)
    if k == 19: ap = p.approval(o - 1, nn); out[i] = put(out[i], 68, 'I', ap); out[i + 1] = put(put(out[i + 1], 68, 'I', ap), 16, 'I', ap)
    if k == 31: out[i:i + 2] = [put(b, 78, 'H', 0) for b in out[i:i + 2]]
    if k == 65: out[i:i + 2] = [put(b, 88, 'B', b[88] ^ 1) for b in out[i:i + 2]]
    if k == 67: out[i:i + 2] = [put(put(b, 85, 'B', b[85] & 254), 88, 'Q', 0) for b in out[i:i + 2]]
    if k == 72: out[i:i + 2] = [put(put(b, 84, 'BB', 4, 1), 88, 'Q', 1) for b in out[i:i + 2]]
    return out
want = {14: 'W11', 15: 'W11', 16: 'W11', 19: 'W11', 31: 'W11', 65: 'W22', 67: 'W22'}
R = random.Random(5); known = [i for i in legs if U(rr[i], 16, 'I')]; lostl = [i for i in legs if not U(rr[i], 16, 'I')]
for k, w in want.items():
    for name, pool in (('a request that finds its account', known), ('one that finds none', lostl)):
        q = [i for i in pool if k < 65 or recs[i][85] & 1]
        if not q: print(k, name, 'no target'); continue
        res = collections.Counter(); m = min(4, len(q))
        for i in R.sample(q, m): b = judge(kind(k, i))[0]; res[w in b] += 1; other = sorted(b)
        print('kind', k, 'on', name, f'({len(q)} targets):', w, 'reported', res[True], 'of', m, '; reported:', other)
