from fees_world import *
res=[run(a) for a in range(48)]
F=floor(res)
for k in ['six apart','seven apart','first capped']:
    print(k,[(a,c,res[a][0],'fee',res[a][2][c]['fee'],'min before',res[a][2][c-1]['min']) for a,c in F[k]])
print('with c>=6:',{k:sum(c>=6 for a,c in v) for k,v in F.items()})
# every gap of exactly seven, whatever the minimum
print('gaps of 7:',[(a,c,st[c-1]['min']) for a,(b,n,st) in enumerate(res) for c in range(8,len(st)) if st[c]['fee'] and st[c-7]['fee'] and not any(z['fee'] for z in st[c-6:c])])
# default amounts: does a look back of 7 differ?
print('defaults 3000/4100, look back 7 differs for',sum(run(a,7,3000,4100)[2]!=run(a,6,3000,4100)[2] for a in range(48)))
# minimum cut to 16 bits in the cap
print('minima above 65,535:',sum(z['min']>65535 for r in res for z in r[2]))
m=4294967295; print('TICK-027: right',min(65535,m),'u16 cut',min(65535,m&0xffff),'i32 cut, stored in u16',min(65535,-1)&0xffff)
m=65536; print('with 65,536 and 3,000: right',min(3000,m),'u16 cut',min(3000,m&0xffff))
