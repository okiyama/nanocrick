import sys; sys.path.insert(0,sys.argv[1]+'/gym/card-year/third-model/approval-kinds')
import kinds_streams as K, kinds_check as k
lo,hi=map(int,sys.argv[2:4]); bad=[]; n=0
for s in range(lo,hi):
    d,recs=K.regular(s); m=k.new_a(d); n+=1
    for r in recs: m.push(r)
    f=[h for h in range(m.P0,m.slot_count) if m.slot(h).flags&7]
    if f: bad.append((s,f))
print(n,'regular streams; with a flag:',bad)
