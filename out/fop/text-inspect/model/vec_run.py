import sys,json
from vectors_v4 import diff
from cardrules import *
V=json.load(open(sys.argv[1]))['vectors']; same=rec=0; viol=set()
for v in V:
    q=v['params']; g=lambda k:q.get(k)
    p=Params(q['A'],q['START_DAY'],q['DAYS'],q['N'],q['I'],q['RUN_TAG'],g('LATE_FEE_FIRST'),g('LATE_FEE_REPEAT'),g('HOLD_DAYS'),g('STANDIN_TIMER_MS'),g('STANDIN_MAX_AMOUNT'),g('STANDIN_DAY_SUM'),g('STANDIN_DAY_COUNT'))
    m=Model(q['R'],p); ck=Checker()
    for h in v['records']:
        if m.apply(bytes.fromhex(h).ljust(128,b'\0'))=='checkpoint': viol|={x[0] for x in ck.check(m)}
    d=diff(v,m); same+=not d; rec+=len(v['records'])
    if d: print(v['name'],d[:6])
print(same,'of',len(V),'vectors,',rec,'records, violated',viol)
