"""Twelve of the kinds 1 to 75, edited here from the words of world-design.md 17.6, 8.3, 14 and 15.6 alone, judged by my judge."""
import random
from world21_judge import *
z = random.Random(77); F = lambda b: struct.pack('<I', b)
def put(b, off, x): g = bytearray(b); g[off:off + len(x)] = x; seal(g); return bytes(g)
clean = {k for k, v in bad.items() if v}; print('base breaks', sorted(clean), 'refused', sum(1 for r in rr if r[22] == 1 and r[20] == 2 and U(r, 16, 'I') and front.result(r) == 3), 'dead letters', len(y.m.dead), 'unresolved', un)
req = [i for i, b in enumerate(recs) if b[22] == 1 and U(b, 20, 'H') == 2]; found = [i for i in req if U(rr[i], 16, 'I')]; acc = {i: U(rr[i], 64, 'I') for i in found}; app = {i: U(rr[i], 68, 'I') for i in found}
clr = {U(b, 68, 'I'): i for i, b in enumerate(recs) if b[22] == 1 and U(b, 20, 'H') == 4}; adv = [i for i, b in enumerate(recs) if b[22] == 1 and U(b, 20, 'H') == 7]; ticks = [i for i, b in enumerate(recs) if b[22] == TICK]
tick = lambda i: next(t for t in ticks if t > i) + 1
num = lambda i: U(recs[i], 68, 'I'); line = {a: [i for i in found if acc[i] == a] for a in set(acc.values())}; proven = [i for i in found if front.result(rr[i]) == 1]
own = {U(b, 16, 'I'): bytes(b[32:40]) for b in recs if b[22] == 1 and U(b, 20, 'H') == 1}
nxt = {i: l[j + 1] for l in line.values() for j, i in enumerate(l[:-1])}; prv = {v: k for k, v in nxt.items()}
def both(i, f): g = list(recs); g[i] = f(g[i]); g[i + 1] = f(g[i + 1]); return g
def k5(i): o = nxt[i]; return recs[:i] + recs[o:o + 2] + recs[i + 2:o] + recs[i:i + 2] + recs[o + 2:], {'W4'}
def k14(i):
    j = i + z.randrange(2); g = list(recs); g[j] = put(g[j], 16, F(1 + z.randrange(p.slot_count - 1))); return g, {'W9', 'W24'}
def k16(i): b = z.choice([x for x in range(1, p.A + 1) if x != acc[i]]); g = list(recs); g[i] = put(g[i], 16, F(b)); return g, {'W9', 'W24'}
def k17(i): return both(i, lambda b: put(b, 68, F(num(prv[i])))), {'W10'}
def k18(i): v = z.randrange(16); return both(i, lambda b: put(b, 68, F(num(i) + 16 + v))), {'W10'}
def k19(i): b = z.choice([x for x in own if x != acc[i]]); return both(i, lambda r: put(r, 32, own[b])), {'W14'} | ({'W22'} if i in proven else set())
def k20(i):
    t = tick(i); r = bytearray(rr[i]); r[8:16] = recs[t - 1][8:16]; r[16:20] = F(app[i]); r[20:22] = b'\4\0'; r[32:40] = bytes(8); r[80:128] = bytes(48); seal(r); return recs[:t] + [bytes(r)] + recs[t:], {'W10'}
def k31(i): v = z.choice((0, U(recs[i], 78, 'H') % 65535 + 1)); return both(i, lambda b: put(b, 78, struct.pack('<H', v))), {'W11'}
def k61(i): q = next(j for j in line[U(recs[i], 64, 'I')] if U(recs[j], 80, 'I') <= p.STANDIN_TIMER_MS); t = tick(max(i, q)); return recs[:t] + [put(put(recs[i], 16, F(app[q])), 68, F(app[q]))] + recs[t:], {'W4', 'W16', 'W21'}
def k66(i): o = max(j for j in line[acc[i]] if j < i and j in proven); return both(i, lambda b: put(b, 88, recs[o][88:96])), {'W22'}
def k70(i):
    m = (U(recs[i], 72, 'I') + 1) % P.get('merchants', P.get('M')); mine = recs[i][76:78]; cats = {bytes(b[76:78]) for j, b in enumerate(recs) if b[22] == 1 and U(b, 20, 'H') in (2, 4, 7) and U(b, 72, 'I') == m}
    return both(i, lambda b: put(b, 72, F(m))), {'W22'} | ({'W14'} if app[i] in clr else set()) | ({'W13'} if cats - {mine} else set())
def k74(i): g = list(recs); b = g[i + 1]; g[i + 1] = put(b, 88, bytes([b[88] ^ 1])); return g, {'W9'}
T = {5: [i for i in nxt if U(recs[nxt[i]], 8, 'Q') > U(recs[i], 8, 'Q')], 14: req, 16: found, 17: list(prv), 18: [i for i in found if num(i) + 31 < p.N and i in nxt and num(nxt[i]) < num(i) + 16], 19: [i for i in found if app[i] in clr], 20: [i for i in found if app[i] not in clr and tick(i) - 1 != ticks[-1]], 31: found,
 61: [i for i in adv if any(U(recs[j], 80, 'I') <= p.STANDIN_TIMER_MS for j in line[U(recs[i], 64, 'I')])], 66: [i for i in proven if any(j < i and j in proven for j in line[acc[i]])], 70: proven, 74: proven}
if __name__ == '__main__':
    tot = miss = 0
    for k, t in T.items():
        seen = collections.Counter(); w = 0
        for i in z.sample(t, min(12, len(t))):
            g, says = globals()[f'k{k}'](i); b, _, _ = judge(g); b = {x for x, v in b.items() if v}; tot += 1; seen.update(b)
            if not says <= b: w += 1; print('  short', k, i, says - b, b) if w < 4 else None
        miss += w; print('kind', k, 'targets', len(t), dict(seen), 'short', w, flush=True)
    print(tot, 'applications,', miss, 'short')
