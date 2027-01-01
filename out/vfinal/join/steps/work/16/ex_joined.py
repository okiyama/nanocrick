import sys; sys.path.insert(0,'.')
import joined_rate, joined_a, joined_b
import rate_examples as ex
for mod in joined_a, joined_b:
    n=0; bad=[]
    for sec in ex.sections():
        try: c,e=ex.example(sec, joined_rate.lane_made(mod))
        except Exception as x: c,e=0,[repr(x)]
        n+=c; bad+=[(sec[:5],y) for y in e]
    print(mod.__name__, n, 'wrong', len(bad), *bad[:12], sep='\n  ')
