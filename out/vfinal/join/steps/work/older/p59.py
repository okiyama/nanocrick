import sys; sys.path.insert(0,'.')
import joined_payouts as P, joined_a, joined_b
seed=int(sys.argv[1]); par,recs=P.drawn(seed,15); print({k:v for k,v in par.items() if k in('DAYS','PAYOUT_DAYS','PAYOUT_CYCLES')})
a,b=joined_a.Model(**par),joined_b.Model(**par)
d=lambda t:round((t-a.START_NS)/P.DAY_NS+1,2)
for x in recs:
    a.push(x); b.push(x); k=int.from_bytes(x[20:22],'little'); t=int.from_bytes(x[8:16],'little')
    if x[22]==1: print(d(t),'kind',k,'slot',a.kind(int.from_bytes(x[16:20],'little')),int.from_bytes(x[24:32],'little'),x[64:80].hex())
    if bytes(a.t)!=bytes(b.t):
        print('tick',d(t))
        for m in(a,b):
            s=joined_a.Slot
            l=s(m.t,a.L0,'LEDGER'); print({f:getattr(l,f) for f in joined_a.F['LEDGER']})
            for h in range(a.M0,a.H0):
                y=s(m.t,h,'PAYMENT')
                if any(bytes(m.t[64*h:64*h+64])): print(h-a.M0,{f:getattr(y,f) for f in joined_a.F['PAYMENT'] if getattr(y,f)})
            for h in range(a.Q0,a.D0):
                y=s(m.t,h,'REFUND')
                if any(bytes(m.t[64*h:64*h+64])): print('R',{f:getattr(y,f) for f in joined_a.F['REFUND'] if getattr(y,f)})
            for h in range(a.S0,a.P0):
                y=s(m.t,h,'STATEMENT')
                if any(bytes(m.t[64*h:64*h+64])): print('S',{f:getattr(y,f) for f in joined_a.F['STATEMENT'] if getattr(y,f)})
        break
