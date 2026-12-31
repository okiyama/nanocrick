"""My own errors in the author's model B, one at a time: the first example of the text that breaks, else a difference on the author's streams (30 seeds), else NOTHING. (plants.py holds the list.)"""
import sys,itertools; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/cbinsp.ooJH/pl/gym/card-year/third-model/chargebacks'); sys.argv=['x','none','/tmp/claude-1000/s/932045526554/scratchpad/cbinsp.ooJH/pl']
import chargebacks_check as cc, chargebacks_examples as ex
src=open('/tmp/claude-1000/s/932045526554/scratchpad/cbinsp.ooJH/model2/plants.py').read(); ns={}; exec(src[src.index('MODELS=['):src.index('EXA=[')],ns)
S=ex.sections(); cases=None; miss=n=0
for name,o,w in ns['MODELS']:
    if o==w: continue
    if cc.chargebacks_b and open(cc.chargebacks_b.__file__).read().count(o)!=1: print('not one place:',name); continue
    make=cc.planted_card(cc.plant([(o,w)])); ex.RUNS.clear(); hit=[]
    for s in S:
        try: bad=ex.example(s,make)[1]
        except cc.BROKEN: bad=True
        if bad: hit.append(s.split(':')[0]); break
    by='example '+hit[0] if hit else None
    if not by:
        if cases is None: cases=[c for c in cc.pool(30) if c[1]['R']==23]
        c=next((c for c in cases if cc.shows(make,*c[1:])),None); by='no example; stream '+c[0] if c else 'NOTHING'
    n+=1; miss+=not hit; print('models |',name,'|',by,flush=True)
print('models',n,'planted',miss,'noticed by no example')
