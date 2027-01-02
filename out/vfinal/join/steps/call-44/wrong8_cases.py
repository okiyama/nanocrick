"""wrong8_cases.py [N2] [N1] [N1b] [G]: the hand-built cases of WRONG8.md, each worked by hand there before it was played here.
JOINED set; run through light.sh.  `rh.go` (call-43) plays model A and model B together and prints 'same' or 'DIFFER' at every state.
Each case is played with the payment that comes back and without it; case G also on two copies of model A (wrong8_variant.py).

N2  a day below 0, from a purchase taken by a step that closed three days (REFUND-086 counts it from the step's last day on)
N1  a day below 0, from a purchase that a late step put on the statement before, claimed with the statement that its date gives
G   a claim that found the cycle free because an earlier credit, with a late payment, had given grace back; that payment comes back"""
import os
import sys
sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(os.path.dirname(HERE), 'call-43')]
from rh import *
import wrong8_variant as variants


def end(ms):
    for name, m in [('A', ms['A'])]:                        # model B beside it is compared by rh.show: 'same' or 'DIFFER'
        l = m.ledger(0)
        print('   END %s: balance %d sum %d grace %d returned_interest %d | SET_ASIDE %s' % (
            name, l.posted_balance, l.interest_sum, l.grace, l.returned_interest, [d.marks & 1 for d in m.disputes(0) if d.state]))


def play(title, rows, make=None, **par):
    print('########', title)
    g, ms = go(rows, make=make, end='stop', **par)
    end(ms)
    return ms['A']


which = sys.argv[1:] or ["N2", "N1", "N1b", "G"]

if 'N2' in which:
    P = dict(R=15, F=0, D=1, DAYS=62, quiet=('9 Jan 12:00', '12 Jan 00:00'))
    base = [opened(200000), buy('1 Jan 10:10', 0, 30000), buy('10 Jan 10:10', 1, 10000), ('12 Jan 00:00',), ('19 Jan 00:00',),
            claim('19 Jan 10:10', 0, 1, 10000, 10, 1), verdict('21 Jan 10:10', 0, 10000), ('21 Jan 11:00',), ('27 Jan 00:00',)]
    gone = [pay('27 Jan 10:10', 0, 1000), bounce('27 Jan 14:10', 0, 1000, '27 Jan 10:10')]
    tail = [('27 Jan 15:00',), ('2 Feb 12:00',), ('2 Mar 12:00',)]
    a = play('N2 with a payment of 1,000 that comes back the same day', base + gone + tail, **P)
    b = play('N2 without it', base + tail, **P)
    print('N2: with less without, 2 March:', a.ledger(0).posted_balance - b.ledger(0).posted_balance)
    c = play('N2 with it, model A alone takes each day of purchases at least 0 (B beside it is the built one)', base + gone + tail, make=variants.FLOOR, **P)
    print('N2: that copy less without, 2 March:', c.ledger(0).posted_balance - b.ledger(0).posted_balance)

if 'N1' in which:
    P = dict(R=15, F=0, D=1, DAYS=100, quiet=('1 Feb 12:00', '2 Feb 12:00'))
    base = [opened(200000), buy('2 Feb 10:10', 0, 30000), ('2 Feb 12:00',), claim('3 Feb 10:10', 0, 0, 30000, 33, 2), ('3 Feb 11:00',),
            verdict('9 Feb 10:10', 0, 30000), ('9 Feb 11:00',), ('25 Feb 00:00',), ('28 Feb 00:00',)]
    gone = [pay('28 Feb 10:10', 0, 1000), bounce('28 Feb 14:10', 0, 1000, '28 Feb 10:10')]
    tail = [('28 Feb 15:00',), ('2 Mar 12:00',), ('2 Apr 12:00',)]
    a = play('N1 with a payment of 1,000 that comes back the same day', base + gone + tail, **P)
    b = play('N1 without it', base + tail, **P)
    print('N1: with less without, 2 April:', a.ledger(0).posted_balance - b.ledger(0).posted_balance)
    base1 =[opened(200000), buy('2 Feb 10:10', 0, 30000), ('2 Feb 12:00',), claim('3 Feb 10:10', 0, 0, 30000, 33, 1), ('3 Feb 11:00',),
             verdict('9 Feb 10:10', 0, 30000), ('9 Feb 11:00',), ('25 Feb 00:00',), ('28 Feb 00:00',)]
    a = play('N1 with the claim naming statement 1, on which the purchase stands: with the payment', base1 + gone + tail, **P)
    b = play('N1 with the claim naming statement 1: without the payment', base1 + tail, **P)
    print('N1, statement 1 named: with less without, 2 April:', a.ledger(0).posted_balance - b.ledger(0).posted_balance)

if 'N1b' in which:                                           # N1, but the payment comes back after the cut of 1 March: interest that was charged falls
    P = dict(R=15, F=0, D=1, DAYS=100, quiet=('1 Feb 12:00', '2 Feb 12:00'))
    base = [opened(200000), buy('2 Feb 10:10', 0, 30000), claim('3 Feb 10:10', 0, 0, 30000, 33, 2), verdict('9 Feb 10:10', 0, 30000), ('28 Feb 00:00',)]
    gone = [pay('28 Feb 10:10', 0, 1000), bounce('5 Mar 10:10', 0, 1000, '28 Feb 10:10')]
    play('N1b with a payment of 1,000 of 28 February that comes back on 5 March, up to the step after the return',
         base + gone + [('2 Mar 12:00',), ('5 Mar 00:00',), ('5 Mar 11:00',)], **P)
    a = play('N1b with it, to 2 April', base + gone + [('2 Apr 12:00',)], **P)
    b = play('N1b without it', base + [('2 Mar 12:00',), ('5 Mar 11:00',), ('2 Apr 12:00',)], **P)
    print('N1b: with less without, 2 April:', a.ledger(0).posted_balance - b.ledger(0).posted_balance)

if 'G' in which:
    P = dict(R=15, F=0, D=2, DAYS=100)
    base = [opened(200000), buy('1 Jan 10:10', 0, 30000), buy('1 Jan 11:10', 1, 20000), claim('27 Jan 10:10', 0, 1, 10000, 1, 0), ('27 Jan 11:00',)]
    mid = [('2 Feb 12:00',), verdict('3 Feb 10:10', 0, 10000), ('3 Feb 11:00',), claim('5 Feb 10:10', 1, 0, 30000, 1, 0), ('5 Feb 11:00',)]
    paid, back = [pay('1 Feb 10:10', 0, 60000)], [bounce('6 Feb 10:10', 0, 60000, '1 Feb 10:10')]
    tail = [('6 Feb 11:00',), ('2 Mar 12:00',), ('2 Apr 12:00',)]
    a = play('G with the payment of 60,000 that comes back', base + paid + mid + back + tail, **P)
    b = play('G without it', base + mid + tail, **P)
    print('G: with less without, 2 March and 2 April: see the two balances; at the end:', a.ledger(0).posted_balance - b.ledger(0).posted_balance)
    c = play('G with it, model A alone judges the claim again where the running cycle has come to begin charged (B beside it is the built one)',
             base + paid + mid + back + tail, make=variants.BEGUN, **P)
    print('G: that copy less without, at the end:', c.ledger(0).posted_balance - b.ledger(0).posted_balance)
    a = play('G, the payment stays (it never comes back)', base + paid + mid + tail, **P)
