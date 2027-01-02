"""Misreadings planted one at a time after call 43: the reader's eighteen of call 42 again (rplants.py, with the strings of the code as it
is now; his twelfth was the better reading and is the rule now, so its plant is the order by number), and twelve in the lines that call 43
touched, in model A and in model B.  What notices each, every check up to its first:
  rows    the examples of versions-together-examples.md and the joined cases
  cb      credit-balance-examples.md
  pay14   150 runs of joined_payouts.drawn at version 14 against the other model, seeds from 4400000
  pay15   150 at version 15, seeds from 4401000
  dense   250 runs of rdense.draw against the other model, seeds from 4402000
  late    250 runs of rlate.late against the other model, a step after each record, seeds from 4403000
python3 plants43.py [FIRST [LAST]]"""
import sys
from rh import *
import cured
import joined_misread as jm
import joined_payouts as jp
import rdense
import rlate
PL = [
    # the reader's eighteen
    ('a', 'R1 verdicts before refunds on one day', 'PAYOUT-146', ("[(e.credited_day, 0, e.posted_then", "[(e.credited_day, 1, e.posted_then"), ("[(day(d), 1, 0, 0, d.o, d)", "[(day(d), 0, 0, 0, d.o, d)"),
     ("for at, verdict, posted, _, o, e in plays:", "for at, verdict, posted, _, o, e in [(x[0], not x[1], *x[2:]) for x in plays]:")),
    ('a', 'R2 the last refund alone says what is returned of a dispute', 'PAYOUT-151', ("out[n][0] = max(out[n][0], d.disputed - max(0, posted - amounts - won))", "out[n][0] = max(0, d.disputed - max(0, posted - amounts - won))")),
    ('a', 'R3 a verdict credits all that is in dispute, not what was found wrong', 'PAYOUT-152', ("out[o][1] = min(disputes_refunds.found(e), max(", "out[o][1] = min(e.disputed, max(")),
    ('a', 'R4 what stays of refunds that went before is forgotten', 'PAYOUT-143', (" - sum(e.stays for e in rs)\n", "\n")),
    ('a', 'R5 more can stay than the refund takes off', 'PAYOUT-143', ("max(-r.debit, min(r.refund_amount - r.debit, stays))", "max(-r.debit, stays)")),
    ('a', 'R6 a refund of the day of a verdict returns nothing of the dispute', 'PAYOUT-151', ("or at <= day(d))", "or at < day(d))")),
    ('a', 'R7 a verdict counts from the refunds of its own day too', 'PAYOUT-152', ("if x.credited_day > at]", "if x.credited_day >= at]")),
    ('a', 'R8 a verdict does not look at refunds that were taken back', 'PAYOUT-152', ("[x.posted_then for x in rs if x.credited_day > at]", "[x.posted_then for x in rs if x.credited_day > at and x.state == 1]")),
    ('a', 'R9 refunded of an ended dispute keeps what it has credited', 'PAYOUT-147', ("max(0, sum(without[d.o]) - d.credited)", "sum(without[d.o])")),
    ('a', 'R10 the room is judged by all that the refund took off', 'PAYOUT-104', ("r.marks & PAID_SINCE or room < off:", "r.marks & PAID_SINCE or room < off + stays:")),
    ('a', 'R11 what stays has no part in the new money', 'PAYOUT-144', ("Piece(r, 0, -r.stays, r.new_part - min(r.new_part, r.refund_amount - r.debit - r.stays), state=1)", "Piece(r, 0, -r.stays, 0, state=1)")),
    ('a', 'R12 the refunds of one day go by their numbers (the rule before)', 'PAYOUT-146', cured.BY_NUMBER),
    ('a', 'R13 the interest that comes with an earlier cycle is not missing on the statement', 'PAY-208', ("self.known(a, k - 1, 'missing') + paid + more)", "self.known(a, k - 1, 'missing') + paid)")),
    ('a', 'R14 a claim is judged again only where the test turned', 'PAY-201', ("if (other or turned) and since <= r and DISPUTED", "if turned and since <= r and DISPUTED")),
    ('a', 'R15 the fee charged again goes to the payment credited last', 'PAY-203', ("first = min(back, key=lambda y: y.credited_cycle)", "first = max(back, key=lambda y: y.credited_cycle)")),
    ('a', 'R16 the running cycle never has its test turned', 'PAY-201', ("turned = z.due_day <= end and", "turned = k < v and z.due_day <= end and")),
    ('a', 'R17 the old part is raised by all that is put on', 'PAY-191', ("+ off - min(r.new_part, off))", "+ off - r.new_part)")),
    ('a', 'R18 the first day of a dispute is the day after the opening', 'DISP-074', ("self.m.opened(self.a))", "self.m.opened(self.a) + 1)")),
    # twelve in what call 43 touched
    ('a', 'N1 of two refunds of one day the later stamp is played first', 'PAYOUT-146', ('e.posted_then, e.refund_s, e.o, e) for e in rs', 'e.posted_then, -e.refund_s, e.o, e) for e in rs')),
    ('a', 'N2 the stamp goes before what was posted', 'PAYOUT-146', ("for at, verdict, posted, _, o, e in plays:", "for at, verdict, posted, _, o, e in sorted(plays, key=lambda x: (x[0], x[1], x[3], x[2], x[4])):")),
    ('a', 'N3 the day of the stamp orders, not its second', 'PAYOUT-146', ('e.posted_then, e.refund_s, e.o, e) for e in rs', 'e.posted_then, e.refund_s // 86400, e.o, e) for e in rs')),
    ('a', 'N4 the disputes of one day are played from the highest slot down', 'PAYOUT-146', ('[(day(d), 1, 0, 0, d.o, d) for d in', '[(day(d), 1, 0, -d.o, d.o, d) for d in')),
    ('a', 'N5 a claim of the day of the payment keeps what it found', 'PAY-201', ('since <= r and DISPUTED', 'since < r and DISPUTED')),
    ('a', 'N6 the payment credited last says from when claims are judged again', 'PAY-201', ('min(y.credited_cycle for y in back), min(y.credited_day for y in back)', 'min(y.credited_cycle for y in back), max(y.credited_day for y in back)')),
    ('a', 'N7 the day on which the payment went back says from when', 'PAY-201', ('min(y.credited_cycle for y in back), min(y.credited_day for y in back)', 'min(y.credited_cycle for y in back), min(y.returned_day for y in back)')),
    ('a', 'N8 an open claim is judged again whenever it was opened', 'PAY-201', ('since <= r and DISPUTED <= e.state', '(since <= r or e.state == DISPUTED) and DISPUTED <= e.state')),
    ('a', 'N9 a claim from before the payment is judged again (the rule before)', 'PAY-201', ('if (other or turned) and since <= r and DISPUTED', 'if (other or turned) and DISPUTED')),
    ('b', 'N10 model B: the refunds of one day go by their numbers (the rule before)', 'PAYOUT-146', ('for then, _, o in sorted((g(o, 32, 4), g(o, 12, 4), o) for o in refunds', 'for then, _, o in sorted((g(o, 32, 4), 0, o) for o in refunds')),
    ('b', 'N11 model B: a claim from before the payment is judged again (the rule before)', 'PAY-201', ('if any(flips[-2:]) and day >= paid_first and e.state', 'if any(flips[-2:]) and e.state')),
    ('b', 'N12 model B: the payment credited last says from when claims are judged again', 'PAY-201', ('paid_first = min(day for *_, day in gone)', 'paid_first = max(day for *_, day in gone)')),
]


def payruns(make, other, R, first, n):
    for s in range(first, first + n):
        par, recs = jp.drawn(s, R)
        a, b = make(par), other(**par)
        for x in recs:
            a.push(x)
            b.push(x)
            if x[22] == 0xFC and bytes(a.t) != bytes(b.t):
                return 'seed %d' % s
    return '-'


def dense(make, other, draw, first, n):
    for s in range(first, first + n):
        rows = draw(s)
        if bytes(rdense.run(rows, lambda **p: make(p)).t) != bytes(rdense.run(rows, other).t):
            return 'seed %d' % s
    return '-'


def page(make):
    ex = jm.ex
    _, sections, example = ex.PAGES['credit-balance-examples.md']
    named = ex.named_by_the_page('credit-balance-examples.md', ex.placed(make))
    for sec in sections():
        try:
            if example(sec, named)[1]:
                return ex.name(sec)
        except Exception as e:
            return ex.name(sec) + ' ' + type(e).__name__
    return '-'


def guard(f, *a):
    try:
        return f(*a)
    except Exception as e:
        return type(e).__name__


lo, hi = (int(sys.argv[1]), int(sys.argv[2])) if len(sys.argv) > 2 else (0, 99)
for which, name, line, *ed in PL[lo:hi]:
    try:
        C = cured.make(*ed, which=which)
    except AssertionError as e:
        print('NOT PLANTED', name, e, flush=True)
        continue
    mk, other = (lambda par, C=C: C(**par)), (joined_b.Model if which == 'a' else joined_a.Model)
    print(' | '.join((name, line, 'rows ' + guard(jm.cases, mk), 'cb ' + guard(page, mk), 'pay14 ' + guard(payruns, mk, other, 14, 4400000, 150), 'pay15 ' + guard(payruns, mk, other, 15, 4401000, 150),
                      'dense ' + guard(dense, mk, other, rdense.draw, 4402000, 250), 'late ' + guard(dense, mk, other, rlate.late, 4403000, 250))), flush=True)
