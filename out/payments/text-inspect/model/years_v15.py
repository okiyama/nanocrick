"""The inspector's own years: an account with payments that come back beside the same account without them, each side with the late fees of its own, under three minimum payments.
years_v15.py N [FIRST] | variants"""
import sys, random, collections
sys.dont_write_bytecode = True
from cases_v15 import *
class In(Model15): OUT = 0
class V(Model15):
    """OUT 1: the added interest is out of the minimum of the statement that first shows it. 2: so is the fee that the return charged."""
    OUT = 1
    def _close(m, a, d, cut):
        l = m.ledger(a); c = l.cycles_closed; ri = l.returned_interest; super()._close(a, d, cut)
        if l.cycles_closed == c: return
        t = m.statement(a, c); f = sum(m.pay(a, n).fee_charged for n in m.live[a] if m.pay(a, n).state == 2 and m.pay(a, n).returned_cycle == c) if m.OUT == 2 else 0
        t.minimum_due = minimum_due(t.new_balance, t.late_fee - f, interest(t.interest_sum, m.auth(a).rate))
class Both(V): OUT = 2
KIND = (('in', In), ('out', V), ('both out', Both))
def owes(m): l = m.ledger(0); return l.posted_balance + (interest(l.interest_sum, m.auth(0).rate) if l.grace else 0)
def misses(m):
    v = m.ledger(0).cycles_closed; return sum(m.statement(0, c).flags & 1 for c in range(v)) + m.ledger(0).past_due
def play(M, days, rate, cyc, buys, bad, good, with_bad, fixed=None, hours=24):
    """good: (day, family, amount). fixed: the amounts of the good payments, to be used as they are."""
    r = Run(days, 99_999_999, rate, cyc, N=max(1, len(buys)), M=M, hours=hours); num = 0; sent = []; r.after = {}
    for d, x in buys: r.buy(d, x)
    least = lambda m: m.statement(0, m.ledger(0).cycles_closed - 1).minimum_due if m.ledger(0).cycles_closed else 0
    recs = []
    for i, (d, h, x, gap) in enumerate(sorted([(d, 2, x, g) for d, x, g in bad] + [(d, 4, x, None) for d, x in good], key=lambda e: e[:2])):
        if gap is not None and not with_bad: continue
        def f(m, t, i=i, x=x, gap=gap, d=d):
            y = fixed[i] if fixed and i in fixed else x(m) if callable(x) else x; r.after[i] = y
            return [payment(r.p, 0, i, t, y)] if y > 0 else []
        r.at(d, h, f)
        if gap is not None: r.at(d + gap, 1, lambda m, t, i=i: [giveback(r.p, 0, i, t, m.pay(0, i).amount, m.pay(0, i).paid_ns)] if m.pay(0, i).legs else [])
    m = r.go(); m.sent = r.after; return m
def year(z):
    days = 366; rate = z.choice((1500, 1999, 2400, 2999)); cyc = z.randint(1, 28); big = z.choice((5000, 30000, 150000, 600000)); fam = z.choice(('drawn', 'reads own', 'reads the other'))
    buys = sorted((z.randrange(330), z.randint(100, big)) for _ in range(z.randint(1, 7))); least = lambda m: m.statement(0, m.ledger(0).cycles_closed - 1).minimum_due if m.ledger(0).cycles_closed else 0
    whole = lambda m: max(0, m.ledger(0).posted_balance); bad = [(z.randrange(300), z.choice((whole, least, z.randint(1, big))), z.choice((1, 2, 4, 9, 15, 25, 33, 45, 60))) for _ in range(z.randint(1, 6))]
    good = [(min(364, 30 * k + z.randint(1, 27)), z.randint(1, max(2, big // 6)) if fam == 'drawn' else least) for k in range(1, 12) if z.random() < .85]; return fam, days, rate, cyc, buys, bad, good
def years(n, first):
    C = collections.defaultdict(collections.Counter); w = collections.Counter(); b = collections.Counter()
    for s in range(first, first + n):
        q = year(random.Random(f'year {s}')); fam, rest = q[0], q[1:]; key = [i for i, e in enumerate(sorted([(d, 2, g) for d, x, g in rest[4]] + [(d, 4, None) for d, x in rest[5]], key=lambda e: e[:2])) if e[2] is None]
        for name, M in KIND:
            if fam == 'reads the other': bare = play(M, *rest, False); fx = {i: bare.sent[i] for i in key}; m = play(M, *rest, True, fx)
            else: m = play(M, *rest, True); fx = {i: m.sent[i] for i in key}; bare = play(M, *rest, False, fx)
            more = owes(m) - owes(bare); c = C[fam, name]; c['years'] += 1; c['dearer'] += more > 0; c['cheaper'] += more < 0; c['one more minimum missed than the other'] += misses(m) > misses(bare); c['misses by which'] += max(0, misses(m) - misses(bare)); w[name] = max(w[name], more); b[name] = min(b[name], more)
            # a late fee of a due test whose payments would have met the minimum had the added interest (or the fee of the return too) been left out of it
            v = m.ledger(0).cycles_closed
            for k in range(1, v + 1):
                P = [m.pay(0, i) for i in range(m.p.PLACES)]; z = m.statement(0, k - 1); ad = sum(x.interest_added for x in P if x.state == 2 and x.returned_cycle == k - 1); fe = sum(x.fee_charged for x in P if x.state == 2 and x.returned_cycle == k - 1)
                if (ad or fe) and (m.statement(0, k).flags & 1 if k < v else m.ledger(0).past_due):
                    got = sum(x.amount for x in P if x.state == 1 and x.credited_cycle == k and x.credited_day <= z.due_day); i0 = interest(z.interest_sum, m.auth(0).rate)
                    if name == 'in' and got >= minimum_due(z.new_balance, z.late_fee, i0): c['due tests failed by the added interest alone'] += 1
                    elif name != 'both out' and got >= minimum_due(z.new_balance, z.late_fee - fe, i0): c['due tests failed by the fee of the return (with the interest)'] += 1
        if (s - first) % 100 == 99 or s == first + n - 1:
            print('years', first, 'to', s, flush=True)
            for k, c in sorted(C.items()): print('  ', *k, dict(c))
            print('   most dearer', dict(w), flush=True)
def variants():
    """80,000 bought on 1 January at 24%, cycle day 1; a bad cheque for all of it on 5 February, back on 10 March; the cardholder goes on paying what the account without the cheque reads."""
    buys = [(0, 80000)]; least = lambda m: m.statement(0, m.ledger(0).cycles_closed - 1).minimum_due if m.ledger(0).cycles_closed else 0
    good = [(d, least) for d in (50, 80, 110, 141)]; bad = [(35, lambda m: m.ledger(0).posted_balance, 34)]
    for name, M in KIND:
        bare = play(M, 170, 2400, 1, buys, bad, good, False); fx = dict(bare.sent); m = play(M, 170, 2400, 1, buys, bad, good, True, {i: x for i, x in ((k, v) for k, v in bare.sent.items())})
        print('==', name)
        for who, y in (('never sent', bare), ('with the bad cheque', m)):
            print(' ', who, 'good money', [y.sent[i] for i in sorted(y.sent)])
            for c in range(y.ledger(0).cycles_closed):
                t = y.statement(0, c); ad = [(q.interest_added, q.fee_charged) for q in (y.pay(0, i) for i in range(9)) if q.state == 2 and q.returned_cycle == c]
                print(f'    {iso(t.closing_day)} new {t.new_balance:>7,} interest {interest(t.interest_sum, 2400):>6,} late fee {t.late_fee:>5,} added/fee of return {ad} minimum {t.minimum_due:>6,} due {iso(t.due_day)} past due {t.flags & 1}')
            print('    owes', owes(y), 'past due', y.ledger(0).past_due)
def variants2():
    """The fee of a return: 80,000 on 1 January, 24%; a bad cheque for the minimum of 2,500 on 10 January... back on 5 February, after the due day and the close."""
    buys = [(0, 80000)]; least = lambda m: m.statement(0, m.ledger(0).cycles_closed - 1).minimum_due if m.ledger(0).cycles_closed else 0
    good = [(d, least) for d in (50, 80, 110, 141)]; bad = [(9, 2500, 26)]
    for name, M in KIND:
        bare = play(M, 170, 2400, 1, buys, bad, good, False); m = play(M, 170, 2400, 1, buys, bad, good, True, dict(bare.sent)); print('==', name)
        for who, y in (('never sent', bare), ('with the bad cheque', m)):
            print(' ', who, 'good money', [y.sent[i] for i in sorted(y.sent)], 'statements', [(iso(t.closing_day)[5:], t.new_balance, 'fee', t.late_fee, 'min', t.minimum_due, 'past due', t.flags & 1) for t in (y.statement(0, c) for c in range(y.ledger(0).cycles_closed))], 'owes', owes(y))
if __name__ == '__main__':
    from cardrules.model import iso
    variants() if sys.argv[1] == 'variants' else variants2() if sys.argv[1] == 'variants2' else years(int(sys.argv[1]), int(sys.argv[2]) if len(sys.argv) > 2 else 0)
