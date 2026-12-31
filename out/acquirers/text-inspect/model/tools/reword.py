import subprocess,re,sys,json,difflib
R='/home/julian/Projects/nanocrick'
B='c9e66137';H='1b5f84ab'
def sh(*a): return subprocess.run(['git','-C',R,*a],capture_output=True,text=True,check=True).stdout
def lines(c):
    d={}
    for f in sh('ls-tree','-r','--name-only',c,'docs/intent').split('\n'):
        if f.endswith('-specs.md'):
            for l in sh('show',f'{c}:{f}').split('\n'):
                m=re.match(r'- \[(.)\] \*\*(NC-[A-Z0-9-]+)\*\*(.*)',l)
                if m:
                    if m[2] in d: print('DUP',m[2])
                    d[m[2]]=(m[1],m[3],f)
    return d
b=lines(B);h=lines(H)
print('base',len(b),'head',len(h),'lost',[i for i in b if i not in h])
new=[i for i in h if i not in b]; ch=[i for i in b if i in h and b[i][:2]!=h[i][:2]]
print('new',len(new),'marks',{h[i][0] for i in new},'changed',len(ch),'marker changed',[(i,b[i][0],h[i][0]) for i in ch if b[i][0]!=h[i][0]])
print('moved file',[i for i in b if i in h and b[i][2]!=h[i][2]])
json.dump({'new':new,'ch':{i:[b[i][0],b[i][1],h[i][0],h[i][1]] for i in ch}},open(sys.argv[1],'w'))
# classify the word diffs
from collections import defaultdict
g=defaultdict(list)
for i in ch:
    a=b[i][1].split(' ');c=h[i][1].split(' ')
    s=difflib.SequenceMatcher(None,a,c,autojunk=False)
    k=tuple((' '.join(a[x1:x2]),' '.join(c[y1:y2])) for t,x1,x2,y1,y2 in s.get_opcodes() if t!='equal')
    g[k].append(i.replace('NC-GYM-CARD-',''))
for k,v in sorted(g.items(),key=lambda t:-len(t[1])): print(len(v),k,v[:200])
