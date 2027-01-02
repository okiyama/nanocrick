"""The case of cap43.py with its records on days of their own, one step a day: whether steps within one day are needed.
python3 cap43d.py"""
import rdense
from rdense import *
from cap43 import show, FREE


def spread(x, part, verdict, back, stands=False, never=False):
    d = 24
    rows = [(9, 'ask', lambda k: k.ask(0, 0, 400000), None), (10, 'part', lambda k: k.clear(0, 0, 200000, 0, 1), None),
            (d + 9, 'claim 0', lambda k: k.claim(0, 0, 0, 100000, 1, 0, 0, 3), None), (d + 11, 'claim 1', lambda k: k.claim(0, 1, 0, 100000, 1, 0, 0, 1), None),
            (2 * d + 9, 'refund 0', lambda k: k.refund(0, 0, 0, 50000), 0), (3 * d + 1, 'verdict 0', lambda k: k.verdict(0, 0, 100000, 1), None),
            (4 * d + 9, 'refund 1', lambda k: k.refund(0, 1, 0, x), 1), (part, 'last part', lambda k: k.clear(0, 0, 200000, 1, 0), None),
            (verdict, 'verdict 1', lambda k: k.verdict(0, 1, 100000, 1), None), (back, 'back 1', lambda k: k.take_back(0, 1, x, 2), 1)]
    return [r for r in rows if not (stands and r[1] == 'back 1') and not (never and r[3] == 1)]


if __name__ == '__main__':
    d = 24
    for what, part, verdict, back in (('part, verdict and take-back on the day after the refund', 5 * d + 2, 5 * d + 3, 5 * d + 9),
                                      ('part on the day of the refund, verdict and take-back on the day after', 4 * d + 15, 5 * d + 3, 5 * d + 9),
                                      ('part and verdict on the day of the refund, take-back on the day after', 4 * d + 15, 4 * d + 17, 5 * d + 9),
                                      ('part on the day after the refund, verdict two days after (the take-back of that day comes too late; of the day before it finds the claim open)', 5 * d + 2, 6 * d + 3, 6 * d + 9)):
        print('==', what, '; one step a day')
        for x in (10000,):
            for name, rows in (('taken back', spread(x, part, verdict, back)), ('stands', spread(x, part, verdict, back, stands=True)), ('never comes', spread(x, part, verdict, back, never=True))):
                a = rdense.run(rows, joined_a.Model, sparse=1)
                b = rdense.run(rows, joined_b.Model, sparse=1)
                show(name + (' (A and B differ)' if bytes(a.t) != bytes(b.t) else ''), a)
            show('taken back, what stays without its bound', rdense.run(spread(x, part, verdict, back), FREE, sparse=1))
