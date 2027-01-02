"""Call 45, part B: one drawn run, every TICK on one line.  JOINED set; through light.sh; run from this folder.

python3 steps.py DRAW SEED R FEE COPY [days=DAY[,DAY...]] [other=COPY2] [neg=1]

Plays COPY (e.g. R4.G.F) on the records of the seed and, beside it, the built model A on the same records without the
payments that come back in the run of COPY (what m45.judge compares with); with other=COPY2 the second account is COPY2
on all the records instead.  After every TICK: run day and hour, f (the first day the step found open), then
(posted_balance, interest_sum, grace, cycle_late_fee, cycles_closed) of both, and with less without.  A line 'S', 'P' or 'D'
follows when the statements, payments or disputes of either have changed.  days=... prints at the first TICK of each named
day the kept figures balance(d), purchases(d) of the running cycle's closed days of both accounts.  neg=1 prints, whenever the
list changes, the kept days (HISTORY, the last 92) of which a figure is below 0.

Days are days of the run: day 1 is 1 January 2028 (START_DAY).  No file of the tree and none of the call's tools is changed."""
import os
import sys
sys.dont_write_bytecode = True
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import m45
from d45 import spec

joined_a = m45.joined_a


def led(m):
    x = m.ledger(0)
    return (x.posted_balance, x.interest_sum, x.grace, x.cycle_late_fee, x.cycles_closed)


def rd(m, d):
    return d - m.START_DAY + 1


def stm(m):
    return [(k, rd(m, z.closing_day), rd(m, z.due_day), z.new_balance, z.interest_sum, z.late_fee, z.flags, z.minimum_due, z.payments)
            for k in range(m.ledger(0).cycles_closed) for z in [m.statement(0, k)]]


def pay(m):
    return [(k, y.state, y.amount, rd(m, y.credited_day), rd(m, y.returned_day) if y.state == 2 else None, y.credited_cycle,
             y.returned_cycle if y.state == 2 else None, y.marks, y.fee_charged, y.interest_added) for k, y in m.places(0)]


def dis(m):
    return [(n, d.state, d.disputed, d.credited, d.marks & 1, d.opened_on + 1, d.posted_on + 1, d.shown_on, d.closed_cycle if d.state > 1 else None,
             d.credited_on + 1 if d.state > 1 else None, d.fee_credited, d.interest_credited) for n, d in enumerate(m.disputes(0)) if d.state]


def kept(m, f):
    v = m.ledger(0).cycles_closed
    first = m.statement(0, v - 1).closing_day + 1 if v else m.START_DAY
    out = []
    for d in range(first, f):
        s, k = m.figure(0, d)
        out.append((rd(m, d), getattr(s, 'balance%d' % k), getattr(s, 'purchases%d' % k)))
    return out


def below(m, fnow):
    """The kept days of the last 92 with a figure below 0: (day, balance, purchases)."""
    out = []
    for d in range(max(m.START_DAY, fnow - 91), fnow):
        s, k = m.figure(0, d)
        x, y = getattr(s, 'balance%d' % k), getattr(s, 'purchases%d' % k)
        if x != joined_a.SHUT and (x < 0 or y < 0):
            out.append((rd(m, d), x, y))
    return out


def main(draw, seed, R, fee, name, *more):
    opts = dict(x.split('=') for x in more)
    days = {int(x) for x in opts.get('days', '').split(',') if x}
    par, recs, told = m45.DRAWS[draw](seed, R, fee)
    m45.tell(par, told)
    r, g, f = spec(name)
    a = m45.make_a(r, g, f)(**par)
    for x in recs:
        a.push(x)
    gone = {a.M0 + k for k, y in a.places(0) if y.state == 2}
    print('rate', a.auth(0).rate, '| payments that come back:', sorted(k for k, y in a.places(0) if y.state == 2))
    a = m45.make_a(r, g, f)(**par)
    if 'other' in opts:
        r2, g2, f2 = spec(opts['other'])
        b, skip = m45.make_a(r2, g2, f2)(**par), set()
        print('with = %s, without = %s ON ALL THE RECORDS' % (name, opts['other']))
    else:
        b, skip = joined_a.Model(**par), gone
        print('with = %s, without = built model A without the returned payments' % name)
    print('TICK: day hh f | with (balance, interest_sum, grace, cycle_late_fee, cycles_closed) | without | balance apart, sum apart')
    print('S: (k, closing day, due day, new_balance, interest_sum, late_fee, flags, minimum_due, payments)')
    print('P: (place, state, amount, credited day, returned day, credited cycle, returned cycle, marks, fee_charged, interest_added)')
    print('D: (k, state, disputed, credited, SET_ASIDE, opened_on, posted_on, shown_on, closed_cycle, credited_on, fee_credited, interest_credited)')
    was, seen, low = None, set(), None
    for x in recs:
        fa = a.world().last_settle_ns // m45.DAY_NS or par['START_DAY']
        a.push(x)
        if not (x[22] == 1 and x[20] in (5, 20) and int.from_bytes(x[16:20], 'little') in skip):
            b.push(x)
        if m45.is_tick(x):
            t = int.from_bytes(x[8:16], 'little') - par['START_DAY'] * m45.DAY_NS
            day = t // m45.DAY_NS + 1
            la, lb = led(a), led(b)
            print('%s day %3d %02d f %3d | %-32s | %-32s | %7d %9d' % ('->' if la[:3] != lb[:3] else '  ', day, t % m45.DAY_NS // m45.HOUR, rd(a, fa), la, lb, la[0] - lb[0], la[1] - lb[1]))
            now = (stm(a), pay(a), dis(a), stm(b), pay(b), dis(b))
            for n, tag in enumerate('SPD'):
                if was is None or (now[n], now[n + 3]) != (was[n], was[n + 3]):
                    if now[n] or now[n + 3]:
                        print('      %s with    %s' % (tag, now[n][-1:] if tag == 'S' else now[n]))
                        print('      %s without %s' % (tag, now[n + 3][-1:] if tag == 'S' else now[n + 3]))
            was = now
            if 'neg' in opts:
                fnow = a.world().last_settle_ns // m45.DAY_NS
                now_low = (below(a, fnow), below(b, fnow))
                if now_low != low and any(now_low):
                    print('      kept days below 0 (day, balance, purchases) with    %s' % now_low[0])
                    print('      kept days below 0 (day, balance, purchases) without %s' % now_low[1])
                low = now_low
            if day in days and day not in seen:
                seen.add(day)
                fnow = a.world().last_settle_ns // m45.DAY_NS
                print('      kept days (day, balance, purchases) with   ', kept(a, fnow))
                print('      kept days (day, balance, purchases) without', kept(b, fnow))


if __name__ == '__main__':
    main(sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]), *sys.argv[5:])
