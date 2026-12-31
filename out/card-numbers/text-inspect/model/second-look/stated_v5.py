#!/usr/bin/env python3
"""Works every example K1..K31 and Y1..Y16 of mid-year-rule-examples.md with the model and compares every value the file states.
   stated_v5.py [FILE] [--mutate NAME] [-q]"""
import sys, re, struct, hashlib
from cardrules import *
from cardrules.records import *
from cardrules.model import LAYOUT
FILE = '/home/julian/Projects/nanocrick-v5-text/docs/intent/gym/card-year/rules/mid-year-rule-examples.md'
H = 3600 * 10 ** 9; MON = dict(Jan=1, Feb=2, Mar=3, Dec=12)
num = lambda s: int(s.replace(',', '').replace('−', '-'))
sha = lambda b: hashlib.sha256(bytes(b)).hexdigest()
def when(s):
    m = re.match(r'(\d+) (\w{3}) (\d\d):(\d\d)(?::(\d\d))?', s); d, mo, h, mi, sec = m.groups()
    return (epoch_day(2027 if mo == 'Dec' else 2028, MON[mo], int(d)) * 86400 + int(h) * 3600 + int(mi) * 60 + int(sec or 0)) * 10 ** 9
def tables(body):
    cur = []
    for l in body.splitlines() + ['']:
        if l.startswith('|'): cur.append([c.strip().strip('`') for c in re.split(r' ?\| ?', l.strip('|').strip())])
        elif cur: yield cur[0], cur[2:]; cur = []
def spread(s):
    out = []
    for x in s.split(','):
        m = re.match(r'(\d+)(?: × (\d+))?$', x.strip()); out += [int(m[1])] * int(m[2] or 1)
    return out
class Ex: pass
def build(p, what, t, stamp=None):
    """The records of one cell of the column 'Record'."""
    w = what.replace('`', ''); a = 1 if 'account 1' in w and not w.startswith('ACCOUNT') else 0; s = stamp or t
    if w == 'CHECKPOINT': return ['C']
    m = re.match(r'ACCOUNT_OPEN, account (\d+), limit ([\d,]+), cycle day (\d+)', w)
    if m: return [account_open(p, int(m[1]), s, num(m[2]), int(m[3]))]
    m = re.match(r'LIMIT_SET ([−\d,]*\d)(.*)', w)
    if m:
        b = bytearray(limit_set(p, a, s, num(m[1])))
        x = re.search(r'record byte (\d+) is 1', m[2]); y = re.search(r'domain_id (\d+)', m[2])
        if x: b[int(x[1])] = 1
        if y: b[16:20] = struct.pack('<I', int(y[1]))
        seal(b); return [bytes(b)]
    m = re.match(r'(request|requests|leg|CLEARING|PAYMENT) (\d+)(?: to (\d+))? of ([\d,]*\d)(?:, issuer (\d))?', w)
    k, lo, hi, x, iss = m.groups(); out = []
    for n in range(int(lo), int(hi or lo) + 1):
        kw = dict(issuer=int(iss) if iss else None, merchant=77, mcc=5411)
        if k == 'CLEARING': out.append(clearing(p, a, n, s, num(x), **kw))
        elif k == 'PAYMENT': out.append(payment(p, a, n, s, num(x)))
        else:
            out.append(auth_decide(p, a, n, s, num(x), **kw))
            if k != 'leg': out.append(auth_record(p, a, n, s, num(x), **kw))
    return out
def parse(text):
    """name -> Ex: params, R, lives, items [(time, text, records, outcome)], expected tables."""
    out = {}
    for name, title, body in re.findall(r'^## ([KY]\d+): (.*?)\n(.*?)(?=^#+ |\Z)', text, re.M | re.S):
        e = Ex(); e.name, e.title, e.body = name, title, body; r = re.search(r'^Run: (.*)$', body, re.M); r = r[1] if r else ''; e.run = r
        g = lambda n, d: num(re.search(rf'`{n} = ([\d,]+)`', r)[1]) if re.search(rf'`{n} = ', r) else d
        if not r: r = e.run = 'Y14/15/17'
        e.R = g('R', 5); e.p = Params(2, 21184, g('DAYS', 60), 32, 4, 77, 3000, 4100, g('HOLD_DAYS', 7)); e.step = 12 if '12:00 only' in r else 1
        m = re.search(r'No TICK after (.*?) and before (.*?)\.', r); e.gap = (when(m[1]), when(m[2])) if m else (1, 0)
        m = re.search(r'Request (\d+) is stamped (\d+ \w+ [\d:]+)', r); stamp = {f'request {m[1]} ': when(m[2])} if m else {}
        e.items = []
        for h, rows in tables(body):
            if h[0] == 'Record at':
                for t, w, o in rows: e.items.append((when(t), w, build(e.p, w, when(t), next((v for k, v in stamp.items() if w.startswith(k)), None)), o))
        if 'The records of Y1' in r:
            base = list(out['Y1'].items)
            if name == 'Y13': mine = {t for t, *_ in e.items}; base = [i for i in base if i[0] not in mine]
            e.items = sorted(base + e.items, key=lambda i: i[0])                     # stable: the example's own records after those of Y1 at an equal time
        if name != 'Y16' and not any('ACCOUNT_OPEN, account 0' in i[1] for i in e.items) or name == 'Y16':
            t = e.p.START_DAY * DAY_NS - H; e.items.insert(0, (t, 'open', [account_open(e.p, 0, t, 1_000_000, 10)], None))
        m = re.search(r'^Lives: (.*)\.$', body, re.M)
        e.lives = [(int(v), int(ep) if ep else None) for v, ep in re.findall(r'version (\d)(?: to epoch (\d+))?', m[1])] if m else [(e.R, None)]
        e.tables = [(h, rows) for h, rows in tables(body) if h[0] in ('At', 'Epoch')]
        m = re.search(r'At the end: (\d+) egress records?, (\d+) dead letters?', body); e.end = (int(m[1]), int(m[2])) if m else None
        out[name] = e
    return out
def stream(e):
    """[(time, record, item or None)] in stream order with epochs numbered from 1."""
    p = e.p; ev = []
    for t in range(p.START_DAY * DAY_NS, (p.START_DAY + p.DAYS) * DAY_NS + 1, e.step * H):
        if e.gap[0] < t < e.gap[1]: continue
        ev.append((t, 0, tick(t), None))
        if t % DAY_NS == 0: ev.append((t, 1, 'C', None))
    for i, (t, w, rs, o) in enumerate(e.items):
        for r in rs: ev.append((t, 2, r, (i, w, o)))
    ev.sort(key=lambda v: v[:2]); out = []; ep = 0
    for t, _, r, i in ev:
        if r == 'C': ep += 1; r = checkpoint(t, ep)
        out.append((t, r, i))
    return out + [(out[-1][0], eos(out[-1][0]), None)]
class Trace: pass
def play(e, lives=None, mutate=(), hook=None, R1=None):
    """Runs the lives; a trace of the tables after every record, at every barrier, the outcomes and the outputs."""
    lives = lives or e.lives; k = 0; m = Model(lives[0][0], e.p, mutate); tr = Trace(); tr.after = []; tr.at = {}; tr.bad = set(); tr.outcome = []; ck = Checker()
    for t, r, i in stream(e):
        before = (len(m.egress), m.table[:]); o = m.apply(r); tr.after.append((t, r[22], bytes(m.table))); tr.outcome.append((i, r, o, len(m.egress) - before[0], before[1]))
        if o == 'checkpoint':
            ep = m.last_epoch; tr.at[ep] = bytes(m.table); tr.bad |= ck.check(m)
            if k + 1 < len(lives) and lives[k][1] == ep: k += 1; m = resume(m, lives[k][0]); m = hook(m, k) if hook else m
    tr.m = m; return tr
def check(e, tr):
    """(values compared, differences) of one example."""
    n = 0; bad = []
    def eq(what, got, want):
        nonlocal n; n += 1
        if got != want: bad.append((e.name, what, 'text', want, 'model', got))
    done = {}
    for i, r, o, eg, before in tr.outcome:
        if i is None or i[2] is None: continue
        w = i[2]; cat = r[20]
        if w == 'dead letter': eq(i[1], o, ('dead', 11))
        elif cat == 2:
            b = Model(5, e.p); b.table = bytearray(before); a = struct.unpack_from('<I', r, 16)[0] - 1; q = struct.unpack_from('<I', r, 68)[0] - e.p.approval(a, 0)
            tb = tr.after[tr.outcome.index((i, r, o, eg, before))][2]; b2 = Model(5, e.p); b2.table = bytearray(tb); j = q - b2.auth(a).window_base
            old = b.auth(a).decision_log >> 4 * j & 15 if 0 <= j < 16 else 0; new = b2.auth(a).decision_log >> 4 * j & 15 if 0 <= j < 16 else 0
            code = new if new != old else None
            want = None if w == 'no code' else int(w.split()[1]); eq((i[1], q), (o, code, eg), ('accepted', want, int(want == 1)))
        else: eq(i[1], 'accepted' if o == 'checkpoint' else o, 'accepted')
    def table_at(t):
        last = None
        full = t % H == 0
        for u, st, tb in tr.after:
            if u > t: break
            if full:
                if u == t and st == TICK: return tb
            else: last = tb
        return last
    for h, rows in e.tables:
        for row in rows:
            if h[0] == 'Epoch': eq(('sha', row[0]), sha(tr.at[int(row[0])]), row[1]); continue
            m = Model(5, e.p); m.table = bytearray(table_at(when(row[0]))); s = m.slot(int(row[1]))
            for f, v in zip(h[2:], row[2:], strict=True):
                if v == '—': continue
                if f == 'Responses':
                    a = int(row[1]) - 1; got = [m.approval(a, k).response for k in range(e.p.N)]; w = spread(v); eq((row[0], row[1], f), got, w + [0] * (e.p.N - len(w)))
                elif f == 'Bytes 40 to 47': eq((row[0], f), s.raw()[40:48].hex(' '), v)
                else: eq((row[0], row[1], f), getattr(s, f), int(v, 16) if v.startswith('0x') else num(v))
    if e.end: eq('end', (len(tr.m.egress), len(tr.m.dead)), e.end)
    return n, bad
def same(x, y): return x.at == y.at and x.m.egress == y.m.egress and x.m.dead == y.m.dead and x.m.table == y.m.table
def zero_counts(m, k):
    if k == 2:
        for a in range(m.p.A): m.auth(a).cycle_requests = 0
    return m
def zero_table(m, k):
    if k == 1: m.table[:] = bytes(len(m.table))
    return m
def y14(ex, mutate=()):
    e = ex['Y1']; t0 = play(e, mutate=mutate); n = 0; bad = []; L = {'N1': ([(4, None)], None), 'N2': ([(4, 38), (5, 40), (5, None)], zero_counts), 'N3': ([(4, 38), (5, None)], zero_table), 'N4': ([(4, 39), (5, None)], None), 'N5': ([(5, 40), (4, None)], None)}
    res = {}
    for h, rows in tables(ex['Y14'].body):
        for id_, lives, first, resp, eg, dead, sh in rows:
            tr = res[id_] = play(e, *[L[id_][0]], mutate, L[id_][1]); f = min((k for k in tr.at if tr.at[k] != t0.at[k]), default=None)
            m = Model(5, e.p); m.table = bytearray(tr.m.table)
            for w, g in ((num(first), f), (num(resp), m.approval(0, 5).response), (num(eg), len(tr.m.egress)), (num(dead), len(tr.m.dead)), (sh, sha(tr.at[61]))):
                n += 1
                if w != g: bad.append(('Y14', id_, 'text', w, 'model', g))
    def au(tr, ep): m = Model(5, e.p); m.table = bytearray(tr.at[ep]); return m.auth(0)
    facts = {'N1 and N4 equal': same(res['N1'], res['N4']), 'N2 epoch 41': (au(res['N2'], 41).cycle_requests, au(res['N2'], 41).open_to_buy) == (1, 347_000),
      'Y1 epoch 41': (au(t0, 41).cycle_requests, au(t0, 41).open_to_buy) == (2, 348_000), 'kill at 42 equals Y1': same(play(e, [(4, 38), (5, 42), (5, None)], mutate, zero_counts), t0),
      'N3 status 0': au(res['N3'], 61).status == 0, 'N5 5 beside 6': (au(res['N5'], 41).limit_next, au(res['N5'], 41).window_next) == (5, 6)}
    n += len(facts); bad += [('Y14', k) for k, v in facts.items() if not v]; return n, bad
def facts(ex, mutate=()):
    """The sentences of Y2 to Y6, Y13 and Y16 that compare runs."""
    y1 = play(ex['Y1'], mutate=mutate); z = play(ex['Y16'], mutate=mutate); f = {}
    for n in ('Y2', 'Y3', 'Y4', 'Y10', 'Y11'): f[n + ' equals Y1'] = same(play(ex[n], mutate=mutate), y1)
    for n in ('Y5', 'Y6', 'Y7', 'Y8', 'Y9', 'Y12'): f[n + ' equals its throughout run'] = same(play(ex[n], mutate=mutate), play(ex[n], [(5, None)], mutate))
    f['Y3: every E 1..38'] = all(same(play(ex['Y1'], [(4, E), (5, None)], mutate), y1) for E in range(1, 39))
    f['Y6: 6 egress'] = len(play(ex['Y6'], mutate=mutate).m.egress) == 6
    e = ex['Y1']; items = e.items; e2 = Ex(); e2.__dict__.update(e.__dict__); e2.items = [i for i in items if not i[1].startswith('LIMIT')]
    a = play(e2, [(4, None)], mutate); b = play(ex['Y13'], [(5, None)], mutate); d = [i for i in range(len(a.m.table)) if a.m.table[i] != b.m.table[i]]
    f['Y13 against R = 4'] = a.m.egress == b.m.egress and a.m.dead == b.m.dead and bool(d) and all(64 + 40 <= i < 64 + 46 for i in d) and not any(a.m.table[104:110])
    f['Z: every E 1..53'] = all(same(play(ex['Y16'], [(4, E), (5, None)], mutate), z) for E in range(1, 54))
    f['Z: 54 differs'] = not same(play(ex['Y16'], [(4, 54), (5, None)], mutate), z)
    f['Z: records and epochs'] = (len(stream(ex['Y16'])), len(z.at)) == (308, 93)
    return f
def main(path=FILE, mutate=(), quiet=False):
    ex = parse(open(path).read()); tot = 0; bad = []; caught = []; viol = set()
    for n, e in ex.items():
        if n in ('Y14', 'Y15', 'Y17'): continue
        tr = play(e, mutate=mutate); c, b = check(e, tr); tot += c; bad += b; viol |= {(n, v[0]) for v in tr.bad}
        if b: caught.append(n)
        if not quiet: print(f'{n:4} {c:3} values, {len(b)} differ, invariants {sorted(tr.bad) or "hold"}   {e.title}')
    c, b = y14(ex, mutate); tot += c; bad += b; caught += ['Y14'] * bool(b); f = facts(ex, mutate); tot += len(f); bad += [k for k, v in f.items() if not v]
    return tot, bad, caught, viol
if __name__ == '__main__':
    a = sys.argv[1:]; mu = (a.pop(a.index('--mutate') + 1),) if '--mutate' in a else (); paths = [x for x in a if x[0] != '-']
    tot, bad, caught, viol = main(paths[0] if paths else FILE, mu, '-q' in a); print(tot, 'values,', len(bad), 'differ, invariants violated:', sorted(viol) or 'none')
    for b in bad: print('  ', b)
