import sys; sys.path.insert(0,'.')
import joined_check as jc
ex=jc.ex; lane=ex.beside
for kind,f in lane.FIELDS.items(): lane.F[kind].update(f)
ev=lane.drawn(int(sys.argv[1]));
for e in sorted(ev,key=lambda e:e[0]): print(e)
plain=lane.Model
res={}
for n,make in {'lane':plain,**{k:(lambda make=m,**p: ex.Beside(make,{**p,'R':11})) for k,m in jc.MODELS.items()}}.items():
    lane.Model=make; out={}
    def look(m,day):
        b=(bytes(m.m.t) if hasattr(m,'m') else b''.join(bytes(m.slot(h).b) for h in range(m.slot_count)))
        out[day]=b
    lane.play(lane.drawn(int(sys.argv[1])),look=look,**lane.HIGH); res[n]=out
lane.Model=plain
m=plain(**lane.RUN)
import joined_a
g=joined_a.Model(**{**lane.RUN,'R':11})
for day in range(int(sys.argv[2]),int(sys.argv[3])):
    for n,o in res.items():
        t=o[day]; ds=[t[64*(g.D0+k):64*(g.D0+k)+64] for k in range(3)]
        i4=lambda b,x:int.from_bytes(b[x:x+4],'little')
        print(day,n,[{f:int.from_bytes(d[o_:o_+w],'little') for f,(o_,w,_) in joined_a.F['DISPUTE'].items() if f in('state','disputed','credited','fee_credited','interest_credited','refunded','closed_cycle')} for d in ds if any(d)], 'bal',int.from_bytes(t[64*g.L0:64*g.L0+8],'little',signed=True),int.from_bytes(t[64*g.L0+40:64*g.L0+48],'little'))
