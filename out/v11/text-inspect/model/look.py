import sys
from hard import *
import cardrules.v11 as v
if '--fix' in sys.argv: import fix
from story import show
seed=int(sys.argv[1]); p,ev,ticks,items,claims=build(seed); print(p); print('items (n,part,day,amount,more)',[(i[0],i[1],i[2]-p.START_DAY,i[3]) for i in items]); print('claims (k,_,n,part,x,claim day,reason,verdict day,v)',[(c[0],c[1],c[2],c[3],c[4],c[5]-p.START_DAY,c[6],c[7] and c[7]-p.START_DAY,c[8]) for c in claims])
print('payments',[(e[0]//DAY_NS-p.START_DAY,int.from_bytes(e[1][24:32],'little')) for e in sorted(ev,key=lambda e:e[0]) if e[2][0]=='pay'])
m,o=play(p,ev,ticks); print('rate',m.auth(0).rate, 'due/cut',[(m.statement(0,c).cut_day-p.START_DAY,m.statement(0,c).due_day-p.START_DAY) for c in range(m.ledger(0).cycles_closed)]); show(m,'v11'); w=twin(p,ev,ticks,items,m); m8,o8=play(p,w[1],ticks,8); show(m8,'without')
print([ (d-p.START_DAY,o8[d][0]-o[d][0]) for d in ticks if o8[d][0]!=o[d][0] and (d-1 not in o or o8[d][0]-o[d][0]!=o8.get(d-1,(0,))[0]-o.get(d-1,(0,))[0])][:20])
