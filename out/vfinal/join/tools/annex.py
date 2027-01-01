"""The annexes of a step page: lines and sentences that are in neither parent.
usage: python3 annex.py CLONE_DIR VERSION BASE TEXT NEW > VERSION-annex.md      BASE: the line before; TEXT: join/<branch>; NEW: the merge"""
import re,difflib,subprocess,sys
C,v_,base,text,new=sys.argv[1:6]; D='docs/intent/gym/card-year/'
g=lambda *a: subprocess.run(['git','-C',C,*a],capture_output=True,text=True,check=True).stdout
def words(a,b):
    A,B=a.split(' '),b.split(' '); o=[]
    for k,p,q,r,t in difflib.SequenceMatcher(None,A,B,False).get_opcodes():
        if k!='equal': o.append('[%s] → [%s]'%(' '.join(A[max(0,p-2):q])[:260],' '.join(B[max(0,r-2):t])[:420]))
    return '; '.join(o).replace('\n',' ').replace('|','\\|')
def ids(ref):
    return {m[1]:m[2] for m in re.finditer(r'^- \[.\] \*\*NC-GYM-CARD-([A-Z-]+\d+)\*\* — (.*)$',g('grep','-hE',r'^- \[.\] \*\*NC-GYM-CARD-',ref,'--','docs'),re.M)}
o,v,n=ids(base),ids(text),ids(new)
norm=lambda t: re.sub(r'(?:\b\d+(?:, | and | or | to | nor )*)+','#',t).replace('neither','none of').replace(' ','')
own=[(i,v[i],n[i]) for i in v if i not in o and i in n and n[i]!=v[i]]
drop=[i for i in v if i not in o and i not in n]
add=[(i,n[i]) for i in n if i not in o and i not in v]
old=[(i,o[i],n[i]) for i in o if n[i]!=o[i] and norm(n[i])!=norm(o[i])]
lists=[i for i in o if n[i]!=o[i] and norm(n[i])==norm(o[i])]
# of the line's lines: those that the text itself changed the same way need no reader
same=[i for i,_,c in old if v.get(i)==c]
def para(ref,f):
    try: return g('show',ref+':'+f).split('\n')
    except subprocess.CalledProcessError: return []
des=[]
for f in [f for f in g('ls-tree','-r','--name-only',new,D).split() if f.endswith('.md') and not f.endswith('-specs.md')]:
    a,b,c=para(base,f),para(text,f),para(new,f); known=set(a)|set(b); bag=[(x,set(x.split())) for x in a+b if x]
    for l in c:
        if l and l not in known:
            s=set(l.split()); near=max(bag,key=lambda x:len(x[1]&s)/(1+len(x[1]|s)))[0] if bag else ''
            if norm(near)!=norm(l): des.append((f[len(D):],words(near,l)[:900]))
cell=lambda t: t.replace('|','\\|')
out=['## Annex 1: requirement lines','\n### New on the line, in neither text (%d)\n'%len(add),'| Line | Text |','|---|---|']+['| `%s` | %s |'%(i,cell(t)) for i,t in add]
out+=['\n### Version %s\'s own lines with other words than in the text (%d)\n'%(v_,len(own)),'| Line | Old → new |','|---|---|']+['| `%s` | %s |'%(i,words(a,b)) for i,a,b in own]
if drop: out+=['\nDropped, because a line of the line says it: '+', '.join('`%s`'%i for i in drop)+'.']
out+=['\n### Lines of the line (%d, of which %d as the text itself changed them)\n'%(len(old),len(same)),'| Line | Old → new |','|---|---|']+['| `%s`%s | %s |'%(i,' (text)' if i in same else '',words(a,b)) for i,a,b in old]
out+=['\n### %s added to a list or a range alone (%d)\n'%(v_,len(lists)),', '.join('`%s`'%i for i in lists)]
out+=['\n## Annex 2: sentences of the design documents, decisions and examples that are in neither parent (%d)\n'%len(des),'Compared with the nearest paragraph of a parent. Pure additions of a number to a list are left out.\n','| File | Old → new |','|---|---|']+['| `%s` | %s |'%d for d in des]
print(v_,'new',len(add),'own',len(own),'drop',len(drop),'old',len(old),'same',len(same),'lists',len(lists),'des',len(des),'lines',len(o),len(n),file=sys.stderr)
print('\n'.join(out))
