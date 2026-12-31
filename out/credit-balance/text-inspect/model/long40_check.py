"""The six rule lines among the 40, held against my model at version 14: SETTLE-055 played; SETTLE-017, -032, -039, -093 and AUTH-057 as predicates over the author's
vectors of version 14.   python3 long40_check.py VECTORS.json"""
import sys,json,struct,collections; sys.dont_write_bytecode=True
from hard14 import *
p=P(A=2,DAYS=31,N=4,I=4); Z=(21915-21184)*DAY_NS  # the line's stream
def play(R):
    m=Model(R,p); S0=p.START_DAY*DAY_NS; m.apply(account_open(p,0,S0-H,50000,1)); m.apply(tick(S0)); m.apply(checkpoint(S0,1)); s7,s8=(p.approval(0,0),p.approval(0,1)); assert (s7,s8)==(7,8),(s7,s8)
    for h in range(1,17):
        lo=S0+(h-1)*H
        if h==10:
            for n,x,mi in ((0,30000,30),(1,25000,40)): m.apply(auth_decide(p,0,n,lo+mi*60*10**9,x)); m.apply(auth_record(p,0,n,lo+mi*60*10**9,x))
        if h==16: m.apply(part(p,0,0,lo+15*60*10**9,30000))
        m.apply(tick(S0+h*H))
    q=m.approval(0,0); l=m.ledger(0); s=m.auth(0)
    return q.state,q.response,q.flags,q.hold,q.posted,q.settled_s,l.posted_balance,l.confirmed_holds,l.cycle_purchases,l.cycle_purchase_count,s.open_to_buy
for R in (1,7,14): print('SETTLE-055 at',R,play(R))
c=collections.Counter(); bad=collections.Counter()
for v in json.load(open(sys.argv[1]))['vectors']:
    d=v['params']
    if d['R']!=14: continue
    pp=Params(d['A'],d['START_DAY'],d['DAYS'],d['N'],d['I'],d['RUN_TAG'],d['LATE_FEE_FIRST'],d['LATE_FEE_REPEAT'],d['HOLD_DAYS'],d.get('F',0),d.get('PAYOUT_DAYS',5),d.get('PAYOUT_CYCLES',6)); m=Model(14,pp); hi={}; seen={}; wait=collections.Counter()
    for h in v['records']:
        b=bytes.fromhex(h).ljust(128,b'\0'); cat=struct.unpack_from('<H',b,20)[0]; S=struct.unpack_from('<Q',b,8)[0]; t=bytes(m.table); w0=(m.world.windows_settled,m.world.recon_breaks)
        def at(sl,o,f): return struct.unpack_from('<'+f,t,sl*64+o)[0]
        o=m.apply(b)
        if o=='accepted' and cat==5 and b[22]==1:
            sl=struct.unpack_from('<I',b,16)[0]; sl=[a for a in range(pp.A) if pp.ledger(a)==sl][0] if hasattr(pp,'ledger') else sl-1-pp.A; n=struct.unpack_from('<H',b,68)[0]; x=struct.unpack_from('<Q',b,24)[0]
            L=1+pp.A+sl; six0=int.from_bytes(t[L*64+32:L*64+38],'little')>>43; nx0=at(L,38,'H'); six1=int.from_bytes(m.table[L*64+32:L*64+38],'little')>>43; nx1=struct.unpack_from('<H',m.table,L*64+38)[0]
            if sl in hi and 1<=hi[sl]-n<=5 and n not in seen[sl]:
                c['AUTH-057']+=1; bad['AUTH-057']+= (six1,nx1)!=(six0&~(1<<nx0-2-n),nx0)
            if n in seen.get(sl,()) or (sl in hi and hi[sl]-n>5): c['repeated or too old']+=1; x=0      # credits nothing, by AUTH-055
            wait[sl]+=x; hi[sl]=max(hi.get(sl,-1),n); seen.setdefault(sl,set()).add(n)
        if m.world.windows_settled!=w0[0]:
            br=0
            for a in range(pp.A):
                s=1+a; B=at(s,2,'H'); log=at(s,16,'Q'); T=sum(at(pp.approval(a,B+i),4,'I') for i in range(16) if B+i<pp.N and log>>4*i&15==1 and t[pp.approval(a,B+i)*64]&1); br+=T!=at(s,28,'I')
                L=1+pp.A+a; k=int.from_bytes(t[L*64+32:L*64+38],'little')&(1<<43)-1; c['SETTLE-093']+=wait[a]>0; bad['SETTLE-093']+=k!=wait[a]; wait[a]=0
                for n in range(pp.N):
                    q=pp.approval(a,n)
                    if t[q*64]&2 and at(q,56,'I')==0:
                        c['SETTLE-032']+=1; bad['SETTLE-032']+=struct.unpack_from('<I',m.table,q*64+56)[0]!=at(q,16,'I')
                        st=t[q*64+48]
                        if st==0 and t[q*64]&1: i=n-B; st={1:1,0:0}.get((log>>4*i&15) if 0<=i<16 else 0,3)
                        if st==1 and at(q,16,'I')>at(q,4,'I'): c['SETTLE-039']+=1; bad['SETTLE-039']+=m.table[q*64+50]!=2
            c['SETTLE-017']+=1; bad['SETTLE-017']+=m.world.recon_breaks!=w0[1]+br; c['SETTLE-017 with a break']+=br>0
print('tested',dict(c)); print('failed',{k:v for k,v in bad.items() if v})
