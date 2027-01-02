"""Misreadings of version 19 of the reader's own, each in a copy of model A; which check notices.   JOINED=<folder joined> python3 plants19.py [FIRST LAST]"""
import os, sys, random
sys.path.insert(0, os.environ['JOINED'])
import joined_misread as jm, joined_b, joined_a, joined_acquirers as ja
import stays, hand19, joined_cases as jc
OWE, BACK = 'self.owe(a, self.R >= 19 and self.bank_of(r.merchant), -x)', 'self.owe(a, self.R >= 19 and self.bank_of(r.merchant), r.refund_amount)'
BUY = 'self.bank_of(self.at(r.approval_slot).merchant if r.approval_slot and self.at(r.approval_slot).legs & 1 else r.merchant)'
ROUTE = 'f.routed, f.late = u(r, 78, 2) == 1 + a % self.I and self.right_bank(r), R >= 6 and u(r, 80, 4) > self.STANDIN_TIMER_MS'
P = [
 ('P1 a repeat from the wrong bank sets the mark', 19, 'ACQUIRER-028', ('        if not s.legs & 1:                                  # a take-back may have come first', '        s.wrong_bank |= bool(s.legs & 1 and not self.right_bank(r))\n        if not s.legs & 1:                                  # a take-back may have come first')),
 ('P2 the unassigned bank is named, and the last acquirer booked', 19, 'ACQUIRER-035', ('(self.party(self.I + bank - 1), d))', '(self.party(self.I + min(bank, self.Q) - 1), d))')),
 ('P3 one issuer owes for all', 19, 'ACQUIRER-034', ('((self.party(a % self.I), -d)', '((self.party(0), -d)')),
 ('P4 last_day is the day of the TICK', 19, 'ACQUIRER-040', ('p.last_net, p.day_net, p.last_day = p.day_net, 0, self.last - 1', 'p.last_net, p.day_net, p.last_day = p.day_net, 0, self.last')),
 ('P5 a quiet day leaves last_net', 19, 'ACQUIRER-040', ('p.last_net, p.day_net, p.last_day = p.day_net, 0, self.last - 1', 'p.last_net, p.day_net, p.last_day = p.day_net or p.last_net, 0, self.last - 1')),
 ('P6 a refund is booked to the bank of its purchase', 19, 'ACQUIRER-037', (OWE, 'self.owe(a, self.R >= 19 and %s, -x)' % BUY)),
 ('P7 a take-back is booked to the bank of the purchase', 19, 'ACQUIRER-062', (BACK, 'self.owe(a, self.R >= 19 and %s, r.refund_amount)' % BUY)),
 ('P8 a take-back takes the mark away', 19, 'ACQUIRER-062', (BACK, BACK + '; r.wrong_bank = 0')),
 ('P9 a take-back books what the cardholder gives back', 19, 'ACQUIRER-061', (BACK, 'self.owe(a, self.R >= 19 and self.bank_of(r.merchant), off)')),
 ('P10 the bank is kept in one byte', 19, 'ACQUIRER-020', ('s.acquirer = self.bank_of(s.merchant) if', 's.acquirer = (self.bank_of(s.merchant) - 1) % 256 + 1 if')),
 ('P11 the bank in the record is read as one byte', 19, 'ACQUIRER-009', ('u(r, 100, 2) == self.bank_of', 'u(r, 100, 1) == self.bank_of')),
 ('P12 a request from the wrong bank uses no place of the request limit', 19, 'ACQUIRER-023', ('f.within = self.limit_test(s, n)', 'f.within = not self.right_bank(r) or self.limit_test(s, n)')),
 ('P13 the network answers a late request whatever its bank', 19, 'ACQUIRER-024', (ROUTE, 'f.late = R >= 6 and u(r, 80, 4) > self.STANDIN_TIMER_MS; f.routed = u(r, 78, 2) == 1 + a % self.I and (f.late or self.right_bank(r))')),
 ('P14 a claimed request from the wrong bank uses points', 20, 'ACQUIRER-024, ENTRY-013', ('f.limited = asked and not f.late and claimed\n        if f.limited:', 'f.limited = asked and not f.late and claimed\n        if f.limited or claimed and not f.late and not self.right_bank(r):')),
 ('P15 an AUTH_RECORD from the wrong bank is a dead letter', 19, 'ACQUIRER-026', ('        free = BANK if', '        if k == 3 and not self.right_bank(r): return False\n        free = BANK if')),
 ('P16 a request from the wrong bank leaves its number free', 19, 'ACQUIRER-024', ('        if R >= 6:\n            s.network_next = max(s.network_next, n + 1)\n        if i >= 16:', '        if R >= 6 and self.right_bank(r):\n            s.network_next = max(s.network_next, n + 1)\n        if i >= 16:')),
 ('P17 a take-back of a marked refund moves no position', 19, 'ACQUIRER-062', (BACK, 'r.wrong_bank or ' + BACK)),
 ('P18 below 19 the bank bytes are let through', 19, 'ACQUIRER-008', ('free = BANK if self.R >= 19 and', 'free = BANK if')),
]


def first_stay(make):
    for seed in range(900_000, 900_060):
        par, recs = stays.drawn(seed); a, b = make(par), joined_b.Model(**par)
        for r in recs:
            try: a.push(r)
            except Exception as e: return '%d (%s)' % (seed, type(e).__name__)
            b.push(r)
            if a.t != b.t: return str(seed)
    return '-'


def hand(make):
    return next((n.split()[0] for n, c in hand19.CASES.items() if jc.play(make, c)[1]), '-')


if __name__ == '__main__':
    if sys.argv[1:] == ['hand']:
        for p in P: print(p[0], '|', ' '.join(n.split()[0] for n, c in hand19.CASES.items() if jc.play(jm.planted('A', p[3:]), c)[1]) or '-', flush=True)
        sys.exit()
    lo, hi = map(int, sys.argv[1:3]) if sys.argv[1:] else (0, 99)
    for p in P: jm.planted('A', p[3:])
    streams = jm.Streams(joined_b)
    print('misreading | line | example | joined case | folder stream | joined stream | stays.py | hand19', flush=True)
    for name, v, line, *ed in P[lo:hi]:
        make = jm.planted('A', ed)
        v = min(v, 17) if name.startswith('P18') else v
        print(' | '.join((name, line, jm.examples(make, v), jm.cases(make), streams.first(make, 'folder', v), streams.first(make, 'joined', v), first_stay(make), hand(make))), flush=True)
