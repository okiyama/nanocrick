"""The plants that no example and no stream of joined_misread.py shows, on the runs of joined_payouts.py.  usage: silent.py CLONE"""
import sys,collections
sys.dont_write_bytecode=True; sys.path.insert(0,sys.argv[1]+'/gym/card-year/third-model/joined')
import joined_misread as q, joined_payouts as p, joined_b
for l in ('PAYOUT-150','PAYOUT-138','PAY-201','PAY-199','PAY-206'):
    for x in q.A:
        if x[2]!=l: continue
        make=q.planted('A',x[3:]); shown=0; first=None; R=14 if l[3]=='O' else 15
        for s in range(200):
            try: got=p.one(s,R,collections.Counter(),(lambda **k: make(k),joined_b.Model),False)
            except Exception as e: got=(s,type(e).__name__)
            if got: shown+=1; first=first or got
            if shown>2: break
        print(l,x[0],'| runs that show it, until three:',shown,'| first',str(first)[:160],flush=True)
