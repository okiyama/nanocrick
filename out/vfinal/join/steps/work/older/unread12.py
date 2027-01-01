import re,subprocess,sys,difflib,glob
sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from reqs import lines,bound
L='/tmp/claude-1000/s/932045526554/scratchpad/join/line12'
a=lines('e80b6235'); b=lines('origin/cc/line-in-v12-text',L)
nd=lambda k,t:(re.sub(r'\d+$','',k),re.sub(r'\d+','',t))
by={}
for k,t in b.items(): by.setdefault(nd(k,t),[]).append(k)
m={}
for k,t in a.items():
    c=by.get(nd(k,t),[])
    m[k]=k if k in c else c[0] if c else None
print(len(a),len(b),'without a match',[k for k in a if m[k] is None])
now={}
for f in glob.glob(L+'/docs/intent/gym/card-year/*/*-specs.md'):
    for l in open(f):
        k=re.match(r'- \[.\] \*\*NC-GYM-CARD-(\S+?)\*\* — (.*)',l)
        if k: now[k[1]]=k[2]
U=re.findall(r'\b(?:RULES-|ENGINE-)?[A-Z]+-\d{3,4}\b',open('/home/julian/Projects/nanocrick-notes/out/tokens/text/UNREAD-LINES.md').read().split('\n## ',1)[1])
U=[u for u in U if u in a]; print('unread',len(U))
norm=lambda t: re.sub(r'(?:none of |neither )?\b\d+(?:, \d+)*,? (?:or|and|to|nor) \d+(?: (?:or|and) (?:12|higher))?\b|\b\d+ or higher','#',t)
same=lst=0; out=[]
for u in U:
    i=m[u]
    if i is None: print('GONE',u); continue
    x,y=b[i],now[i]
    if x==y: same+=1; continue
    A,B=x.split(' '),y.split(' ')
    d='; '.join('[%s] -> [%s]'%(' '.join(A[p:q]),' '.join(B[r:t])) for k,p,q,r,t in difflib.SequenceMatcher(None,A,B,False).get_opcodes() if k!='equal')
    if norm(x)==norm(y): lst+=1; out.append(('list',i,bound(y),d)); continue
    out.append(('words',i,bound(y),d))
print('same',same,'list only',lst,'words',len(out)-lst)
for k,i,bd,d in out: print(k,i,bd,d[:500])
print('=== the lines whose words the final version 10 changed')
for u in U:
    if m[u] is None:
        n=int(u.split('-')[-1]); p=u.rsplit('-',1)[0]
        c=u if u in now and n<559 or p.startswith('RULES') else p+'-%d'%(n+(315 if p=='WORLD' else 305)) if n>=559 else u
        A,B=a[u].split(' '),now.get(c,'NOT THERE').split(' ')
        print(u,c,'; '.join('[%s] -> [%s]'%(' '.join(A[x:q]),' '.join(B[r:t])) for k,x,q,r,t in difflib.SequenceMatcher(None,A,B,False).get_opcodes() if k!='equal')[:700])
print('=== lists that end at 10')
for i,t in now.items():
    for g in re.finditer(r'(?:(?:\d+, )+\d+,? (?:or|and)|\d+ (?:to|or|and)) 10\b(?! (?:and|or) (?:12|11)|,? or 12)',t):
        if re.search(r'version|`R`',t[max(0,g.start()-60):g.start()]): print(i,'...',t[max(0,g.start()-50):g.end()+30])
