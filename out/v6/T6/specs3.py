"""specs3.py: the requirement lines of base c73a4fde, cc/v5 e09a6038 and cc/line 6a00c67e, by id (imported by the others; run: prints the classes)."""
import re, subprocess, collections, json
REPO='/home/julian/projects/nanocrick'; B,V5,LN='c73a4fde','e09a6038','6a00c67e3d0ac0c01ee657cd36f3c8611a3b035a'
D='docs/intent/gym/card-year/'; P='NC-GYM-CARD-'
L=re.compile(r'^- \[(.)\] \*\*(NC-GYM-CARD-[A-Z0-9-]+)\*\* — (.*)$')
git=lambda *a: subprocess.run(['git','-C',REPO,*a],capture_output=True,text=True,check=True).stdout
def tree(r): return {f:git('show',f'{r}:{f}') for f in git('ls-tree','-r','--name-only',r,'--',D).split() if f.endswith('-specs.md')}
def ids(t):
    out={}
    for f,s in t.items():
        for m in map(L.match,s.split('\n')):
            if m: assert m[2] not in out,m[2]; out[m[2]]=(m[1],m[3],f)
    return out
def load():
    ts=[tree(r) for r in (B,V5,LN)]; return ts,[ids(t) for t in ts]
if __name__=='__main__':
    ts,(b,o,t)=load()
    for n,s in zip(('base','v5','line'),(b,o,t)):
        c=collections.Counter((v[2].split('/')[-1],v[0]) for v in s.values()); print(n,len(s),collections.Counter(v[0] for v in s.values())); 
    sh=lambda x:sorted(i[len(P):] for i in x)
    print('files only line',set(ts[2])-set(ts[1]),'odd lines',[l for tt in ts for s in tt.values() for l in s.split('\n') if l.startswith('- [') and not L.match(l)][:5])
    print('only v5',sh(set(o)-set(t)),'of these in base',sh((set(o)-set(t))&set(b)))
    print('lost v5 from base',sh(set(b)-set(o)),'lost line',sh(set(b)-set(t)))
    nb=(set(o)&set(t))-set(b); print('new on both',sh(nb))
    both=set(b)&set(o)&set(t)
    print('v5 text',sh(i for i in both if o[i][1]!=b[i][1]))
    rw=[i for i in both if t[i][1]!=b[i][1]]
    print('line text',len(rw),collections.Counter(o[i][0] for i in rw),'line marker of them',collections.Counter((b[i][0],t[i][0]) for i in rw))
    print('both',sh(i for i in rw if o[i][1]!=b[i][1] and o[i][1]!=t[i][1]))
    print('markers b/v5/line',collections.Counter((b[i][0],o[i][0],t[i][0]) for i in both))
    print('line new, not open',sh(i for i in set(t)-set(b) if t[i][0]!=' '))
    print('file moved',sh(i for i in both if len({b[i][2],o[i][2],t[i][2]})>1))
