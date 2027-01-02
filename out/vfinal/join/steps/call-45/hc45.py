"""Call 45: a player for hand cases: one copy of model A and one of model B side by side (m45), a TICK every hour but for a named gap.
go(rows, quiet=(from, to), a='R1', b='R1', g='', f=False, **par) -> the two models.  A row is (time, maker of a record) or (time,)
for a look: it prints whether the two tables are equal and the figures of model A.  The record makers are those of call-43/rh.py."""
import os
import sys
sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(os.path.dirname(HERE), 'call-43')]
import m45
import rh
from rh import opened, buy, part, refund, back, claim, verdict, pay, bounce, T, tick, ns, HOUR, c, seal


def go(rows, quiet=None, a='W', b=None, g='', f=False, every=HOUR, say=True, **par):
    p = {**c.RUN, 'DAYS': 100, 'F': 0, 'D': 2, 'R': 15, **par}
    k = c.Records(p)
    ms = {'A': m45.make_a(a, g, f)(**p)}
    if b != '-':
        ms['B'] = m45.make_b(b or a, g, f)(**p)
    at, end = k.g.START_NS, k.g.END_NS
    looks = []

    def push(r):
        for n, m in ms.items():
            d = len(m.dlq)
            m.push(r)
            if len(m.dlq) > d and say:
                print('  dead letter', n, r[20])

    def steps(u):
        nonlocal at
        while at <= min(u, end):
            if not (quiet and ns(quiet[0]) < at < ns(quiet[1])):
                push(tick(at))
            at += every
    for row in sorted(rows, key=lambda r: T(r[0])):
        t = T(row[0])
        steps(t)
        if len(row) == 1:
            m = ms['A']
            same = 'B' not in ms or bytes(m.t) == bytes(ms['B'].t)
            l = m.ledger(0)
            looks.append((row[0], l.posted_balance, l.interest_sum, l.grace, [d.marks & 1 for d in m.disputes(0) if d.state], same))
            if say:
                print('%-13s| %s | balance %d sum %d grace %d | SET_ASIDE %s | disputes %s | payments %s' % (
                    row[0], 'A = B' if same else 'A AND B DIFFER', l.posted_balance, l.interest_sum, l.grace, [d.marks & 1 for d in m.disputes(0) if d.state],
                    [(d.state, d.disputed, d.credited) for d in m.disputes(0) if d.state],
                    [(y.state, y.amount, y.credited_day - m.START_DAY + 1, y.returned_day - m.START_DAY + 1 if y.state == 2 else None, y.fee_charged, y.returns_refused) for _, y in m.places(0) if y.legs]))
            continue
        rs = row[1](k)
        for r in rs if isinstance(rs, list) else [rs]:
            push(seal(r[:8] + t.to_bytes(8, 'little') + r[16:]))
    return ms, looks


def case(title, base, gone, readings=('W', 'R1', 'R2', 'R3', 'X'), g='', f=False, **par):
    """The rows `base + gone` under each reading (A and B side by side), and `base` alone: the account without the payments.
    Prints the looks of the account without, and for each reading the looks that differ from it from the last return on."""
    print('########', title)
    _, want = go(base, a='W', g=g, f=f, say=False, **par)
    last = max(T(r[0]) for r in gone if len(r) > 1)
    for r in readings:
        _, got = go(base + gone, a=r, b='-' if r == 'X' else r, g=g, f=f, say=False, **par)
        rows = [x for x in got if x[0] in {w[0] for w in want}]
        later = [(x, w) for x, w in zip(rows, want) if T(x[0]) > last]
        bad = [(x[0], x[1:5], w[1:5]) for x, w in later if x[1:4] != w[1:4]]
        marks = [(x[0], x[4], w[4]) for x, w in later if x[4] != w[4]]
        ab = all(x[5] for x in got)
        print('  %-3s %s | end %d, without %d: %+d | %s%s' % (r, 'A = B' if ab else 'A AND B DIFFER', rows[-1][1], want[-1][1], rows[-1][1] - want[-1][1],
                                                       'equal to the account without from the last return on' if not bad else 'first apart: %s' % (bad[0],),
                                                       '' if not marks else ' | SET_ASIDE apart: %s' % (marks[0],)))
    return want


if __name__ == '__main__':
    import hand45
    for name in sys.argv[1:] or hand45.CASES:
        hand45.CASES[name]()
