import random,sys
from harness import *
def U16(b,i): return b[i]|b[i+1]<<8
n5=0;nsw=0;nraise=0;midw=0;multi=0
for seed in range(int(sys.argv[1])):
    g=random.Random(seed); p=P(4,24,2,70); t=p.START_NS-H; ev=[]; cp=0; q=0
    limseen=False; recs=[]
    def add(st,**k):
        global H
        recs.append((t,rec(st,k.pop('seq',len(recs)+1),t,**k)))
    nxt=[0,0]; firstlim=None; adm=[]; pays=[0,0]
    for a in range(2):
        if g.random()<.85: add(1,dom=1+a,cat=1,x=g.choice([3000,20000,10**6]),payload=bytes([g.randint(1,28)]))
    late=g.random()<.7
    for step in range(g.randint(60,220)):
        r=g.random(); a=g.randrange(2)
        if r<.30:
            t=max(t,p.START_NS)+g.choice([H,3*H,D//2,D,D,5*D,20*D]); t=min(t,p.END_NS)
            if t%H: t-=t%H
            if g.random()<.5: t-=t%D
            st=0xFC; add(st)
        elif r<.45:
            cp+=1; add(0xFF,seq=cp); 
            if firstlim is None: adm.append(cp)
        elif r<.50 and (not late or step>40):
            v=g.choice([0,1,1,2,3,5,65535,65536]); tt=t; 
            if t>=p.END_NS: continue
            add(1,dom=1+a,cat=6,x=v)
            if 1<=v<=65535 and firstlim is None: firstlim=len(recs)-1
        elif t>=p.END_NS: continue
        elif r<.80:
            n=nxt[a]; z=g.random()
            if z<.1: n=min(23,n+g.randint(1,18))
            elif z<.25: n=max(0,n-g.randint(1,3))
            if n>23: continue
            nxt[a]=max(nxt[a],n+1); x=g.choice([500,1000,9000])
            for c in ([2,3] if g.random()<.9 else [2]):
                add(1,dom=(1+a if c==2 else p.approval(a,n)),cat=c,x=x,payload=pl(p,a,n,None if g.random()<.95 else 4))
        elif r<.9:
            n=g.randrange(max(1,nxt[a])) if nxt[a]<=24 else 0
            add(1,dom=p.approval(a,n),cat=4,x=g.choice([500,1000]),payload=pl(p,a,n))
        elif r<.95:
            add(1,dom=p.ledger(a),cat=5,x=2000,payload=struct.pack('<IH',1+a,pays[a])); pays[a]+=1
        else:
            if g.random()<.5: add(1,dom=1+a,cat=1,x=10**6,payload=bytes([g.randint(1,28)]))
    cp+=1; add(0xFF,seq=cp)
    if firstlim is None: adm.append(cp)
    T=Run(p,recs)
    assert Run(p,recs,reload_every=True).tab==T.tab
    acc=[o.ENVELOPE.unpack_from(r) for _,r in recs]; dead={i for i,_ in T.dl}
    # switch theorem
    if adm:
        for E in set(g.choice(adm) for _ in range(3)):
            s=Run(p,recs,[(E,3),(None,4)]); nsw+=1
            assert s.tab==T.tab and s.eg==T.eg and s.dl==T.dl,(seed,E)
            midw+= any(T.tab[E][64*(1+a)+16:64*(1+a)+24]!=bytes(8) for a in range(2))
        if len(adm)>=2:
            e1,e2=adm[0],adm[-1]
            if e1<e2:
                mid=[(e1,4),(e2,3),(None,4)]; assert Run(p,recs,mid).tab==T.tab; multi+=1
    if firstlim is None:
        O=Run(P(3,24,2,70),recs); assert O.tab==T.tab and O.dl==T.dl and O.eg==T.eg
    # invariants
    prev=None; k=0
    for i,(tt,r) in enumerate(recs):
        if r[22]!=0xFF or i in dead: continue
        e=acc[i][0]; tb=T.tab[e]
        for a in range(2):
            u=tb[64*(1+a):64*(2+a)]; l=tb[64*(3+a):64*(4+a)]
            rl,cr,ln,wn=U16(u,40),U16(u,42),U16(u,44),U16(u,4)
            assert rl or not any(u[40:48]); assert cr<=rl and cr<=ln<=wn and not any(u[46:48])
            assert (cr==0) or ln
            for n in range(24):
                v=tb[64*p.approval(a,n):64*p.approval(a,n)+64]
                if v[49]==5: n5+=1; assert rl and n<ln and u[0]==1
            base=U16(u,2); lg=int.from_bytes(u[16:24],'little')
            for j in range(16):
                if lg>>4*j&15==5: assert rl and base+j<ln and u[0]==1
            # replay relation
            cc=U16(l,24); m=min(cc,p.C); lastcut=None
            if m:
                z=tb[64*p.statement(a,m-1):64*p.statement(a,m-1)+64]; lastcut=int.from_bytes(z[28:32],'little')
            seen=0; cnt=0; on=False; lastS=0
            for jx in range(i):
                E_=acc[jx]
                if jx in dead: continue
                if E_[4]==0xFC and p.START_NS<=E_[1]<=p.END_NS and E_[1]>lastS:
                    if lastcut is not None and E_[1]//D==lastcut and lastS//D!=lastcut: cnt=0
                    lastS=E_[1]
                elif E_[4]==1 and E_[2]==1+a and E_[3]==6: on=True
                elif E_[4]==1 and E_[2]==1+a and E_[3]==2 and on:
                    n=p.request_of(struct.unpack_from('<I',recs[jx][1],68)[0])[1]
                    if n>=seen: seen=n+1; cnt+=1
            assert ln==seen and cr==min(rl,cnt),(seed,e,a,ln,seen,cr,cnt,rl)
            if prev:
                w=prev[64*(1+a):64*(2+a)]; lw=prev[64*(3+a):64*(4+a)]
                if U16(w,40): assert U16(w,40)==rl
                assert U16(w,44)<=ln
                if U16(lw,24)==cc: assert U16(w,42)<=cr
        prev=tb
    # never reached metamorphic
    if n5>=0 and not any(T.end) is None:
        five=any(tb[64*s+49]==5 for tb in T.tab.values() for s in range(p.first_approval,p.slot_count)) or any(any(int.from_bytes(tb[64*(1+a)+16:64*(1+a)+24],'little')>>4*j&15==5 for j in range(16)) for tb in T.tab.values() for a in range(2))
        if not five:
            rr=[x for i,x in enumerate(recs) if not (acc[i][3]==6 and acc[i][4]==1 and i not in dead)]
            O=Run(P(3,24,2,70),rr); nraise+=1
            for e in [k for k in O.tab if not isinstance(k,tuple)]:
                x=bytearray(T.tab[e]); 
                for a in range(2): x[64*(1+a)+40:64*(1+a)+46]=bytes(6)
                assert bytes(x)==O.tab[e]
            assert [e for _,e in O.eg]==[e for _,e in T.eg]
print('ok; code-5 approvals',n5,'switches',nsw,'mid-window E',midw,'back-forth',multi,'never-reached',nraise)
