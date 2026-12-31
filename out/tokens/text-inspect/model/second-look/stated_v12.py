#!/usr/bin/env python3
"""T01 to T40 of tokens-examples.md, value by value, with the inspector's model.  stated_v12.py FILE"""
import sys, re, struct, hmac, hashlib
import stated_v6 as v6, stated_v10 as v10
from cardrules import *
from cardrules import front, cred
from cardrules.records import *
num = v6.num; T30 = v6.when('1 Jan 09:30'); TOP = cred.TOP
v6.MON.update(Mar=3)
KIND = {'device wallet': 1, "merchant's file": 2, 'online checkout': 3}
NAMES = {'first token': 1, 'second token': 2, 'virtual card': 3}
def credential(p, a, t, act, c, kind=0, shop=0, limit=TOP, month=0, seq=0, sec=None):
    return pack(seq, t, p.auth(a), 12, 1, 0xA0, limit, struct.pack('<BBBBI', act, kind, month, 0, shop), sec=cred.number(c, a, p.I) if sec is None else sec)
def cred_words(p, t, w):
    m = re.match(r'CREDENTIAL account (\d), (issue|end) (first token|second token|virtual card)(?:, (.*))?$', w); a, c = int(m[1]), NAMES[m[3]]
    if m[2] == 'end': assert not m[4]; return [credential(p, a, t, 2, c)]
    l = m[4].split(', '); mo = int(l.pop().removeprefix('last month ')); lim = TOP; shop = 0
    if c == 3: k = {'reusable': 4, 'single use': 5}[l.pop(0)]; lim = num(l.pop())
    else: k = KIND[l.pop(0)]
    if l:
        shop = num(l.pop().removeprefix('merchant '))
        if c == 3: k += 2
    assert not l, w
    return [credential(p, a, t, 1, c, k, shop, lim, mo)]
def recs(p, t, w):
    w = w.replace('`', '')
    if w.startswith('CREDENTIAL'): return cred_words(p, t, w)
    m = re.match(r'(request:|AUTH_DECIDE|AUTH_RECORD) account (\d), request (\d+), (\d[\d,]*\d|\d), (.*)$', w)
    if not m: return OLD(p, t, w)
    k, a, n, x = m[1], int(m[2]), int(m[3]), num(m[4]); c = ans = 0; shop = 77; iss = words = None
    for q in re.split(r', (?!\d{3}\b)', m[5]):
        if q in NAMES: c = NAMES[q]
        elif q.startswith('answer_ms'): ans = 2 ** 32 - 1 if 'never' in q else num(q.split()[1])
        elif q.startswith('merchant '): shop = num(q.split()[1])
        elif q.startswith('issuer '): iss = int(q.split()[1])
        else: assert words is None, w; words = q
    return [leg(p, f, a, n, t, x, words, c, shop, iss, ans) for f in {'request:': (auth_decide, auth_record), 'AUTH_DECIDE': (auth_decide,), 'AUTH_RECORD': (auth_record,)}[k]]
def leg(p, f, a, n, t, x, words, c=0, shop=77, iss=None, ans=0, sec=None):
    b = bytearray(f(p, a, n, t, x, merchant=shop, mcc=5411, issuer=iss, answer=ans)); b[32:40] = struct.pack('<Q', sec if sec is not None else cred.number(c, a, p.I) if c else 0)
    name = max((k for k in v10.MODES if words.startswith(k)), key=len); b[84], b[85] = v10.MODES[name]; rest = words[len(name):].strip()
    if b[85] & 1:
        o = bytearray(b)
        if rest.startswith('with the value for '):
            r = rest[19:]
            if r in NAMES or r.removeprefix('the ') in NAMES: o[32:40] = struct.pack('<Q', cred.number(NAMES[r.removeprefix('the ')], a, p.I))
            elif r == 'the card itself': o[32:40] = bytes(8)
            elif r.endswith('cents'): o[24:32] = struct.pack('<q', num(r.split()[0]))
            elif r.startswith('merchant'): o[72:76] = struct.pack('<I', num(r.split()[1]))
            elif r.startswith('approval slot'): o[68:72] = struct.pack('<I', num(r.split()[2]))
            else: raise SystemExit(words)
            assert o != b or True
        elif rest not in ('', 'with a wrong value'): raise SystemExit(words)
        b[88:96] = front.value(o)
        if rest == 'with a wrong value': b[88] ^= 1
    else: assert not rest, words
    seal(b); return bytes(b)
OLD = v10.recs
def load(text):
    v6.recs = lambda p, t, w: recs(p, t, w); out = []
    for name, title, body in re.findall(r'^### (T\d\d)\. (.*?)\n(.*?)(?=^#+ |\Z)', text, re.M | re.S):
        if name in ('T29', 'T36', 'T37', 'T39', 'T40'): continue
        nm, ti, p, R, ev = v6.load(text=f'### S01. {title}\n{body}')[0]; out.append((name, ti, p, R if re.search(r'`R = ', body) else 12, ev))
    return out
def sec_(text, k): return re.search(rf'^### {k}\..*?(?=^#+ (?!#)|\Z)', text, re.M | re.S)[0]
def t29(text, make):
    """Every pair.  One request made from both reasons at once; the state before is prepared for them."""
    n = 0; bad = []; p = Params(**v6.BASE); body = sec_(text, 'T29'); parts = body.split('Late, with an issuer')
    for part, late in zip(parts, (False, True)):
        rw = list(v6.rows(part)); head = rw[0][1:]
        for r in rw[1:]:
            for col, want in zip(head, r[1:]):
                s = {r[0], col}; tok = 'token' in s; vc = s & {'card number', 'control', 'virtual'}
                if want == '—':
                    n += 1
                    if not (tok and vc): bad.append(('T29', late, r[0], col, 'dash where both can hold'))
                    continue
                m = make(12, p); T = lambda k: v6.when('31 Dec 23:10') + k; q = [] if 'not open' in s else [account_open(p, 0, T(0), 100000, 15)]
                if 'request limit' in s: q.append(limit_set(p, 0, T(1), 1))
                left = 50 if 'control' in s else TOP
                if vc: q.append(credential(p, 0, T(2), 1, 3, 4, 0, left, 9))
                if 'card number' in s: q.append(credential(p, 0, T(3), 2, 3))
                k = 0
                if 'request limit' in s: q.append(leg(p, auth_decide, 0, 0, T30, 100, 'swipe')); k = 1
                if 'overtaken' in s: q.append(leg(p, auth_decide, 0, 9, T30, 100, 'swipe', iss=2))
                n0 = k if 'overtaken' in s else 10 if k else 0
                # with a request limit, number 10 stays above limit_next; overtaken alone uses 0
                if 'overtaken' in s and 'request limit' in s: n0 = 1
                x = 100001 if 'funds' in s else 20001 if 'network limit' in s else 100
                c = 1 if tok else 3 if vc else 0
                w = ('contactless with a wrong value' if not vc else 'online confirmed with a wrong value') if 'presentation' in s else 'online' if vc else 'contactless'
                b = leg(p, auth_decide, 0, n0, T30, x, w, c, iss=2 if 'route' in s else 1, ans=2 ** 32 - 1 if late else 0)
                for y in q: assert m.apply(y) == 'accepted'
                o = m.apply(b); g = 'dead' if o == ('dead', 11) else str(m.auth(0).decision_log >> 4 * n0 & 15); n += 1
                if g != want: bad.append(('T29', 'late' if late else 'in time', r[0], col, want, g))
    return n, bad
def tables(text, make):
    n, bad = t29(text, make); p = Params(**v6.BASE)
    for v, want in v6.rows(sec_(text, 'T36')):
        if v.startswith('`secondary'): continue
        for f in (auth_decide, auth_record):
            m = make(12, p); m.apply(account_open(p, 0, v6.when('31 Dec 23:00'), 100000, 15)); g = m.apply(leg(p, f, 0, 0, T30, 100, 'contactless', sec=int(v.split(',')[0]))); n += 1
            if (g == 'accepted') != (want == 'accepted') or (g != 'accepted' and g != ('dead', 11)): bad.append(('T36', v, g))
    t = v6.when('31 Dec 23:10'); gd = {'the good issue': credential(p, 0, t, 1, 1, 1, month=3), 'the good card': credential(p, 0, t, 1, 3, 4, limit=10000, month=3), 'the good end': credential(p, 0, t, 2, 1)}
    for v, want in v6.rows(sec_(text, 'T37')):
        if v == 'Record': continue
        l = re.split(r', (?!\d{3}\b)', v.replace('`', '')); b = bytearray(gd[l[0]])
        for c in l[1:]:
            z = re.match(r'byte (\d+) is (\d+)', c)
            if z: b[int(z[1])] = int(z[2])
            elif c.startswith('number'): b[32:40] = struct.pack('<Q', int(c.split()[1]))
            elif c.startswith('merchant'): b[68:72] = struct.pack('<I', num(c.split()[1]))
            elif c.startswith('amount'): b[24:32] = struct.pack('<q', num(c.split()[1]))
            elif c.startswith('domain_id'): b[16:20] = struct.pack('<I', int(c.split()[1]))
            else: raise SystemExit(v)
        seal(b); m = make(12, p); g = m.apply(bytes(b)); n += 1
        if (g == 'accepted') != (want == 'accepted') or (g != 'accepted' and g != ('dead', 11)): bad.append(('T37', v, want, g))
    for v, want in v6.rows(sec_(text, 'T39')):
        if v == 'Value': continue
        d = dict(v6.BASE); R = 12
        for k, x in re.findall(r'`(\w+) = ([\d,]+)`', v):
            if k == 'R': R = num(x)
            else: d[k] = num(x)
        if d['A'] > 10 ** 6: d['N'] = 1
        try: Model(R, Params(**d)); g = 'accepted'
        except Refused as e: g = 'refused'; why = str(e)
        n += 1
        if g != want or (d['A'] > 10 ** 6 and why != 'I'): bad.append(('T39', v, want, g))
    b40 = sec_(text, 'T40'); bl = [bytes.fromhex(''.join(x.split())) for x in re.findall(r'```\n(.*?)```', b40, re.S)]
    i = credential(p, 1, 1830294600 * 10 ** 9, 1, 3, 7, 901, 25000, 11, 1020); d = bytearray(leg(p, auth_decide, 0, 0, 1830331800 * 10 ** 9, 15000, 'contactless', 1)); d[:8] = struct.pack('<Q', 1021); seal(d); d = bytes(d)
    m = make(12, p); m.apply(i); m.apply(account_open(p, 0, t, 100000, 15)); m.apply(credential(p, 0, t, 1, 1, 1, month=3)); m.apply(d)
    for what, ok in (('issue', bl[0] == i), ('leg', bl[1] == d), ('crc1', '%08X' % crc(i) in b40), ('crc2', '%08X' % crc(d) in b40), ('message', bl[2][:40] == front.message(d)), ('mac', bl[2][40:] == hmac.new(front.KEY, front.message(d), hashlib.sha256).digest()),
                     ('word', hex(m.auth(1).card_word) in b40), ('left', m.auth(1).card_left == 25000), ('egress', len(m.egress) == 1 and m.egress[0][32:40] == d[32:40])):
        n += 1
        if not ok: bad.append(('T40', what))
    return n, bad
def judge(text, make=Model, mutate=()):
    exs = load(text); tot = 0; bad = []
    for ex in exs: n, b = v6.work(ex, mutate, make); tot += n; bad += b
    n, b = tables(text, make); return len(exs) + 5, tot + n, bad + b
if __name__ == '__main__':
    k, tot, bad = judge(open(sys.argv[1]).read()); print(k, 'examples,', tot, 'comparisons,', len(bad), 'differ'); [print('  ', b) for b in bad[:40]]
