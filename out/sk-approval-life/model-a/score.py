"""Plays every example of the examples file on model.py and compares every stated value.  usage: score.py EXAMPLES.md"""
import re
import sys
from invariants import check, snap
from model import *

MON = {'Jan': 1, 'Feb': 2, 'Mar': 3, 'Dec': 12}
num = lambda s: int(s.replace(',', '').replace('−', '-').split()[0], 0)
LED = ('posted_balance', 'confirmed_holds', 'cycle_purchases', 'cycle_purchase_count')
text = open(sys.argv[1], encoding='utf8').read()
good, bad, values = [], [], 0

for sec in re.split(r'^## ', text, flags=re.M)[1:]:
    title = sec.split('\n')[0]
    name = title.split(':')[0]
    err, n = [], 0

    def cmp(what, got, want):
        global values
        values += 1
        if got != want:
            err.append((what, 'model', got, 'example', want))
    rows = [[c.strip() for c in l.strip('|').split('|')] for l in sec.split('\n') if l.startswith('|') and '---' not in l]
    if name == 'X3':
        for r, h, nn, out in rows[1:]:
            try:
                Model(R=int(r), HOLD_DAYS=num(h.split()[0].rstrip(',') if 'handed' in h else h), N=num(nn))
                got = 'accepted'
            except Refused:
                got = 'refused'
            cmp((r, h, nn), got, out.split(';')[0])
        (bad if err else good).append(name)
        print(title, err or 'equal')
        continue
    line = re.search(r'^Run: (.*)$', sec, re.M).group(1)
    par = dict(A=2, START_DAY=21_184, DAYS=31, N=4, I=4, HOLD_DAYS=7)
    for k, v in re.findall(r'`(R|START_DAY|DAYS|HOLD_DAYS) = ([\d,]+)`', line):
        par[k] = num(v)
    cyc = re.search(r'cycle day (\d+)', line)
    m = Model(**par)

    def when(s):
        d, mo, h, mi = re.match(r'(\d+) (\w+) (\d+):(\d+)', s).groups()
        for y in (2028, 2029):
            t = (datetime.date(y, MON[mo], int(d)) - datetime.date(1970, 1, 1)).days * DAY_NS + (int(h) * 60 + int(mi)) * 60 * NS
            if m.OPEN_NS <= t <= m.END_NS:
                return t
    gap = re.search(r'No TICK after (.*?) and before (.*?)\.', line)
    gap = (when(gap.group(1)), when(gap.group(2))) if gap else (0, 0)
    split = next(i for i, r in enumerate(rows) if r[0] == 'After the TICK')
    ev = [(m.OPEN_NS + 23 * 3600 * NS, OPENACC(1, 50_000, int(cyc.group(1)) if cyc else 28, 0 or m.OPEN_NS + 23 * 3600 * NS), 'applied')]
    for t, rec, out in rows[1:split]:
        t = when(t)
        app, x = re.search(r'slot (\d+), ([\d,]+)', rec).groups()
        app, x = int(app), num(x)
        want = 'code 1' if out.startswith('approved') else 'code 2' if out.startswith('declined') else \
            'dead 11' if out.startswith('dead') else 'dropped'
        if rec.startswith('32'):
            ev += [(t + i * 60 * NS, CLEAR(1, app, x, t + i * 60 * NS, i, 1), want) for i in range(32)]
        elif rec.startswith('`CLEARING'):
            p = re.search(r'`part` (\d+), `more` (\d+)', rec)
            p = (int(p.group(1)), int(p.group(2))) if p else (0, 0)
            ev.append((t, CLEAR(1, app, x, t, *p), want))
        elif rec.startswith('`REVERSAL'):
            ev.append((t, REVERSE(1, app, x, t), want))
        else:
            if '`AUTH_DECIDE`' in rec:
                ev.append((t, DECIDE(1, app, x, t), want))
            if '`AUTH_RECORD`' in rec:
                ev.append((t, RECORD(1, app, x, t), 'dropped'))
    head = [h.strip('`') for h in rows[split]]
    expect = {}
    for r in rows[split + 1:]:
        expect.setdefault(when(r[0]), []).append(r)
    t, i, old, epoch = m.START_NS, 0, [], 0
    while t <= m.END_NS:
        while i < len(ev) and ev[i][0] < t:
            got = m.push(ev[i][1])
            want = ev[i][2]
            cmp('intake %d' % i, 'dropped' if want == 'dropped' and got in ('applied', 'ignored') else got, want)
            i += 1
        if not gap[0] < t < gap[1]:
            assert m.push(TICK(t)) == 'tick'
            if t % DAY_NS == 0:
                epoch += 1
                m.push(CHECKPOINT(epoch))
                v = check(m, old)
                if v:
                    err.append(('invariants', v))
                old.append(snap(m))
        for r in expect.pop(t, []):
            slot = int(r[1])
            for h, c in zip(head[2:], r[2:]):
                s = m.slot(1) if h == 'open_to_buy' else m.slot(3) if h in LED else m.slot(slot)
                cmp((r[0], slot, h), getattr(s, h), num(c))
            st = re.search(r'^`statement\(0, 0\)`, slot 5: (.*)\.$', sec, re.M)
            if st and r is rows[-1]:
                for h, c in re.findall(r'`(\w+)` ([\d,]+?)(?:,? |$|,$)', st.group(1) + ' '):
                    cmp(('statement', h), getattr(m.slot(5), h), num(c))
                    n += 1
        t += 3600 * NS
    assert not expect and i == len(ev), (name, expect)
    if 'statement(0, 0)' in sec:
        assert n == 11, (name, n)
    b = re.search(r'`WORLD.recon_breaks` is (\d+)', sec)
    cmp('recon_breaks', m.slot(0).recon_breaks, int(b.group(1)) if b else 0)
    (bad if err else good).append(name)
    print(title, err or 'equal')
print('examples equal %d, not equal %d %s; values compared %d' % (len(good), len(bad), bad, values))
