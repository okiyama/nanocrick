"""python3 vectors14.py VECTORS.json   my model on the author's vectors of version 14: three hashes, every named slot; and CX4: v9's vectors at R=14."""
import sys,json,hashlib,struct; sys.dont_write_bytecode=True
from cardrules import *
bad=[];n=0;vals=0;vs=json.load(open(sys.argv[1],encoding='utf-8'))['vectors']
H=lambda b: hashlib.sha256(b).hexdigest()
for v in vs:
    d=v['params']; p=Params(d['A'],d['START_DAY'],d['DAYS'],d['N'],d['I'],d['RUN_TAG'],d['LATE_FEE_FIRST'],d['LATE_FEE_REPEAT'],d['HOLD_DAYS'],d.get('F',0),d.get('PAYOUT_DAYS',5),d.get('PAYOUT_CYCLES',6))
    m=Model(d['R'],p); n+=len(v['records'])
    for h in v['records']: m.apply(bytes.fromhex(h).ljust(128,b'\0'))
    t=bytes(m.table); e=[]
    if H(t)!=v['table_sha256']: e.append('table')
    if H(b''.join(m.egress))!=v['egress_sha256']: e.append('egress')
    if H(b''.join(m.dead))!=v['dead_letters_sha256']: e.append('dead letters')
    named={int(k):bytes.fromhex(s).ljust(64,b'\0') for k,s in v['slots'].items()}
    for i in range(len(t)//64):
        vals+=1
        if t[64*i:64*i+64]!=named.get(i,bytes(64)): e.append(('slot',i)); break
    if e: bad.append((v['name'],d['R'],e))
print(len(vs),'vectors',n,'records',vals,'slots',len(bad),'differ',bad[:6])
