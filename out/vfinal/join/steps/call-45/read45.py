"""Call 45: one run read record by record.  python3 read45.py DRAW SEED R FEE [COPY]   (JOINED set, through light.sh)

Plays the copy (default R4.G.F) on the records of the seed and the built model A on the same records without the
payments that came back, and prints every step at which either account changes by more than the addition of a day, or the two sums move apart, with the ledger, the statements,
the payments and the disputes of both; an arrow marks the steps at which they differ."""
import sys
import m45
from d45 import spec

joined_a = m45.joined_a


def state(m):
    led = m.ledger(0)
    return (led.posted_balance, led.interest_sum, led.grace, led.past_due, led.cycle_late_fee, led.cycles_closed)


def more(m):
    led = m.ledger(0)
    zs = [m.statement(0, k) for k in range(led.cycles_closed)]
    return dict(statements=[(z.new_balance, z.minimum_due, z.late_fee, z.flags, z.interest_sum, z.payments) for z in zs],
                payments=[(k, y.state, y.amount, y.credited_day - m.START_DAY + 1, (y.returned_day - m.START_DAY + 1) if y.state == 2 else None, y.marks, y.fee_charged, y.interest_added)
                          for k, y in m.places(0)],
                disputes=[(d.state, d.disputed, d.credited, d.marks, d.opened_on + 1) for d in m.disputes(0) if d.state])


def main(draw, seed, R, fee, name='R4.G.F'):
    par, recs, told = m45.DRAWS[draw](seed, R, fee)
    m45.tell(par, told)
    r, g, f = spec(name)
    a = m45.make_a(r, g, f)(**par)
    for x in recs:
        a.push(x)
    gone = {a.M0 + k for k, y in a.places(0) if y.state == 2}
    a, b = m45.make_a(r, g, f)(**par), joined_a.Model(**par)
    print('  (balance, interest_sum, grace, past_due, cycle_late_fee, cycles_closed); statements (new_balance, minimum_due, late_fee, flags, interest_sum, payments);')
    print('  payments (place, state, amount, credited day, returned day, marks, fee_charged, interest_added); disputes (state, disputed, credited, marks, opened_on)')
    was = None
    for x in recs:
        a.push(x)
        if not (x[22] == 1 and x[20] in (5, 20) and int.from_bytes(x[16:20], 'little') in gone):
            b.push(x)
        if m45.is_tick(x):
            now = (state(a), more(a), state(b), more(b))
            quiet = lambda w: w and (w[0][0], w[0][2:], w[1], w[2][0], w[2][2:], w[3], w[0][1] - w[2][1])      # all but the day's addition
            if quiet(now) != quiet(was):
                t = int.from_bytes(x[8:16], 'little') - par['START_DAY'] * m45.DAY_NS
                print('%s day %3d %02d:00 with    %s %s' % ('->' if state(a)[:3] != state(b)[:3] else '  ', t // m45.DAY_NS + 1, t % m45.DAY_NS // m45.HOUR, now[0], now[1]))
                print('                 without %s %s' % (now[2], now[3]))
            was = now


if __name__ == '__main__':
    main(sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]), *sys.argv[5:])
