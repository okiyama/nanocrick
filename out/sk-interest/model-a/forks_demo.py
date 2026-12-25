#!/usr/bin/env python3
"""Runs the inputs of FORKS.md under both readings. Reading 1 is the one model.py takes."""
from model import *
from model import Stream
import datetime
def T(s): return int((datetime.datetime.fromisoformat(s) - datetime.datetime(1970, 1, 1)).total_seconds()) * 10 ** 9
H = DAY // 24
def gap(p, x, y): return [t for t in range(p.START, p.END + 1, H) if not T(x) < t < T(y)]
P = lambda days=91: Params(2, 21184, days, 4)
B = lambda amt: (T('2028-01-01T15:15'), 'buy', 0, 0, amt)
out = {}
def show(k, a, b): out[k] = (a, b); print(k, '| reading 1:', a, '| reading 2:', b)
def st(m, c): t = m.st[0][c]; return dict(interest_sum=t.interest_sum, new_balance=t.new_balance, flags=t.flags)
# F1
def f1(alt):
    s = Stream(P(), alt); return s.open(0, 1000, 5, 10001), s.m.au[0].status
show('F1', f1(()), f1(('F1',)))
# F2: V30 of a stream with one part payment, credited by the midnight TICK
m = run(P(60), [(0, 10 ** 7, 1, 2499)], [B(310000), (T('2028-01-28T23:30'), 'pay', 0, 0, 1000)])
show('F2 violations (account, cycle, model, V30)', check_v30(m), check_v30(m, 'stamp'))
# F3: a step that closes 1, 2 and 3 February at 01:00 of 4 February and posts 50,000
def f3(alt):
    m = run(P(60), [(0, 10 ** 7, 1, 2499)], [B(310000), (T('2028-02-01T13:00'), 'clear', 0, 1, 50000)],
            [t for t in gap(P(60), '2028-02-01T12:00', '2028-02-04T01:00') if t <= T('2028-02-04T01:00')], alt)
    return st(m, 1), m.le[0].interest_sum
show('F3', f3(()), f3(('F3',)))
# F4: January paid in full with 50,000 bought on 10 January; that statement then not paid
def f4(alt):
    m = run(P(91), [(0, 10 ** 7, 1, 10000)], [B(100000), (T('2028-01-10T12:00'), 'buy', 0, 1, 50000), (T('2028-01-20T12:00'), 'pay', 0, 0, 100000)], None, alt)
    return st(m, 2)
show('F4', f4(()), f4(('F4',)))
# F5: a NO_GRACE statement paid in full before its due day
m = run(P(), [(0, 10 ** 7, 1, 2499)], [B(310000), (T('2028-02-10T12:00'), 'pay', 0, 0, 319595)])
show('F5', (m.text(0, 1)['pay_by'], st(m, 2)), 'as STMT-121 words it: no interest')
# F6: cut late, still tested
m = run(P(60), [(0, 10 ** 7, 28, 10000)], [(T('2028-01-05T12:00'), 'clear', 0, 0, 1000)], gap(P(60), '2028-01-28T23:00', '2028-02-01T00:00'))
z = m.st[0][0]
show('F6 reach back in days', z.due_day + 1 - z.cut_day, z.due_day - z.closing_day); print('   V30:', check_v30(m))
# F7: cleared before the opening, opened inside a window of several days
s = Stream(P()); s.tick(s.p.START); s.leg(4, 0, 0, 1000, s.p.START); s.tick(T('2028-01-02T00:00')); s.tick(T('2028-01-03T00:00'))
s.open(0, 10 ** 6, 20, 2499, T('2028-01-05T12:00')); s.tick(T('2028-01-06T00:00'))
show('F7 interest_sum', s.m.le[0].interest_sum, 1000)
# F8: payment inside a step of several days lowers the days before it, a purchase does not raise them
m = run(P(60), [(0, 10 ** 7, 1, 2499)], [B(310000), (T('2028-02-09T12:00'), 'pay', 0, 0, 100000)],
        [t for t in gap(P(60), '2028-02-05T00:00', '2028-02-10T00:00') if t <= T('2028-02-10T00:00')])
show('F8 interest_sum on 10 February 00:00', m.le[0].interest_sum, 319595 * 7 + 219595)
