from t10 import *
import itertools
print('\n\n########')
def bal(x,J=None,**k):
    import io,contextlib
    with contextlib.redirect_stdout(io.StringIO()): g,ms=go(x+[(D(126,'14:00'),)],R=15,end='stop',DAYS=130)
    l=ms['A'].ledger(0); return l.posted_balance,l.interest_sum,l.grace
P=[pay(D(53),0,40_000),bounce(D(93,'11:30'),0,40_000,D(53))]
base=[opened(99_999_999,rate=3650),part(D(1),0,30_000,0,1),part(D(1),1,30_000),claim(D(13),1,1,30_000,1,0),verdict(D(19,'23:30'),1,15_000),refund(D(21,'02:30'),0,0,30_000),part(D(34),0,30_000,1,0),claim(D(72),0,0,30_000,34,2,1,3),pay(D(74),1,40_000)]
names='open p0 p1 claim1 verdict refund part2 claim0 pay1'.split()
keep=list(range(9)); print(bal(base+P),bal(base))
for i in range(8,0,-1):
    t=[j for j in keep if j!=i]
    try: a,b=bal([base[j] for j in t]+P),bal([base[j] for j in t])
    except Exception as e: print(names[i],e); continue
    if a!=b: keep=t; print('without',names[i],a,b)
print([names[i] for i in keep])
x=[base[j] for j in keep]
for w in (1,0): print('== as is' if w else '== without'); g,ms=go(x+(P if w else [])+[(D(n,'14:00'),) for n in (33,53,56,72,75,93,94,126)],R=15,end='stop',DAYS=130); dump(ms,g,1,92)
