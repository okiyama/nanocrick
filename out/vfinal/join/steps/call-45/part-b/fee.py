"""Call 45, part B, point A: the days of a late fee that is charged again, counted and compared with the models.
JOINED set; through light.sh; run from this folder.

python3 fee.py DRAW SEED R FEE [COPY]          (COPY defaults to R4.G.F)

The run is played on COPY (with) and on the built model A without the payments that come back (without), as m45.judge does.
From the tables alone the script takes
  - the payment with FEE_AGAIN: the fee F charged again (PAYMENT.fee_charged) and r, its returned_day;
  - h, the statement whose fee K(h, v) of the kept book rose at that step, and D, its due_day (the fee was first charged when
    the step closed D, so it is in the balance of the days from D + 1 on);
  - g, the first open day of the step at which K(h, v) of the with-account fell (the give-back), and c, the cycle running then.
The hand count: the with-account lacks F on the days  A = max(D + 1, first day of cycle c) ..= r - 1  and is otherwise the
account without the payments.  For each cycle k from c on, with e(k) the cents that with is apart from without at its start
(0 for c):  sum apart = sum over its closed days of (e(k) - F on a day of A);  interest of the cycle = (interest_sum of
'without' + sum apart) * rate // 3,650,000;  e(k + 1) = e(k) + that interest less the interest of 'without'.
Every TICK from the step of the return on is then compared: posted_balance apart with e(k), interest_sum apart with the sum
over the days closed so far.  A TICK that does not fit is printed.  The count holds only for cycles that begin charged in
both accounts (grace bit 0); the script says so if one does not."""
import os
import sys
sys.dont_write_bytecode = True
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import m45
from d45 import spec

joined_a = m45.joined_a


def main(draw, seed, R, fee, name='R4.G.F'):
    par, recs, told = m45.DRAWS[draw](seed, R, fee)
    r_, g_, f_ = spec(name)
    a = m45.make_a(r_, g_, f_)(**par)
    for x in recs:
        a.push(x)
    gone = {a.M0 + k for k, y in a.places(0) if y.state == 2}
    a, b = m45.make_a(r_, g_, f_)(**par), joined_a.Model(**par)
    S = par['START_DAY']
    rd = lambda d: d - S + 1
    rows, was_k, again = [], {}, None
    falls, rises, credits = [], [], []
    was_credit = None
    for x in recs:
        f = a.world().last_settle_ns // m45.DAY_NS or S
        v0 = a.ledger(0).cycles_closed
        a.push(x)
        if not (x[22] == 1 and x[20] in (5, 20) and int.from_bytes(x[16:20], 'little') in gone):
            b.push(x)
        if not m45.is_tick(x):
            continue
        t = int.from_bytes(x[8:16], 'little') - S * m45.DAY_NS
        la, lb = a.ledger(0), b.ledger(0)
        v = la.cycles_closed
        book = a.book(0) if a.disputed(0) else None
        ks = {h: book.K(h, v) for h in range(v)} if book else {}
        for h in ks:
            if h in was_k and ks[h] < was_k[h]:
                falls.append((h, rd(f), v0, was_k[h] - ks[h]))
            if h in was_k and ks[h] > was_k[h]:
                rises.append((h, rd(f), v0, ks[h] - was_k[h]))
        was_k = ks
        credit = [(d.credited, d.fee_credited, d.interest_credited) for d in a.disputes(0)]
        if was_credit is not None and credit != was_credit:
            credits.append(rd(f))
        was_credit = credit
        fnow = a.world().last_settle_ns // m45.DAY_NS
        rows.append(dict(day=t // m45.DAY_NS + 1, hour=t % m45.DAY_NS // m45.HOUR, f=rd(f), fnow=rd(fnow), v=v, back={k for k, y in a.places(0) if y.state == 2},
                         a=(la.posted_balance, la.interest_sum, la.grace), b=(lb.posted_balance, lb.interest_sum, lb.grace)))
    rate = a.auth(0).rate
    ys = [(k, y) for k, y in a.places(0) if y.state == 2 and y.marks & joined_a.FEE_AGAIN]
    print('seed %d version %d fee %d copy %s rate %d: the interest of a cycle is its sum * %d // 3,650,000%s' % (
        seed, R, fee, name, rate, rate, ' (1,000 cent-days are 1 cent)' if rate == 3650 else ' (1,000 cent-days are NOT 1 cent here)'))
    if len(ys) != 1:
        print('  payments with FEE_AGAIN:', len(ys), '- the count is made for exactly one')
        return
    k, y = ys[0]
    F, r, vr = y.fee_charged, rd(y.returned_day), y.returned_cycle
    print('  payment %d of %d: credited day %d (cycle %d), returned day r = %d (cycle %d), FEE_AGAIN, fee charged again F = %d, interest_added %d'
          % (k, y.amount, rd(y.credited_day), y.credited_cycle, r, vr, F, y.interest_added))
    up = [e for e in rises if e[1] == r and e[3] == F]
    print('  K(h, v) of the kept book of the with-account: falls (h, f of the step, cycle, by)', falls, '| rises', rises)
    if len(up) != 1:
        print('  no single statement whose fee rose by F at the return: not counted')
        return
    h = up[0][0]
    D = rd(a.statement(0, h).due_day)
    down = [e for e in falls if e[0] == h and e[1] <= r]
    g, c = down[-1][1], down[-1][2]
    nv = a.ledger(0).cycles_closed
    close = [rd(a.statement(0, j).closing_day) for j in range(nv)]
    first = lambda j: close[j - 1] + 1 if j else 1
    A0 = max(D + 1, first(c))
    A = set(range(A0, r))
    print('  the fee is that for missing statement %d, due day D = %d; given back by the step with f = g = %d in cycle %d (first day %d)' % (h, D, g, c, first(c)))
    print('  days without the fee A = %d ..= %d: %d days, F x days = %d cent-days; of them before the give-back (D + 1 ..= g - 1): %d days, from it to the return (g ..= r - 1): %d days'
          % (A0, r - 1, len(A), F * len(A), len([d for d in A if d < g]), len([d for d in A if d >= g])))
    due_next = min(rd(a.statement(0, j).due_day) for j in range(nv) if rd(a.statement(0, j).due_day) >= r)
    credit_next = min((d for d in credits if d > r), default=None)
    says = min(x for x in (due_next, credit_next) if x is not None)
    print('  PAY-213 says nothing from: next due day %s, next credit of a dispute (f of its step) %s' % (due_next, credit_next))
    # the hand count, cycle by cycle
    e, pred = {c: 0}, {}
    last_day = rows[-1]['fnow'] - 1
    for j in range(c, nv + 1):
        lo, hi = first(j), close[j] if j < nv else last_day
        apart = sum(e[j] - (F if d in A else 0) for d in range(lo, hi + 1))
        line = '  cycle %d (days %d ..= %d): begins %d cents apart; days of A in it: %d, F x days = %d; sum apart %d' % (
            j, lo, hi, e[j], len([d for d in A if lo <= d <= hi]), F * len([d for d in A if lo <= d <= hi]), apart)
        if j < nv:
            zb, za = b.statement(0, j), a.statement(0, j)
            iw = zb.interest_sum * rate // 3_650_000
            ip = (zb.interest_sum + apart) * rate // 3_650_000
            e[j + 1] = e[j] + ip - iw
            shown = za.interest_sum if j >= vr else None       # a statement cut before the return keeps what it was cut with
            line += ' | interest_sum without %d -> %d cents; counted with %d -> %d cents; cents apart at the cut %d, in all %d' % (zb.interest_sum, iw, zb.interest_sum + apart, ip, ip - iw, e[j + 1])
            if shown is not None:
                line += ' | STATEMENT.interest_sum of with: %d (%s)' % (shown, 'fits' if shown == zb.interest_sum + apart else 'DOES NOT FIT')
        print(line)
    # the cents at the step of the return itself
    own = sum(b.statement(0, j).interest_sum * rate // 3_650_000 - a.statement(0, j).interest_sum * rate // 3_650_000 for j in range(y.credited_cycle, vr))
    ca, cb = (sum(d.interest_credited for d in m.disputes(0) if d.state) for m in (a, b))
    fa, fb = (sum(d.fee_credited for d in m.disputes(0) if d.state) for m in (a, b))
    early = [d for d in range(D + 1, A0)]
    print('  at the return: interest_added %d; the interest of the statements cut between credit and return, without less with as cut: %d; the rest: %d'
          % (y.interest_added, own, y.interest_added - own))
    print('  the disputes gave back: interest with %d, without %d (%+d); fees with %d, without %d (%+d)' % (ca, cb, ca - cb, fa, fb, fa - fb))
    print('  days of the fee in cycles cut before the give-back (D + 1 ..= %d): %d days, F x days = %d cent-days; these stay charged (PAY-196): given back as interest by the credit and added again at the return'
          % (A0 - 1, len(early), F * len(early)))
    # every TICK from the return on
    fit, bad, first_bad, n_before, n_after = 0, 0, None, 0, 0
    charged = True
    tk = [w for w in rows if k in w['back']]              # from the step that took the payment back
    for w in tk:
        j = w['v']
        lo = first(j)
        want_sum = sum(e[j] - (F if d in A else 0) for d in range(lo, w['fnow']))
        got = (w['a'][0] - w['b'][0], w['a'][1] - w['b'][1])
        ok = got == (e[j], want_sum) and w['a'][2] == w['b'][2]
        charged &= bool(w['a'][2] & 1) and bool(w['b'][2] & 1)
        fit += ok
        bad += not ok
        if w['fnow'] - 1 >= says:
            n_after += 1
        else:
            n_before += 1
        if not ok:
            first_bad = first_bad or w
            print('  DOES NOT FIT: day %d %02d:00 f %d: with %s without %s apart %s, counted (%d, %d)' % (w['day'], w['hour'], w['f'], w['a'], w['b'], got, e[j], want_sum))
    print('  TICKs from the step of the return (f = %d) on: %d, of them %d before the step that closes day %d and %d from it on; fit the count: %d, do not: %d; every cycle in them begins charged in both: %s'
          % (r, len(tk), n_before, says, n_after, fit, bad, charged))
    w0 = tk[0]
    print('  the step of the return: day %d %02d:00 (f = %d): with %s, without %s: balance apart %d, sum apart %d' % (
        w0['day'], w0['hour'], w0['f'], w0['a'], w0['b'], w0['a'][0] - w0['b'][0], w0['a'][1] - w0['b'][1]))
    w1 = rows[-1]
    print('  end of the run: with %s, without %s: balance apart %d (counted %d)' % (w1['a'], w1['b'], w1['a'][0] - w1['b'][0], e[w1['v']]))


if __name__ == '__main__':
    main(sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]), *sys.argv[5:])
