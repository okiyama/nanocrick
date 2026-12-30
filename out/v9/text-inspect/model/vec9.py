"""Do the 120 vectors notice the plants that no example notices?"""
import os,sys,json,hashlib
sys.path[:0]=[os.environ['REF']]; sys.argv=['x','0','0','1']
import plant9 as P, refunds_check as ck
vs=json.load(open(os.environ['REF']+'/vectors.json'))['vectors']; five=ck.five
names=['timestamp END_NS','no lower bound','lower bound START','secondary_value','bit 0 of byte 44','amount 99,999,999','a gap in','every refund of','earlier refunds without','mark 1 counts','first REFUND','issuer']
for what,*pairs in P.W:
    if not any(n in what for n in names): continue
    mod=P.plant(pairs); hit=[]
    for v in vs:
        d=v['params']; recs=[bytes.fromhex(h).ljust(128,b'\0') for h in v['records']]
        m=ck.new_a(d,mod)
        for r in recs: m.push(r)
        t=ck.table(m); h=lambda b: hashlib.sha256(b).hexdigest()
        if h(t)!=v['table_sha256'] or h(b''.join(m.dlq))!=v['dead_letters_sha256']: hit.append(v['name'])
    print(what,'|',len(hit),hit[:4],flush=True)
