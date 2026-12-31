import re,sys
from stated_v22b import tables, examples
D='/tmp/claude-1000/s/932045526554/scratchpad/st-inspect-0Hic/'
o={n:b for n,_,b in examples(open(D+'old_examples.md').read())}; n={n:b for n,_,b in examples(open(D+'new/docs/intent/gym/card-year/rules/statement-examples.md').read())}
def st(b):
    for h,r in tables(b):
        if h[0]=='Statement': return {x[0]:x[1:] for x in r}
    return {}
for k in n:
    if k not in o: continue
    a,b=st(o[k]),st(n[k])
    if a.keys()!=b.keys() or not a: continue
    ch=[(s,i) for s in a for i in range(len(a[s])) if a[s][i]!=b[s][i]]
    if ch and all(i==3 for _,i in ch):
        print(k, re.search(r'^Run: (.*)',n[k],re.M)[1]); [print('    ',s,a[s][3],'->',b[s][3], 'balance',b[s][5],'fee',b[s][2]) for s in dict.fromkeys(s for s,_ in ch)]
