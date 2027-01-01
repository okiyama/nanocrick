import sys, os, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import j20, entry_a as E, entry_check as c
W=json.load(open(os.path.join(c.HERE,'vectors.json'))); bad=refused=n=0; names=[]
for v in W['vectors']:
    p=v['params']
    if p['R']<20: continue
    n+=1
    more={**{'STANDIN_DAY%d_SUM'%k:p['STANDIN_DAY_SUM'] for k in (2,3,4)},**{'STANDIN_DAY%d_COUNT'%k:p['STANDIN_DAY_COUNT'] for k in (2,3,4)}}
    try: b=j20.J(**p,**more); a=E.Model(**p)
    except Exception: refused+=1; continue
    for h in v['records']:
        r=bytes.fromhex(h).ljust(128,b'\0'); a.push(r); b.push(r)
    d=a.table()!=b.table() or a.egress!=b.egress or a.dlq!=b.dlq
    bad+=d
    if d and v['name'][0]=='E': names.append(v['name'])
print(n,'vectors of version 20;',refused,'with parameters that version 17 refuses;',bad,'end otherwise on the joined model',names)
