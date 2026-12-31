import re,random,glob
rid=lambda s:s.split(' ')[0]
L=lambda f:[l.rstrip('\n') for l in open(f) if l.strip() and not l.startswith('#')]
xl=L('xl.txt'); a={rid(l) for f in('xl_a.txt','xl_c.txt') for l in L(f)}
u=set(re.findall(r'^((?:ENGINE|PROOF|WORLD|RULES)-[A-Z]*-?\d+|[A-Z]+-\d+) \[',open('unch.txt').read()+'\n'+open('unchwp.txt').read(),re.M))
ids=[rid(l) for l in xl]; print('ids',len(ids),'net',len(a),'unch',len(u&set(ids)))
R=[l for l in xl if rid(l) not in a and rid(l) not in u]; random.seed(15); s60={rid(l) for l in random.sample(R,60)}
left=[l for l in R if rid(l) not in s60]; print('R',len(R),'left',len(left))
def lines(t):
    d={}
    for f in glob.glob(t+'/docs/intent/gym/card-year/**/*-specs.md',recursive=True):
        for l in open(f):
            m=re.match(r'- \[(.)\] \*\*NC-GYM-CARD-(\S+?)\*\* — (.*)',l)
            if m: d[m[2]]=(m[1],m[3])
    return d
new,old=lines('tree_new'),lines('tree')
f=lambda i:i if i in new else 'RULES-'+i
ch=[rid(l) for l in left if new[f(rid(l))]!=old[f(rid(l))]]; print('changed among those',ch)
left=[l for l in left if rid(l) not in ch]
random.seed(16)
for l in random.sample(left,40): i=f(rid(l)); print(f'{i} [{new[i][0]}] {new[i][1]}\n')
