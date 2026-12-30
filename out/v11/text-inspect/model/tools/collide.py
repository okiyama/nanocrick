import subprocess,re
W='/home/julian/Projects/nanocrick'; P=re.compile(r'^- \[(.)\] \*\*(NC-[A-Z0-9-]+)\*\* — (.*)$',re.M)
def load(rev):
    d={}
    for f in subprocess.run(['git','-C',W,'ls-tree','-r','--name-only',rev,'docs/intent/gym/card-year'],capture_output=True,text=True).stdout.split():
        if f.endswith('.md'):
            t=subprocess.run(['git','-C',W,'show',f'{rev}:{f}'],capture_output=True,text=True).stdout
            for m in P.finditer(t): d[m[2]]=m[3]
    return d
T={}
b=load('0b46ff5a'); me=load('78a76198'); mine={i for i in me if i not in b}; ch={i for i in me if i in b and me[i]!=b[i]}
def rng(s):
    g={}
    for i in s: k,n=i.replace('NC-GYM-CARD-','').rsplit('-',1); g.setdefault(k,[]).append(int(n))
    return {k:(min(v),max(v),len(v)) for k,v in sorted(g.items())}
print('v11',rng(mine))
for r in ('c9e66137','57f830b2','5d0c1a30','8acb677e'):
    o=load(r); base=subprocess.run(['git','-C',W,'merge-base',r,'0b46ff5a'],capture_output=True,text=True).stdout.strip(); ob=load(base)
    new={i for i in o if i not in ob}; oc={i for i in o if i in ob and o[i]!=ob[i]}
    print(r,'base',base[:8],'new',rng(new)); print('   same new id',sorted(mine&new)); both=ch&oc; print('   lines both reword',len(both),sorted(x.replace('NC-GYM-CARD-','') for x in both)[:8],'...'); print('   mine new vs their any',sorted(mine&set(o))[:5])
