import sys; sys.path.insert(0,'.')
import joined_check as K, joined_a
ex=K.ex; gen,lane,lacks=K.FOLDERS['stand-in-complete']
for seed in range(20):
    par,recs=gen(seed)
    if par['R']<15: continue
    c=lane.Model(**par); a=K.FREE['A'](**K.parameters(par)); pays=[]
    for r in map(bytes,recs):
        x=ex.at_its_place(a,ex.chip(r)); h=int.from_bytes(r[16:20],'little'); before=bytes(c.t) if hasattr(c,'t') else c.table()
        a.push(x); c.push(r); now=bytes(c.t) if hasattr(c,'t') else c.table()
        if r[20:22]==b'\5\0' and r[22]==1: pays.append((r[64],r[68],int.from_bytes(r[24:32],'little'),now==before))
    d=K.differs(a,now)-set(lacks)
    if d and not any(joined_a.Slot(a.t,h,'PAYMENT').refused_count for h in range(a.M0,a.H0)): print(seed,d,pays)
