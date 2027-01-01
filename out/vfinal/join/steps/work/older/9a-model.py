# One account, abstract. Table rules REFUND-084..089 against the count of "The recount with refunds", written apart.
import random,sys
H=24; RATE=3650
def due(cut): return cut+22          # cycle: closing days 0,31,62,.. ; cut_day = day after the step's last... 
CLOSE=[0,31,62,93]
def run(steps,parts,refs,pays,opened=0,v_model=False):
    """steps: ascending S in hours. parts (hour,appr,amt); refs (hour,appr or None,amt); pays (hour,amt)."""
    bal=cp=cpay=0; g=0; s=0; v=0; st=[]; posted={}; lc={}; lcp={}; rs=[]; p=0
    for S in steps:
        inw=lambda t: p<=t<S
        fresh={}
        for t,a,x in parts:
            if inw(t): fresh[a]=fresh.get(a,0)+x
        for a,x in fresh.items():
            posted[a]=posted.get(a,0)+x; bal+=x; cp+=x
            if lc.get(a)==v: lcp[a]+=x
            else: lcp[a]=x; lc[a]=v
        for t,x in pays:
            if inw(t): bal-=x; cpay+=x
        for t,a,x in refs:
            if inw(t):
                new=0
                if a is not None:
                    L=lcp[a] if lc.get(a)==v else 0; e=posted.get(a,0)-L
                    T=sum(r[2] for r in rs if r[1]==a); Tn=sum(r[3] for r in rs if r[1]==a and r[4]==v)
                    new=max(0,min(L-Tn,x-max(0,e-(T-Tn))))
                rs.append((t,a,x,new,v)); bal-=x
        v0=v
        for d in range(p//H,S//H):
            vv=v if v_model else v0
            u=0 if S==(d+1)*H else sum(min(x,lcp[a]-sum(r[3] for r in rs if r[1]==a and r[4]==vv)) for a,x in fresh.items())
            n=sum(r[3] for r in rs if r[4]==v)
            s+=max(0,(bal-u) if g else (cp-n-u))
            if v and st[-1]['due']==d:
                z=st[-1]; l=max(0,z['nb']-sum(r[2]-r[3] for r in rs if r[4]==v))
                if l>cpay:
                    if not g&1: s+=(l-cpay)*(z['due']+1-z['cut'])
                    g|=2
            if d in CLOSE:
                q=s if g else 0; i=q*RATE//3650000; bal+=i
                cut=S//H if S//H>d else d+1
                st.append(dict(nb=bal,cl=d,cut=cut,due=due(cut),q=q,i=i,step=S)); s=0; g=1 if g&2 else 0; cp=cpay=0; v+=1
        p=S
    return st,s,p
def recount(steps,parts,refs,pays,st,last):
    prev={}; q=0
    for S in steps: prev[S]=q; q=S
    first=lambda t: next((S for S in steps if S>t),None)
    cyc=lambda S: sum(1 for z in st if z['step']<S)
    cr=[]                                                    # counted refunds
    for t,a,x in refs:
        S=first(t)
        if S is None: continue
        c=cyc(S); new=0
        if a is not None:
            L=sum(y for w,b,y in parts if b==a and first(w) and cyc(first(w))==c and first(w)<=S)
            e=sum(y for w,b,y in parts if b==a and first(w) and cyc(first(w))<c)
            T=sum(r['x'] for r in cr if r['a']==a); Tn=sum(r['n'] for r in cr if r['a']==a and r['c']==c)
            new=max(0,min(L-Tn,x-max(0,e-(T-Tn))))
        cr.append(dict(a=a,x=x,n=new,c=c,S=S,d=prev[S]//H))
    owed=[]                                                  # (day, amount, step)
    for S in steps:
        c=cyc(S)
        for a in {b for w,b,y in parts if first(w)==S}:
            x=sum(y for w,b,y in parts if b==a and first(w)==S)
            L=sum(y for w,b,y in parts if b==a and first(w) and first(w)<=S and cyc(first(w))==c)
            Hh=sum(r['n'] for r in cr if r['a']==a and r['c']==c and r['S']<=S)
            y=max(0,Hh-(L-x)); owed+=[(prev[S]//H,y,S),((S-1)//H,x-y,S)]
    pay=[(prev[first(t)]//H,x,first(t)) for t,x in pays if first(t)]
    def G(d): return max(0,sum(x for e,x,_ in owed if e<=d)+sum(z['i'] for z in st if d>=z['cl']+1)-sum(x for e,x,_ in pay if e<=d)-sum(r['x'] for r in cr if r['d']<=d))
    out=[]; lost=False
    for c in range(len(st)+1):
        z=st[c-1] if c else None; cutS=z['step'] if z else -1
        days=range(z['cl']+1 if z else 0,(st[c]['cl'] if c<len(st) else last//H-1)+1)
        B=lambda d: max(0,sum(x for e,x,S in owed if e<=d and S>cutS)-sum(r['n'] for r in cr if r['S']>cutS and r['d']<=d))
        now=False
        if z and len(days) and z['due']<=days[-1]:
            K=sum(x for e,x,S in pay if S>cutS and e<=z['due'])
            l=max(0,z['nb']-sum(r['x']-r['n'] for r in cr if r['S']>cutS and r['d']<=z['due'])); now=l>K
        if lost: Q=sum(map(G,days))
        elif now: Q=(z['due']+1-z['cut'])*(l-K)+sum(B(d) for d in days if d<=z['due'])+sum(G(d) for d in days if d>z['due'])
        else: Q=0 if c<len(st) else sum(map(B,days))
        out.append(Q); lost=now
    return out
def check(n):
    bad=ndiff=late=0
    for k in range(n):
        R=random.Random(k); end=100
        steps=[h for h in range(1,end*H) if R.random()<(0.25 if k%2 else .03) or (h%H==0 and R.random()<(.9 if k%2 else .3))]
        A=lambda: R.randrange(5)
        parts=sorted((R.randrange(end*H),A(),R.randrange(1,50)*1000) for _ in range(R.randrange(1,12)))
        refs=[(R.randrange(end*H),R.choice([None]+[A()]*5),R.randrange(1,50)*1000) for _ in range(R.randrange(0,8))]
        refs+=[(min(t+R.randrange(0,20),end*H-1),a,x) for t,a,x in parts if R.random()<.3]; refs.sort(key=lambda r:r[0])
        pays=sorted((R.randrange(end*H),R.randrange(1,40)*1000) for _ in range(R.randrange(0,5)))
        st,s,last=run(steps,parts,refs,pays)
        got=[z['q'] for z in st]+[s]
        if got!=recount(steps,parts,refs,pays,st,last): bad+=1; print('differs',k,got,recount(steps,parts,refs,pays,st,last)) if bad<4 else 0
        st2,s2,_=run(steps,parts,refs,pays,v_model=True); ndiff+=[z['q'] for z in st2]+[s2]!=got
    print(n,'streams,',bad,'where the recount differs from the table;',ndiff,'where u of the open cycle (as refunds_interest.py reads it) gives another sum')
if __name__=='__main__': check(int(sys.argv[1]))
