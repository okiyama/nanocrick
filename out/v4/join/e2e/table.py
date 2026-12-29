#!/usr/bin/env python3
"""table.py DIR : reads ingress.bin, egress.bin, dlq.bin and export.bin of a finished run by the byte layouts of
rules-design.md and says what became of every approval; no code of the repository is used."""
import struct, sys, collections, os
d=sys.argv[1]; m=dict(l.split(' = ',1) for l in open(d+'/ingress.manifest').read().splitlines())
rec=lambda f:(lambda b:[b[i:i+128] for i in range(0,len(b),128)])(open(os.path.join(d,f),'rb').read())
A,N,H=int(m['accounts']),int(m['approvals_per_account']),int(m['hold_days'])
img=open(d+'/export.bin','rb').read(); slots=img[4096:]
C=int(m['statements_per_account']); base=1+2*A+A*C
print('slots',len(slots)//64,'manifest',m['slot_count'],'| approvals from slot',base)
state=collections.Counter(); rows={}
for s in range(base,base+A*N):
    b=slots[64*s:64*s+64]
    if not any(b): continue
    st,resp,fl=b[48],b[49],b[50]; hold,posted,sec=struct.unpack('<III',b[52:64]); rows[s]=(st,resp,fl,hold,posted,sec,b[0])
    state[(st,fl)]+=1
print('approvals by (state, flags):',dict(sorted(state.items())))
ex=[s for s,r in rows.items() if r[0]==4]; print('EXPIRED',len(ex),'| of them posted',[ (s,rows[s]) for s in ex if rows[s][4]])
open_=[s for s,r in rows.items() if r[0]==1]
start=min(r[5] for r in rows.values() if r[5]) if rows else 0
last=max(struct.unpack('<Q',slots[8:16])[0],0); 
import datetime
t0=int(datetime.datetime.fromisoformat(m['start_date']+'T00:00:00+00:00').timestamp()); OPEN=t0-86400
end=last//10**9-OPEN
print('last step at',datetime.datetime.fromtimestamp(last//10**9,datetime.timezone.utc),'| OPEN at the end',len(open_))
for s in open_:
    due=rows[s][5]+H*86400; due=-(-due//86400)*86400
    print('  slot',s,'confirmed',datetime.datetime.fromtimestamp(rows[s][5]+OPEN,datetime.timezone.utc),'would expire',datetime.datetime.fromtimestamp(due+OPEN,datetime.timezone.utc),'after the last step' if due>end else 'OVERDUE','| legs',rows[s][6])
print('manifest: never cleared',m['approvals_never_cleared'],'| clearings beyond the range',m['clearings_beyond_range'],'| expected approved',m['requests_expected_approved'])
print('dead letters',len(rec('dlq.bin')),'egress',len(rec('egress.bin')))
cl={struct.unpack('<I',r[68:72])[0] for r in rec('ingress.bin') if r[:]and r[64:]and struct.unpack('<I',r[68:72])[0]>=base and rows.get(struct.unpack('<I',r[68:72])[0],(0,)*7)[6]&2}
print('approvals approved without a clearing leg in the table:',sum(1 for r in rows.values() if r[0] in(1,4) and not r[6]&2),'(expired',sum(1 for r in rows.values() if r[0]==4 and not r[6]&2),', open',sum(1 for r in rows.values() if r[0]==1 and not r[6]&2),')')
