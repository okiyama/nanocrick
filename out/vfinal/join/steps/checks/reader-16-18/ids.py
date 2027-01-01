import re,subprocess,collections,sys,difflib
def sh(*a): return subprocess.run(['git',*a],capture_output=True,text=True,check=True).stdout
def lines(rev):
    out=collections.defaultdict(list)
    for f in sh('ls-tree','-r','--name-only',rev,'docs').split('\n'):
        if f.endswith('-specs.md'):
            for n,l in enumerate(sh('show',f'{rev}:{f}').split('\n'),1):
                m=re.match(r'- \[.\] \*\*(NC-[A-Z0-9-]+-\d+)\*\* — (.*)',l)
                if m: out[m[1]].append((f,n,m[2]))
    return out
L={r:lines(r) for r in ('442f1bf1','fdccdfd1','19f04640','edda259c','215c190d','8512f510','1845e052','origin/cc/rate-text','origin/cc/openings-text')}
for r,x in L.items():
    print(r,len(x),'twice',[k for k,v in x.items() if len(v)>1][:5],'not one shall',sum(len(re.findall(r'\bshall\b',v[0][2]))<1 for v in x.values()))
for a,b in (('442f1bf1','fdccdfd1'),('fdccdfd1','19f04640'),('19f04640','edda259c'),('edda259c','215c190d')):
    print(a,b,'lost',sorted(set(L[a])-set(L[b])),'new',len(set(L[b])-set(L[a])))
# text own lines: in renumbered copy, not in the merge base
for copy,head,onto,txt in (('8512f510','fdccdfd1','442f1bf1','origin/cc/rate-text'),('1845e052','edda259c','19f04640','origin/cc/openings-text')):
    base=sh('merge-base',copy,onto).strip(); B=lines(base)
    own=set(L[copy])-set(B); print(copy,'base',base[:8],'own',len(own),'in the text head',len(set(L[txt])-set(B)),'missing on line',sorted(own-set(L[head])),'on line not from text',sorted(set(L[head])-set(L[onto])-own))
    print('  changed by the text in base lines', len([k for k in B if k in L[copy] and L[copy][k][0][2]!=B[k][0][2]]),'dropped by text',sorted(set(B)-set(L[copy])))
    print('  own ids that clash with onto',sorted(own&set(L[onto])))
# citations
H=L['215c190d']; defs=set(H); miss=collections.Counter()
for f in sh('ls-tree','-r','--name-only','215c190d','docs','gym/card-year').split('\n'):
    if f.endswith(('.md','.py')):
        t=sh('show',f'215c190d:{f}')
        for m in re.findall(r'NC-GYM-CARD-[A-Z]+-[A-Z]+-\d+',t):
            if m not in defs: miss[(m,f)]+=1
print('cited, not defined',list(miss.items())[:20])
areas=collections.defaultdict(set)
for k in defs:
    if 'GYM-CARD' in k: a,n=k.rsplit('-',1); areas[a.split('-')[-1]].add(int(n))
for f in sh('ls-tree','-r','--name-only','215c190d','docs/intent/gym/card-year','gym/card-year/third-model').split('\n'):
    if f.endswith(('.md','.py')):
        for a,n in re.findall(r'(?<![\w-])([A-Z]{3,10})-(\d{3})(?!\d)',sh('show',f'215c190d:{f}')):
            if a in areas and int(n) not in areas[a]: print('short id not defined',f,a,n)
print('=====DIFF')
def show(a,b,ids):
    for k in sorted(ids):
        if k not in L[a] or k not in L[b]: continue
        x,y=L[a][k][0][2].split(),L[b][k][0][2].split()
        if x==y: continue
        ops=[(' '.join(x[i:j]),' '.join(y[m:n])) for t,i,j,m,n in difflib.SequenceMatcher(None,x,y,autojunk=False).get_opcodes() if t!='equal']
        ops=[o for o in ops if re.search('[a-zA-Z]{3}',re.sub('[A-Z]+-[0-9]+|higher|lower|where|Where|and|or ','',o[0]+o[1]))]
        if ops: print(k.replace('NC-GYM-CARD-',''),' || '.join(f'[{o[0]}]->[{o[1]}]' for o in ops)[:700])
import sys
if sys.argv[1]=='16': B=lines(sh('merge-base','8512f510','442f1bf1').strip()); show('8512f510','fdccdfd1',set(L['8512f510'])-set(B))
if sys.argv[1]=='18': B=lines(sh('merge-base','1845e052','19f04640').strip()); show('1845e052','edda259c',set(L['1845e052'])-set(B))
if sys.argv[1]=='o16': show('442f1bf1','fdccdfd1',L['442f1bf1'])
if sys.argv[1]=='o18': show('19f04640','edda259c',L['19f04640'])
