"""Requirement lines of the branch against its base, and against every other text branch."""
import subprocess, re, sys, json, collections
G='/home/julian/Projects/nanocrick-v14-text'; B,H='c9e66137','8e963b2b'
def g(*a): return subprocess.run(['git','-C',G,*a],capture_output=True,text=True).stdout
def files(c): return [f for f in g('ls-tree','-r','--name-only',c,'docs/intent/gym/card-year').split() if f.endswith('.md')]
L=re.compile(r'^- \[(.)\] \*\*(NC-[A-Z0-9-]+-\d+)\*\* — (.*)$',re.M)
def lines(c): 
    d=collections.OrderedDict(); dup=[]
    for f in files(c):
        if f.endswith('-specs.md'):
            for m in L.finditer(g('show',f'{c}:{f}')):
                if m[2] in d: dup.append(m[2])
                d[m[2]]=(m[1],m[3],f.split('/')[-1])
    return d,dup
b,db=lines(B); h,dh=lines(H)
print('base',len(b),'head',len(h),'dup',db,dh,'lost',[i for i in b if i not in h])
new=[i for i in h if i not in b]; print('new',len(new),collections.Counter(h[i][0] for i in new),collections.Counter(i.rsplit('-',1)[0] for i in new))
ch=[i for i in b if i in h and b[i]!=h[i]]; print('changed',len(ch),collections.Counter(b[i][0]+h[i][0] for i in ch))
json.dump({'new':new,'changed':{i:[b[i],h[i]] for i in ch}},open(sys.argv[1],'w'))
allmd={f:g('show',f'{H}:{f}') for f in files(H)}
cites=collections.defaultdict(set)
ab={'PAYOUT','REFUND','LIFE','LIMIT','SWITCH','WIRE','AUTH','SETTLE','STMT','INV'}
for f,t in allmd.items():
    for m in re.finditer(r'(NC-GYM-CARD-[A-Z-]+?-\d{3,4})(?:` to `(NC-GYM-CARD-[A-Z-]+?-(\d{3,4})))?',t): 
        cites[m[1]].add(f)
        if m[2]:
            p,n=m[1].rsplit('-',1)
            for k in range(int(n),int(m[3])+1): cites[f'{p}-{k:0{len(n)}d}'].add(f)
print('cited, not existing',sorted(i for i in cites if i not in h and not i.startswith('NC-GYM-CARD-ORACLE'))[:20])
nd=[i for i in new if not any('design' in f or 'decisions' in f for f in cites[i])]; print('new and cited by no design by full id',len(nd),collections.Counter(i.rsplit('-',1)[0] for i in nd))
for w in ('Mastercard','Visa','Amex','Discover'): print(w,[f for f,t in allmd.items() if f.endswith('specs.md') and w in t])
# other branches
new_=set(new); 
for br in g('branch','--list','cc/*-text','--format=%(refname:short)').split():
    if br=='cc/v14-text': continue
    o=lines(br)[0]; c=[i for i in new if i in o and i not in b]
    print(br,g('rev-parse','--short',br).strip(),'shared new ids',len(c),dict(collections.Counter(i.rsplit('-',1)[0] for i in c)))
