import sys; sys.path.insert(0,'.')
import joined_check as K
ex=K.ex
for name in ('approval-kinds-examples.md','credit-balance-examples.md','disputes-refunds-examples.md','disputes-examples.md'):
    own=ex.PAGES[name][0]
    got=ex.play(name,lambda par:K.MODELS['A']({**par,'R':15 if par['R']==own else par['R']}))
    bad=[g for g in got if g[2]]
    print(name,len(got),sum(g[1] for g in got),'bad',len(bad),flush=True)
    for g in bad: print('  ',g[0][:30],len(g[2]),str(g[2][:2])[:260])
