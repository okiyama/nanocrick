import sys; sys.path.insert(0, sys.argv[1] + '/model'); sys.argv[1:] = sys.argv[1:]
from yearmodel import *; from hand import P, at, req
import random_v6 as v6, random_year as ry
from cardrules.records import seal as fix
bad = lambda r: r[:30] + bytes([r[30] ^ 1]) + r[31:]
f = [account_open(P, 0, at(-1), 100000, 15)] + [tick(at(h)) for h in range(10)] + req(0, at(9, 30), 100) + [tick(at(10)), checkpoint(at(10), 1)]
cases = {'a rejected late request in the stretch': f + [bad(auth_decide(P, 0, 5, at(10, 5), 100, answer=2**32 - 1, merchant=77, mcc=5411))],
         'a rejected TICK in the stretch': f + [bad(tick(at(11)))]}
for name, recs in cases.items():
    y = Year(5, 6, P, 1, ry.PRIOR); [y.apply(r) for r in recs]; print(name, '| mine: network_next', y.m.auth(0).network_next, 'dead', len(y.m.dead))
    for d in sys.argv[2:]:
        import importlib
        for m in ('change_a', 'change_b', 'standin_a', 'standin_b'): sys.modules.pop(m, None)
        for n, mk, ep in ry.theirs(d, (5, 6), P, 1):
            x = mk(); [x.push(r) for r in recs]; print('   ', d.split('/')[-2], n, 'equal' if v6.whole(x) == bytes(y.m.table) else 'DIFFERS')
