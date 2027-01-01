"""Older requirement lines that each branch ends below its own version (or takes itself out of), and those that two or more end."""
S='/tmp/claude-1000/s/932045526554/scratchpad/join/'
import json,subprocess as sp,re,collections
d=json.load(open('/home/julian/Projects/nanocrick-notes/out/vfinal/join/id-plan.json'))['branches']
g=lambda *a: sp.run(['git','-C',S+'trial',*a],capture_output=True,text=True).stdout
def lines(c):
    o={}
    for f in g('ls-tree','-r','--name-only',c,'docs/intent/gym/card-year').split():
        if f.endswith('-specs.md'):
            for l in g('show',c+':'+f).split('\n'):
                m=re.match(r'- \[.\] \*\*NC-GYM-CARD-([A-Z-]+-\d+)\*\*',l)
                if m:o[m[1]]=l
    return o
C={}; L=lambda c: C.setdefault(c,lines(c))
def top(l):
    """the highest version at which the line holds: None = no end"""
    m=re.search(r'`?R`? (?:is|=) (?:`?(\d+)`? or lower|(?:from )?(\d+) to (\d+)|(\d+) or higher and below (\S+?),|(\d+) or higher and (\d+) or lower|below (\S+?),)',l[:420].replace('`R_STATEMENT`','22').replace('`RV`','16').replace('`PV`','15'))
    if m: return next(x for x in (m[1],m[3],m[5],m[7],m[8]) if x)
    m=re.search(r'where the run parameter `R` is (\d+),',l,re.I)
    return m[1] if m else None
end=collections.defaultdict(list); re_=collections.defaultdict(list)
for b,e in d.items():
    h='join/'+b; ps=g('log','-1','--format=%P',h).split(); f=ps[1] if len(ps)>1 and e['written_on'] else e['fork']; a,z=L(f),L(h)
    for k in a:
        if k in z and a[k]!=z[k]:
            re_[k].append(b)
            if top(a[k])!=top(z[k]): end[k].append((e['version'],top(z[k])))
    print(b,'older lines reworded',sum(b in v for v in re_.values()),'ended',sum(any(x[0]==e['version'] for x in v) for v in end.values()))
print('reworded by one',sum(len(v)==1 for v in re_.values()),'by two or more',sum(len(v)>1 for v in re_.values()))
two={k:v for k,v in end.items() if len(v)>1}
print('ended by one',sum(len(v)==1 for v in end.values()),'by two or more',len(two), collections.Counter(len(v) for v in two.values()))
per=collections.Counter()
for v in two.values():
    for x in sorted(v)[1:]: per[x[0]]+=1
print('of those, per later version:',dict(sorted(per.items())))
fac=collections.Counter(re.sub(r'-\d+$','',k) for k in two); print(fac)
for k,v in sorted(two.items(),key=lambda x:-len(x[1]))[:25]: print(k,sorted(v))
json.dump({k:sorted(v) for k,v in two.items()},open('/tmp/claude-1000/s/932045526554/scratchpad/join/ends.json','w'))
