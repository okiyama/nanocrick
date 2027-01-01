"""The examples of one page at another rules version, on both joined models: what differs from the page.
usage: python3 play.py CLONE_DIR PAGE FROM TO...     e.g. play.py $WORK/c19 account-openings-examples.md 18 20 21"""
import sys
sys.dont_write_bytecode=True; sys.path.insert(0,sys.argv[1]+'/gym/card-year/third-model/joined')
import joined_check as c, joined_examples as ex
page,a,to=sys.argv[2],int(sys.argv[3]),[int(x) for x in sys.argv[4:]]
for v in to:
    for model,make in c.MODELS.items():
        g=ex.play(page,c.opened_before(lambda par: make({**par,'R':v if par['R']==a else par['R']})))
        print('model',model,'at',v,len(g),'examples',sum(x[1] for x in g),'values,',sum(1 for x in g if x[2]),'differ')
        for x in g:
            if x[2]: print('  ',x[0],str(x[2][:2])[:400])
