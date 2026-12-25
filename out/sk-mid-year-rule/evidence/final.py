import io,contextlib
with contextlib.redirect_stdout(io.StringIO()):
    from switch import *
for n in (1,38,39,40,41,42): print('T epoch',n,sha(T.tab[n]))
print('T end',sha(T.end)); print('T egress records',[ (o.ENVELOPE.unpack_from(e)[2],struct.unpack_from('<I',e,68)[0]) for _,e in T.eg])
print('v3 end',sha(allold.end))
b39=Run(p,st,[(39,3),(None,4)]); print('E39 end==v3?',b39.end==allold.end,sha(b39.end))
g=Run(p,st,[(40,4),(None,3)]); print('gone end',sha(g.end)); show_all(g,42,[(1,A)])
z=with_edit(zero_count,40); print('zero40 end',sha(z.end)); show_all(z,42,[(1,A)]); show_all(z,61,[(1,A)]); show_all(z,40,[])
k=[x for x in range(1,62) if z.tab[x]!=T.tab[x]]; print('zero40 differs at',k[0],k[-1])
e=with_edit(wipe,38); print('wipe differs',[x for x in range(1,62) if e.tab[x]!=T.tab[x]][:1], [struct.unpack_from('<I',r,68)[0] for _,r in e.eg]); show_all(e,39,[(0,o.World),(1,A)])
e39=[x for x in range(1,62) if b39.tab[x]!=T.tab[x]]; print(e39[0]); show_all(b39,39,[(1,A)]); show_all(b39,40,[(1,A)])
print('mid table31',sha(T2.tab[31]),'32',sha(T2.tab[32]))
# repeated leg after kill at 40: request 3 repeated 9 Feb 09:00
Yr=Y+dec(p,'02-09T09:10',0,3,1000); r=Run(p,stream(p,Yr),reload_every=True); print('repeat after resume',r.end==T.end,len(r.eg)); 
# request-one-left Z
z=Run(p,stream(p,Z),reload_every=True); print('Z',sha(z.end),len(z.eg))
import cases
