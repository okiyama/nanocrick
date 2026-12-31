#!/usr/bin/env python3
"""F01 to F31 of front-of-path-examples.md, value by value, with the inspector's model.  stated_v10.py FILE [MUTANT]"""
import sys, re, struct
import stated_v6 as v6
from cardrules import *
from cardrules import front
from cardrules.records import *
MODES = {'chip': (1, 1), 'contactless': (2, 1), 'swipe': (3, 0), 'keyed': (4, 0), 'on file': (5, 0), 'online': (6, 0), 'online without a result': (6, 2), 'online confirmed': (6, 5), 'no presentation': (0, 0)}
u32 = lambda v: struct.pack('<I', v)
def leg(p, f, a, n, t, x, words, mcc, issuer, answer):
    b = bytearray(f(p, a, n, t, x, merchant=77, mcc=mcc, issuer=issuer, answer=answer))
    if words == 'no presentation': return bytes(b)
    name = max((k for k in MODES if words.startswith(k)), key=len); mode, ev = MODES[name]; rest = words[len(name):].strip()
    b[84], b[85] = mode, ev; good = front.value(b)
    if rest == 'without a value': b[85] = ev & ~1
    elif ev & 1:
        v = bytearray(good)
        if rest == 'with a wrong value': v[0] ^= 1
        elif rest == 'with a wrong last byte': v[7] ^= 1
        elif rest == 'with a wrong last bit': v[7] ^= 128
        elif rest.startswith('with the value for'):
            w = rest[len('with the value for '):]; c = bytearray(b)
            if re.match(r'\d+ cents', w): c[24:32] = struct.pack('<q', int(w.split()[0]))
            elif w.startswith('merchant'): c[72:76] = u32(int(w.split()[1]))
            elif w.startswith('account slot'): c[64:68] = u32(int(w.split()[2]))
            elif w.startswith('approval slot'): c[68:72] = u32(int(w.split()[2]))
            elif w == 'contactless': c[84] = 2
            elif w.startswith('authentication'): c[85] = c[85] & 1 | int(w.split()[1]) << 1
            elif w == 'the online label': c = None
            else: raise SystemExit('value for ' + w)
            import hmac, hashlib
            v = bytearray(front.value(c) if c is not None else hmac.new(front.KEY, b'ONLINE\0\0' + front.message(b)[8:], hashlib.sha256).digest()[:8])
        elif rest: raise SystemExit('words ' + words)
        b[88:96] = v
    seal(b); return bytes(b)
def recs(p, t, w):
    w = w.replace('`', ''); m = re.match(r'(request:|AUTH_DECIDE|AUTH_RECORD) account (\d), request (\d+), (\d[\d,]*\d|\d), (.*)$', w)
    six = re.match(r'sixteen requests, 0 to 15: account 0, ([\d,]+) each, (.*)$', w)
    if six: return [leg(p, f, 0, n, t, v6.num(six[1]), six[2].split(',')[0], 5411, None, 0) for n in range(16) for f in (auth_decide, auth_record)]
    if not m: return OLD(p, t, w + (', answer_ms 0' if w.startswith(('ADVICE', 'CLEARING')) else ''))
    k, a, n, x, rest = m[1], int(m[2]), int(m[3]), v6.num(m[4]), m[5]; ans = 0; mcc = 5411; iss = None; words = None
    for part in rest.split(', '):
        if part.startswith('answer_ms'): ans = 2 ** 32 - 1 if 'never' in part else v6.num(part.split()[1])
        elif part.startswith('issuer'): iss = int(part.split()[1])
        elif part.startswith('category'): mcc = int(part.split()[1])
        else: assert words is None, w; words = part
    return [leg(p, f, a, n, t, x, words, mcc, iss, ans) for f in {'request:': (auth_decide, auth_record), 'AUTH_DECIDE': (auth_decide,), 'AUTH_RECORD': (auth_record,)}[k]]
OLD = v6.recs
def load(text):
    v6.recs = lambda p, t, w: recs(p, t, w)
    t = re.sub(r'^### F(\d\d)', r'### S\1', text, flags=re.M)
    skip = ('F13', 'F14', 'F30', 'F31'); out = []
    for name, title, body in re.findall(r'^### (S\d\d)\. (.*?)\n(.*?)(?=^#+ |\Z)', t, re.M | re.S):
        f = 'F' + name[1:]
        if f in skip: continue
        # stated_v6 skips S42, S44.. by name; give it one neutral name at a time and the default R of this file
        one = f'### S01. {title}\n{body}'
        r = v6.load(text=one)
        nm, ti, p, R, ev = r[0]
        out.append((f, ti, p, R if re.search(r'`R = ', body) else 10, ev))
    return out
def tables(text, make):
    """F13, F14, F30, F31."""
    n = 0; bad = []; p = Params(**v6.BASE); sec = lambda k, e: re.search(rf'^### {k}\..*?(?=^{e})', text, re.M | re.S)[0]
    T = v6.when('1 Jan 09:30')
    def run(pairs):
        m = make(10, p); m.apply(account_open(p, 0, v6.when('31 Dec 23:00'), 100000, 15)); r = [m.apply(b) for b in pairs]; return m, r
    names = ('refused', 'claimed', 'proven')
    b13 = sec('F13', '### '); rows = [r for r in v6.rows(b13)]
    first = [r for r in rows if re.match(r'\d (chip|contactless|swipe|keyed|on file|online)', r[0])]; second = [r for r in rows if re.fullmatch(r'\d', r[0])]
    assert len(first) == 6 and len(second) == 6
    for i, (rw, pr) in enumerate(zip(first, second)):
        for e in range(6):
            b = present(p, auth_record(p, 0, 0, T, 100, merchant=77, mcc=5411), i + 1, e); m, r = run([b]); q = m.approval(0, 0)
            want = rw[e + 1].strip('*'); n += 2
            if names[0 if r == [('dead', 11)] else {1: 2, 2: 1}[q.presentation >> 5]] != want: bad.append(('F13', i + 1, e, want, q.presentation, r))
            if q.presentation != int(pr[e + 1].replace('—', '0')) or (want == 'refused') != (pr[e + 1] == '—'): bad.append(('F13', i + 1, e, pr[e + 1], q.presentation))
            m, r = run([present(p, auth_decide(p, 0, 0, T, 100, merchant=77, mcc=5411), i + 1, e)]); n += 1
            if (len(m.egress) == 1) != (want != 'refused') or (r == [('dead', 11)]) != (want == 'refused') or (m.auth(0).network_next == 0) != (want == 'refused'): bad.append(('F13 decide', i + 1, e))
            w = bytearray(b); w[88] ^= 1                                                 # the sentence about wrong values
            if e & 1:
                seal(w); m, r = run([bytes(w)]); n += 1
                if m.approval(0, 0).raw() != bytes(64) or r != [('dead', 11)]: bad.append(('F13 wrong value', i + 1, e))
    for r in v6.rows(sec('F14', '## ')):
        if r[0] == 'Record bytes': continue
        for mk in (auth_decide, auth_record):
            b = bytearray(present(p, mk(p, 0, 0, T, 100, merchant=77, mcc=5411), 3, 0))
            if r[0] != 'none':
                for ch in r[0].split(', '): i, v = ch.split(' is '); b[int(i)] = int(v)
            seal(b); m, o = run([bytes(b)]); n += 1; o2 = r[1]
            if o2.startswith('dead'): ok = o == [('dead', 11)]
            elif o2 == 'emitted': ok = o == ['accepted'] and (mk is auth_record or len(m.egress) == 1)
            else: ok = False
            if not ok: bad.append(('F14', r, o))
    b30 = sec('F30', '### '); bl = re.findall(r'```\n(.*?)```', b30, re.S); num = lambda s: v6.num(s)
    r1 = present(p, auth_decide(p, 0, 0, 1830331800 * 10 ** 9, 15000, seq=1008, merchant=77, mcc=5411, issuer=1), 1, 1)
    r2 = present(p, auth_decide(p, 1, 3, 1830332700 * 10 ** 9, 4250, seq=1010, merchant=901, mcc=5942, issuer=2, answer=2 ** 32 - 1), 6, 5)
    import hmac, hashlib
    for b, rec, ms in ((r1, bl[0], bl[1]), (r2, bl[2], bl[3])):
        want = bytes.fromhex(''.join(rec.replace('(twice)', '').split())); want += want[-16:]; n += 4
        if want != b: bad.append(('F30 record', want.hex(), b.hex()))
        if '0x%08X' % crc(b) not in b30: bad.append(('F30 crc', '%08X' % crc(b)))
        l = ms.split()
        if bytes.fromhex(l[0]) != front.message(b): bad.append(('F30 message', l[0], front.message(b).hex()))
        if l[1] != hmac.new(front.KEY, front.message(b), hashlib.sha256).hexdigest(): bad.append(('F30 mac', l[1]))
    if re.search(r'`EVIDENCE_KEY` is `([0-9a-f ]+)`', b30)[1].replace(' ', '') != front.KEY.hex() or front.KEY != b'nanocrick card year evidence key': bad.append(('F30 key',))
    for v, want in v6.rows(re.search(r'^### F31\..*?(?=^#+ )', text, re.M | re.S)[0]):
        if v == 'Value': continue
        d = dict(v6.BASE); R = 10
        for k, x in re.findall(r'`(\w+) = ([\d,]+)`', v):
            if k == 'R': R = num(x)
            else: d[k] = num(x)
        try: Model(R, Params(**d)); got = 'accepted'
        except Refused: got = 'refused'
        n += 1
        if got != want: bad.append(('F31', v, want, got))
    return n, bad
def judge(text, make=Model, mutate=()):
    exs = load(text); tot = 0; bad = []
    for ex in exs: n, b = v6.work(ex, mutate, make); tot += n; bad += b
    n, b = tables(text, make); return len(exs) + 4, tot + n, bad + b
if __name__ == '__main__':
    k, tot, bad = judge(open(sys.argv[1]).read()); print(k, 'examples,', tot, 'comparisons,', len(bad), 'differ'); [print('  ', b) for b in bad[:40]]
