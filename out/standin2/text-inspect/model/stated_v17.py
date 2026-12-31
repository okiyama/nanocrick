#!/usr/bin/env python3
"""Works S73 to S127 of stand-in-complete-examples.md with the model, value by value, and the 68 streams of version 6 at R = 17.  stated_v17.py [RULESDIR]"""
import sys, re, struct
import stated_v6 as v6
from stated_v6 import *
DIR = '/home/julian/Projects/nanocrick-standin2-text/docs/intent/gym/card-year/rules/'
DAYS = dict(STANDIN_DAY2_SUM=75000, STANDIN_DAY3_SUM=75000, STANDIN_DAY4_SUM=75000, STANDIN_DAY2_COUNT=8, STANDIN_DAY3_COUNT=8, STANDIN_DAY4_COUNT=8)
old_recs = v6.recs
def recs(p, t, w):
    c = w.replace('`', ''); iss = re.search(r'issuer (\d+)$', c); iss = int(iss[1]) if iss else None
    m = re.match(r'LATE_ANSWER account (\d), request (\d+), (\d[\d,]*\d|\d)', c)
    if m: k = re.search(r'answer_ms ([\d,]+)', c); return [late_answer(p, int(m[1]), int(m[2]), t, num(m[3]), merchant=77, mcc=5411, issuer=iss, answer=num(k[1]) if k else 9000)]
    if c.startswith('sixteen requests, 0 to 15: account 0, 100 each'): return old_recs(p, t, w)
    if c.startswith('fourteen requests, 1 to 14: account 0, 100 each'): return [f(p, 0, n, t, 100, answer=0, merchant=77, mcc=5411) for n in range(1, 15) for f in (auth_decide, auth_record)]
    return old_recs(p, t, w)
def s117(p, t, w):
    b = bytearray(late_answer(p, 0, 0, t, 100)); w = w.replace('`', ''); u = lambda i, v: b.__setitem__(slice(i, i + 4), struct.pack('<I', v))
    m = re.match(r'(domain_id|account_slot|approval_slot|category_code) (\d+)', w); m2 = re.match(r'amount ([\d,]+)', w); m3 = re.match(r'record byte (\d+) is 1', w)
    if w.startswith('LATE_ANSWER'): pass
    elif m: 
        o = dict(domain_id=16, account_slot=64, approval_slot=68, category_code=20)[m[1]]; b[o:o + (2 if o == 20 else 4)] = int(m[2]).to_bytes(2 if o == 20 else 4, 'little')
    elif m2: u(24, num(m2[1]))
    elif m3: b[int(m3[1])] = 1
    elif w.startswith('without CRC'): b[44] = 0
    elif w.startswith('stamped END_NS'): b[8:16] = struct.pack('<Q', (p.START_DAY + p.DAYS) * DAY_NS)
    else: raise SystemExit('S117 ' + w)
    seal(b); return [bytes(b)]
def load17(text):
    v6.BASE.update(DAYS); v6.recs = recs; v6.s117 = s117
    return v6.load(text=text, R0=17)
def s119(text):
    body = re.search(r'^### S119\..*?(?=^### )', text, re.M | re.S)[0]; n = 0; bad = []
    for v, run in rows(body):
        if v == 'Value': continue
        d = dict(BASE, **DAYS); R = 17
        for k, x in re.findall(r'`(\w+) = ([\d,]+)`', v):
            if k == 'R': R = num(x)
            else: d[k] = num(x)
        try: Model(R, Params(**d)); got = 'accepted'
        except Refused: got = 'refused'
        n += 1
        if not run.startswith(got): bad.append(('S119', v, run, got))
    return n, bad
def s120(text):
    body = re.search(r'^### S120\..*?(?=^### )', text, re.M | re.S)[0]; p = Params(**dict(BASE, **DAYS))
    x = bytes.fromhex(''.join(re.search(r'```\n(.*?)```', body, re.S)[1].replace('(twice)', '').split())); x += x[-16:] * ((128 - len(x)) // 16)
    b = late_answer(p, 0, 0, 1830331809 * 10 ** 9, 20000, seq=1010, merchant=77, mcc=5411, answer=9000)
    return 2, [y for y in [('S120', b.hex())] if b != x] + ([] if '%08X' % crc(b) in body else [('S120 crc', crc(b))])
def six(text6, text17):
    """The examples of version 6 at 17: returns the rows that differ from what is printed there, and the rows of the table."""
    exs = [e for e in v6_load(text6)]; diff = {}
    for name, title, p, R, ev in exs:
        n, bad = work((name, title, p, 17, ev))
        if bad: diff[name] = bad
    return len(exs), diff
def v6_load(text):
    v6.BASE.update(DAYS); return [e for e in v6.load(text=text) if e[3] == 6]
if __name__ == '__main__':
    d = sys.argv[1] if len(sys.argv) > 1 else DIR; text = open(d + 'stand-in-complete-examples.md').read(); t6 = open(d + 'stand-in-examples.md').read()
    main = text.split('## The examples of version 6 at version 17')[0]; tot = 0; bad = []; exs = load17(main)
    for ex in exs: n, b = work(ex); tot += n; bad += b
    for g in (s119, s120): n, b = g(text); tot += n; bad += b
    print(len(exs) + 2, 'examples of version 17,', tot, 'comparisons,', len(bad), 'differ'); [print('  ', b) for b in bad]
    n, diff = six(t6, text); print(n, 'examples of version 6 at 17; differ from what is printed there:', len(diff), sorted(diff))
    table = {}
    for r in rows(text.split('## The examples of version 6 at version 17')[1]):
        if re.match(r'S\d\d$', r[0]): table.setdefault(r[0], []).append(r)
    mine = {k: [x for x in v if len(x) > 5] for k, v in diff.items()}
    for k in sorted(set(table) | set(diff)):
        print(k, 'table:', [(r[1], r[2].replace('`', '')) for r in table.get(k, [])]); [print('      model:', x) for x in diff.get(k, [])]
