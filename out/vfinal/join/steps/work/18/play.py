import sys; sys.path.insert(0,'.')
import joined_check as c, joined_examples as ex
R=[int(x) for x in sys.argv[1:]] or [18]
for v in R:
  for model,make in c.MODELS.items():
    m=(lambda par,make=make: make({**par,'R':v if par['R']==18 else par['R']}))
    g=ex.play('account-openings-examples.md',m); print(model,v,len(g),sum(x[1] for x in g))
    for x in g:
        if x[2]: print('  ',x[0],x[1],str(x[2][:2])[:420])
