"""Call 45: the hand cases of HAND.md, each worked there before it was played here.  python3 hc45.py [CASE ...]; JOINED set, light.sh."""
from hc45 import *

base = [opened(200000), buy('1 Jan 10:10', 0, 30000), buy('10 Jan 10:10', 1, 20000)]
ends = [('2 Feb 12:00',), ('2 Mar 12:00',), ('2 Apr 12:00',)]
won = [verdict('28 Jan 10:10', 0, 15000), ('28 Jan 11:00',)]
claim0 = lambda at: claim(at, 0, 0, 30000, 1, 0)
ALL = ('W', 'N', 'R1', 'R2', 'R3', 'R4', 'X')


def say(rows, **kw):
    go(rows, **kw)


def H1():
    b = base + [claim0('26 Jan 10:10'), ('26 Jan 11:30',), ('26 Jan 13:30',), verdict('28 Jan 10:10', 0, 30000, 2)] + ends
    gone = [pay('20 Jan 10:10', 0, 30000), bounce('26 Jan 12:10', 0, 30000, '20 Jan 10:10')]
    case('H1 a payment that comes back on the claim\'s own day, by a later step', b, gone, ALL, D=1)
    print('  R1, every look:'); say(b + gone, a='R1', D=1)
    print('  R3, every look:'); say(b + gone, a='R3', D=1)


PB21 = [opened(200000), buy('1 Jan 10:10', 0, 30000), pay('26 Jan 10:10', 0, 40000), buy('28 Jan 10:10', 1, 60000), claim('6 Feb 10:10', 0, 0, 30000, 1, 0), ('6 Feb 11:00',),
        verdict('26 Feb 10:10', 0, 15000), ('26 Feb 11:00',), ('27 Feb 11:00',), ('2 Mar 12:00',), ('2 Apr 12:00',)]


def H2():
    for name, at in (('H2 a payment that came back on the claim\'s own day, by an earlier step', '6 Feb 08:10'), ('H2c the same, return and claim taken by one step', '6 Feb 10:05')):
        gone = [pay('25 Feb 10:10', 1, 100000), bounce('27 Feb 10:10', 1, 100000, '25 Feb 10:10'), pay('5 Jan 10:10', 2, 1000), bounce(at, 2, 1000, '5 Jan 10:10')]
        case(name, PB21, gone, ALL, D=1)
    print('  R3, every look:'); say(PB21 + gone, a='R3', D=1)


def H3():
    q = dict(quiet=('24 Jan 23:00', '25 Jan 11:00'), D=1)
    b = base + [claim0('25 Jan 10:10'), ('25 Jan 11:30',)] + won + [('30 Jan 11:00',)] + ends
    gone = [pay('20 Jan 10:10', 0, 30000), bounce('22 Jan 10:10', 0, 30000, '20 Jan 10:10'), pay('25 Jan 12:10', 1, 15000), bounce('30 Jan 10:10', 1, 15000, '25 Jan 12:10')]
    case('H3 a payment credited on the claim\'s own day by a later step, the claim taken by a late step', b, gone, ALL, **q)
    print('  R3, every look:'); say(b + gone, a='R3', **q)


def PB26(at='27 Jan 10:10'):
    b = base + [claim0('26 Jan 10:10'), verdict('26 Jan 12:10', 0, 15000), ('26 Jan 13:00',), claim('27 Jan 12:10', 1, 1, 20000, 10, 1), ('27 Jan 13:00',), ('30 Jan 11:00',),
                verdict('31 Jan 10:10', 1, 20000, 2)] + ends
    return b, [pay(at, 0, 15000), bounce('30 Jan 10:10', 0, 15000, at)]


def H4():
    b, gone = PB26('27 Jan 12:20')
    case('H4 a payment and a claim taken by one step, the payment stamped after the claim', b, gone, ALL)
    print('  R3, every look:'); say(b + gone, a='R3')
    b, gone = PB26()
    case('PB26 itself', b, gone, ALL)


def H5():
    b = base + [claim0('26 Jan 10:10'), ('26 Jan 11:00',)] + won + [('29 Jan 11:00',), ('30 Jan 11:00',)] + ends
    three = [pay('20 Jan 10:10', 0, 30000), pay('23 Jan 10:10', 1, 10000), bounce('25 Jan 10:10', 1, 10000, '23 Jan 10:10'), pay('27 Jan 10:10', 2, 15000)]
    gone = three + [bounce('29 Jan 10:10', 0, 30000, '20 Jan 10:10'), bounce('30 Jan 10:10', 2, 15000, '27 Jan 10:10')]
    case('H5 three payments whose times overlap', b, gone, ALL, D=1)
    print('  R3, every look:'); say(b + gone, a='R3', D=1)
    gone = three + [bounce('29 Jan 10:10', 0, 30000, '20 Jan 10:10'), bounce('29 Jan 10:20', 2, 15000, '27 Jan 10:10')]
    case('H5b the same, payments 0 and 2 come back in one step', b, gone, ALL, D=1)


def H6():
    b = base + [claim0('26 Jan 10:10'), ('26 Jan 11:00',)] + won + [('29 Jan 11:00',), claim('29 Jan 12:10', 1, 1, 20000, 10, 1), ('29 Jan 13:00',), ('30 Jan 11:00',),
                                                                     verdict('31 Jan 10:10', 1, 20000, 2)] + ends
    gone = [pay('20 Jan 10:10', 0, 30000), pay('27 Jan 10:10', 1, 15000), bounce('29 Jan 10:10', 0, 30000, '20 Jan 10:10'), bounce('30 Jan 10:10', 1, 15000, '27 Jan 10:10')]
    case('H6 two claims on one account', b, gone, ALL)
    print('  R3, every look:'); say(b + gone, a='R3')


def H7():
    q = dict(quiet=('24 Jan 23:00', '25 Jan 11:00'), D=1)
    b = base + [claim0('25 Jan 10:10'), ('25 Jan 11:30',)] + won + [('30 Jan 11:00',)] + ends
    gone = [pay('20 Jan 10:10', 0, 30000), bounce('22 Jan 10:10', 0, 30000, '20 Jan 10:10'), pay('27 Jan 10:10', 1, 15000), bounce('30 Jan 10:10', 1, 15000, '27 Jan 10:10')]
    case('H7 PB24: a claim taken by a late step, no payment stood', b, gone, ALL, **q)
    q = dict(quiet=('24 Jan 12:00', '26 Jan 12:00'), D=1, DAYS=60)
    b = [opened(200000), buy('1 Jan 10:10', 0, 30000), buy('10 Jan 11:10', 1, 20000), claim('25 Jan 10:10', 0, 1, 20000, 10, 1), ('26 Jan 12:00',), ('29 Jan 11:00',)]
    gone = [pay('10 Jan 10:10', 0, 30000), bounce('29 Jan 10:10', 0, 30000, '10 Jan 10:10')]
    case('H7 PB19: a claim taken by a late step, the payment stood', b, gone, ALL, **q)


def H8():
    b = base + [claim('26 Jan 10:10', 0, 1, 20000, 10, 1), ('26 Jan 11:00',), ('2 Feb 00:30',), ('2 Feb 01:30',), verdict('5 Feb 10:10', 0, 20000, 2)] + ends
    gone = [pay('20 Jan 10:10', 0, 30000), bounce('2 Feb 00:10', 0, 30000, '20 Jan 10:10')]
    case('H8 a return in the step after a statement was cut', b, gone, ALL, D=1)
    print('  R3, every look:'); ms, _ = go(b + gone, a='R3', D=1)
    y = [y for _, y in ms['A'].places(0) if y.legs][0]
    print('  PAYMENT sum0 %d interest_added %d' % (y.sum0, y.interest_added))


def H9():
    b = base + [pay('20 Jan 10:10', 0, 30000), claim0('26 Jan 10:10'), ('26 Jan 11:30',), ('26 Jan 13:30',), verdict('28 Jan 10:10', 0, 30000, 2)] + ends
    part_back = [bounce('26 Jan 12:10', 0, 15000, '20 Jan 10:10')]
    print('######## H9 a return for a part of a payment')
    _, want = go(b, a='R3', D=1, say=False)
    ms, got = go(b + part_back, a='R3', D=1, say=False)
    y = [y for _, y in ms['A'].places(0) if y.legs][0]
    print('  looks equal to those without the return record:', [x[1:5] for x in got] == [x[1:5] for x in want], '| A = B:', all(x[5] for x in got),
          '| PAYMENT state %d returns_refused %d' % (y.state, y.returns_refused), '| dead letters', len(ms['A'].dlq))


def G():
    base_ = [opened(200000), buy('1 Jan 10:10', 0, 30000), buy('1 Jan 11:10', 1, 20000), claim('27 Jan 10:10', 0, 1, 10000, 1, 0), ('27 Jan 11:00',)]
    mid = [('2 Feb 12:00',), verdict('3 Feb 10:10', 0, 10000), ('3 Feb 11:00',), claim('5 Feb 10:10', 1, 0, 30000, 1, 0), ('5 Feb 11:00',)]
    tail = [('6 Feb 11:00',), ('2 Mar 12:00',), ('2 Apr 12:00',)]
    gone = [pay('1 Feb 10:10', 0, 60000), bounce('6 Feb 10:10', 0, 60000, '1 Feb 10:10')]
    for g in ('', 'G', 'GO'):
        case('PB27 (case G) with the beginning of a cycle read as %r' % (g or 'built'), base_ + mid + tail, gone, ('W', 'R1', 'R3', 'X'), g=g)
    print('  R3 with G, every look:'); say(base_ + mid + tail + gone, a='R3', g='G')
    print('  without the payment, every look:'); say(base_ + mid + tail, a='R3', g='G')


def N():
    P = dict(D=1, DAYS=62, quiet=('9 Jan 12:00', '12 Jan 00:00'))
    b = [opened(200000), buy('1 Jan 10:10', 0, 30000), buy('10 Jan 10:10', 1, 10000), ('12 Jan 00:00',), ('19 Jan 00:00',),
         claim('19 Jan 10:10', 0, 1, 10000, 10, 1), verdict('21 Jan 10:10', 0, 10000), ('21 Jan 11:00',), ('27 Jan 00:00',), ('27 Jan 15:00',), ('2 Feb 12:00',), ('2 Mar 12:00',)]
    gone = [pay('27 Jan 10:10', 0, 1000), bounce('27 Jan 14:10', 0, 1000, '27 Jan 10:10')]
    for f in (False, True):
        case('PB28 (case N2), each closed day at least 0: %s' % f, b, gone, ('W', 'R3'), f=f, **P)
    print('  R3 with F, every look:'); say(b + gone, a='R3', f=True, **P)
    P = dict(D=1, DAYS=100, quiet=('1 Feb 12:00', '2 Feb 12:00'))
    b = [opened(200000), buy('2 Feb 10:10', 0, 30000), ('2 Feb 12:00',), claim('3 Feb 10:10', 0, 0, 30000, 33, 2), ('3 Feb 11:00',),
         verdict('9 Feb 10:10', 0, 30000), ('9 Feb 11:00',), ('25 Feb 00:00',), ('28 Feb 00:00',), ('28 Feb 15:00',), ('2 Mar 12:00',), ('2 Apr 12:00',)]
    gone = [pay('28 Feb 10:10', 0, 1000), bounce('28 Feb 14:10', 0, 1000, '28 Feb 10:10')]
    for f in (False, True):
        case('case N1 (late cut), each closed day at least 0: %s' % f, b, gone, ('W', 'R3'), f=f, **P)
    print('  R3 with F, every look:'); say(b + gone, a='R3', f=True, **P)


def H10():
    q = dict(quiet=('24 Jan 23:00', '25 Jan 11:00'), D=1)
    b = base + [claim0('25 Jan 10:10'), ('25 Jan 11:30',), verdict('25 Jan 11:40', 0, 15000), ('25 Jan 12:30',), ('25 Jan 13:30',)] + ends
    gone = [pay('20 Jan 10:10', 0, 30000), bounce('22 Jan 10:10', 0, 30000, '20 Jan 10:10'), pay('25 Jan 12:40', 1, 15000), bounce('25 Jan 12:50', 1, 15000, '25 Jan 12:40')]
    case('H10 a payment credited and taken back by one step, on the day of a claim that a late step took', b, gone, ALL, **q)
    print('  R3, every look:'); say(b + gone, a='R3', **q)
    print('  R4, every look:'); say(b + gone, a='R4', **q)


def N1b():
    P = dict(D=1, DAYS=100, quiet=('1 Feb 12:00', '2 Feb 12:00'))
    rows = [opened(200000), buy('2 Feb 10:10', 0, 30000), ('2 Feb 12:00',), claim('3 Feb 10:10', 0, 0, 30000, 33, 2), verdict('9 Feb 10:10', 0, 30000), ('9 Feb 11:00',),
            pay('28 Feb 10:10', 0, 1000), ('2 Mar 12:00',), bounce('5 Mar 10:10', 0, 1000, '28 Feb 10:10'), ('5 Mar 11:00',), ('2 Apr 12:00',)]
    for f in (False, True):
        print('######## B-150 (case N1b), each closed day at least 0: %s' % f)
        ms, _ = go(rows, a='R4', g='G', f=f, **P)
        m = ms['A']
        print('  returned_interest %d | interest_added %s' % (m.ledger(0).returned_interest, [y.interest_added for _, y in m.places(0) if y.legs]))


CASES = dict(N1b=N1b, H10=H10, H1=H1, H2=H2, H3=H3, H4=H4, H5=H5, H6=H6, H7=H7, H8=H8, H9=H9, G=G, N=N)
