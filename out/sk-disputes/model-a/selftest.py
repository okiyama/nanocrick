"""Own cases of model A. Expected values were worked out by hand from the requirement lines, before the examples file was opened."""
import struct
from scenario import *
n = 0; bad = 0
def eq(name, got, want):
    global n, bad
    n += 1
    if got != want: bad += 1; print('FAIL', name, 'got', got, 'want', want)
B = [('2027-12-31 23:00', 'open', 0, 1000000, 1), ('01-01 09:00', 'buy', 0, 0, 600000)]
def run(ev, at, days=274, base=B, gaps=(), step=24, **k):
    return Run(Params(DAYS=days, **k), base + ev, step, gaps).to(at)
def d(m, k=0): q = m.disp(0, k); return (q.state, q.credited, q.fee_credited, q.closed_cycle)
bal = lambda m: m.led(0).posted_balance
D0 = 21184
# version 3 worked examples, as given by rules-specs.md (SETTLE-077..084, STMT-065..068)
for at, w in (('01-25', (1, 3000, 603000)), ('02-25', (1, 4100, 607100))):
    m = run([], at, 91, R=3); l = m.led(0); eq('v3 ' + at, (l.past_due, l.cycle_late_fee, l.posted_balance), w)
pays = [(f'0{i}-20 12:00', 'pay', 0, 10000) for i in range(2, 8)]
m = run(pays[:5], '07-25', R=3); eq('v3 079', (m.led(0).cycle_late_fee, bal(m)), (4100, 557100))
m = run(pays, '08-25', R=3); eq('v3 080', (m.led(0).cycle_late_fee, bal(m)), (3000, 546000))
m = run(pays, '09-02', R=4); z = m.st(0, 8); eq('v4 as v3 STMT-068', (z.previous_balance, z.late_fee, z.new_balance, z.minimum_due, z.due_day, z.flags), (543000, 3000, 546000, 8460, 21451, 1))
eq('M', [M(b, f) for b, f in ((-1, 2500), (0, 3000), (1, 3000), (100, 2500), (5000, 2500), (249999, 1), (250100, 0), (9999999900, 4100))], [0, 0, 1, 100, 2550, 2500, 2501, 99999999])
# opening, lapse
c = [('01-10 12:00', 'claim', 0, 0, 0, 600000)]
m = run(c, '01-10'); eq('not yet taken in', (m.disp(0, 0).state, m.disp(0, 0).legs), (0, 0))
m = run(c, '01-11'); q = m.disp(0, 0); eq('opened', (q.state, q.opened_day, q.resolve_by, bal(m), q.claim_s), (1, D0 + 9, D0 + 91, 600000, 10 * 86400 + 43200))
m = run(c, '01-25'); eq('no fee: req(0) = 0', (m.led(0).past_due, bal(m)), (0, 600000))
m = run(c, '02-02'); z = m.st(0, 1); eq('IN_DISPUTE, whole minimum', (z.flags, z.minimum_due, z.new_balance), (2, 6000, 600000))
m = run(c, '04-01'); eq('open on its last day', d(m)[0], 1)
m = run(c, '04-02'); z = m.st(0, 3); eq('lapse before the close', (d(m), z.new_balance, z.flags, bal(m)), ((5, 600000, 0, 3), 0, 0, 0))
# verdicts
v = lambda t, k, x: [(t, 'verdict', 0, 0, k, x)]
eq('credited', d(run(c + v('01-12 01:00', 1, 700000), '01-13')), (2, 600000, 0, 1))
eq('credited, equal', d(run(c + v('01-12 01:00', 1, 600000), '01-13')), (2, 600000, 0, 1))
m = run(c + v('01-12 01:00', 1, 100000), '01-13'); eq('part', (d(m), bal(m)), ((3, 100000, 0, 1), 500000))
eq('denied', d(run(c + v('01-12 01:00', 2, 5), '01-13')), (4, 0, 0, 1))
eq('verdict before the claim', d(run(c + v('01-05 01:00', 1, 9), '01-11')), (3, 9, 0, 1))
eq('verdict on the last day', d(run(c + v('04-01 12:00', 2, 9), '04-02'))[0], 4)
eq('verdict a day late', d(run(c + v('04-02 01:00', 2, 9), '04-03'))[0], 5)
eq('long window over the last day', d(run(c + v('03-30 12:00', 2, 9), '04-04', gaps=[('03-30', '04-04')])), (5, 600000, 0, 3))
eq('second verdict ignored', d(run(c + v('01-12 01:00', 2, 5) + v('01-12 02:00', 1, 5), '01-14'))[0], 4)
m = run(c + v('01-12 01:00', 2, 5), '01-25'); eq('denied before due day, still counts', m.led(0).past_due, 0)
m = run(c + v('01-12 01:00', 2, 5), '02-25'); eq('denied: next minimum is whole', (m.led(0).past_due, m.led(0).cycle_late_fee), (1, 3000))
# claimed amounts
m = run([('01-10 12:00', 'claim', 0, 0, 0, 400000)], '01-25'); eq('req on the rest: M(200000,0)', m.led(0).cycle_late_fee, 2500)
m = run([('01-10 12:00', 'claim', 0, 0, 0, 900000)] + v('01-12 01:00', 1, 900000), '01-13'); eq('claim above the item', d(m)[1], 600000)
# late fees caused by the item
f = [('01-26 12:00', 'claim', 0, 0, 0, 600000)]
m = run(f + v('01-28 01:00', 1, 600000), '01-29'); eq('whole fee back', (d(m), bal(m)), ((2, 600000, 3000, 1), 0))
m = run(f + v('01-28 01:00', 1, 400000), '01-29'); eq('part of the fee', (d(m), bal(m)), ((3, 400000, 500, 1), 202500))
eq('fee stays as charged', m.led(0).cycle_late_fee, 3000)
m = run(f + v('01-28 01:00', 1, 400000), '02-02'); z = m.st(0, 1); eq('statement after', (z.late_fee, z.new_balance, z.minimum_due), (3000, 202500, 5025))
m = run(f + [('01-27 12:00', 'pay', 0, 2500)] + v('01-28 01:00', 1, 400000), '01-29'); eq('late payment lifts the fee', (d(m), bal(m)), ((3, 400000, 3000, 1), 197500))
eq('denied: no fee back', d(run(f + v('01-28 01:00', 2, 1), '01-29')), (4, 0, 0, 1))
m = run(f, '02-25'); eq('W: 603000-600000-3000', (m.req(0, 1), m.led(0).past_due), (0, 0))
m = run([('01-26 12:00', 'claim', 0, 0, 0, 590000)], '02-25'); eq('f = 0', (m.req(0, 1), m.led(0).cycle_late_fee), (2500, 2500))
m = run(f, '04-02'); eq('lapse gives the fee back', (d(m), bal(m)), ((5, 600000, 3000, 3), 0))
# refusals
eq('not open', d(run(c, '01-11', base=B[1:])), (6, 0, 0, 0))
eq('not posted', d(run([('01-10 12:00', 'claim', 0, 0, 1, 5)], '01-11')), (7, 0, 0, 0))
e = c + [('01-10 12:00', 'claim', 0, 1, 0, 5)]
m = run(e, '01-11'); eq('duplicate', (d(m)[0], d(m, 1)[0]), (1, 8))
m = run([('01-10 12:00', 'claim', 0, 0, 1, 5), ('01-12 12:00', 'buy', 0, 1, 50), ('01-14 12:00', 'claim', 0, 1, 1, 50)], '01-15'); eq('refused does not block', (d(m)[0], d(m, 1)[0]), (7, 1))
m = run(c + v('01-12 01:00', 2, 5) + [('01-20 12:00', 'claim', 0, 1, 0, 5)], '01-21'); eq('ended blocks', d(m, 1)[0], 8)
for t, r, w in (('03-02', 3, 1), ('03-03', 3, 9), ('09-03', 1, 1)):
    eq('60 days ' + t, d(run([(t + ' 12:00', 'claim', 0, 0, 0, 5, r)], t[:3] + '%02d' % (int(t[3:]) + 1)))[0], w)
m = run(c + [('01-10 13:00', 'claim', 0, 0, 0, 7, 3)], '01-11'); eq('second claim ignored', (m.disp(0, 0).claim_amount, m.disp(0, 0).reason), (600000, 1))
eq('90 days bind', resolve_by(eday(2028, 7, 2), 1), eday(2028, 9, 30))
eq('on the cycle day', resolve_by(eday(2028, 7, 1), 1), eday(2028, 9, 1))
eq('over the year', resolve_by(eday(2028, 11, 20), 5), eday(2029, 2, 5))
m = run([], '02-03'); eq('posted_cycle', m.ap(0, 0).posted_cycle, 0)
m = run([('02-01 12:00', 'buy', 0, 1, 5), ('02-02 12:00', 'buy', 0, 2, 5)], '02-03'); eq('posted_cycle 1, 2', (m.ap(0, 1).posted_cycle, m.ap(0, 2).posted_cycle), (1, 2))
# application checks
p = Params(); s = Stream(p); T0 = p.START_NS; m = Model(p)
pl = lambda a, x, r, tail=b'': struct.pack('<IIB', a, x, r) + tail
C = lambda dm, pay, cat=6, pv=5, **k: m.push(s.raw(T0, 1, dm, cat, pv, pay, **k))
X, A0, A1 = p.dispute(0, 0), p.approval(0, 0), p.approval(1, 0)
no = ('dlq', 11)
for name, g, w in (('ok', C(X, pl(1, A0, 1)), 'ok'), ('approval as domain', C(A0, pl(1, A0, 1)), no), ('other account', C(X, pl(2, A0, 1)), no),
  ('item of other account', C(X, pl(1, A1, 1)), no), ('item is a dispute', C(X, pl(1, X, 1)), no), ('reason 2', C(X, pl(1, A0, 2)), no),
  ('verdict 3', C(X, pl(1, 0, 3), 7), no), ('verdict pad', C(X, pl(1, A0, 1), 7), no), ('tail', C(X, pl(1, A0, 1, b'\1')), no), ('amount 0', C(X, pl(1, A0, 1), pv=0), no),
  ('kind 8', C(X, pl(1, A0, 1), 8), no), ('beyond', C(p.slot_count, pl(1, A0, 1)), ('dlq', 8)), ('verdict ok', C(X, pl(1, 0, 2), 7), 'ok'), ('secondary', C(X, pl(1, A0, 1), sv=1), no)): eq(name, g, w)
eq('slots', p.slot_count, 1 + 2 * (2 + 1 + 4 + 8))
def ref(**k):
    try: Params(**k); return False
    except Refused: return True
eq('D bounds', (ref(D=-1), ref(D=65536), ref(D=0), ref(D=65535), ref(D=65536, R=3), ref(R=5), ref(A=70000, D=65535)), (True, True, False, False, False, True, True))
# FORKS.md note U1: a lapse day is never a due day
eq('lapse day is never a due day', [cd for cd in range(1, 29) for r in range(D0, D0 + 1500) if dom(resolve_by(r, cd)) == (cd + 23 if cd <= 5 else cd - 5)], [])
print(n, 'checks', bad, 'failed')
