import re,sys
def names(f):
    d={};t=''
    for l in open(f,errors='replace'):
        m=re.search(r'Running (?:unittests )?(\S+)|Doc-tests (\S+)',l)
        if m: t=m.group(1) or m.group(2)
        m=re.match(r'test (.+?) \.\.\. (ok|FAILED|ignored)',l)
        if m: d[(t,m.group(1).replace(' - should panic',''))]=m.group(2)
    return d
a,b=names('/home/julian/Projects/nanocrick-notes/out/v4/base/leg7-4f817f79.log'),names(sys.argv[1])
from collections import Counter
print(len(a),Counter(a.values()),len(b),Counter(b.values()))
print('gone',[k for k in a if k not in b]); new=[k for k in b if k not in a]; print('new',len(new),Counter(k[0] for k in new))
print('changed',[(k,a[k],b[k]) for k in a if k in b and a[k]!=b[k]])
tot=lambda f:[sum(int(x) for x in re.findall(r'(\d+) '+w,'\n'.join(re.findall(r'^test result.*',open(f,errors='replace').read(),re.M)))) for w in ('passed','failed','ignored')]
print('totals',tot('/home/julian/Projects/nanocrick-notes/out/v4/base/leg7-4f817f79.log'),tot(sys.argv[1]))
