import subprocess,re,collections
B,H='8836746e','c73777bb'
def git(*a): return subprocess.run(['git',*a],capture_output=True,text=True,check=True).stdout
def lines(c):
    d={}
    for f in git('ls-tree','-r','--name-only',c,'docs/').split():
        if not f.endswith('-specs.md'): continue
        for l in git('show',f'{c}:{f}').splitlines():
            m=re.match(r'- \[(.)\] \*\*(NC-[A-Z0-9-]+)\*\* — (.*)',l)
            if m: d.setdefault(m[2],[]).append((m[1],m[3],f))
    return d
b,h=lines(B),lines(H)
print('base',len(b),'head',len(h),'dups',[k for k,v in h.items() if len(v)>1],'lost',[k for k in b if k not in h])
new=[k for k in h if k not in b]; print('new',len(new),collections.Counter(re.sub(r'-\d+$','',k) for k in new),collections.Counter(h[k][0][0] for k in new))
print('no one shall',[k for k in new if h[k][0][1].count(' shall ')!=1])
ch=[k for k in b if b[k][0][1]!=h[k][0][1]]; print('changed',len(ch),collections.Counter(h[k][0][0] for k in ch),'marker changed',[k for k in b if b[k][0][0]!=h[k][0][0]])
import json; json.dump({k:(b[k][0],h[k][0]) for k in ch},open('/tmp/claude-1000/s/932045526554/scratchpad/v13insp.zfdC/changed.json','w'),indent=0)
json.dump({k:h[k][0] for k in new},open('/tmp/claude-1000/s/932045526554/scratchpad/v13insp.zfdC/new.json','w'),indent=0)
import difflib
c=collections.Counter()
for k in ch:
    x,y=b[k][0][1].split(),h[k][0][1].split()
    d=[(' '.join(x[i1:i2]),' '.join(y[j1:j2])) for t,i1,i2,j1,j2 in difflib.SequenceMatcher(None,x,y,autojunk=False).get_opcodes() if t!='equal']
    print(k,h[k][0][0],d)
