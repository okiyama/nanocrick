import json,glob
for f in sorted(glob.glob('*/vectors.json')):
    W=json.load(open(f)); n=bad=em=no=0; Rs={}
    for v in W['vectors']:
        R=v.get('params',{}).get('R',v.get('R')); Rs[R]=Rs.get(R,0)+1; n+=1
        p=v['params']; a=p['A']
        if R is None or R<7: continue
        hit=False
        S=v.get('slots') or v.get('table') or {}
        it=S.items() if isinstance(S,dict) else S
        for k,h in it:
            b=bytes.fromhex(h).ljust(64,b'\0')
            if b[48]==2 and a<int(k)<=a+a*p["N"] and b[1]&2 and not b[1]&8: hit=True
        bad+=hit
    print(f,n,'R',Rs,'slots with charge and no bit 3:',bad, sorted(W['vectors'][0])[:12])
