import sys; sys.path.insert(0,'.')
import joined_payouts as P, joined_a, joined_b
seed=int(sys.argv[1]); par,recs=P.drawn(seed,15); print({k:v for k,v in par.items() if k in('DAYS','PAYOUT_DAYS','PAYOUT_CYCLES')})
a=joined_a.Model(**par)
d=lambda t:round((t-a.START_NS)/P.DAY_NS+1,2)
def show(m):
    s=joined_a.Slot; l=m.ledger(0); print('L',{f:getattr(l,f) for f in joined_a.F['LEDGER'] if getattr(l,f)})
    for k,lo,hi in (('PAYMENT',a.M0,a.H0),('REFUND',a.Q0,a.D0),('STATEMENT',a.S0,a.P0),('DISPUTE',a.D0,a.Y0)):
        for h in range(lo,hi):
            if any(bytes(m.t[64*h:64*h+64])): print(k[0],h-lo,{f:getattr(s(m.t,h,k),f) for f in joined_a.F[k] if getattr(s(m.t,h,k),f) and not f.endswith(('_ns','_s','merchant'))})
for x in recs:
    a.push(x); k=int.from_bytes(x[20:22],'little'); t=int.from_bytes(x[8:16],'little')
    if x[22]==1 and k!=3: print(d(t),'kind',k,int.from_bytes(x[24:32],'little'),x[64:80].hex())
    if x[22]==0xFC:
        bad=P.broken(a,t//P.DAY_NS-1 if t%P.DAY_NS==0 else None)
        if bad:
            print('tick',d(t),bad); show(a); b=a.book(0); v=a.ledger(0).cycles_closed
            for i in range(v): print(i,'F',b.fee(i),'K',[b.K(i,t) for t in range(i+1,v+1)],'J',b.J(i,i),[b.J(i,t) for t in range(i,v+1)],'Q',[b.Q(i,t) for t in range(i,v+1)],'P',b.paid(i), 'U',[b.U(i,t) for t in range(i,v+1)])
            break
