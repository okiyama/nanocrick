"""The same with refunds, take-backs, parts and estimates: the streams of joined_payouts.py with claims and returns in one, without payouts."""
import sys, inspect, collections
import back, back as bk
from back import *
src = inspect.getsource(jp.drawn).replace('refunds, claims = 0, 0, 7 * returns', 'refunds, claims = 0, 0, 0').replace('returns = R >= 15 and seed % 2', 'returns = True') \
    .replace("PAYOUT_CYCLES=r.choice((0, 2, 2, 3))", "PAYOUT_CYCLES=0").replace('(1).to_bytes(4, \'little\')))\n', "(1).to_bytes(4, 'little')) if 0 else None)\n")
src = src.replace('    rows = [(t, seal(', '    rows = [p for p in rows if p[1]]\n    rows = [(t, seal(')
src = src.replace('LATE_FEE_FIRST=3_000, LATE_FEE_REPEAT=4_100', 'LATE_FEE_FIRST=FEE, LATE_FEE_REPEAT=FEE')
ns = dict(jp.__dict__, FEE=int((sys.argv + [0] * 4)[3])); exec(src, ns)
KINDS = 20


def split(par, recs):
    """The stream without payments that come back: which records go is read from the table of the full run."""
def one(seed, show=False):
    par, recs = ns['drawn'](seed, 15)
    m = M(**par); seen = []
    for x in recs:
        m.push(x)
        if x[22] == 0xFC:
            led = m.ledger(0); seen.append((led.posted_balance, led.interest_sum, led.grace, led.cycles_closed))
    if m.dlq: return 'dead', m.dlq[:1]
    ys = {n: y for n, y in m.places(0) if y.state == RETURNED}
    if not ys: return 'no return', None
    last = max(y.returned_day for y in ys.values())
    w, i = M(**par), -1
    for x in recs:
        if x[22] == 1 and x[20] in (5, 20) and int.from_bytes(x[16:20], 'little') in [m.M0 + n for n in ys] : continue
        w.push(x)
        if x[22] == 0xFC:
            i += 1
            led = w.ledger(0); now = led.posted_balance, led.interest_sum, led.grace, led.cycles_closed
            if led.cycles_closed != seen[i][3]: return 'cycles', None
            if x is recs[-1] and any(y.fee_charged and not y.marks & 4 for _, y in m.places(0)): return 'fee with the return', None
            if x is recs[-1] and [m.book(0).fee(c) for c in range(led.cycles_closed)] != [w.book(0).fee(c) for c in range(led.cycles_closed)]: return 'other fees', None
            if (x is recs[-1] if ns['FEE'] else True) and (int.from_bytes(x[8:16], 'little') // DAY_NS) > last and seen[i] != now:
                if [(r.state, r.credited_day, r.taken_back_day) for r in m.refunds(0)] != [(r.state, r.credited_day, r.taken_back_day) for r in w.refunds(0)]: return 'another take-back', None
                if [(d.state, d.disputed, d.closed_cycle) for d in m.disputes(0)] != [(d.state, d.disputed, d.closed_cycle) for d in w.disputes(0)]: return 'another claim', None
                return 'wrong', (int.from_bytes(x[8:16], 'little') // DAY_NS - 21183, seen[i], now, 'returned', [y.returned_day - 21183 for y in ys.values()], 'refunds', [(r.state, r.credited_day - 21183, max(0, r.taken_back_day - 21183)) for r in m.refunds(0) if r.state], 'claims', [(d.state, d.opened_on + 1, d.credited_on + 1) for d in m.disputes(0) if d.state < 7])
    if any(w.at(w.M0 + n).legs for n in ys): return 'NOT REMOVED', None
    return ('right, disputed' if m.disputed(0) else 'right') + (', refunds' if any(r.state for r in m.refunds(0)) else ''), None


if __name__ == '__main__':
    c, bad = collections.Counter(), []
    for s in range(int(sys.argv[1]), int(sys.argv[2])):
        try: k, x = one(s)
        except Exception as e: k, x = type(e).__name__ + str(e)[:70], None
        c[k] += 1
        if k == 'wrong': bad.append((s, x))
    print(dict(c)); print(*bad[:7], sep='\n')
