"""Call 45, part B: the first step apart, return by return.  JOINED set; through light.sh; run from this folder.

python3 stages.py DRAW SEED R FEE COPY [COPY ...]

m45.judge compares a copy with the account without ALL the payments that come back in the run, and only after the last return.
PAY-213 holds from the first step that takes a payment back, against the account without the payments taken back up to that
step.  So for each step of COPY that takes payments back (a stage) this plays the built model A on the same records without the
payments taken back up to that step (payment and return record both left out; the later payments stay, and are credited there
as in the run), and compares posted_balance, interest_sum and grace after every TICK from that step to the TICK before the
next stage (the last stage to the end of the run).  It prints per stage: the payments gone, the TICKs compared, the first TICK
apart with both accounts, the first TICK at which a SET_ASIDE differs, and the last TICK of the stage.
Days are days of the run (day 1 is 1 January 2028); f is the first day the step found open."""
import os
import sys
sys.dont_write_bytecode = True
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import m45
from d45 import spec

joined_a = m45.joined_a
look = lambda m: (m.ledger(0).posted_balance, m.ledger(0).interest_sum, m.ledger(0).grace)
marks = lambda m: [d.marks & 1 for d in m.disputes(0) if 1 <= d.state <= 6]


def play(par, recs, make, skip):
    m, out = make(**par), []
    S = par['START_DAY']
    for x in recs:
        f = m.world().last_settle_ns // m45.DAY_NS or S
        if x[22] == 1 and x[20] in (5, 20) and int.from_bytes(x[16:20], 'little') in skip:
            continue
        m.push(x)
        if m45.is_tick(x):
            t = int.from_bytes(x[8:16], 'little') - S * m45.DAY_NS
            out.append(dict(day=t // m45.DAY_NS + 1, hour=t % m45.DAY_NS // m45.HOUR, f=f - S + 1, look=look(m), marks=marks(m),
                            back=frozenset(k for k, y in m.places(0) if y.state == 2)))
    return m, out


def main(draw, seed, R, fee, *names):
    par, recs, told = m45.DRAWS[draw](seed, R, fee)
    for name in names:
        r, g, f = spec(name)
        a, rows = play(par, recs, m45.make_a(r, g, f), set())
        print('seed %d version %d fee %d copy %s rate %d' % (seed, R, fee, name, a.auth(0).rate))
        starts = [i for i, w in enumerate(rows) if w['back'] != (rows[i - 1]['back'] if i else frozenset())]
        if not starts:
            print('  nothing came back')
        for n, i in enumerate(starts):
            end = starts[n + 1] if n + 1 < len(starts) else len(rows)
            gone = rows[i]['back']
            _, other = play(par, recs, joined_a.Model, {a.M0 + k for k in gone})
            apart = [j for j in range(i, end) if rows[j]['look'] != other[j]['look']]
            odd = [j for j in range(i, end) if rows[j]['marks'] != other[j]['marks']]
            w = rows[i]
            print('  stage %d: the step of day %d %02d:00 (f = %d) has taken back %s; payments gone: %s; TICKs compared %d; apart %d' % (
                n + 1, w['day'], w['hour'], w['f'], sorted(gone - (rows[i - 1]['back'] if i else frozenset())), sorted(gone), end - i, len(apart)))
            tell = lambda tag, j: print('    %s day %d %02d:00 (f = %d): with %s marks %s | without %s marks %s | balance apart %d, sum apart %d' % (
                tag, rows[j]['day'], rows[j]['hour'], rows[j]['f'], rows[j]['look'], rows[j]['marks'], other[j]['look'], other[j]['marks'],
                rows[j]['look'][0] - other[j]['look'][0], rows[j]['look'][1] - other[j]['look'][1]))
            if apart:
                tell('first TICK apart:      ', apart[0])
            if odd:
                tell('first SET_ASIDE apart: ', odd[0])
            tell('last TICK of the stage:', end - 1)


if __name__ == '__main__':
    main(sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]), *sys.argv[5:])
