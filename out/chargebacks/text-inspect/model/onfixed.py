"""The worked examples of chargebacks on the fixed base: which values move."""
import sys, stated_v23 as S
if '-f' in sys.argv: import fixbase
import money
t=open(S.DOC).read(); n=0; bad=[]; sh=[]
for name,body in S.examples(t):
    if not __import__('re').search(r'^Run: ',body,8): continue
    try:
        w=money.Shadow(); m,at=S.run(body,each=lambda m: w.step(m,name)); k,b=S.compare(name,body,m,at)
    except StopIteration: continue
    except Exception as e: print(name,repr(e)[:200]); continue
    n+=k; bad+=b; sh+=w.bad
print(n,'values',len(bad),'differences',len(sh),'sums broken')
for b in bad[:40]: print(b)
