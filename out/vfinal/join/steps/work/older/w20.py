"""The tables of entry-limits-waiting-examples.md on the joined model of version 20."""
import re, sys
import j20
A, P = j20.E, j20.P
sys.path.insert(0, j20.T + 'entry-limits')
import entry_examples as ex, entry_waiting as W
H = 3600 * 10**9


def play(section, make=j20.make):
    m = make({**ex.BASE}); t0 = A.ts('2028-01-01T00:00'); bad = []; n = 0
    k = [0]
    m.push(A.OPENACC(1, 1_000_000, 15, t0 - 2 * H)); 
    single = 'single use' in section
    m.push(A.CREDENTIAL(1, 3, t0 - 2 * H, 5 if single else 4, 3, 0, 10_000))
    hour, named, step = 0, None, 0
    app = lambda q: 7 + q
    for when, what, *want in re.findall(r'^\| (\d+ Jan \d\d:\d\d) \| (.*?) \| (.*?) \| (.*?) \| (.*?) \| (.*?) \|$', section, re.M):
        d, clock = when.split(' Jan '); at = (int(d) - 1) * 24 + int(clock[:2]) + int(clock[3:]) / 60; t = t0 + int(at * 60 + .5) * 60 * 10**9
        while hour + 1 <= at + 1e-9 or step == 0:
            hour += step > 0; step += 1
            m.push(A.TICK(t0 + hour * H, step))
        kind, _, rest = what.partition(' ')
        if kind != 'step' and kind != 'declined':
            head, _, tail = rest.partition(': '); named = int(re.match(r'\d+', head)[0])
        ident = dict(merchant=77, mcc=5411, issuer=1)
        if kind in ('approved', 'declined'):
            q = named if kind == 'approved' else named + 1; x = W.num(tail if kind == 'approved' else rest.split(': ')[1])
            for leg in (A.DECIDE, A.RECORD):
                r = A.shown(leg(1, app(q), x, t, **ident), 6, 0, None)
                if not ('itself' in what and leg is A.DECIDE): r = A.carrying(r, 3)
                m.push(r)
            code = ex.u(ex.old.raw(m, 1), 16, 8) >> 4 * (q - m.slot(1).window_base) & 15
            assert code == (1 if kind == 'approved' else 9), (when, code)
        elif kind == 'reversal':
            m.push(P.REVERSE(1, app(named), W.num(tail), t, **ident))
        elif kind == 'part':
            p, x, more = re.match(r'(\d+), ([\d,]+), (more|final)', tail).groups()
            m.push(P.PART(1, app(named), W.num(x), t, int(p), int(more == 'more'), **ident))
        assert not m.dlq, (when, what)
        a = m.approval(0, named)
        got = [m.slot(1).card_left] + ([a.state, a.hold, a.posted] if kind == 'step' else [])
        w = [W.num(v) for v in want if v.strip()]; n += len(w)
        if got != w: bad.append((when, what, got, w))
    return n, bad


if __name__ == '__main__':
    tx = open(W.PAGE).read(); N = 0
    for s in re.split(r'^## (?=W\d+\.)', tx, flags=re.M)[1:]:
        n, b = play(s); N += n
        print(s[:3], n, b)
    print(N)
