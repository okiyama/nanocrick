"""fix3.py N DAYS: this copy of v11.py has one more mark. Its accounts against the `open` reading of the model without it (dumped by dump3.py) on the same streams."""
import json, sys; from sameday3 import *
import stated_v11 as sv
def streams(N, D):
    r = random.Random(17)
    for i in range(N):
        s = r.randrange(11, D - 8); e = s + r.randrange(0, 12); f = e + r.randrange(1, 6); g = f + r.randrange(0, 6)
        if g > D - 2: continue
        z = [60000, r.choice((40000, 60000, 80000)), r.choice((60000, 80000)), r.choice((60000, 80000, 100000, 160000))]
        yield case(z, [(A, '5 Jan', '8 Jan', 'withdrawn', z[0]), (U, '10 Jan', mon(s), 'denied', z[1]), (A, mon(s), mon(e), 'withdrawn', z[2]), (A, mon(f), mon(g), 'upheld', z[3])], days=D)
if __name__ == '__main__':
    out = []
    for rows, d, q in streams(int(sys.argv[1]), int(sys.argv[2])):
        m, h = play(q, d, rows, 'open' if sys.argv[3] == 'open' else 'days'); l = m.ledger(0); out.append([l.posted_balance, l.interest_sum, [(m.dispute(0, k).fee_credited, m.dispute(0, k).interest_credited) for k in range(4)]])
    json.dump(out, open(sys.argv[3] + '.json', 'w'))
