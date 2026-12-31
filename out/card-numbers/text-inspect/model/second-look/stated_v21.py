#!/usr/bin/env python3
"""N01 to N22 of card-numbers-examples.md, value by value.  stated_v21.py FILE"""
import sys, re, struct
import stated_v6 as v6, stated_v12 as v12, stated_v10 as v10
from resolver21 import *
num = v6.num
NAMES = {'first token': 1, 'second token': 2, 'virtual card': 3, 'own': 0}
def table(text):
    t = {}
    for r in v6.rows(text.split('## A number and its account')[0]):
        if r[0].isdigit():
            for c, v in enumerate(r[2:]):
                if v != '—': t[int(r[0]), c] = int(v)
    return t
def recs(p, t, w, D, R):
    w = w.replace('`', ''); sec = None; x = re.search(r', number (\d{4,}|0)(?=,|$)', w)
    if x and not w.startswith('PAYMENT'): sec = int(x[1]); w = w.replace(x[0], '', 1)
    k = w.split()[0]
    if k == 'ACCOUNT_OPEN':
        b = bytearray(v6.recs_old(p, t, w)[0]); a = U(b, 16, 'I') - 1; b[32:40] = struct.pack('<Q', D[a, 0] if sec is None else sec); seal(b); return [bytes(b)]
    if k == 'CREDENTIAL':
        c = next(NAMES[n] for n in NAMES if n in w); b = bytearray(v12.cred_words(p, t, w)[0]); a = U(b, 16, 'I') - 1; b[32:40] = struct.pack('<Q', D[a, c] if sec is None else sec); seal(b); return [bytes(b)]
    if k in ('request:', 'AUTH_DECIDE', 'AUTH_RECORD'):
        m = re.match(r'(request:|AUTH_DECIDE|AUTH_RECORD) account (\d+), request (\d+), (\d[\d,]*\d|\d), (.*)$', w); a, n, x = int(m[2]), int(m[3]), num(m[4]); c = ans = 0; shop = 77; words = None
        for q in re.split(r', (?!\d{3}\b)', m[5]):
            if q in NAMES: c = NAMES[q]
            elif q.startswith('answer_ms'): ans = 2 ** 32 - 1
            elif q.startswith('merchant '): shop = num(q.split()[1])
            else: assert words is None, w; words = q
        v = D[a, c] if sec is None else sec; out = []
        for f in {'request:': (auth_decide, auth_record), 'AUTH_DECIDE': (auth_decide,), 'AUTH_RECORD': (auth_record,)}[m[1]]:
            b = bytearray(v12.leg(p, f, a, min(n, p.N - 1), t, x, words, 0, shop, None, ans, sec=v)); b[68:72] = struct.pack('<I', p.approval(a, n))
            if b[85] & 1: b[88:96] = front.value(b)
            b[16:20] = bytes(4); b[64:68] = bytes(4); b[68:72] = struct.pack('<I', n); seal(b); out.append(bytes(b))
        return out
    b = bytearray(v10.recs(p, t, w)[0])
    if sec is not None: b[32:40] = struct.pack('<Q', sec)
    seal(b); return [bytes(b)]
v6.recs_old = v6.recs
def load(text):
    D = table(text); out = []
    for name, title, body in re.findall(r'^### (N\d\d)\. (.*?)\n(.*?)(?=^#+ |\Z)', text, re.M | re.S):
        if name in ('N17', 'N18', 'N19', 'N21', 'N22'): continue
        R = 12 if '`R = 12`' in body else 21; keep = v6.recs; files = re.findall(r'^\| \*\*([^|]*)\*\* \| \*\*file\*\* \| (.*?) \|$', body, re.M)
        v6.recs = lambda p, t, w: recs(p, t, w, D, R); b2 = body.replace('| **file** |', '| **state** |')
        nm, ti, p, _, ev = v6.load(text=f'### S01. {title}\n{b2}')[0]; v6.recs = keep; out.append((name, p, R, ev))
    return D, out
def parse_file(s, D):
    m = re.match(r'(\d+) entr(?:y|ies): (.*); (\d+) committed$', s); l = []
    for x in m[2].split('; '):
        q = re.match(r'account (\d+) (own|first token|second token|virtual card)( without a number)?(?:, record (\d+))?$', x); l.append((int(q[1]) + 1, NAMES[q[2]], 0 if q[3] else 1) + ((int(q[4]),) if q[4] else ()))
    assert len(l) == int(m[1]); return l, int(m[3])
def egress(e):
    out = []
    for part in e.split(', '):
        if part == 'nothing': continue
        m = re.match(r'(?:requests? )?(\d+)(?: to (\d+))?(?: of account (\d+))?$', part); out += [(int(m[3] or 0), n) for n in range(int(m[1]), int(m[2] or m[1]) + 1)]
    return out
def work(ex, D):
    name, p, R, ev = ex; n = 0; bad = []; src = []; y = Year(p, R); cut = None; tail = b''; prev = None; at = 0; stream = []; killed = False
    for t, _, _, k, x, o in ev:
        if k == 'kill': y2 = Year(p, R); [y2.push(b) for b in stream[:cut]]; y = y2; stream = stream[:cut]; tail = b''; continue
        if k == 'state':
            if re.match(r'\d+ entr', x):
                want, com = parse_file(x, D); f = y.file; got = [struct.unpack_from('<IBB', f, i + 8) + (struct.unpack_from('<Q', f, i + 16) if len(want[i // 32 if i // 32 < len(want) else 0]) > 3 else ()) for i in range(0, len(f), 32)]; n += len(want) + 1
                if got != want: bad.append((name, 'file', want, got))
                c = len(y.commits[-1][2]) // 32 if y.commits else 0
                if c != com: bad.append((name, 'committed', com, c))
                continue
            body, _, e = x.partition('egress so far: '); want, _ = v6.slot_checks(p, body.rstrip('; ')) if body else ([], None); eg = egress(e) if e else None
            for i, kind, f, v in want:
                s = y.m.slot(i); n += 1
                if s.k != kind or getattr(s, f) != v: bad.append((name, x[:30], i, f, 'text', v, 'model', getattr(s, f)))
            if eg is not None:
                got = [divmod(U(e, 68, 'I') - p.approval(0, 0), p.N) for e in y.m.egress]; n += 1
                if got != eg: bad.append((name, 'egress', x, got))
            continue
        for b in x:
            if o and 'killed before it commits' in o: continue                # the entry is on the disk, the commit is not: Run tests it
            e0 = len(y.m.egress); r = y.push(b); stream.append(b)
            if r == 'checkpoint':
                cut = len(stream); v = ck_inv(y, stream, prev) if R == 21 else set(); prev = y.file
                if v: bad.append((name, 'invariants', v))
            if o is None: continue
            n += 1; em = len(y.m.egress) > e0; o2 = o.replace('**', '').strip()
            ok = {'emitted': r == 'accepted' and em == (b[20] == 2), 'dropped': r == 'accepted' and not em, 'dead letter, reason 11': r == ('dead', 11), 'commits': r == 'checkpoint'}[o2]
            if not ok: bad.append((name, o2, r, em))
    if R == 21: bad += [(name, 'invariants at the end', v) for v in [ck_inv(y, stream + [checkpoint(0, 99)], prev)] if v]
    return n, bad
def ck_inv(y, stream, prev): return vn(y.file, y.m, y.p, stream, prev)
def sect(text, k): return re.search(rf'^### {k}\..*?(?=^#+ (?!#)|\Z)', text, re.M | re.S)[0]
def rowsplit(v): return re.split(r', (?!\d{3}\b)', v.replace('`', ''))
def tables(text, D):
    n = 0; bad = []; p = Params(**v6.BASE); T = v6.when('1 Jan 09:30'); T0 = v6.when('31 Dec 23:00')
    base = lambda: [recs(p, T0, 'ACCOUNT_OPEN account 0, limit 100,000, cycle day 15', D, 21)[0], recs(p, T0, 'ACCOUNT_OPEN account 1, limit 50,000, cycle day 15', D, 21)[0], recs(p, T0, 'CREDENTIAL account 0, issue first token, device wallet, last month 3', D, 21)[0]]
    good = recs(p, T, 'request: account 0, request 3, 100, contactless', D, 21)
    for row, want in v6.rows(sect(text, 'N18')):
        if row == 'Record': continue
        for j, g in enumerate(good):
            b = bytearray(g); c = row.replace('`', '')
            if c.startswith('secondary_value'):
                v = int(c.split()[1].strip(',')); b[32:40] = struct.pack('<Q', v); o = bytearray(b); rt = 'right there' in c; o[64:72] = struct.pack('<II', 2 if rt else 1, p.approval(1 if rt else 0, 3)); b[88:96] = front.value(o)
            elif c.startswith('domain_id'): b[16:20] = struct.pack('<I', int(c.split()[1]))
            elif c.startswith('account_slot'): b[64:68] = struct.pack('<I', int(c.split()[1]))
            elif c.startswith('approval_slot'): n9 = int(c.split()[1].strip(',')); b[68:72] = struct.pack('<I', n9)
            elif c.startswith('the lowest bit of record byte 88'): b[88] ^= 1
            elif c.startswith('record byte'): z = c.split(); b[int(z[2])] = int(z[4])
            elif c.startswith('without'): b[44] = 0
            elif c != 'the good request' and not c.startswith('the last CRC'): raise SystemExit(row)
            if c.startswith('approval_slot') and 'right there' in c: o = bytearray(b); o[64:72] = struct.pack('<II', 1, p.approval(0, n9)); b[88:96] = front.value(o)
            seal(b) if not c.startswith('without') else None
            if c.startswith('the last CRC'): b[43] ^= 1
            y = Year(p); [y.push(q) for q in base()]; d0 = len(y.m.dead); r = y.push(bytes(b)); n += 1
            if want.startswith('accepted'):
                acct = 2 if 'account 1' in want else 1; res = y.resolved[-1]; ok = r == 'accepted' and U(res, 64, 'I') == acct
            else:
                w = want.split(', '); ok = r == ('dead', int(w[1].split()[1])) and len(y.m.dead) == d0 + 1; d = y.m.dead[-1]; e = bytearray(b); e[45:48] = d[45:48]
                if w[2] == 'as it came': ok &= bytes(e) == d
                elif 'domain_id' in w[2]: e[16:20] = bytes(4); e[40:44] = d[40:44]; q = bytearray(d); q[45:48] = bytes(3); ok &= bytes(e) == d and U(d, 16, 'I') == 0 and U(d, 40, 'I') == crc(q)
                else: own = y.l.bound.get(U(b, 32, 'Q')); ap = p.approval(own - 1, U(b, 68, 'I')); ok &= U(d, 64, 'I') == own and U(d, 68, 'I') == ap and U(d, 16, 'I') == (own if j == 0 else ap) and d[72:128] == b[72:128] and d[32:40] == b[32:40]
            if not ok: bad.append(('N18', row, 'leg', j, want, r))
    gd = {'the good opening': recs(p, T0, 'ACCOUNT_OPEN account 1, limit 50,000, cycle day 15', D, 21)[0], 'the good issue': recs(p, T0, 'CREDENTIAL account 1, issue first token, device wallet, last month 3', D, 21)[0], 'the good end': recs(p, T0, 'CREDENTIAL account 1, end first token', D, 21)[0]}
    for row, want in v6.rows(sect(text, 'N19')):
        if row == 'Record': continue
        l = rowsplit(row); b = bytearray(gd[l[0]])
        for c in l[1:]:
            z = re.match(r'byte (\d+) is (\d+)', c)
            if z: b[int(z[1])] = int(z[2])
            elif c.startswith('number'): b[32:40] = struct.pack('<Q', int(c.split()[1]))
            elif c.startswith('domain_id'): b[16:20] = struct.pack('<I', int(c.split()[1]))
            elif c.startswith('timestamp_ns'): b[8:16] = struct.pack('<Q', int(c.split()[1]))
            else: raise SystemExit(row)
        seal(b); y = Year(p); r = y.push(bytes(b)); n += 1
        if (want == 'accepted, one entry') != (r == 'accepted' and len(y.file) == 32) or (want.startswith('dead') and (r != ('dead', 11) or y.file)) or (creation(bytes(b), p) is None) != want.startswith('dead'): bad.append(('N19', row, want, r))
    for row, want in v6.rows(sect(text, 'N21')):
        if row == 'Value': continue
        d = dict(v6.BASE); R = 21
        for k, x in re.findall(r'`?(\w+) = ([\d,]+)`?', row):
            if k == 'R': R = num(x)
            else: d[k] = num(x)
        if d['A'] > 10 ** 6: d['N'] = 1
        try: Model(R, Params(**d)); g = 'accepted'
        except Refused as e: g = 'refused'
        n += 1
        if g != want: bad.append(('N21', row, want, g))
    s22 = sect(text, 'N22'); bl = [bytes.fromhex(''.join(x.split())) for x in re.findall(r'```\n(.*?)```', s22, re.S)]
    o = bytearray(recs(p, 1830294000 * 10 ** 9, 'ACCOUNT_OPEN account 0, limit 100,000, cycle day 15', D, 21)[0]); o[:8] = struct.pack('<Q', 2100); seal(o); o = bytes(o)
    g = bytearray(recs(p, 1830331800 * 10 ** 9, 'AUTH_DECIDE account 0, request 3, 15,000, contactless', D, 21)[0]); g[:8] = struct.pack('<Q', 2101); seal(g); g = bytes(g)
    y = Year(p); y.push(o); y.push(g)
    for what, ok in (('opening', bl[0] == o), ('leg', bl[1] == g), ('resolved', bl[2] == y.resolved[1]), ('entry', bl[3] == y.file), ('egress', len(y.m.egress) == 1 and y.m.egress[0][32:40] == g[32:40])) + tuple(('crc', '%08X' % v in s22) for v in (U(o, 40, 'I'), U(g, 40, 'I'), U(y.resolved[1], 40, 'I'), U(y.file, 24, 'I'))):
        n += 1
        if not ok: bad.append(('N22', what))
    # N17
    y = Year(p); [y.push(b) for b in base()]; y.push(checkpoint(T, 1)); f = y.file; z = Year(Params(**dict(v6.BASE, RUN_TAG=2))); [z.push(b) for b in base()]
    fl = lambda i: bytes(c ^ (j == i) for j, c in enumerate(f)); files = {'as it was left': f, 'one entry longer': f + f[:32], '17 bytes longer': f + f[:17], 'one entry shorter': f[:64], 'one byte shorter': f[:95], 'missing': None, 'the lowest bit of byte 0 changed': fl(0), 'the lowest bit of byte 40 changed': fl(40), 'the lowest bit of byte 95 changed': fl(95), 'the first two entries exchanged': f[32:64] + f[:32] + f[64:], 'written by a run with RUN_TAG 2': z.file}
    for row, want in v6.rows(sect(text, 'N17')):
        if row == 'The file': continue
        h = files[row.replace('`', '')]; n += 1
        try:
            if h is None or len(h) < 96: raise Damaged('short')
            read(h[:96], 1, p); g = 'resumes'
        except Damaged: g = 'refused'
        if not want.startswith(g): bad.append(('N17', row, want, g))
    return n, bad
def judge(text):
    D, exs = load(text); tot = 0; bad = []
    for ex in exs: n, b = work(ex, D); tot += n; bad += b
    n, b = tables(text, D); return len(exs) + 5, tot + n, bad + b
if __name__ == '__main__':
    k, tot, bad = judge(open(sys.argv[1]).read()); print(k, 'examples,', tot, 'comparisons,', len(bad), 'differ'); [print('  ', b) for b in bad[:40]]
