#!/usr/bin/env python3
"""Plays the author's 160 vectors on my model.  vectors_v24.py FILE"""
import sys, json, hashlib, collections; sys.dont_write_bytecode=True
from cardrules import *; from random_v24 import play, out
V=json.load(open(sys.argv[1]))['vectors']; bad=[]; n=0; h=lambda b:hashlib.sha256(b).hexdigest()
for v in V:
    d=v['params']; recs=[bytes.fromhex(r).ljust(128,b'\0') for r in v['records']]; n+=len(recs)
    p=Params(d['A'],d['START_DAY'],d['DAYS'],d['N'],d['I'],d['RUN_TAG'],d.get('LATE_FEE_FIRST',0),d.get('LATE_FEE_REPEAT',0),d.get('HOLD_DAYS',0),d.get('Q',0))
    m,_,_,viol=play(d['R'],p,recs,check=True); t,e,q=out(m)
    dl=[[q[i+45],q[i+46]+256*q[i+47]] for i in range(0,len(q),128)]
    if (h(t),h(e),h(q),dl)!=(v['table_sha256'],v['egress_sha256'],v['dead_letters_sha256'],v['dead_letters']): bad.append((v['name'],'differs'))
    if 'payout' in v:
        got=[list(m.asked(a).values()) for a in range(d['A'])]; npay=globals().get('npay',0)+1
        if got!=v['payout']: bad.append((v['name'],'payout',got,v['payout']))
    if viol: bad.append((v['name'],sorted(viol)))
print(globals().get('npay',0),'with a payout',end='; '); print(len(V),'vectors',n,'records',len(bad),'faults',bad[:8])
