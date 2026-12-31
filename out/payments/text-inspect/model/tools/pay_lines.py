import subprocess,re,collections
R='/home/julian/Projects/nanocrick-pay-text'; B='0b46ff5a'; HD='2c95f5f4'
g=lambda *a: subprocess.run(['git','-C',R,*a],capture_output=True,text=True).stdout
files=[f for f in g('ls-tree','-r','--name-only',HD,'docs/intent').split() if f.endswith('specs.md')]
def lines(rev):
    d={}
    for f in files:
        for l in g('show',f'{rev}:{f}').splitlines():
            m=re.match(r'- \[(.)\] \*\*(NC-[A-Z0-9-]+-\d+)\*\* — (.*)',l)
            if m:
                if m[2] in d: print('TWICE',rev,m[2])
                d[m[2]]=(m[1],m[3],f)
    return d
a,b=lines(B),lines(HD); print('base',len(a),'head',len(b),'lost',[k for k in a if k not in b])
new=[k for k in b if k not in a]; ch=[k for k in a if k in b and a[k]!=b[k]]
print('new',len(new),'markers',collections.Counter(b[k][0] for k in new),'by file',collections.Counter(b[k][2].split('/')[-1] for k in new))
print('changed',len(ch),collections.Counter(b[k][0] for k in ch),'marker changed',[k for k in ch if a[k][0]!=b[k][0]])
print('no shall / two shall',[k for k in new if len(re.findall(r'\bshall\b',b[k][1]))!=1])
page=open('/home/julian/Projects/nanocrick-notes/out/payments/text/FOR-INSPECTOR.md').read().split('## The bounded lines')[1]
named=set('NC-GYM-CARD-'+x for x in re.findall(r'^- ([A-Z]+(?:-[A-Z]+)?-\d+) \[',page,re.M)); print('page names',len(named),'not on page',set(ch)-named,'on page only',named-set(ch))
import difflib
norm=collections.Counter(); odd=[]
for k in ch:
    x,y=a[k][1],b[k][1]; sx,sy=re.findall(r'\S+|\s',x),re.findall(r'\S+|\s',y); ops=[(x_,''.join(sx[i:j]),''.join(sy[p:q])) for x_,i,j,p,q in difflib.SequenceMatcher(None,sx,sy,autojunk=False).get_opcodes() if x_!='equal']
    key=' | '.join(f'{o}->{n}' for _,o,n in ops); norm[key]+=1
    odd.append((k,key))
seen=set()
for key,n in norm.most_common(): print(n,key[:300],[k for k,q in odd if q==key][:3])
allt='\n'.join(g('show',f'{HD}:{f}') for f in g('ls-tree','-r','--name-only',HD,'docs/intent/gym/card-year').split())
cited=set(re.findall(r'NC-GYM-CARD-[A-Z-]+?-\d{3,4}\b',allt)); print('cited, not existing',sorted(x for x in cited if x not in b)[:20])
