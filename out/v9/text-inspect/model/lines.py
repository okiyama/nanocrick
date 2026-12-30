import subprocess,re,json,collections
G=['git','-C','/home/julian/Projects/nanocrick']
def tree(ref):
    fs=subprocess.run(G+['ls-tree','-r','--name-only',ref,'docs/intent/gym/card-year'],capture_output=True,text=True).stdout.split()
    return {f:subprocess.run(G+['show',f'{ref}:{f}'],capture_output=True,text=True).stdout for f in fs}
L=re.compile(r'^- \[(.)\] \*\*(NC-GYM-CARD-[A-Z]+-(?:[A-Z]+-)?\d+)\*\* — (.*)$',re.M)
def lines(t):
    o={};dup=[]
    for f,s in t.items():
        if f.endswith('specs.md'):
            for m in L.finditer(s):
                if m[2] in o: dup.append(m[2])
                o[m[2]]=(m[1],m[3],f)
    return o,dup
T={k:tree(k) for k in ('8836746e','c9e66137','0b46ff5a','0228d4dd')}
R={k:lines(t) for k,t in T.items()}
b,_=R['8836746e'];n,d=R['c9e66137']
print('base',len(b),'new',len(n),'dups',d,'lost',[i for i in b if i not in n])
new=[i for i in n if i not in b];chg=[i for i in b if n[i][:2]!=b[i][:2]]
print('added',len(new),collections.Counter(n[i][0] for i in new),'changed',len(chg),'markers changed',[i for i in chg if n[i][0]!=b[i][0]],collections.Counter(b[i][0] for i in chg))
j=json.load(open('/home/julian/Projects/nanocrick-notes/out/v9/text/bound.json'));print(type(j),len(j)); 
keys=set(k if k.startswith('NC-') else 'NC-GYM-CARD-'+k for k in (j if isinstance(j,dict) else [x[0] if isinstance(x,list) else x for x in j]))
print('bound equals changed',keys==set(chg),list(keys)[:2],len(keys^set(chg)))
page=open('/home/julian/Projects/nanocrick-notes/out/v9/text/FOR-INSPECTOR.md').read().split('## The changed lines')[1]
pg=set('NC-GYM-CARD-'+x for x in re.findall(r'^- ([A-Z]+-(?:[A-Z]+-)?\d+) \[',page,re.M));print('page list',len(pg),pg==set(chg))
no=re.compile(r'mastercard|visa\b|discover|capital one|amex|american express|citi',re.I)
for f,s in T['c9e66137'].items():
    if f.endswith('specs.md'):
        for m in no.finditer(s): print('network name',f,s[max(0,m.start()-40):m.end()+30].replace('\n',' '))
allt=' '.join(T['c9e66137'].values())
# every id cited exists; every new id cited in a design
cit=set(re.findall(r'NC-GYM-CARD-[A-Z]+-(?:[A-Z]+-)?\d+',allt));print('cited, not defined',sorted(cit-set(n))[:20])
des=' '.join(s for f,s in T['c9e66137'].items() if not f.endswith('specs.md'))
def num(i): return int(i.rsplit('-',1)[1])
un=[i for i in new if i not in des and not re.search(r'\b'+i.replace('NC-GYM-CARD-','').replace('RULES-','')+r'\b',des)]
print('new, not cited literally in a design',len(un),un[:90])
# collisions
def rng(v):
    v=sorted(v);o=[];
    for x in v:
        if o and o[-1][1]==x-1:o[-1][1]=x
        else:o.append([x,x])
    return ', '.join(f'{a:03}' if a==c else f'{a:03}-{c:03}' for a,c in o)
for ref,nm in (('0b46ff5a','v8'),('0228d4dd','v6')):
    o,dd=R[ref]
    bb=subprocess.run(G+['merge-base',ref,'8836746e'],capture_output=True,text=True).stdout.strip()[:8]
    if bb not in R: T[bb]=tree(bb);R[bb]=lines(T[bb])
    ob=R[bb][0]
    on=[i for i in o if i not in ob]; print('==',nm,'base',bb,'lines',len(o),'added',len(on),'dups',dd,'lost',[i for i in ob if i not in o])
    pre=lambda i:i.rsplit('-',1)[0]
    g=collections.defaultdict(list)
    for i in on:g[pre(i)].append(num(i))
    for p in sorted(g):print('  ',nm,p,rng(g[p]),len(g[p]))
    col=[i for i in on if i in new];gc=collections.defaultdict(list)
    for i in col:gc[pre(i)].append(num(i))
    print('  collide with v9',len(col),{p:rng(v) for p,v in gc.items()})
    both=[i for i in o if i in ob and o[i][:2]!=ob[i][:2] and i in b and n[i][:2]!=b[i][:2]]
    print('  old lines reworded on both',len(both)); json.dump({i:[ob[i][1],o[i][1],n[i][1]] for i in both},open('/tmp/claude-1000/s/932045526554/scratchpad/v9insp.q87z/both_'+nm+'.json','w'),indent=1)
    only=[i for i in o if i in ob and o[i][:2]!=ob[i][:2] and i not in both]; print('  reworded there alone',len(only),only[:60])
g=collections.defaultdict(list)
for i in new:g[i.rsplit('-',1)[0]].append(num(i))
for p in sorted(g):print('v9',p,rng(g[p]),len(g[p]))
for p in sorted({i.rsplit('-',1)[0] for i in n}):
    print('max',p,{k:max([num(i) for i in R[k][0] if i.rsplit('-',1)[0]==p] or [0]) for k in ('8836746e','c9e66137','0b46ff5a','0228d4dd')})
