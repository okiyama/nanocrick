"""wrong8_trace.py SEED [full] [-drop TEXT]... : a seed of ret44.py, cut down as small-wrong-*.txt has it (or `full`, as drawn), played on
model A with the payments that come back (W), on model A without them (O), and on ByDay (D, the comparison account of PAY-219).
One line for every step at which a figure of one of the three moves.  At the step after a verdict or a return the kept days
(balance(d), purchases(d)) and the kept figures of the statements (missing, charged, next_charged) are shown before and after it.
Days are days of the run: day 1 is START_DAY (1 January 2028).  JOINED set; run through light.sh.
-drop TEXT leaves out the records whose description contains TEXT (to try a smaller case)."""
import os
import re
import sys
sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import ret44
from ret44 import joined_a, jp, DAY_NS, HOUR

SMALL = [os.path.expanduser('~/projects/cy-scratch/call44.KPMH/out/small-wrong-%s.txt' % c) for c in 'ab']


def kept(seed):
    """the (day, hour, description) lines of the cut-down form of a seed"""
    out, on = None, False
    for p in SMALL:
        if not os.path.exists(p):
            continue
        for line in open(p):
            m = re.match(r'seed (\d+) cut down', line)
            if m:
                on = int(m.group(1)) == seed
                if on:
                    out = []
            elif on:
                m = re.match(r'\s+day\s+(\d+) (\d\d):30  (.*)$', line)
                if m:
                    out.append((int(m.group(1)), int(m.group(2)), m.group(3).strip()))
    return out


def records(seed, full=False, drop=()):
    par, recs, told = ret44.draw(seed)
    if not full:
        keep = kept(seed)
        assert keep is not None, 'no cut-down form of %d' % seed
        told = [(t, w, x) for t, w, x in told if not w or (w[0], w[1], w[2]) in keep]
        assert sum(1 for _, w, _ in told if w) == len(keep), (len(keep), [w for _, w, _ in told if w])
    told = [(t, w, x) for t, w, x in told if not (w and any(s in w[2] for s in drop))]
    return par, told


def days(m, par, upto):
    """the kept days before epoch day `upto`, equal neighbours joined: 'first-last: balance / purchases'"""
    out, run = [], None
    for d in range(max(par['START_DAY'], upto - 91), upto):
        s, k = m.figure(0, d)
        x = (getattr(s, 'balance%d' % k), getattr(s, 'purchases%d' % k))
        if run and run[2] == x:
            run[1] = d
        else:
            run = [d, d, x]
            out.append(run)
    n = lambda d: d - par['START_DAY'] + 1
    return '; '.join('%s: %s / %d' % (('%d' % n(p) if p == q else '%d-%d' % (n(p), n(q))), 'shut' if x[0] == joined_a.SHUT else x[0], x[1]) for p, q, x in out)


def kept_statements(m):
    v = m.ledger(0).cycles_closed
    return ', '.join('S%d missing %d charged %d next_charged %d' % (c, m.known(0, c, 'missing'), m.known(0, c, 'charged'), m.known(0, c, 'next_charged'))
                     for c in range(max(0, v - 4), v))


def disputes(m):
    return [dict(state=e.state, reason=e.reason, shown_on=e.shown_on, posted=e.posted_on + 1, opened=e.opened_on + 1, disputed=e.disputed, credited=e.credited,
                 credited_on=e.credited_on + 1, closed_cycle=e.closed_cycle, marks=e.marks, interest_credited=e.interest_credited, fee_credited=e.fee_credited)
            for e in m.disputes(0) if e.state]


def play(par, told, out=print):
    a, b, c = joined_a.Model(**par), joined_a.Model(**par), jp.ByDay(**par)
    for _, _, x in told:
        a.push(x)
    gone = {h: y for h, y in ((a.M0 + k, y) for k, y in a.places(0)) if y.state == 2}
    a = joined_a.Model(**par)
    c.span = [(y.credited_cycle, y.returned_cycle, y.returned_day) for y in gone.values()]
    L = lambda m: (m.ledger(0).posted_balance, m.ledger(0).interest_sum, m.ledger(0).grace, m.ledger(0).cycles_closed)
    day = lambda t: (t - par['START_DAY'] * DAY_NS) // DAY_NS + 1
    buf, prev, closed = [], None, par['START_DAY']
    for t, w, x in told:
        skip = x[22] == 1 and x[20] in (5, 20) and int.from_bytes(x[16:20], 'little') in gone
        deep = not w and any('verdict' in s or 'comes back' in s for s in buf)
        if deep:
            for name, m in (('W', a), ('O', b), ('D', c)):
                out('   before, %s: days %s\n             %s' % (name, days(m, par, closed), kept_statements(m)))
        a.push(x)
        if not skip:
            b.push(x)
            c.push(x)
        if w:
            buf.append(('GONE: ' if skip else '') + w[2])
            continue
        closed = t // DAY_NS
        d = (L(a), L(b), L(c))
        if buf or prev is None or d != prev:
            marks = [(e.marks & 1, f.marks & 1) for e, f in zip(a.disputes(0), b.disputes(0)) if e.state or f.state]
            step = '' if prev is None else ' step W %+d O %+d D %+d' % tuple(p[1] - q[1] for p, q in zip(d, prev))
            out('day %3d %02dh %s\n      W %s | O %s | D %s | W-O %s | W-D %s | SET_ASIDE (W, O) %s |%s' % (
                day(t), t % DAY_NS // HOUR, '; '.join(buf), d[0], d[1], d[2], tuple(p - q for p, q in zip(d[0], d[1]))[:3],
                tuple(p - q for p, q in zip(d[0], d[2]))[:3], marks, step))
        if deep:
            for name, m in (('W', a), ('O', b), ('D', c)):
                out('   after,  %s: days %s\n             %s' % (name, days(m, par, closed), kept_statements(m)))
                out('             disputes %s' % disputes(m))
        buf, prev = [], d
    for k in range(a.ledger(0).cycles_closed):
        for name, m in (('W', a), ('O', b)):
            s = m.statement(0, k)
            n = lambda q: q - par['START_DAY'] + 1
            out(' S%d %s closing day %d cut day %d due day %d previous %d purchases %d payments %d new_balance %d sum %d minimum %d late_fee %d flags %d' % (
                k, name, n(s.closing_day), n(s.cut_day), n(s.due_day), s.previous_balance, s.purchases, s.payments, s.new_balance, s.interest_sum, s.minimum_due,
                s.late_fee, s.flags))
    for name, m in (('W', a), ('O', b), ('D', c)):
        l = m.ledger(0)
        out(' END %s balance %d sum %d grace %d | %s' % (name, l.posted_balance, l.interest_sum, l.grace, disputes(m)))
    out(' payments back (credited day, returned day, credited cycle, returned cycle, interest_added, sums): %s' % [
        (y.credited_day - par['START_DAY'] + 1, y.returned_day - par['START_DAY'] + 1, y.credited_cycle, y.returned_cycle, y.interest_added, y.sum0, y.sum1, y.sum2)
        for y in gone.values()])
    out(' ByDay changed a sum %d times; rate %d, limit %d' % (c.changed, a.auth(0).rate, a.auth(0).credit_limit))
    return a, b, c


if __name__ == '__main__':
    args = sys.argv[1:]
    drop = [args[i + 1] for i, x in enumerate(args) if x == '-drop']
    args = [x for i, x in enumerate(args) if x != '-drop' and (i == 0 or args[i - 1] != '-drop')]
    seed, full = int(args[0]), 'full' in args
    par, told = records(seed, full, drop)
    ret44.tell(par, told)
    steps = {t for t, w, _ in told if not w}
    print('  days that begin without a step:', [d + 1 for d in range(par['DAYS']) if (par['START_DAY'] + d) * DAY_NS not in steps])
    print('  steps at noon on days:', sorted((t - par['START_DAY'] * DAY_NS) // DAY_NS + 1 for t in steps if t % DAY_NS))
    print('  judge:', ret44.judge(par, [x for _, _, x in told], joined_a.Model)[:2], '| A and B equal:', ret44.equal(par, [x for _, _, x in told]))
    play(par, told)
