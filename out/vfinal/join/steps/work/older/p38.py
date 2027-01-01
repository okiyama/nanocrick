import sys; sys.path.insert(0,'.')
import joined_payouts as P, joined_a, joined_b
par,recs=P.drawn(20438,15)
a,b=joined_a.Model(**par),joined_b.Model(**par); s=joined_a.Slot
d=lambda t:round((t-a.START_NS)/P.DAY_NS+1,2)
for x in recs:
    a.push(x); b.push(x); k=int.from_bytes(x[20:22],'little'); t=int.from_bytes(x[8:16],'little')
    if x[22]==0xFC and d(t)>3 and d(t)<27: print('tick',d(t),[(m.__class__.__module__[-1],s(m.t,a.L0,'LEDGER').interest_sum,s(m.t,a.L0,'LEDGER').posted_balance,s(m.t,a.L0,'LEDGER').cycle_purchases) for m in(a,b)], [ {f:getattr(s(a.t,h,'DISPUTE'),f) for f in joined_a.F['DISPUTE'] if getattr(s(a.t,h,'DISPUTE'),f)} for h in range(a.D0,a.D0+3) if any(a.t[64*h:64*h+64])] if d(t)>20 else '')
