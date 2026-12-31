"""E78 to E91: worked by hand from the records alone, before their values were read: balance, running sum, (fee, interest) credited by dispute."""
import stated_v11 as sv
HAND = {'E78': (55640, 1001520, {2: (0, 2480)}), 'E79': (119360, 2148480, {2: (0, 0)}), 'E80': (55640, 778960, {2: (0, 0)}), 'E81': (55640, 778960, {2: (0, 3080)}), 'E82': (62541, 250164, {2: (0, 8016)}),
        'E83': (158025, None, {0: (0, 0)}), 'E84': (55640, 834600, {1: (0, 0), 2: (0, 0)}), 'E85': (158120, 2666160, {3: (0, 0)}), 'E86': (55640, 778960, {0: (0, 0), 2: (0, 0)}), 'E87': (155640, 612040, {1: (0, 0)}),
        'E88': (60000, None, {2: (0, 0), 3: (1500, 0)}), 'E89': (55640, 500760, {1: (0, 0)}), 'E90': (0, 0, {0: (2500, 3140)}), 'E91': (55640, 778960, {3: (0, 2480)})}
ex = dict(sv.examples(open(sv.FILE).read()))
for k, (bal, q, d) in HAND.items():
    m, at = sv.run(k, ex[k]); l = m.ledger(0); got = (l.posted_balance, l.interest_sum, {i: (m.dispute(0, i).fee_credited, m.dispute(0, i).interest_credited) for i in d})
    n, bad = sv.compare(k, ex[k], m, at); print(k, 'hand', (bal, q, d), 'model', got, 'same' if all(a is None or a == b for a, b in zip((bal, q, d), got)) else 'DIFFERS', '| text against model', bad)
