#!/usr/bin/env python3
"""names.py OLD.log NEW.log : tests by program and name, what is gone, what is new, what has another result."""
import re,sys
def names(f):
    d={};t=''
    for l in open(f,errors='replace'):
        m=re.search(r'Running (?:unittests )?(\S+)|Doc-tests (\S+)',l)
        if m: t=m.group(1) or m.group(2)
        m=re.match(r'test (.+?) \.\.\. (ok|FAILED|ignored)',l)
        if m: d[(t,m.group(1).replace(' - should panic',''))]=m.group(2)
    return d
a,b=map(names,sys.argv[1:])
print('old',len(a),'new',len(b))
for w,x,y in(('gone',a,b),('new ',b,a)):
    k=sorted(set(x)-set(y)); print(w,len(k)); [print('  ',*i) for i in k]
print('other result',[(k,a[k],b[k]) for k in a if k in b and a[k]!=b[k]])
