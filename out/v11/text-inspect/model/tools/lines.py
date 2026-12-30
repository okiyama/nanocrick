import subprocess,re,sys
W='/home/julian/Projects/nanocrick-v11-text'; B='0b46ff5a'
def g(*a): return subprocess.run(['git','-C',W,*a],capture_output=True,text=True).stdout
fs=[f for f in g('ls-tree','-r','--name-only','78a76198','docs/intent/gym/card-year').split() if f.endswith('.md')]
bs=[f for f in g('ls-tree','-r','--name-only',B,'docs/intent/gym/card-year').split() if f.endswith('.md')]
P=re.compile(r'^- \[(.)\] \*\*(NC-[A-Z0-9-]+)\*\* — (.*)$',re.M)
def load(rev,files):
    d={};dup=[]
    for f in files:
        for m in P.finditer(g('show',f'{rev}:{f}')):
            if m[2] in d: dup.append(m[2])
            d[m[2]]=(m[1],m[3],f)
    return d,dup
n,dn=load('78a76198',fs); o,do=load(B,bs)
print('head',len(n),'base',len(o),'dup',dn,do,'lost',[i for i in o if i not in n])
new=[i for i in n if i not in o]; print('new',len(new),'not [ ]',[i for i in new if n[i][0]!=' '])
ch=[i for i in o if i in n and o[i][1]!=n[i][1]]; print('changed',len(ch),'x',sum(n[i][0]=='x' for i in ch),'marker changed',[i for i in o if i in n and o[i][0]!=n[i][0]])
page=open('/home/julian/Projects/nanocrick-notes/out/v11/text/FOR-INSPECTOR.md').read()
lst=set(re.findall(r'^- ((?:ENGINE|PROOF|RULES|WORLD)[A-Z-]*-\d+) \[',page,re.M))
s=set(i.replace('NC-GYM-CARD-','') for i in ch); print('page list',len(lst),'not on page',s-lst,'only on page',lst-s)
txt={f:g('show',f'78a76198:{f}') for f in fs}
des='\n'.join(t for f,t in txt.items() if 'specs' not in f)
import collections; fac=collections.Counter(i.rsplit('-',1)[0] for i in new); print(fac)
# cited in design: explicit or range
def cited(i):
    k,num=i.replace('NC-GYM-CARD-','').rsplit('-',1)
    if i in des: return True
    short=k.replace('RULES-','')
    if f'{short}-{num}' in des: return True
    return False
un=[i for i in new if not cited(i) and 'DISP' not in i]; print('not cited by id outside DISP',len(un),un[:20])
ids=set(n)
bad=set()
for f,t in txt.items():
    for m in re.finditer(r'NC-GYM-CARD-(?:RULES|ENGINE|WORLD|PROOF)(?:-[A-Z]+)?-\d+',t):
        if m[0] not in ids: bad.add((m[0],f.split('/')[-1]))
print('cited but absent',bad)
for f,t in txt.items():
    for m in re.finditer(r'`(DISP|INTEREST|LIFE|LIMIT|SWITCH|SETTLE|STMT|INV|WIRE|AUTH)-(\d+)`',t):
        if f'NC-GYM-CARD-RULES-{m[1]}-{m[2]}' not in ids: bad.add((m[0],f.split('/')[-1]))
print('short cites absent',bad)
