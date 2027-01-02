"""Call 45: the fee runs that the draw calls wrong: was a fee charged again, which late fees each side bears, and when the tables part.
python3 fees45.py R SEED...   (draw ret, fee 3000; JOINED a tree at 5cd61a91; through light.sh)"""
import sys
import d45
import m45

R = int(sys.argv[1])
for seed in map(int, sys.argv[2:]):
    par, recs, told, out = d45.one('ret', seed, R, 3000, ['R4.G.F'])
    j = out['R4.G.F']
    a = j['a']
    gone = [y for _, y in a.places(0) if y.state == 2]
    S = par['START_DAY']
    print('seed', seed, j['kind'], j['cents'], 'first apart', j['first'], '| fee charged again:', j['again'],
          '| returned (credited, returned, fee_charged, marks):', [(y.credited_day - S + 1, y.returned_day - S + 1, y.fee_charged, y.marks) for y in gone],
          '| due days:', [a.statement(0, k).due_day - S + 1 for k in range(a.ledger(0).cycles_closed)],
          '| disputes (opened, credited_on, state):', [(d.opened_on + 1, d.credited_on + 1, d.state) for d in a.disputes(0) if d.state], flush=True)
