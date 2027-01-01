import sys; sys.dont_write_bytecode=True
sys.path.insert(0,sys.argv[1]+'/gym/card-year/third-model/joined')
import joined_check as c, joined_examples as ex
for n in ('disputes-examples.md','disputes-refunds-examples.md'):
    m=c.MODELS[sys.argv[2]]
    got=ex.play(n,c.opened_before(lambda par: m({**par,'R':18 if par['R']==11 else par['R']})))
    bad=[g for g in got if g[2]]; print(n,len(got),len(bad),[str(b)[:300] for b in bad[:5]])
