import sys; S=sys.argv[1]; sys.path.insert(0, S + '/model')
from yearmodel import *; from hand import P, at, req
import random_v6 as v6, random_year as ry
print('N', P.N)
f = [account_open(P, 0, at(-1), 100000, 15)] + [tick(at(h)) for h in range(9)]
for q in range(16): f += req(q, at(9, q), 100)
f += [checkpoint(at(9, 30), 1), auth_decide(P, 0, 15, at(9, 40), 100, answer=2**32 - 1, merchant=77, mcc=5411)]
y = Year(5, 6, P, 1, ry.PRIOR)
print([str(y.apply(r)) for r in f][-3:], 'mine network_next', y.m.auth(0).network_next)
for n, mk, ep in ry.theirs(sys.argv[2], (5, 6), P, 1):
    x = mk(); [x.push(r) for r in f]; print(n, 'equal' if v6.whole(x) == bytes(y.m.table) else 'DIFFERS')
