import re,ast,difflib,subprocess
S='/tmp/claude-1000/s/932045526554/scratchpad/join/'; J='/home/julian/Projects/nanocrick-notes/out/vfinal/join/'
g=lambda *a: subprocess.run(['git','-C',S+'line20',*a],capture_output=True,text=True,check=True).stdout
D='docs/intent/gym/card-year/'
base='77f79990'; text='b7d52b25'
def words(a,b):
    A,B=a.split(' '),b.split(' '); o=[]
    for k,p,q,r,t in difflib.SequenceMatcher(None,A,B,False).get_opcodes():
        if k!='equal': o.append('[%s] → [%s]'%(' '.join(A[max(0,p-2):q])[:260],' '.join(B[max(0,r-2):t])[:420]))
    return '; '.join(o).replace('\n',' ').replace('|','\\|')
def ids(ref):
    return {m[2]:m[3] for m in re.finditer(r'^- \[(.)\] \*\*NC-GYM-CARD-([A-Z-]+\d+)\*\* — (.*)$',g('grep','-hE',r'^- \[.\] \*\*NC-GYM-CARD-',ref,'--','docs'),re.M)}
o,v,n=ids(base),ids(text),ids('HEAD')
norm=lambda t: re.sub(r'(?:\b\d+(?:, | and | or | to | nor )*)+','#',t).replace('neither','none of').replace(' ','')
own=[(i,v[i],n[i]) for i in v if i not in o and i in n and n[i]!=v[i]]
old=[(i,o[i],n[i]) for i in o if n[i]!=o[i] and norm(n[i])!=norm(o[i])]
lists=[i for i in o if n[i]!=o[i] and norm(n[i])==norm(o[i])]
# design sentences: paragraphs of the result that are in neither parent
files=[f for f in g('ls-tree','-r','--name-only','HEAD',D).split() if f.endswith('.md') and not f.endswith('-specs.md')]
def para(ref,f):
    try: return g('show',ref+':'+f).split('\n')
    except subprocess.CalledProcessError: return []
des=[]
for f in files:
    a,b,c=para(base,f),para(text,f),para('HEAD',f)
    known=set(a)|set(b)
    for l in c:
        if l and l not in known:
            near=max(a+b,key=lambda x:len(set(x.split())&set(l.split()))/(1+len(set(x.split())|set(l.split()))))
            w=words(near,l)
            if norm(near)!=norm(l): des.append((f[len(D):],w[:900]))
print(len(own),len(old),len(lists),len(des))
out=['## Annex 1: requirement lines changed for meaning\n','### Version 20\'s own lines (%d)\n'%len(own),'Why, for all: on the line version 20 stands on versions 1 to 12 and 17, in the final form of 10 and 12.\n','| Line | Old → new |','|---|---|']
out+=['| `%s` | %s |'%(i,words(a,b)) for i,a,b in own]
out+=['\n### Lines of the line (%d)\n'%len(old),'Why: a line that said "or higher" or named no version ends at 19 where a line of version 20 speaks, or excepts a request that is out of reach.\n','| Line | Old → new |','|---|---|']
out+=['| `%s` | %s |'%(i,words(a,b)) for i,a,b in old]
out+=['\n### 20 added to a list or a range alone (%d)\n'%len(lists),', '.join('`%s`'%i for i in lists)]
out+=['\n## Annex 2: sentences of the design documents, decisions and examples that are in neither parent (%d)\n'%len(des),'Compared with the nearest paragraph of a parent. Pure additions of 20 to a list are left out.\n','| Document | Old → new |','|---|---|']
out+=['| `%s` | %s |'%d for d in des]
h=open(S+'20-head.md',encoding='utf-8').read()
from pathlib import Path
for k,x in (('HEAD',g('log','-1','--format=%h').strip()),('RUST',Path(S+'rust20.txt').read_text().strip()),('END',g('log','-1','--format=%cd','--date=format:%H:%M:%S').strip()),('OWN',len(own)),('OLD',len(old)),('LISTS',len(lists)),('DES',len(des)),('MEAN',len(own)+len(old)+len(des))): h=h.replace('@@%s@@'%k,str(x))
open(J+'steps/20.md','w',encoding='utf-8').write(h+'\n'+'\n'.join(out)+'\n')
