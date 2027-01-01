import sys
sys.path.insert(0,'.')
import joined_check as c, joined_a, collections
gen,lane,_=c.FOLDERS['entry-limits']; K=collections.Counter()
for seed in range(100):
    par,recs=gen(seed); a=joined_a.Model(**c.parameters(par)); l=lane.Model(**par); first=None
    for i,r in enumerate(map(bytes,recs)):
        x,y=len(a.egress),len(l.egress); 
        b0=bytes(a.t),l.table(); a.push(r); l.push(r)
        if first is None and len(a.egress)-x!=len(l.egress)-y or first is None and any(a.slot(h)[16:24]!=l.table()[64*h+16:64*h+24] for h in range(1,1+a.A)):
            h=int.from_bytes(r[16:20],'little'); first=1
            print(seed,par['R'],i,'kind',r[20],'late',int.from_bytes(r[80:84],'little')>par['STANDIN_TIMER_MS'],'log',a.slot(h)[16:24][::-1].hex(),l.table()[64*h+16:64*h+24][::-1].hex(),'before: joined block',b0[0][64*h+38]>>5,'count',b0[0][64*h+38]&31,'lane count',b0[1][64*h+38], 'limit',par.get('STANDIN_DAY_COUNT'),a.p if hasattr(a,'p') else '', 'sum', int.from_bytes(b0[0][64*h+32:64*h+36],'little'),int.from_bytes(b0[1][64*h+32:64*h+36],'little'),par.get('STANDIN_DAY_SUM'),int.from_bytes(r[24:32],'little'))
