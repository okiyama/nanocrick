import re,sys
def load(p):
    out={};t=None;tm={}
    for l in open(p,errors='replace'):
        m=re.search(r'Running (?:unittests )?(\S+) \(',l) or re.search(r'Doc-tests (\S+)',l)
        if m: t=m.group(1); 
        m=re.match(r'test (.*?)(?: - should panic)? \.\.\. .*?(ok|FAILED|ignored)?',l)
        m=re.match(r'test (\S+.*?) \.\.\. ?(.*)$',l)
        if m: out[(t,m.group(1).replace(' - should panic',''))]=(m.group(2).split(',')[0] or '?')
        m=re.match(r'test result.*?(\d+) passed; (\d+) failed; (\d+) ignored.*finished in ([\d.]+)s',l)
        if m: tm.setdefault(t,[]).append((*map(int,m.groups()[:3]),float(m.group(4))))
    return out,tm
a,ta=load(sys.argv[1]); b,tb=load(sys.argv[2])
print('gone',sorted(set(a)-set(b))[:20]); print('new',len(set(b)-set(a)))
from collections import Counter
print(Counter(k[0] for k in set(b)-set(a)))
print('changed',[(k,a[k],b[k]) for k in a if k in b and a[k]!=b[k]][:10])
s=lambda t:tuple(round(sum(x[i] for v in t.values() for x in v),1) for i in range(4))
print('totals',s(ta),s(tb))
for k in tb:
    x=sum(v[3] for v in ta.get(k,[])); y=sum(v[3] for v in tb[k])
    if abs(y-x)>5: print(k,x,y)
