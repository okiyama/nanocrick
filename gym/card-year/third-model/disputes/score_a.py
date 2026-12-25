"""Scores model A against every value of disputes-examples.md: python3 score_a.py EXAMPLES
Provisional: built on the draft's recommended option. Julian has not ruled."""
import re, sys, struct
from scenario import *
t = open(sys.argv[1]).read().replace('−', '-'); num = lambda s: int(s.replace(',', ''))
MON = 'Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec'.split()
def when(s, h='00:00'):
    d, m, y, *r = s.split(); return T(f'{y}-{MON.index(m) + 1}-{d} {r[0] if r else h}')
res = {}; vals = 0
def cmp(ex, what, got, want):
    global vals
    vals += 1; res.setdefault(ex, [])
    if got != want: res[ex].append((what, 'model', got, 'example', want))
for r in re.findall(r'^\| (\d+) \| ([\d,]+) \([\d-]+\) \| ([\d,]+) \([\d-]+\) \| ([\d,]+) \([\d-]+\) \| ([\d,]+) \(([\d-]+)\) \|$', t, re.M):
    cmp('E1', r, (resolve_by(num(r[1]), int(r[0])), num(r[1]) + 90, str(date(num(r[4])))), (num(r[4]), num(r[2]), r[5]))
e2 = t.split('**E2.')[1].split('**E3.')[0]
for a, da, b, db in re.findall(r'^\| ([\d,]+) \(([\d-]+)\) \| ([\d,]+) \(([\d-]+)\) \|$', e2, re.M):
    cmp('E2', a, (num(a) + 60, str(date(num(a))), str(date(num(b)))), (num(b), da, db))
# E3: hand-coded from the table
SET = dict(A=2, N=8, I=4, D=4, START_DAY=21184, DAYS=60)
p = Params(**SET); cmp('E3', 'slots', (p.C, p.D0, p.slot_count), (2, 25, 33))
def leg(cat, dm=25, pv=30000, ac=1, ap=9, r=1, R=4):
    q = Params(**SET, R=R); m = Model(q); m.push(Stream(q).raw(q.START_NS, 1, dm, cat, pv, struct.pack('<IIB', ac, ap, r)))
    return (struct.unpack('<H', m.dlq[0][46:48])[0], m.dlq[0][45]) if m.dlq else 'ok'
rows = [(6, dict(dm=9)), (6, dict(dm=33)), (6, dict(ac=2)), (6, dict(ap=17)), (6, dict(r=2)), (6, dict(pv=0)), (7, dict(ap=0, r=0)), (7, dict(ap=0, r=2, pv=0)), (7, dict(ap=9)), (6, dict(dm=9, R=3))]
want = [(int(a), int(b.strip('`'), 0)) for a, b in re.findall(r'\| (\d+), (0|`0xFF`) \|$', t.split('**E3.')[1].split('## 3.')[0], re.M)]
assert len(rows) == len(want)
for (c, k), w in zip(rows, want): cmp('E3', (c, k), leg(c, **k), w)
runs = {}
for sec in re.split(r'^### ', t.split('## 4. Records')[0], flags=re.M)[1:]:
    ex = sec.split('.')[0]; sd = re.search(r'START_DAY = ([\d,]+)`', sec); dy = re.search(r'`DAYS = (\d+)`', sec); cd = re.search(r'cycle day (\d+)\.', sec)
    p = Params(A=2, N=8, I=4, D=4, START_DAY=num(sd[1]) if sd else 21184, DAYS=int(dy[1]) if dy else 60)
    k = re.search(r'\(`C = (\d+)`\)', sec);
    if k: cmp(ex, 'C', p.C, int(k[1]))
    ev = [] if 'no `ACCOUNT_OPEN`' in sec else [(p.START_NS - 3600 * 10**9, 'open', 0, 1000000, int(cd[1]) if cd else 1)]
    gap = [(when(a), when(b)) for a, b in re.findall(r'after the TICK at (.+?) and before that at (.+?)\.', sec)]
    for a, b in re.findall(r'^\| (purchase.*?|`DISPUTE_.*?|`PAYMENT`) \| (.*) \|$', sec, re.M):
        f = b.split(', '); a0 = a
        if a0.startswith('purchase'):
            n, x = int(a.split()[-1]), num(f[0])
            ev += [(when(f[1], '09:30'), 'dec', 0, n, x), (when(f[1], '09:30'), 'rec', 0, n, x), (when(f[1], '15:15'), 'clear', 0, n, x)]
        elif 'PAYMENT' in a0: ev.append((when(f[1]), 'pay', 0, num(f[0])))
        else:
            ks = re.search(r'dispute\(0, (\d)\)` \(slot (\d+)\)', a); kk = int(ks[1]); cmp(ex, 'slot', p.dispute(0, kk), int(ks[2]))
            if 'CLAIM' in a0: ev.append((when(f[3]), 'claim', 0, kk, int(f[0].split()[-1]), num(f[1]), int(f[2].split()[-1])))
            else: ev.append((when(f[2]), 'verdict', 0, kk, {'UPHELD': 1, 'DENIED': 2}[f[0].strip('`')], num(f[1])))
    r = Run(p, ev, 1, gap); runs[ex] = r; shown = 0
    for at, body in re.findall(r'^\| (\d+ \w+ \d{4} \d\d:\d\d) \| (.*) \|$', sec, re.M):
        if 'request number' in body: continue
        m = r.to(when(at)); shown += 1; assert m.world.last_settle_ns == when(at)
        parts = re.split(r'`((?:dispute|ledger|auth)\(0(?:, \d)?\))`: ', body)[1:]; seen = set()
        for nm, fs in zip(parts[::2], parts[1::2]):
            o = m.led(0) if nm[0] == 'l' else m.auth(0) if nm[0] == 'a' else m.disp(0, int(nm[-2]))
            seen.add(nm); got = dict(re.findall(r'`(\w+)` (-?[\d,]*\d)', fs))
            for fn, x in got.items(): cmp(ex, (at, nm, fn), getattr(o, fn), num(x))
            for day, y in re.findall(r'(?:opened_day|resolve_by)` ([\d,]+) \((.*?)\)', fs): cmp(ex, (at, 'date', y), num(day) * DAY, when(y))
            if nm[0] == 'd':
                for fn in ('opened_day', 'resolve_by', 'closed_cycle', 'credited', 'fee_credited'):
                    if fn not in got: cmp(ex, (at, nm, fn + ' unlisted'), getattr(o, fn), 0)
        for kk in range(4):
            if f'dispute(0, {kk})' not in seen: cmp(ex, (at, kk, 'not listed'), (m.disp(0, kk).state, m.disp(0, kk).legs), (0, 0))
    S = re.findall(r'^\| S(\d+) \| (.*) \|$', sec, re.M); cmp(ex, 'statements shown', len(S), m.led(0).cycles_closed)
    for c, row in S:
        names = 'previous_balance purchases payments late_fee new_balance minimum_due flags cut_day due_day'.split()
        for fn, x in zip(names, row.split(' | ')): cmp(ex, ('S' + c, fn), getattr(m.st(0, int(c)), fn), num(x))
    assert shown; r.last = m
# values stated in the prose
P = lambda e: runs[e].last
for e, c, w in (('G1', 0, 0), ('G3', 0, 0), ('G3', 1, 2500), ('G18', 0, 2500), ('G21', 0, 2500), ('G22', 0, 2500), ('G28', 1, 0)): cmp(e, f'req({c})', P(e).req(0, c), w)
q = P('G6').disp(0, 0); cmp('G6', 'late verdict bytes', (q.legs, q.verdict, q.verdict_amount), (3, 2, 30000))
q = P('G20').disp(0, 0); cmp('G20', 'first legs kept', (q.approval_slot, q.reason, q.verdict), (9, 1, 2))
cmp('G12', 'posted_cycle', P('G12').ap(0, 0).posted_cycle, 1); cmp('G14', 'NO_APPROVAL', P('G14').ap(0, 0).flags & 1, 1)
cmp('G21', 'minimum_due S0', P('G21').st(0, 0).minimum_due, 6300)
def e4(sec):
    ev = [(p.START_NS - 3600 * 10**9, 'open', 0, 1000000, 1), ('01-01 09:30', 'buy', 0, 0, 30000), ('01-10 12:00:0%d' % sec, 'claim', 0, 0, 0, 30000)]
    return Run(p, ev, 1).end()
p = Params(**SET); x, y = e4(0), e4(1); cmp('E4', 'claim_s', (x.disp(0, 0).claim_s, y.disp(0, 0).claim_s), tuple(num(v) for v in re.search(r'`claim_s`: ([\d,]+) in one and ([\d,]+) in', t).groups()))
u, w = x.image(), y.image(); cmp('E4', 'bytes that differ', {i // 64 for i in range(len(u)) if u[i] != w[i]} | {i % 64 // 4 for i in range(len(u)) if u[i] != w[i]}, {25, 3})
p = Params(**SET); s = Stream(p)
for e, ts, f in (('G35', 1831118400 * 10**9, lambda x: s.claim(x, 0, 0, 0, 30000)), ('G36', 1831982400 * 10**9, lambda x: s.verdict(x, 0, 0, 1, 30000))):
    b = t.split(f'**{e}.')[1]; s.seq = 8; rec = f(ts); cmp(e, 'bytes', rec.hex(), ''.join(b.split('```')[1].split()))
    cmp(e, 'crc', struct.unpack_from('<I', rec, 40)[0], int(re.search(r'record_crc32 = (0x\w+)`', b)[1], 16)); cmp(e, 'time', T('2028-01-10 12:00' if e == 'G35' else '2028-01-20 12:00'), ts)
for k, v in res.items():
    if v: print(k, *v, sep='\n   ')
print(len(res), 'examples,', sum(not v for v in res.values()), 'equal;', vals, 'values compared;', 'missing', sorted({f'E{i}' for i in range(1, 4)} | {f'G{i}' for i in range(1, 50)} - set(res))[:0], set(f'G{i}' for i in range(1, 50)) - set(res))
