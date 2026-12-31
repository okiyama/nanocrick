"""python3 vectors9.py VECTORS.json   my model on the author's vectors, by the three hashes and by every named slot."""
import sys, json, hashlib
from random_v19 import *
h=lambda b: hashlib.sha256(b).hexdigest(); bad=[]; n=0
for v in json.load(open(sys.argv[1],encoding='utf-8'))['vectors']:
    d=dict(v['params']); R=d.pop('R'); p=Params(**d); recs=[bytes.fromhex(x).ljust(128,b'\0') for x in v['records']]
    t,e,q=out(play(R,p,recs)[0]); n+=len(recs)
    if (h(t),h(e),h(q))!=(v['table_sha256'],v['egress_sha256'],v['dead_letters_sha256']): bad.append(v['name'])
    if {str(k):t[64*k:64*k+64] for k in range(len(t)//64) if any(t[64*k:64*k+64])}!={k:bytes.fromhex(x).ljust(64,b'\0') for k,x in v['slots'].items()}: bad.append((v['name'],'slots'))
print(len(json.load(open(sys.argv[1]))['vectors']),'vectors',n,'records',len(bad),'differ',bad[:5])
