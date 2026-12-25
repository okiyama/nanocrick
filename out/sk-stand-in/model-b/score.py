import re, struct, sys, datetime, copy
from model import *
text = open('/home/claude/nc/wt/sk-stand-in/docs/intent/gym/card-year/rules/stand-in-examples.md').read()
H = 3_600_000_000_000
START = 21184 * DAY_NS
BASE = dict(A=2, START_DAY=21184, DAYS=31, N=20, I=4, R=4, RUN_TAG=1, FIRST=3000, REPEAT=4100,
            TIMER=2000, MAX=20000, DSUM=50000, DCOUNT=5)
PN = dict(STANDIN_TIMER_MS='TIMER', STANDIN_DAY_COUNT='DCOUNT', STANDIN_MAX_AMOUNT='MAX', STANDIN_DAY_SUM='DSUM', R='R')
FIELDS = {
 'AUTH': dict(status=(0,1),window_base=(2,2),window_next=(4,2),open_to_buy=(8,8,True),decision_log=(16,8),holds_window=(28,4),standin_sum=(32,4),network_next=(36,2),standin_count=(38,1)),
 'LEDGER': dict(posted_balance=(0,8,True),confirmed_holds=(8,8,True),cycle_purchases=(16,8),cycle_purchase_count=(26,2)),
 'APPROVAL': dict(legs=(0,1),request_amount=(4,4),state=(48,1),response=(49,1),flags=(50,1),hold=(52,4),posted=(56,4),settled_s=(60,4)),
 'WORLD': dict(days_closed=(20,4),ticks_ignored=(24,4),recon_breaks=(28,4)),
 'STATEMENT': dict(purchases=(8,8),new_balance=(16,8,True),closing_day=(24,4),cut_day=(28,4),due_day=(32,4),purchase_count=(36,2),status=(40,1),minimum_due=(44,4)),
}
def num(s): return int(s.replace(',', '').replace('−', '-'), 0)
def when(s):
    m = re.match(r'(\d+) (Dec|Jan) (\d\d):(\d\d)(?::(\d\d))?', s)
    d, mon, h, mi, se = m.groups()
    day = 21183 if mon == 'Dec' else 21183 + int(d)
    return day * DAY_NS + (int(h) * 3600 + int(mi) * 60 + int(se or 0)) * 10**9
total = {'checks': 0}; results = {}
for sec in re.split(r'\n### ', text)[1:]:
    name = sec.split('.')[0]
    if name in ('S42', 'S44', 'S45'): continue
    params = dict(BASE)
    for k, v in re.findall(r'`(\w+) = ([\d,]+)`', sec.split('| When')[0]):
        params[PN[k]] = num(v)
    m = Model(**params)
    explicit = 'Only the TICKs listed' in sec
    nxt = [START]; bad = []; checks = 0; egress_names = []
    def ticks(t):
        while not explicit and nxt[0] <= t:
            m.push(tick(nxt[0])); nxt[0] += H
    for line in sec.split('\n'):
        if not line.startswith('|') or line.startswith('| When') or line.startswith('|---'): continue
        w, r, o = [c.strip() for c in line.strip('|').split('|')]
        if w == '—': continue
        state = r == '**state**'
        t = when(w.strip('*'))
        ticks(t)
        if state:
            for part in o.split(';'):
                part = part.strip()
                if part.startswith('egress so far'):
                    got = []
                    for e in m.egress:
                        acct = struct.unpack_from('<I', e, 64)[0] - 1
                        n = struct.unpack_from('<I', e, 68)[0] - m.appr(acct, 0)
                        got.append((acct, n))
                    want = part.split(':', 1)[1].strip()
                    exp = []
                    if want != 'nothing':
                        mm = re.match(r'requests? (\d+) to (\d+) of account (\d+)', want)
                        if mm:
                            exp = [(int(mm[3]), n) for n in range(int(mm[1]), int(mm[2]) + 1)]
                        else:
                            want = re.sub(r'^requests? ', '', want)
                            for tok in want.split(', '):
                                q = re.match(r'(\d+)(?: of account (\d+))?$', tok)
                                exp.append((int(q[2] or 0), int(q[1])))
                    checks += 1
                    if got != exp: bad.append((w, 'egress', exp, got))
                    continue
                mm = re.match(r'(AUTH|LEDGER|APPROVAL|WORLD|STATEMENT) (\d+): (.*)', part)
                kind, slot, rest = mm[1], int(mm[2]), mm[3]
                items = re.findall(r'`(\w+)` (`0x[0-9a-fA-F]+`|−?[\d,]+\d|−?\d)', rest)
                assert len(items) == rest.count('`') // 2 - len(re.findall(r'`0x', rest)), (name, part, items)
                for f, v in items:
                    v = num(v.strip('`'))
                    sp = FIELDS[kind][f]
                    got = m.g(slot, *sp)
                    checks += 1
                    if got != v: bad.append((w, f'{kind} {slot} {f}', v, got))
            continue
        if r == 'TICK':
            before = m.g(0, 24, 4); m.push(tick(t))
            res = 'ignored' if m.g(0, 24, 4) > before else 'effective'
            checks += 1
            if res != o: bad.append((w, r, o, res))
            continue
        if r.startswith('CHECKPOINT'):
            res = m.push(rec(t, status=0xFF, layout=0, seq=1)); checks += 1
            if res[0] != 'checkpoint': bad.append((w, r, o, res))
            continue
        mm = re.match(r'`ACCOUNT_OPEN` account (\d), limit ([\d,]+), cycle day (\d+)', r)
        legs = []
        if mm:
            legs = [rec(t, 1, 1 + int(mm[1]), num(mm[2]), bytes([int(mm[3])]))]
        else:
            many = r.startswith('sixteen requests, 0 to 15')
            if many:
                mm = re.search(r'account (\d), ([\d,]+) each, `answer_ms` (\w+)', r)
                items = [(int(mm[1]), n, num(mm[2]), mm[3], None) for n in range(16)]
                cats = (2, 3)
            else:
                mm = re.match(r'(request:|`\w+`) account (\d), request (\d+), ([\d,]+\d|\d)(?:, `answer_ms` (never|[\d,]*\d))?(?:, issuer (\d+))?$', r)
                assert mm, (name, r)
                cats = {'request:': (2, 3), '`AUTH_DECIDE`': (2,), '`AUTH_RECORD`': (3,), '`CLEARING`': (4,), '`ADVICE`': (6,)}[mm[1]]
                items = [(int(mm[2]), int(mm[3]), num(mm[4]), mm[5], mm[6])]
            for a, n, x, ans, iss in items:
                h = m.appr(a, n)
                for c in cats:
                    pl = struct.pack('<IIIHH', 1 + a, h, 77, 5411, int(iss) if iss else 1 + a % 4)
                    if c in (2, 3):
                        pl += struct.pack('<I', NEVER if ans == 'never' else num(ans))
                    legs.append(rec(t, c, 1 + a if c == 2 else h, x, pl))
        before = len(m.egress)
        outs = [m.push(l) for l in legs]
        checks += 1
        emitted = len(m.egress) - before
        if o.startswith('dead letter'):
            if outs != [('dlq', int(o.split()[-1]))] or emitted: bad.append((w, r, o, outs))
            continue
        ok = all(k == 'ok' for k, _ in outs) and emitted == ((16 if r.startswith('sixteen') else 1) if 'emitted' in o else 0)
        if not ok: bad.append((w, r, o, (outs[:2], emitted)))
    results[name] = (checks, bad)

# S42
m = Model(**BASE)
m.push(rec(when('31 Dec 23:00'), 1, 1, 100000, bytes([15])))
m.push(tick(START))
t = when('1 Jan 09:30')
def adv(dom_id=7, acct=1, ap=7, x=100, b80=0, flags=True, ts=t, cat=6):
    pl = struct.pack('<IIIHH', acct, ap, 0, 0, 0) + bytes([b80])
    r = bytearray(rec(ts, cat, dom_id, x, pl))
    if not flags: r[44] = 0; r[40:44] = bytes(4)
    return bytes(r)
END = (21184 + 31) * DAY_NS
rows = [(adv(), ('ok', None)), (adv(dom_id=1), 11), (adv(acct=2), 11), (adv(acct=3), 11), (adv(dom_id=8), 11),
        (adv(dom_id=6, ap=6), 11), (adv(ap=6), 11), (adv(x=0), 11), (adv(x=100_000_000), 11), (adv(b80=1), 11),
        (adv(flags=False), 11), (adv(ts=END), 11), (adv(dom_id=47, ap=47), 8), (adv(cat=7), 11),
        (rec(t, 2, 1, 100, struct.pack('<IIIHHI', 1, 7, 0, 0, 0, 0) + b'\1'), 11),
        (rec(t, 4, 7, 100, struct.pack('<IIIHH', 1, 7, 0, 0, 0) + b'\1'), 11)]
bad = []; checks = 0
for i, (r, want) in enumerate(rows):
    got = m.push(r); checks += 1
    if (got != want) if isinstance(want, tuple) else (got != ('dlq', want)): bad.append((i, want, got))
for n, got, want in (('legs', m.g(7, 0, 1), 4), ('wn', m.g(1, 4, 2), 0), ('nn', m.g(1, 36, 2), 0), ('egress', len(m.egress), 0)):
    checks += 1
    if got != want: bad.append((n, want, got))
results['S42'] = (checks, bad)
# S44
bad = []; checks = 0
for k, v, want in [('TIMER', 0, 1), ('TIMER', 4294967294, 1), ('TIMER', 4294967295, 0), ('MAX', 0, 1), ('MAX', 99999999, 1),
                   ('MAX', 100000000, 0), ('DSUM', 99999999, 1), ('DSUM', 100000000, 0), ('DCOUNT', 255, 1), ('DCOUNT', 256, 0), ('R', 5, 0), (None, 0, 1)]:
    p = dict(BASE)
    if k: p[k] = v
    else: p.update(R=3, TIMER=4294967295, DCOUNT=999)
    try: Model(**p); got = 1
    except Refused: got = 0
    checks += 1
    if got != want: bad.append((k, v, want, got))
results['S44'] = (checks, bad)
# S45
sec = text.split('### S45')[1]
blocks = re.findall(r'```\n(.*?)```', sec, re.S)
def hexb(b):
    out = b''
    for l in b.strip().split('\n'):
        twice = '(twice)' in l
        h = bytes.fromhex(l.replace('(twice)', '').strip())
        out += h * (2 if twice else 1)
    return out
m = Model(**BASE)
m.push(rec(when('31 Dec 23:00'), 1, 1, 100000, bytes([15])))
bad = []; checks = 0
def chk(n, got, want):
    global checks
    checks += 1
    if got != want: bad.append((n, want, got))
d = rec(1830331800000000000, 2, 1, 15000, struct.pack('<IIIHHI', 1, 7, 77, 5411, 1, 2001), seq=1008)
a = rec(1830332700000000000, 6, 7, 15000, struct.pack('<IIIHH', 1, 7, 77, 5411, 1), seq=1009)
chk('decide bytes', d.hex(), hexb(blocks[0]).hex()); chk('advice bytes', a.hex(), hexb(blocks[1]).hex())
chk('decide crc', hex(crc(d)), '0x25a5ded4'); chk('advice crc', hex(crc(a)), '0x2d389b1f')
chk('time', 1830331800000000000, when('1 Jan 09:30')); chk('time2', 1830332700000000000, when('1 Jan 09:45'))
m.push(d); chk('egress', len(m.egress), 1)
e = m.egress[0]
chk('e status', e[22], 2); chk('e crc', hex(struct.unpack_from('<I', e, 40)[0]), '0xb4791a25')
chk('advice accepted', m.push(a), ('ok', None))
results['S45'] = (checks, bad)
# S43 is covered by the table parser
eq = sum(1 for c, b in results.values() if not b)
print('examples', len(results), 'equal', eq, 'not equal', len(results) - eq, 'checks', sum(c for c, b in results.values()))
for n, (c, b) in sorted(results.items()):
    print(n, c, 'OK' if not b else b)
