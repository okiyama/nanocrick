"""Do the unchanged lines hold on version 23's own regular worlds? Author's generator and author's model A. RULES-LIFE-008, -079, SETTLE-049, ENGINE-TICK-040, WORLD-486, PROOF-186."""
import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/cbinsp.ooJH/tm2/gym/card-year/third-model/chargebacks')
import chargebacks_world as w, chargebacks_a as ca
for name,p in (('quiet: disputes at 23 without irregular claims, tips, orders',w.quiet),('contested: the set chargebacks',w.contested)):
    recs,par,_=w.generate(p); m=ca.Model(**par); c=dict(postings=0,flags_set=0,bit6=0,low_flags=0,ticks=0,ticks_moving_0_48=0,open_flag_moves=0)
    ap=range(64*m.P0,64*m.Q0,64); prev=None
    for r in recs:
        tick=r[22]==0xFC
        if tick: before=bytes(m.table())
        m.push(r)
        if tick:
            t=bytes(m.table()); c['ticks']+=1; moved=False
            for h in ap:
                if t[h:h+48]!=before[h:h+48]: moved=True
                if t[h+56:h+60]!=before[h+56:h+60] and t[h+50]&64 and not before[h+50]&64 and before[h+48]in(0,1): c['open_flag_moves']+=1
            c['ticks_moving_0_48']+=moved
    t=bytes(m.table())
    for h in ap:
        f=t[h+50]; c['postings']+=int.from_bytes(t[h+56:h+60],'little')>0; c['flags_set']+=f!=0; c['bit6']+=f>>6&1; c['low_flags']+=f&7!=0
    print(name,len(recs),'records',c,flush=True)
