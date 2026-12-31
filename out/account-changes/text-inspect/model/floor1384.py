# PROOF-1384 measured with the author's generator: `changes` with kinds 69 to 73 six times each, 74 to 79 once each, and swap_messages (5, my own edit from world-design 8.3) six times; 30 mutation draws.
import sys, collections, random; sys.dont_write_bytecode=True
T='/tmp/claude-1000/s/932045526554/scratchpad/insp24.D0Rw'; sys.path.insert(0,T+'/author/gym/card-year/third-model/account-changes')
import changes_world as W, changes_a as A
from changes_a import u
recs,par,_=W.generate(W.changes)
m=A.Model(**par); G0,Q,P0,N=m.G0,m.Q,m.P0,m.N
def acct(r): return u(r,64,4)-1
def msgs(recs):
    # request (two legs) or clearing: (first index, legs, account)
    out=[]; i=0
    while i<len(recs):
        c=u(recs[i],20,2) if recs[i][22]==1 else 0
        if c==2: out.append((i,2,acct(recs[i]))); i+=2
        elif c==4 or c==3: out.append((i,1,acct(recs[i]))); i+=1
        else: i+=1
    return out
print('categories',collections.Counter(u(r,20,2) if r[22]==1 else -r[22] for r in recs))
base=msgs(recs); nxt={}; last={}
for e in base:
    if e[2] in last: nxt[last[e[2]]]=e
    last[e[2]]=e
targets=[e for e in base if e in nxt and u(recs[nxt[e][0]],8,8)>u(recs[e[0]],8,8)]
good=0; lim={}
# which targets of kind 5 alone give the floor's fourth part
def overtaken_free(stream):
    m=A.Model(**par); seen=collections.defaultdict(int); n4=0; by=0
    for r in stream:
        c=u(r,20,2) if r[22]==1 else 0
        if c==2 and u(r,68,4)>=P0 and 0<=acct(r)<m.A:
            a=acct(r); n=(u(r,68,4)-P0)%N; free=m.auth(a).request_limit==65535; did=m.push(r)
            if did=='code 1' and free and n<seen[a]: n4+=1
            if did.startswith('code'): seen[a]=max(seen[a],n+1)
        else: m.push(r)
    return n4,m
def swap(stream,e,f):
    s=list(stream); i,k,_=e; j,l,_=f
    return s[:i]+s[j:j+l]+s[i+k:j]+s[i:i+k]+s[j+l:]
print('targets of kind 5',len(targets),'base overtaken and approved without a limit',overtaken_free(recs)[0])
# windows: both requests in one window, no limit then
m=A.Model(**par); state={}
free=[]; w=0; win={}
for i,r in enumerate(recs):
    if r[22]==0xFC: w+=1
    win[i]=w
    if r[22]==1 and u(r,20,2)==2: free.append((i,m.auth(acct(r)).request_limit==65535))
    m.push(r)
fr=dict(free)
pair=[e for e in targets if e[1]==2 and nxt[e][1]==2 and win[e[0]]==win[nxt[e][0]] and fr.get(e[0])]
print('of these two requests in one window of an account whose limit a change removed',len(pair),flush=True)
rng=random.Random(5); hits=collections.Counter(); R=30
for t in range(R):
    s=list(recs); used=set()
    # change kinds by record identity, each on its own change
    ch=[r for r in recs if r[22]==1 and u(r,20,2)==21]; rng.shuffle(ch)
    for kind,k in [(x,6) for x in range(69,74)]+[(x,1) for x in range(74,80)]:
        done=0
        while done<k and ch:
            r=ch.pop(); 
            if r not in s: continue
            out=W.mutated(s,par,kind,s.index(r),rng.randrange(1000))
            if out is not None: s=out; done+=1
    five=rng.sample(targets,6)
    for e in five:
        a,b=recs[e[0]],recs[nxt[e][0]]
        try: i,j=s.index(a),s.index(b)
        except ValueError: continue
        if j>i: s=swap(s,(i,e[1],0),(j,nxt[e][1],0))
    n4,_=overtaken_free(s)
    m=A.Model(**par); app={}; f1=0; step=0; prev={}
    for r in s:
        m.push(r)
        if r[22]==0xFC:
            step+=1
            for a in range(m.A):
                for j in range(Q):
                    c=m.change(a,j)
                    if c.legs and c.state and (a,j) not in prev: prev[a,j]=(c.state,c.kind,step)
    f1=sum(st==2 and any(b==a and q>j and s2==1 and k2==k and t2<t1 for (b,q),(s2,k2,t2) in prev.items()) for (a,j),(st,k,t1) in prev.items())
    f2=sum(v[0]==3 for v in prev.values()); f3=sum(m.change(a,j).legs==3 for a in range(m.A) for j in range(Q))
    for k,v in (('state 2 behind a higher one of an earlier step',f1),('state 3',f2),('marked',f3),('approval of an overtaken request without a limit',n4)): hits[k]+=v>0; hits['sum '+k]+=v
print(R,'mutation draws; draws in which each part of the floor is met'); [print('  ',k,v) for k,v in hits.items()]
