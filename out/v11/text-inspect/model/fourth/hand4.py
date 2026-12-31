"""E92 to E94 worked by hand from the records, before their values were read: balance, running sum, {claim: (fee, interest) back}, turns, besides, {withdrawn claim: day}."""
import stated_v11 as sv
HAND = {'E92': (55640, 1001520, {3: (0, 1960)}, [1, 2, 3, 4], [0, 0, 2, 0], {0: 7, 2: 26}), 'E93': (65520, 1179360, {1: (0, 0)}, [1, 2], [0, 0], {0: 9}), 'E94': (119360, 2148480, {1: (0, 0)}, [1, 2], [0, 0], {0: 33})}
if __name__ == '__main__':
    ex = dict(sv.examples(open(sv.FILE).read()))
    for k, h in HAND.items():
        m, at = sv.run(k, ex[k]); l = m.ledger(0); D = [m.dispute(0, i) for i in range(len(h[3]))]
        got = (l.posted_balance, l.interest_sum, {i: (D[i].fee_credited, D[i].interest_credited) for i in h[2]}, [d.turn for d in D], [d.beside for d in D], {i: D[i].credited_on for i in h[5]})
        print(k, 'hand', h, 'same' if h == got else ('DIFFERS', got), '| text against model', sv.compare(k, ex[k], m, at)[1])
