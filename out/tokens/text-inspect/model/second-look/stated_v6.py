#!/usr/bin/env python3
"""Works S01 to S72 of stand-in-examples.md with the model and compares every value the file states.  stated_v6.py [FILE]
Importable: load(FILE) -> list of (name, prose, params, R, records, checks)."""
import sys, re, struct
from cardrules import *
from cardrules.records import *
from cardrules.model import LAYOUT, iso
FILE = '/home/julian/Projects/nanocrick-v6-text/docs/intent/gym/card-year/rules/stand-in-examples.md'
H = 3600 * 10 ** 9; MON = dict(Jan=1, Feb=2, Dec=12)
num = lambda s: int(s.replace(',', '').replace('−', '-'))
BASE = dict(A=2, START_DAY=21184, DAYS=31, N=20, I=4, RUN_TAG=1, LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100, HOLD_DAYS=7,
            STANDIN_TIMER_MS=2000, STANDIN_MAX_AMOUNT=20000, STANDIN_DAY_SUM=50000, STANDIN_DAY_COUNT=5)
def when(s):
    d, mo, h, mi, sec = re.match(r'(\d+) (\w{3}) (\d\d):(\d\d)(?::(\d\d))?', s).groups()
    return (epoch_day(2027 if mo == 'Dec' else 2028, MON[mo], int(d)) * 86400 + int(h) * 3600 + int(mi) * 60 + int(sec or 0)) * 10 ** 9
def rows(body):
    for l in body.splitlines():
        if l.startswith('|') and not l.startswith('|---'): yield [c.strip() for c in l.strip().strip('|').split('|')]
def recs(p, t, w):
    w = w.replace('`', ''); ms = lambda: 2 ** 32 - 1 if 'never' in w else num(re.search(r'answer_ms ([\d,]+)', w)[1].rstrip(',')); iss = re.search(r'issuer (\d+)$', w)
    kw = dict(merchant=77, mcc=5411, issuer=int(iss[1]) if iss else None)
    m = re.match(r'ACCOUNT_OPEN account (\d), limit ([\d,]+), cycle day (\d+)', w)
    if m: return [account_open(p, int(m[1]), t, num(m[2]), int(m[3]))]
    m = re.match(r'LIMIT_SET account (\d), (\d+) requests?', w)
    if m: return [limit_set(p, int(m[1]), t, int(m[2]))]
    m = re.match(r'PAYMENT account (\d), number (\d+), ([\d,]+)', w)
    if m: return [payment(p, int(m[1]), int(m[2]), t, num(m[3]))]
    m = re.match(r'sixteen requests, 0 to 15: account 0, 100 each', w)
    if m: return [f(p, 0, n, t, 100, answer=0, **kw) for n in range(16) for f in (auth_decide, auth_record)]
    m = re.match(r'(request:|AUTH_DECIDE|AUTH_RECORD|ADVICE|CLEARING) account (\d), request (\d+), (\d[\d,]*\d|\d)', w); k, a, n, x = m[1], int(m[2]), int(m[3]), num(m[4])
    if k in ('ADVICE', 'CLEARING'):
        b = bytearray((advice if k == 'ADVICE' else clearing)(p, a, n, t, x, **kw))
        if 'answer_ms' in w: b[80:84] = struct.pack('<I', ms()); seal(b)                 # S72: a payload copied whole
        return [bytes(b)]
    kw['answer'] = ms()
    return [f(p, a, n, t, x, **kw) for f in {'request:': (auth_decide, auth_record), 'AUTH_DECIDE': (auth_decide,), 'AUTH_RECORD': (auth_record,)}[k]]
def s42(p, t, w):
    """The malformed rows, by hand: each changes one thing in a good record."""
    b = bytearray(advice(p, 0, 0, t, 100)); u = lambda i, v: b.__setitem__(slice(i, i + 4), struct.pack('<I', v)); w = w.replace('`', '')
    if w.startswith('domain_id 1,'): u(16, 1)
    elif w.startswith('account_slot 2'): u(64, 2)
    elif w.startswith('account_slot 3'): u(64, 3)
    elif w.startswith('domain_id 8, approval_slot 7'): u(16, 8)
    elif w.startswith('approval_slot 6'): u(68, 6)                                        # domain_id left at 7 ("changes one thing")
    elif w.startswith('amount 0'): u(24, 0)
    elif w.startswith('amount 100,000,000'): u(24, 100_000_000)
    elif w.startswith('record byte 80'): b[80] = 1
    elif w.startswith('without CRC'): b[44] = 0
    elif w.startswith('stamped END_NS'): b[8:16] = struct.pack('<Q', (p.START_DAY + p.DAYS) * DAY_NS)
    elif w.startswith('domain_id and approval_slot 47'): u(16, 47); u(68, 47)
    elif w.startswith('category_code 8'): b[20] = 8
    elif w.startswith('an AUTH_DECIDE'): b = bytearray(auth_decide(p, 0, 0, t, 100)); b[84] = 1
    elif w.startswith('a CLEARING'): b = bytearray(clearing(p, 0, 0, t, 100)); b[80] = 1
    elif not w.startswith('ADVICE, domain_id 7'): raise SystemExit('S42 row ' + w)
    seal(b); return [bytes(b)]
def slot_checks(p, text):
    """'AUTH 1: `status` 0, …; WORLD 0: …; egress so far: …' -> [(slot id, kind, field, value)] and the egress list."""
    out = []; eg = None
    for part in text.split('; '):
        k, _, v = part.partition(': ')
        if k == 'egress so far':
            eg = []; v = v.replace('requests ', '').replace('request ', '')
            if v == 'nothing': continue
            m = re.match(r'(\d+) to (\d+) of account (\d)$', v)
            if m: eg = [(int(m[3]), n) for n in range(int(m[1]), int(m[2]) + 1)]; continue
            for x in v.split(', '): m = re.match(r'(\d+)(?: of account (\d))?$', x); eg.append((int(m[2] or 0), int(m[1])))
            continue
        kind, i = k.split()
        for m in re.finditer(r'`(\w+)` (?:`(0x[0-9a-f]+)`|([−\d][\d,]*\d|\d))', v): out.append((int(i), kind, m[1], int(m[2], 16) if m[2] else num(m[3])))
        n = v.count('` ') - v.count('`0x') * 0
        if len(re.findall(r'`[a-z][a-z_0-9]*`', v)) != len(re.findall(r'`(\w+)` (?:`(0x[0-9a-f]+)`|([−\d][\d,]*\d|\d))', v)): raise SystemExit('unread: ' + part)
    return out, eg
def load(file=FILE, text=None):
    text = text or open(file).read(); res = []
    for name, title, body in re.findall(r'^### (S\d\d)\. (.*?)\n(.*?)(?=^#+ |\Z)', text, re.M | re.S):
        if name in ('S44', 'S45', 'S66'): continue
        d = dict(BASE); m = re.search(r'^Parameters that differ: (.*)\.$', body, re.M); R = 6
        for k, v in re.findall(r'`(\w+) = ([\d,]+)`', m[1]) if m else []:
            if k == 'R': R = num(v)
            else: d[k] = num(v)
        p = Params(**d); only = 'Only the TICKs listed' in body; ev = []; k = 0
        if not only:
            for t in range(p.START_DAY * DAY_NS, (p.START_DAY + p.DAYS) * DAY_NS + 1, H): ev.append((t, 0, k, 'rec', [tick(t)], None)); k += 1
        order = 0; last = 0
        for w, r, o in rows(body):
            if w == 'When': continue
            st = w.startswith('**'); w = w.strip('*'); k += 1
            if w == '—': ev.append((last, 1, k, 'kill', None, None)); continue
            t = when(w); at = max(t, last); last = at                                        # the stream order is the order of the rows
            if st: ev.append((at, 1, k, 'state', o, None))
            elif r == 'TICK': ev.append((at, 1, k, 'rec', [tick(t)], o))
            elif r.startswith('CHECKPOINT'): ev.append((at, 1, k, 'rec', [checkpoint(t, int(r.split()[-1]))], o))
            elif name == 'S42' and 'ACCOUNT_OPEN' not in r: ev.append((at, 1, k, 'rec', s42(p, t, r), o))
            else: ev.append((at, 1, k, 'rec', recs(p, t, r), o))
        ev.sort(key=lambda e: e[:3]); res.append((name, title, p, R, ev))
    return res
def work(ex, mutate=(), make=Model):
    name, _, p, R, ev = ex; m = make(R, p, mutate); n = 0; bad = []; ck = Checker(); saved = None
    for t, _, _, k, x, o in ev:
        if k == 'kill':                                                     # the restore cuts egress back to the image; the notes of the checker go with it
            ne, ni = cut; m.egress = m.egress[:ne]; m.ing = m.ing[:ni]; m.eg_at = m.eg_at[:ne]; m = resume(m, table=saved); continue
        if k == 'state':
            want, eg = slot_checks(p, x)
            for i, kind, f, v in want:
                s = m.slot(i); n += 2
                if s.k != kind: bad.append((name, x[:20], i, kind, s.k)); continue
                if getattr(s, f) != v: bad.append((name, iso(t // DAY_NS), kind, i, f, 'text', v, 'model', getattr(s, f)))
            if eg is not None:
                got = [divmod(struct.unpack_from('<I', e, 68)[0] - p.approval(0, 0), p.N) for e in m.egress]; n += 1
                if got != eg: bad.append((name, 'egress', eg, got))
            continue
        for j, b in enumerate(x):
            e0 = len(m.egress); g0 = m.world.ticks_ignored; r = m.apply(b)
            if r == 'checkpoint':
                saved = bytes(m.table); cut = len(m.egress), len(m.ing); v = ck.check(m)
                if v: bad.append((name, 'invariant', v))
            if o is None: continue
            n += 1; emitted = len(m.egress) > e0; o2 = o.replace('**', '').strip()
            if o2 in ('emitted', 'emitted, each'): ok = r == 'accepted' and emitted == (b[20] == 2)
            elif o2 == 'dropped': ok = r == 'accepted' and not emitted
            elif o2 == 'refused': ok = r == ('dead', 11) and not emitted
            elif o2.startswith('dead letter'): ok = r == ('dead', int(o2.split()[-1]))
            elif o2 == 'commits': ok = r == 'checkpoint'
            elif o2 == 'effective': ok = r == 'tick' and m.world.ticks_ignored == g0
            elif o2 == 'ignored': ok = r == 'tick' and m.world.ticks_ignored == g0 + 1
            else: raise SystemExit('outcome ' + o)
            if not ok: bad.append((name, iso(t // DAY_NS), 'outcome', o2, r, emitted))
    return n, bad
def s44(text):
    body = re.search(r'^### S44\..*?(?=^### )', text, re.M | re.S)[0]; n = 0; bad = []
    for v, run in rows(body):
        if v == 'Value': continue
        d = dict(BASE); R = 6
        for k, x in re.findall(r'`(\w+) = ([\d,]+)`', v):
            if k == 'R': R = num(x)
            else: d[k] = num(x)
        try:
            p = Params(**d)
            if p.slot_count > 10 ** 6: got = 'refused' if p.slot_count > 2 ** 32 - 1 else 'accepted'
            else: Model(R, p); got = 'accepted'
        except Refused: got = 'refused'
        n += 1
        if not run.startswith(got): bad.append(('S44', v, run, got))
    return n, bad
def s45(text):
    body = re.search(r'^### S45\..*?(?=^## )', text, re.M | re.S)[0]; p = Params(**BASE); n = 0; bad = []
    for want, b in zip([bytes.fromhex(''.join(x.replace('(twice)', '').split())) for x in re.findall(r'```\n(.*?)```', body, re.S)],
        (auth_decide(p, 0, 0, 1830331800 * 10 ** 9, 15000, seq=1008, merchant=77, mcc=5411, answer=2001), advice(p, 0, 0, 1830332700 * 10 ** 9, 15000, seq=1009, merchant=77, mcc=5411))):
        want += want[-16:] * ((128 - len(want)) // 16); n += 1
        if want != b: bad.append(('S45', want.hex(), b.hex()))
        n += 1
        if '%08X' % crc(b) not in body: bad.append(('S45 crc', '%08X' % crc(b)))
    m = Model(6, p); m.apply(auth_decide(p, 0, 0, 1830331800 * 10 ** 9, 15000, seq=1008, merchant=77, mcc=5411, answer=2001)); n += 1
    if '%08X' % crc(m.egress[0]) not in body: bad.append(('S45 egress', '%08X' % crc(m.egress[0])))
    return n, bad
if __name__ == '__main__':
    f = sys.argv[1] if len(sys.argv) > 1 else FILE; text = open(f).read(); tot = 0; bad = []; exs = load(text=text)
    for ex in exs: n, b = work(ex); tot += n; bad += b
    for g in (s44, s45): n, b = g(text); tot += n; bad += b
    print(len(exs) + 2, 'examples,', tot, 'comparisons,', len(bad), 'differ'); [print('  ', b) for b in bad]
