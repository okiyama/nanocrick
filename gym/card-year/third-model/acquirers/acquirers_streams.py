"""Seeded random record streams for rules version 19.  make(seed) -> (params, records), regular(seed) -> (params, records)

Both take a stream of version 9 (../refunds/refunds_streams.py), give each approval a merchant and each record a bank.
make, by the last digit of the seed:
0     a version below 19, where a bank's number is a byte that has to be zero;
1     every record through its merchant's own bank, over a hostile stream of version 9;
2-9   besides, records astray: a wrong bank on any of the five kinds, alone or before, after and between the right ones; a charge
      that names another merchant, through that merchant's bank; an AUTH_RECORD that comes late or never; a refund that names
      another merchant than its purchase did; the numbers 0, Q + 1 and 65,535;
8     with 700 banks, and as a wrong number also the right one with bit 8 turned over.
regular: version 9's regular stream, every record through its merchant's own bank."""
import os
import random
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'refunds'))
import refunds_streams as nine
from acquirers_a import AT, crc, u, via

KINDS = 2, 3, 4, 8, 11


def carries(r):
    """A record of a kind that has a bank's number, whole enough to be given one."""
    return r[22] == 1 and u(r, 20, 2) in KINDS and r[44] & 1 and u(r, 40, 4) == crc(r) and not any(r[AT:AT + 2])


def purchase(r):
    """The approval that a record is about, 0 when none."""
    return u(r, 68, 4)


def dress(rng, recs, Q, stray=0.0, far=False):
    shop, out, later = {}, [], []
    few = rng.random() < .5                                 # few merchants, so that banks repeat
    pick = lambda: rng.randrange(6) if few else rng.randrange(2**32)
    quiet = {h for h in {purchase(r) for r in recs if carries(r)} if rng.random() < stray / 2}      # AUTH_RECORD late or never
    for r in recs:
        while later and rng.random() < .2:
            out.append(later.pop(0))
        if not carries(r):
            out.append(r)
            continue
        kind, app = u(r, 20, 2), purchase(r)
        m = shop.setdefault(app, pick()) if app else pick()
        right = via(r, Q=Q, merchant=m)
        if rng.random() >= stray:
            if kind == 3 and app in quiet:
                if rng.random() < .6:
                    later.append(right)
                continue
            out.append(right)
            continue
        wrong = via(r, bank=rng.choice([0, Q + 1, 65_535, 1 + (m + 1) % Q, 1 + (m + 1) % Q, (1 + m % Q) ^ 256 if far else 1 + (m + 2) % Q]), Q=Q, merchant=m)
        other = via(r, Q=Q, merchant=(m + rng.choice((1, 1, 2, Q))) % 2**32)
        k = rng.random()
        if k < .25:
            out.append(wrong)
        elif k < .5:
            out += [wrong, right]
        elif k < .6:
            out += [right, wrong]
        elif k < .7:
            out.append(wrong)
            later.append(right)
        elif k < .85:
            out.append(other)
        else:
            out += [other, right]
    return out[:-1] + later + out[-1:] if out and out[-1][22] == 0xFE else out + later


def make(seed):
    rng = random.Random(29 * 10**9 + seed)
    k = seed % 10
    par, recs = nine.make(10 * rng.randrange(10**6) + (0 if k == 0 else rng.randrange(1, 10)))
    Q = rng.choice((1, 2, 3, 3, 3, 5, 200))
    if k == 0:
        if rng.random() < .5:
            par['R'] = 9
            par.setdefault('F', 2)
        if rng.random() < .5:
            par['Q'] = Q
        return par, dress(rng, recs, Q) if rng.random() < .7 else recs
    Q = 700 if k == 8 else Q
    return dict(par, R=19, Q=Q), dress(rng, recs, Q, 0.0 if k == 1 else rng.choice((.05, .15, .3)), k == 8)


def regular(seed):
    rng = random.Random(31 * 10**9 + seed)
    par, recs = nine.regular(seed)
    Q = rng.choice((1, 2, 3, 3, 5))
    return dict(par, R=19, Q=Q), dress(rng, recs, Q)
