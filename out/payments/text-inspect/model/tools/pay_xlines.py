"""Older [x] lines without an upper bound at the head of cc/pay-text: xlines.py > xl.txt"""
import re,glob,os,collections
W='/home/julian/Projects/nanocrick-pay-text/docs/intent/gym/card-year'
L=re.compile(r'^- \[x\] \*\*NC-GYM-CARD-([A-Z]+(?:-[A-Z]+)?)-(\d+)\*\* — (.*)$',re.M)
B=re.compile(r'(lower than \d+|up to version \d+|\d+ to \d+(?= (?:or|and)|,|\b)|`R` is \d+(?:,| or \d+|, \d+)*|`R = \d+`|rules version \d+\b)')
n=collections.Counter(); out=[]
for p in sorted(glob.glob(W+'/**/*-specs.md',recursive=True)):
    f=os.path.basename(p)
    for a,b,t in L.findall(open(p).read()):
        n[f,'x']+=1
        higher='or higher' in t
        low=re.search(r'lower than \d+',t); lst=re.search(r'`R` is (?:one of )?\d+(?!.{0,3}or higher)[^.;]{0,30}',t) and not higher
        k='bounded' if (low or lst) else 'or higher' if higher else 'no bound'
        n[f,k]+=1
        if k!='bounded': out.append((f,a,b,k,t))
for k,v in sorted(n.items()): print('#',*k,v)
for f,a,b,k,t in out: print(f'{a}-{b} [{k}] {t}')
