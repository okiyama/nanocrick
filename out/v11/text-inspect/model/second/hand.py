"""E62 to E69: what I worked by hand from the records alone, before their values were read: balance, grace, running sum, (fee, interest) credited by dispute."""
import stated_v11 as sv
HAND = {'E62': (55640, 1, 778960, {1: (0, 0)}), 'E63': (55640, 1, 778960, {1: (0, 0)}), 'E64': (61580, None, None, {1: (0, 0)}), 'E65': (55640, 1, 778960, {1: (0, 2480)}),
        'E66': (95640, 1, 778960, {2: (0, 0)}), 'E67': (55640, 1, 778960, {2: (0, 0)}), 'E68': (70000, None, None, {3: (0, 0), 4: (1500, 0)}), 'E69': (55640, 1, 1001520, {1: (0, 0), 2: (0, 3720)})}
ex = dict(sv.examples(open(sv.FILE).read()))
for k, (bal, g, q, d) in HAND.items():
    m, _ = sv.run(k, ex[k]); l = m.ledger(0); got = (l.posted_balance, l.grace, l.interest_sum, {i: (m.dispute(0, i).fee_credited, m.dispute(0, i).interest_credited) for i in d})
    n, bad = sv.compare(k, ex[k], *sv.run(k, ex[k])); print(k, 'hand', (bal, g, q, d), 'model', got, 'same' if all(a is None or a == b for a, b in zip((bal, g, q, d), got)) else 'DIFFERS', '| text against model', bad)
