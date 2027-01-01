import re,subprocess,collections
W='/home/julian/Projects/nanocrick-v7-text'; D='docs/intent/gym/card-year'; B='c73a4fde'; S='11759274'; V='8836746e'
g=lambda *a: subprocess.run(['git','-C',W,*a],capture_output=True,text=True,check=True).stdout
L=re.compile(r'^- \[(.)\] \*\*(NC-[A-Z-]+-\d+)\*\* — (.*)$',re.M)
def tab(r):
    t={}; docs={}
    for p in g('ls-tree','-r','--name-only',r,D).split():
        if p.endswith('.md'):
            s=g('show',f'{r}:{p}'); docs[p]=s
            for m,i,w in L.findall(s): t[i]=(m,w,p)
    return t,docs
b,bd=tab(B); s,sd=tab(S); v,vd=tab(V)
def rng(ids):
    d=collections.defaultdict(list)
    for i in ids:
        a,n=i.rsplit('-',1); d[a.replace('NC-GYM-CARD-','')].append(int(n))
    out={}
    for a,n in d.items():
        n.sort(); r=[]; 
        for x in n:
            if r and x==r[-1][1]+1: r[-1][1]=x
            else: r.append([x,x])
        out[a]=(len(n),' '.join(f'{x}-{y}' if x!=y else str(x) for x,y in r))
    return out
if __name__=='__main__':
    ns={i for i in s if i not in b}; nv={i for i in v if i not in b}
    print('base',len(b),'v6',len(s),'new',len(ns),'v7',len(v),'new',len(nv),'lost',[i for i in b if i not in s],[i for i in b if i not in v])
    print('v6 new',rng(ns)); print('v7 new',rng(nv)); print('shared',len(ns&nv),rng(ns&nv))
    cs={i for i in b if i in s and s[i][1]!=b[i][1]}; cv={i for i in b if v[i][1]!=b[i][1]}
    print('changed v6',len(cs),'v7',len(cv),'both',len(cs&cv),rng(cs&cv))
    top=collections.defaultdict(int)
    for t in (b,s):
        for i in t: a,n=i.rsplit('-',1); top[a]=max(top[a],int(n))
    print({k.replace('NC-GYM-CARD-',''):x for k,x in top.items()})
