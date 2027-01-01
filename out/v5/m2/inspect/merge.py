import subprocess,re,difflib,sys
g=lambda r,f: subprocess.run(['git','show',f'{r}:{f}'],capture_output=True,text=True).stdout.splitlines()
B,A,C,M=['a58113c70c79cda7eff6e4599d411d117d3f5db9','147733df','21c5b716','c72fc972']
files=[l for l in open('../files').read().split()]
from collections import Counter
def delta(x,y):
    a,b=Counter(x),Counter(y); return b-a,a-b
for f in files:
    b,a,c,m=(g(r,f) for r in (B,A,C,M))
    if a==b or c==b: continue
    ap,am=delta(b,c); mp,mm=delta(a,m)
    print('==',f)
    for tag,x in (('c added, not in merge step',ap-mp),('merge step added, not by c',mp-ap),('c removed, not by merge',am-mm),('merge removed, not by c',mm-am)):
        for l,n in x.items(): print('  ',tag,n,l[:260])
def ids(r):
    d={};dup=[]
    for l in g(r,'docs/intent/gym/card-year/proof/proof-specs.md'):
        k=re.match(r'- \[(.)\] \*\*(NC-[A-Z0-9-]+)\*\*(.*)',l)
        if k:
            if k[2] in d: dup.append(k[2])
            d[k[2]]=(k[1],k[3])
    return d,dup
D={r:ids(r) for r in (B,A,C,M,'0076ca87')}
b,a,c,m=(D[r][0] for r in (B,A,C,M))
print({r:(len(x),y) for r,(x,y) in D.items()})
bad=0
for i in set(a)|set(c)|set(b)|set(m):
    for p in (0,1):
        v=[x.get(i,(None,None))[p] for x in (b,a,c,m)]
        want=v[2] if v[1]==v[0] else v[1]
        if v[1]!=v[0] and v[2]!=v[0] and v[1]!=v[2]: print('both changed',i,v)
        if v[3]!=want: print('BAD',i,v); bad+=1
print('bad',bad, 'head==merge', m==D['0076ca87'][0])
print('marked by c only:',sorted(i for i in m if c.get(i,(0,))[0]!=b.get(i,(0,))[0] and a.get(i,(0,))[0]==b.get(i,(0,))[0]))
H=set()
def digs(r):
    o=subprocess.run(['git','grep','-hoE','[0-9a-f]{64}',r,'--','gym','docs','zoo','conformance'],capture_output=True,text=True).stdout.split(); return Counter(o)
dA,dC=digs(A),digs(C)
h=digs('0076ca87')
for r in (A,C): print('digests',r,len(dA if r==A else dC),'gone',[x for x in (dA if r==A else dC) if x not in h])
print('head',len(h),'new vs union',[x for x in h if x not in dA and x not in dC])
t='\n'.join(g('0076ca87','gym/card-year/BREAKS.md')); n=[int(x) for x in re.findall(r'^#+ .*?B-(\d+)',t,re.M)]
print('breaks',n==list(range(1,112)),len(n), g('0076ca87','gym/card-year/BREAKS.md')==g(A,'gym/card-year/BREAKS.md'))
