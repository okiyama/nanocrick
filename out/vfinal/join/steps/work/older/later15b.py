import sys; sys.path.insert(0,'.')
import joined_check as K, joined_a
ex=K.ex
F=type('Free',(joined_a.Model,),{'held':lambda m,a,d:0})
for name in ('approval-kinds-examples.md','credit-balance-examples.md'):
    own=ex.PAGES[name][0]
    got=ex.play(name,lambda par:F(**{**par,'R':15 if par['R']==own else par['R']}))
    for g in got:
        if g[2]: print('  ',g[0][:30],len(g[2]),str(g[2][:3])[:400])
