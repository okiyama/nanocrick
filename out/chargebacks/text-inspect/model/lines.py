"""Requirement lines by script: ids, markers, changed lines against the author's page, bytes and numbers on the other text branches."""
import subprocess as sp, re, collections
R='/home/julian/Projects/nanocrick-cb-text'; B,H='78a76198','77cde989'
g=lambda *a: sp.run(['git','-C',R,*a],capture_output=True,text=True).stdout
def lines(rev):
    d={}; dup=[]
    for f in g('ls-tree','-r','--name-only',rev,'docs/intent/gym/card-year').split():
        if not f.endswith('-specs.md'): continue
        for l in g('show',f'{rev}:{f}').split('\n'):
            m=re.match(r'- \[(.)\] \*\*(NC-[A-Z0-9-]+)\*\*',l)
            if m: dup+= [m[2]] if m[2] in d else []; d[m[2]]=(m[1],l,f)
    return d,dup
b,db=lines(B); h,dh=lines(H); new=[k for k in h if k not in b]; chg=[k for k in h if k in b and h[k][1]!=b[k][1]]
print(len(b),'ids in the base',len(h),'at the head; double',db,dh,'; lost',[k for k in b if k not in h])
print(len(new),'new; markers',collections.Counter(h[k][0] for k in new)); print(collections.Counter(re.sub(r'-\d+$','',k) for k in new))
print(len(chg),'changed; marker changed',[k for k in chg if h[k][0]!=b[k][0]])
import difflib
for k in chg:
    x,y=b[k][1].split(),h[k][1].split(); s=[]
    for t,i,j,u,v in difflib.SequenceMatcher(None,x,y,autojunk=False).get_opcodes():
        if t!='equal': s.append(f"{' '.join(x[i:j])!r} -> {' '.join(y[u:v])!r}")
    print(h[k][0],k.replace('NC-GYM-CARD-',''),' ; '.join(s)[:420])
br=[x.strip(' +*') for x in g('branch','--list','cc/*-text').split('\n') if x.strip()]
for k in br:
    if k=='cc/cb-text': continue
    d,_=lines(k); c=[i for i in new if i in d and d[i][1]!=h[i][1]]; ch=[i for i in chg if i in d and d[i][1] not in (b[i][1],h[i][1])]
    q=collections.Counter(re.sub(r'-\d+$','',i).replace('NC-GYM-CARD-','') for i in c)
    print(k,'new ids that stand for something else there:',dict(q),'| changed there too:',[i.replace('NC-GYM-CARD-','').replace('RULES-','') for i in ch])
