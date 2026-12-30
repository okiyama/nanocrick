import subprocess,re,collections
T='/home/julian/Projects/nanocrick-openings-text'; B,Hd='8836746e','752a3bb9'
g=lambda *a: subprocess.run(['git','-C',T,*a],capture_output=True,text=True,check=True).stdout
fs=lambda r:[f for f in g('ls-tree','-r','--name-only',r,'docs/intent/gym/card-year').split() if f.endswith('-specs.md')]
def lines(r):
    d=collections.OrderedDict(); dup=[]
    for f in fs(r):
        for l in g('show',f'{r}:{f}').splitlines():
            m=re.match(r'- \[(.)\] \*\*(NC-[A-Z-]+-\d+)\*\* — (.*)',l)
            if m:
                if m[2] in d: dup.append(m[2])
                d[m[2]]=(m[1],m[3],f.split('/')[-1])
            elif l.startswith('- ['): print('odd line',f,l[:80])
    return d,dup
b,db=lines(B);h,dh=lines(Hd)
print('base',len(b),'head',len(h),'dups',db,dh,'lost',[i for i in b if i not in h])
new=[i for i in h if i not in b]; print('new',len(new),'not [ ]',[i for i in new if h[i][0]!=' '],'shall!=1',[ (i,h[i][1].count('shall')) for i in new if len(re.findall(r'\bshall\b',h[i][1]))!=1])
c=collections.defaultdict(list)
for i in new: p,n=i.rsplit('-',1); c[p].append(int(n))
for p,n in c.items(): print(p,len(n),min(n),max(n),'gaps',sorted(set(range(min(n),max(n)+1))-set(n)), 'highest in base',max([int(i.rsplit('-',1)[1]) for i in b if i.rsplit('-',1)[0]==p],default=0))
ch=[i for i in b if i in h and b[i][1]!=h[i][1]]; print('changed',len(ch),'marker changed',[i for i in b if i in h and b[i][0]!=h[i][0]],'[x] among changed',sum(b[i][0]=='x' for i in ch))
import sys
docs={f:g('show',f'{Hd}:{f}') for f in g('ls-tree','-r','--name-only',Hd,'docs/intent/gym/card-year').split() if f.endswith('.md')}
des=' '.join(v for f,v in docs.items() if not f.endswith('-specs.md'))
cited=[i for i in new if i in des]; print('cited by full id',len(cited)); print('uncited',[i for i in new if i not in des and 'RULES-OPEN' not in i])
ids=set(re.findall(r'NC-GYM-CARD-[A-Z]+(?:-[A-Z]+)*-\d+',' '.join(docs.values()))); print('cited, not defined',sorted(ids-set(h)))
if '-v' in sys.argv:
    import difflib
    for i in ch:
        x,y=b[i][1].split(' '),h[i][1].split(' '); o=[]
        for t,a1,a2,b1,b2 in difflib.SequenceMatcher(None,x,y,False).get_opcodes():
            if t!='equal': o.append('…'+' '.join(x[max(0,a1-3):a1])+' {'+' '.join(x[a1:a2])+' => '+' '.join(y[b1:b2])+'} '+' '.join(x[a2:a2+3]))
        print(b[i][0],i,h[i][2],' | '.join(o))
