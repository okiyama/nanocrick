"""Step 18: bit 1 of `flags` on the page of examples, from both joined models.  usage: flags.py CLONE"""
import sys,re
sys.dont_write_bytecode=True; W=sys.argv[1]; P=W+'/docs/intent/gym/card-year/rules/account-openings-examples.md'
sys.path.insert(0,W+'/gym/card-year/third-model/joined')
import joined_check as c, joined_examples as ex
got=[ex.play('account-openings-examples.md',m) for m in c.MODELS.values()]
t=open(P,encoding='utf-8').read(); n=0
for g,h in zip(*got):
    assert g[2]==h[2],(g,h)
    for e in g[2]:
        assert isinstance(e[0],tuple) and e[0][1]=='flags' and e[2]==e[4]|2,(g[0],e)
        i=re.search(r'^## %s:'%g[0].split(':')[0],t,re.M).start(); z=int(e[0][0].split()[-1]); j=t.find('\n## ',i+5)
        s=t[i:j if j>0 else None]; m=re.findall(r'^`statement\(\d, \d\)`, slot %d: .*`flags` %d\.$'%(z,e[4]),s,re.M); assert len(m)==1,(g[0],z,m)
        s2=s.replace(m[0],m[0][:-len('%d.'%e[4])]+'%d.'%e[2]); t=t[:i]+s2+(t[j:] if j>0 else ''); n+=1
a='A day number is followed by its date.'
assert t.count(a)==1; t=t.replace(a,a+' Bit 1 of `flags` (the value 2) is `NO_GRACE`: the statement before was not paid in full by its due day (`interest-design.md`). The accounts have the rate 0, so nothing is charged.')
a='- An account is open only where an `ACCOUNT_OPEN` says so.'
assert t.count(a)==1; t=t.replace(a,a+'\n- Everything that versions 8 to 17 add is left out: the rate is 0, the requests read the chip and carry the right value, and no number, refund, dispute, payout or offer occurs. The slots of these versions stand behind the ones named here.')
open(P,'w',encoding='utf-8').write(t); print('flags',n)
