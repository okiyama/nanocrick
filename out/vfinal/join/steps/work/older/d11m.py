import re
p='gym/card-year/third-model/disputes/disputes_refunds.py'; t=open(p,encoding='utf-8').read()
def r(a,b,n=1):
    global t
    assert t.count(a)==n,(a,t.count(a)); t=t.replace(a,b)
r('DISP-155 to DISP-170. It checks','DISP-155 to DISP-165. It checks')
r('    python3 disputes_refunds.py            the examples, and how each joined rule shows when it is left out"""',
  '    python3 disputes_refunds.py            the examples; how each joined rule shows when it is left out; the examples of disputes with\n'
  '                                           no place for a refund, and those of refunds with no place for a dispute\n'
  '    python3 disputes_refunds.py runs [N]   N seeded runs of refunds and disputes on one account: DV4, DV5 and VI2 at every step"""')
r("whoever has returned it (DISP-157)","whoever has returned it (DISP-160)")
r("what a refund lowers a balance by (DISP-158)","what a refund lowers a balance by (DISP-157)")
r("not above what is still charged for it (DISP-161)","not above what is still charged for it (DISP-139)")
r("before dispute credits (DISP-159)","before dispute credits (DISP-162)")
r("of the sum of cycle j has of it (DISP-160)","of the sum of cycle j has of it (DISP-163)")
t=t.rstrip('\n')+'''


# -- the examples of disputes-refunds-examples.md: records at 12:00 of their day, and what stands after the TICK that ends a day --------
TWO = [(1, 'buy', 0, 100_000), (1, 'buy', 1, 50_000)]
CLAIM = (5, 'claim', 0, 0, 100_000, 1, 0)                   # day, kind, place, purchase, amount, day of the posting, statement
BACK, UPHELD = (10, 'refund', 0, 0, 100_000), lambda d, x: (d, 'found', 0, 1, x)
HIGH = dict(rate=7_300, late=(2_500, 3_500))
CASES = [                                                   # example, records, the run, {day: {what: value}}
    ('RD1', [*TWO, CLAIM], {}, {5: dict(asked=50_000, need=2_500)}),
    ('RD1', [*TWO, BACK], {}, {10: dict(asked=50_000, need=2_500)}),
    ('RD1', [*TWO, CLAIM, BACK, UPHELD(30, 100_000)], dict(late=(2_500, 3_500)), {10: dict(asked=50_000, need=2_500, posted_balance=50_000), 24: dict(cycle_late_fee=2_500), 30: dict(credited=0)}),
    ('RD2', [*TWO, CLAIM, (10, 'refund', 0, 0, 40_000), UPHELD(20, 100_000)], {}, {10: dict(asked=50_000), 20: dict(credited=60_000, posted_balance=50_000)}),
    ('RD3', [*TWO, (5, 'claim', 0, 0, 30_000, 1, 0), (10, 'refund', 0, 0, 40_000), UPHELD(20, 30_000)], {}, {10: dict(asked=80_000), 20: dict(credited=30_000, posted_balance=80_000)}),
    ('RD3', [*TWO, (5, 'claim', 0, 0, 30_000, 1, 0), UPHELD(8, 30_000), (10, 'refund', 0, 0, 40_000)], {}, {8: dict(credited=30_000), 10: dict(debit=0, posted_balance=80_000)}),
    ('RD4', [*TWO, (3, 'refund', 0, 0, 100_000), CLAIM], {}, {5: dict(state=11, disputed=0)}),
    ('RD4', [*TWO, (3, 'refund', 0, 0, 40_000), CLAIM], {}, {5: dict(state=1, disputed=60_000)}),
    ('RD5', [*TWO, CLAIM, UPHELD(8, 100_000), BACK], {}, {8: dict(posted_balance=50_000), 10: dict(debit=100_000, posted_balance=50_000, credited=100_000)}),
    ('RD6', [(1, 'buy', 0, 100_000), (26, 'claim', 0, 0, 100_000, 1, 0), (41, 'refund', 0, 0, 100_000), UPHELD(51, 100_000)], HIGH,
     {32: dict(posted_balance=108_740), 41: dict(posted_balance=8_740), 51: dict(credited=0, fee_credited=2_500, interest_credited=6_240, posted_balance=0)}),
    ('RD7', [(1, 'buy', 0, 50_000), (5, 'buy', 1, 60_000), (5, 'buy', 2, 20_000), (10, 'claim', 0, 1, 60_000, 5, 1), (15, 'refund', 0, 1, 60_000)], HIGH,
     {10: dict(asked=50_000, day_sum=20_000), 14: dict(day_sum=20_000), 15: dict(asked=50_000, new_part=60_000, day_sum=20_000), 16: dict(day_sum=20_000)}),
    ('RD8', [*TWO, (8, 'missing', 0, 100_000, 5, 1)], {}, {8: dict(state=1, asked_less_missing=150_000)}),
    ('RD8', [*TWO, (8, 'missing', 0, 100_000, 5, 1), (20, 'refund', 0, 0, 100_000)], {}, {20: dict(state=1, asked_less_missing=50_000)}),
    ('RD9', [(1, 'buy', 0, 60_000), (5, 'claim', 0, 0, 30_000, 1, 0), UPHELD(8, 30_000), (10, 'refund', 0, 0, 30_000)], {}, {10: dict(debit=0, posted_balance=0)}),
    ('RD9', [(1, 'buy', 0, 60_000), (5, 'claim', 0, 0, 30_000, 1, 0), UPHELD(8, 30_000), (10, 'refund', 0, 0, 40_000)], {}, {10: dict(debit=10_000, posted_balance=0)}),
    ('RD10', [*TWO, CLAIM, BACK], HIGH, {91: dict(state=1, disputed=100_000), 92: dict(state=5, credited=0)}),
    ('RD11', [(1, 'buy', 0, 100_000), (1, 'buy', 1, 50_000), (5, 'claim', 0, 0, 100_000, 1, 0), (20, 'found', 0, 1, 100_000), (20, 'refund', 0, 0, 100_000)], {},
     {20: dict(credited=0, debit=0, posted_balance=50_000)}),
]


def play(events, rate=0, late=(3_000, 4_100), days=100, look=None):
    m = Model(R=11, F=8, A=2, START_DAY=21_184, DAYS=days, N=8, I=4, D=8, RUN_TAG=1, LATE_FEE_FIRST=late[0], LATE_FEE_REPEAT=late[1], HOLD_DAYS=7)
    p, recs, paid = (lambda n: m.P0 + n), [(m.START_NS, A.OPENRATE(1, 99_999_999, 1, rate, m.START_NS))], 0
    for i, (d, kind, *x) in enumerate(events):
        t = m.START_NS + (d - 1) * DAY_NS + DAY_NS // 2 + i
        if kind == 'buy':                                   # number, amount, whether more parts come
            r = [A.DECIDE(1, p(x[0]), x[1], t, issuer=1), A.RECORD(1, p(x[0]), x[1], t, issuer=1), A.PART(1, p(x[0]), x[1], t, 0, int(len(x) > 2))]
        elif kind == 'part':
            r = [A.PART(1, p(x[0]), x[1], t, x[2], 1)]
        elif kind == 'claim':
            r = [A.CLAIMED(1, m.Q0 + x[0], p(x[1]), x[2], m.START_DAY - 1 + x[3], t, 3, x[5] if len(x) > 5 else 0, x[4])]
        elif kind == 'missing':
            r = [A.CLAIMED(1, m.Q0 + x[0], 0, x[1], m.START_DAY - 1 + x[2], t, NOT_CREDITED, 0, x[3])]
        elif kind == 'found':
            r = [A.FOUND(1, m.Q0 + x[0], x[1], x[2], t)]
        elif kind == 'refund':
            r = [REFUND(m.P1 + x[0], 1, p(x[1]), x[2], t)]
        else:
            r, paid = [A.PAY(1, m.A, paid, x[0], t)], paid + 1
        recs += [(t, q) for q in r]
    recs += [(m.START_NS + d * DAY_NS, A.TICK(m.START_NS + d * DAY_NS)) for d in range(1, days + 1)]
    for t, q in sorted(recs, key=lambda e: e[0]):
        told = m.push(q)
        assert told != 'dead' and not m.dlq, (told, events)
        if told == 'tick' and look:
            look(m, (t - m.START_NS) // DAY_NS)
    return m


def told(events, **run):
    """{day: {what: value}} after the TICK that ends each day."""
    out = {}

    def look(m, day):
        led, d, r, book = m.ledger(0), m.dispute(0, 0), m.slot(m.P1), Book(m, 0)
        v, was = led.cycles_closed, out.get(day - 1, {}).get('interest_sum', 0)
        have = dict(posted_balance=led.posted_balance, cycle_late_fee=led.cycle_late_fee, interest_sum=led.interest_sum, day_sum=led.interest_sum - was)
        have.update({f: getattr(d, f) for f in ('state', 'disputed', 'credited', 'fee_credited', 'interest_credited')}, debit=r.debit, new_part=r.new_part)
        if v == 1:
            have.update(asked=book.B(0, 1), need=book.Q(0, 1), asked_less_missing=book.B(0, 1) + 100_000)
        out[day] = have
    play(events, look=look, **run)
    return out


def text(name):
    s = open(os.path.join(HERE, '..', '..', '..', '..', 'docs', 'intent', 'gym', 'card-year', 'rules', 'disputes-refunds-examples.md'), encoding='utf-8').read()
    return re.split(r'\\n## ', s[s.index(f'\\n## {name}: ') + 4:])[0]


def cases():
    """The examples that disagree with the model, with the values they state."""
    n, bad = 0, []
    for name, events, run, want in CASES:
        have, said = told(events, **run), text(name)
        for day, values in want.items():
            for f, v in values.items():
                n += 1
                if have[day][f] != v:
                    bad.append((name, day, f, have[day][f], v))
                if v and f != 'state' and f'{v:,}' not in said:
                    bad.append((name, day, f, v, 'is not in the text'))
    return n, bad


def alone():
    """Version 11 with one of the two kinds of slots missing: (examples, values, what differs) for each."""
    import disputes_examples as E
    sys.path.insert(0, os.path.join(HERE, '..', 'refunds'))
    import refunds_examples as R
    ds, n, bad = 0, 0, []
    for s in E.sections():
        if 'beside version' not in s:
            c, err = E.example(s, lambda par: Model(**{**par, 'F': 0}))
            ds, n, bad = ds + 1, n + c, bad + [(s.split(':')[0], *e) for e in err]
    print(ds, 'examples of disputes without a refund,', n, 'values,', len(bad), 'wrong', *bad[:3])
    rs, k, other = 0, 0, []
    for s in R.sections():
        if re.match(r'RF|RI', s):
            c, err = R.example(s, lambda par: Model(**{**{a: b for a, b in par.items() if a != 'R'}, 'R': 11, 'D': 0}))
            rs, k = rs + 1, k + c
            other += [(s.split()[0], *e) for e in err if not grace(e)]
    print(rs, 'examples of refunds without a dispute,', k, 'values,', len(other), 'wrong', *other[:3])
    return not bad and not other


def grace(e):
    """The refunds examples state bit 0 of STATEMENT.flags alone; bit 1 is the mark of grace."""
    numbers = [x for x in e if isinstance(x, int)]
    return 'flags' in str(e) and len(numbers) >= 2 and numbers[-2] ^ numbers[-1] == 2


def broken(m, *_):
    """What of DV4, DV5 and VI2 does not hold."""
    out, led, book = [], m.ledger(0), Book(m, 0)
    v, ds = led.cycles_closed, [d for d in m.disputes(0) if 2 <= d.state <= 6]
    k = min(v, m.C)
    for t in range(k + 1):
        for name, field, lost in (('DV4', 'fee_credited', lambda i: book.fee(i) - book.K(i, t)), ('DV5', 'interest_credited', lambda i: book.J(i, i) - book.J(i, t))):
            if sum(getattr(d, field) for d in ds if d.closed_cycle <= t) != sum(lost(i) for i in range(min(t, k))):
                out.append(name)
    if 1 < v <= m.C and bool(led.grace & FROM_START) != bool(book.mark(v - 1, v)):
        out.append('VI2')
    return out


def runs(n):
    """Up to three purchases in one or two parts, claims, verdicts, refunds and payments, at any order."""
    import random
    bad = []
    for seed in range(n):
        r, events, k, c, seen = random.Random(seed), [], 0, 0, []
        for b in range(r.randint(1, 3)):
            x, d0 = r.choice((3, 10, 50, 60)) * 1_000 * r.randint(1, 3), r.choice((1, 1, 5, 20, 28, 40))
            parts = [(d0, x)]
            if r.random() < .5:
                parts = [(d0, x // 2), (d0 + r.choice((10, 33, 40)), x - x // 2)]
                events += [(d0, 'buy', b, x // 2, 1), (parts[1][0], 'part', b, x - x // 2, 1)]
            else:
                events.append((d0, 'buy', b, x))
            for n_, (d, y) in enumerate(parts):
                if r.random() < .7:
                    q = d + r.randint(1, 45)
                    events.append((q, 'claim', c, b, r.choice((y, y, y // 2)), d, 0 if d <= 1 else 1 if d <= 32 else 2 if d <= 60 else 3, n_))
                    if r.random() < .8:
                        events.append((q + r.randint(0, 60), 'found', c, r.choice((1, 1, 1, 2, 3)), r.choice((y, y, y // 3))))
                    c += 1
            for _ in range(r.choice((0, 1, 1, 2))):
                events.append((d0 + r.randint(1, 70), 'refund', k, b, r.choice((x, x // 2, x // 3, x + 500))))
                k += 1
        events += [(r.randint(3, 95), 'pay', r.choice((2_500, 10_000, 40_000, 100_000))) for _ in range(r.randint(0, 4))]
        play([e for e in events if e[0] < 100], look=lambda m, day: seen.extend((day, *broken(m)) for _ in [0] if broken(m)), **HIGH)
        if seen:
            bad.append((seed, seen[0]))
    print(n, 'runs;', len(bad), 'with a broken invariant', *bad[:5])
    return not bad


def main(argv):
    if argv[:1] == ['runs']:
        return runs(int(argv[1]) if argv[1:] else 300)
    n, bad = cases()
    print(len(CASES), 'runs of', len({c[0] for c in CASES}), 'examples,', n, 'values,', len(bad), 'wrong', *bad[:5])
    silent = []
    for rule in ('T1', 'T2', 'T3', 'T4', 'T6'):
        WRONG.clear()
        WRONG.add(rule)
        found_by = sorted({b[0] for b in cases()[1]}, key=lambda s: int(s[2:]))
        print('without', rule, 'wrong:', *found_by)
        silent += [rule] * (not found_by)
    WRONG.clear()
    return alone() and not bad and not silent


if __name__ == '__main__':
    sys.exit(not main(sys.argv[1:]))
'''
open(p,'w',encoding='utf-8').write(t)
