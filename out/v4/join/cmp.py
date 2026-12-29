#!/usr/bin/env python3
"""cmp.py A.log B.log : compares two legs by test program and test name."""
import re,sys
from collections import Counter
def names(f):
    d={};t=''
    for l in open(f,errors='replace'):
        m=re.search(r'Running (?:unittests )?(\S+)|Doc-tests (\S+)',l)
        if m: t=m.group(1) or m.group(2)
        m=re.match(r'test (.+?) \.\.\. (ok|FAILED|ignored)',l)
        if m: d[(t,m.group(1).replace(' - should panic',''))]=m.group(2)
    return d
def tot(f): return [sum(int(x) for x in re.findall(r'(\d+) '+w,'\n'.join(re.findall(r'^test result.*',open(f,errors='replace').read(),re.M)))) for w in ('passed','failed','ignored')]
a,b=map(names,sys.argv[1:3])
print('passed, failed, ignored:',tot(sys.argv[1]),tot(sys.argv[2]))
print('failed by program A',Counter(k[0] for k in a if a[k]=='FAILED')); print('failed by program B',Counter(k[0] for k in b if b[k]=='FAILED'))
gone=[k for k in a if k not in b]; new=[k for k in b if k not in a]; ch=[(k,a[k],b[k]) for k in a if k in b and a[k]!=b[k]]
print('only in A',len(gone)); [print('  ',*k) for k in gone[:60]]
print('only in B',len(new),Counter(k[0] for k in new)); print('changed',len(ch)); [print('  ',*k,x,y) for k,x,y in ch[:12]]
