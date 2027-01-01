import re
S='/tmp/claude-1000/s/932045526554/scratchpad/join/'; P='/home/julian/Projects/nanocrick-notes/out/vfinal/join/steps/14-15-FIXES.md'
rows=[]
def r(n):
    last='?'
    for g in ('AA','AB','AC','AD','AE','AF'):
        m=re.search(r'^%s exit (\d+) \d+ s: *(.*)$'%re.escape(n),open(S+'reports/fix-docs/'+g).read(),re.M)
        if m: last='exit '+m[1]
    return last
T=[('Examples of every page and every later version on both joined models; the 79 cases by hand','`joined_check.py examples`, `cases`, `later`; `joined_rows.py`; `joined_hand.py`',('examples','cases','e-later','rows2','hand')),
('14 folders\' streams on both joined models and their own','`joined_check.py compare`',('compare',)),
('Payouts and take-backs, 200 streams each at 14, 15, 17, 20 and 21: 0 wrong','`joined_payouts.py`',('e-p14','e-p15','e-p17','e-p20','e-p21')),
('The same records without the returned payments, 200 streams at 15: 0 wrong, and 1 left out (item 1)','`joined_payouts.py without`',('e-without',)),
('Offers beside refunds, 200 streams each at 16 and 21','`joined_rate.py runs`, `lane`',('e-r16','e-r21','e-lane')),
('Folder of 11: examples, 200 streams','`disputes_check.py`, `disputes_refunds.py`',('f-dis-ex','f-dis-runs','e-dis')),
('Folder of 14: examples, 200 streams, vectors','`credit_check.py`',('credit-ex','f-credit-cmp','f-credit-vec')),
('Folder of 15: examples, planted images, 200 streams, vectors','`pay_check.py`',('pay-ex','pay-planted','pay-compare','pay-same','f-pay-cmp','f-pay-vec')),
('Folder of 15: 53 of 60 misreadings are noticed, the same seven are not as at step 16','`pay_check.py misreadings`',('pay-mis',)),
('Vectors of the joined models','`joined_vectors.py check`',('e-vec',)),
('The documents: numbers, lines, facts','the `_prose` and `_docs` scripts of ten folders',('dis-prose','kinds-prose','parts-prose','refunds-prose','interest-prose','rate-prose','pay-prose','credit-prose','kinds-lines','tokens-facts','entry-facts','numbers-facts','numbers-lines'))]
o='| What | Script | Result |\n|---|---|---|\n'
for a,b,c in T:
    got=[r(n) for n in c]; print(a[:40],dict(zip(c,got)))
    o+='| %s | %s | %s |\n'%(a,b,'exit 0' if set(got)=={'exit 0'} else ', '.join(sorted(set(got))))
open(S+'w18/fixtable.md','w').write(o)

t=open(P,encoding='utf-8').read(); assert '@CHECKS@' in t
t=t.replace('@CHECKS@',o.rstrip()).replace('@HEAD@','19f04640'); open(P,'w',encoding='utf-8').write(t)
