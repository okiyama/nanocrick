import sys, struct, zlib
from model import *
H=3600*10**9; MI=60*10**9
MON={1:'Jan',2:'Feb',3:'Mar',12:'Dec'}
import datetime
def ts(y,mo,d,h=0,mi=0): return ((datetime.date(y,mo,d)-datetime.date(1970,1,1)).days*86400+h*3600+mi*60)*10**9
def lab(t):
    d=datetime.datetime(1970,1,1)+datetime.timedelta(seconds=t//10**9); return f"{d.day} {MON[d.month]} {d:%H:%M}"
def T(d,h=0,mi=0,mo=1,y=2028): return ts(y,mo,d,h,mi)
f=lambda x:f"{x:,}".replace('-','−')
ST=['PENDING','OPEN','CLEARED','DECLINED','EXPIRED','REVERSED']
out=[]
def ex(name,title,ev,obs,R=4,note=None,gap=None,setup=None,cd=28,watch=(0,),dead=(),stmt=None,world=False,**kw):
    """ev: (t,kind,args); obs: tick times; gap (after,before): no TICK strictly between"""
    m=M(R=R,**kw); m.open(m.OPEN+23*H,0,50000,cd)
    ev=sorted(ev,key=lambda e:e[0]); rows=[]; lines=[]; i=0; t=m.STARTN; base=m.A*2+m.A*m.C+1
    def apply(e):
        t,k,*a=e; sl=base+a[0]; res=None
        if k=='req': m.request(t,0,a[0],a[1]); r1=m.au[0]['log'].get(a[0]-m.au[0]['base']); res={1:'approved, emitted',2:'declined, code 2'}[r1]; lines.append((t,f"`AUTH_DECIDE`, then `AUTH_RECORD`: slot {sl}, {f(a[1])}",res))
        if k=='dec': r=m.decide(t,0,a[0],a[1]); lines.append((t,f"`AUTH_DECIDE` alone: slot {sl}, {f(a[1])}",'approved, emitted' if r=='emit' else 'dropped'))
        if k=='rec': m.record(t,0,a[0],a[1]); lines.append((t,f"`AUTH_RECORD` alone: slot {sl}, {f(a[1])}",'dropped'))
        if k=='clr':
            p,mo=(a[2:4] if len(a)>2 else (0,0)); r=m.clearing(t,0,a[0],a[1],p,mo)
            lines.append((t,f"`CLEARING`: slot {sl}, {f(a[1])}"+(f", `part` {p}, `more` {mo}" if R>4 or p or mo else ''),'dead-lettered, reason 11' if r=='dead' else 'dropped'))
        if k=='rev': r=m.reversal(t,0,a[0],a[1]); lines.append((t,f"`REVERSAL`: slot {sl}, {f(a[1])}",'dead-lettered, reason 11' if r=='dead' else 'dropped'))
    while t<=m.END:
        while i<len(ev) and ev[i][0]<t: apply(ev[i]); i+=1
        if not(gap and gap[0]<t<gap[1]): m.tick(t)
        if t in obs:
            for n in watch:
                p,l,u=m.ap[0][n],m.le[0],m.au[0]
                row=[lab(t),str(base+n),f"{p['state']} `{ST[p['state']]}`",str(p['resp']),f(p['hold']),f(p['posted']),str(p['flags']),f(p['set_s'])]
                if R>4: row+=[str(p['legs']),f(p['clr']),f"0x{p['parts']:X}",f(p['rev'])]
                row+=[f(l['bal']),f(l['holds']),f(l['cp']),str(l['cpc']),f(u['otb'])]; rows.append(row)
        t+=H
    if name=='P11': lines[1:]=[(ev[1][0],'32 `CLEARING` records, one a minute from 10:00 to 10:31: slot 7, 1,000 each, `part` 0 to 31 in order, all with `more` 1','dropped, each')]
    o=[f"## {name}: {title}",""]
    dif=[f"`R = {R}`"]+[f"`{ {'HOLD':'HOLD_DAYS','START':'START_DAY'}.get(k,k)} = {f(v)}`" for k,v in kw.items()]
    if cd!=28: dif.append(f"cycle day {cd}")
    o.append('Run: '+', '.join(dif)+'.'+(f" No TICK after {lab(gap[0])} and before {lab(gap[1])}." if gap else '')); o.append('')
    if lines:
        o+=["| Record at | Record | Outcome at intake |","|---|---|---|"]+[f"| {lab(a)} | {b} | {c} |" for a,b,c in lines]+[""]
    hd=['After the TICK','Slot','`state`','`response`','`hold`','`posted`','`flags`','`settled_s`']+(['`legs`','`clearing_amount`','`parts`','`reversed_amount`'] if R>4 else [])+['`posted_balance`','`confirmed_holds`','`cycle_purchases`','`cycle_purchase_count`','`open_to_buy`']
    o+=['| '+' | '.join(hd)+' |','|'+'---|'*len(hd)]+['| '+' | '.join(r)+' |' for r in rows]+['']
    if stmt is not None:
        z=m.st[0][stmt]; o.append(f"`statement(0, {stmt})`, slot {1+2*m.A+stmt}: `previous_balance` {f(z['prev'])}, `purchases` {f(z['pur'])}, `purchase_count` {z['count']}, `payments` {z['pay']}, `new_balance` {f(z['new'])}, `minimum_due` {f(z['min'])}, `late_fee` {z['fee']}, `closing_day` {f(z['closing'])}, `cut_day` {f(z['cut'])}, `due_day` {f(z['due'])}, `flags` {z['flags']}."); o.append('')
    if world: o.append(f"`WORLD.recon_breaks` is {m.w['rec']} at the end of the run."); o.append('')
    if note: o+=[note,'']
    out.append('\n'.join(o)); return m
Q=(T(1,9,30),'req',0,30000)
# ---- R=4
ex('L1','no clearing',[Q],[T(1,10),T(8),T(9)],note='At 8 Jan 00:00 the hold is 6 days and 14 hours old, 10 hours short of its term. The expiry stands on the first day boundary after the term, not at the hour of the term.')
ex('L2','confirmed at midnight',[(T(1,23,30),'req',0,30000)],[T(2),T(8),T(8,23),T(9)],note='The step of 9 Jan 00:00 is exactly 604,800 seconds after the one that confirmed. Equality expires.')
ex('L3','confirmed one hour after midnight',[(T(2,0,30),'req',0,30000)],[T(2,1),T(9),T(10)],note='At 9 Jan 00:00 the hold is one hour short of its term and waits for the next day boundary, 23 hours past its term.')
ex('L4','cleared in the last window before the expiry',[Q,(T(8,23,30),'clr',0,30000)],[T(8,23),T(9)],note='The step posts before it looks for expiries.')
ex('L5','cleared in the first window after the expiry',[Q,(T(9,0,30),'clr',0,30000)],[T(9),T(9,1)])
ex('L6','the same clearing on both sides of the expiry',[Q,(T(8,23,30),'clr',0,30000),(T(9,0,30),'clr',0,30000)],[T(9),T(9,1)])
ex('L7','a late clearing above the approved amount',[Q,(T(9,0,30),'clr',0,35000)],[T(9,1)],note='`flags` 6 is `AFTER_END` and `OVER_CLEARED`.')
ex('L8','a late clearing below the approved amount',[Q,(T(20,12,30),'clr',0,12000)],[T(20,13)])
ex('L9','no TICK across the expiry, with a clearing',[Q,(T(9,12,0),'clr',0,30000)],[T(7,12),T(10,5)],gap=(T(7,12),T(10,5)),note='The late step posts first, and a cleared approval has no hold left to expire.')
ex('L10','no TICK across the expiry, without a clearing',[Q],[T(7,12),T(10,5)],gap=(T(7,12),T(10,5)),note='The expiry carries the time of the step that found it.')
ex('L11','a request that needs the held credit',[Q,(T(8,23,30),'req',1,40000),(T(9,0,30),'req',2,40000)],[T(9),T(9,1)],watch=(0,1,2),note='The request at 8 Jan 23:30 finds `open_to_buy` 20,000, the one at 9 Jan 00:30 finds 50,000.')
ex('L12','a late clearing after the released credit was spent',[Q,(T(9,0,30),'req',1,40000),(T(9,12,30),'clr',1,40000),(T(10,8,30),'clr',0,30000)],[T(9,13),T(10,9)],watch=(0,1),note='The account owes 70,000 against a limit of 50,000.')
ex('L13','the record leg a window late',[(T(1,22,30),'dec',0,30000),(T(2,0,10),'rec',0,30000)],[T(1,23),T(2,1),T(9),T(10)],world=True,note='The term runs from the step that confirms, 2 Jan 01:00, not from the decision.')
ex('L14','a declined request does not expire',[(T(1,9,30),'req',0,60000)],[T(1,10),T(9),T(20)])
ex('L15','a decision whose record leg never comes',[(T(1,9,30),'dec',0,30000)],[T(1,10),T(9),T(20)],world=True,note='No hold is ever created, so there is nothing to expire.')
ex('L16','expiry in the step that closes the cycle',[Q],[T(9)],cd=8,stmt=0,note='The step of 9 Jan 00:00 expires the hold and closes 8 January, the cycle day. No field of the statement shows the expiry.')
ex('L17','a late clearing on the statement',[Q,(T(9,0,30),'clr',0,30000)],[T(29)],stmt=0,note='The clearing is a purchase of the cycle in which it was posted.')
ex('L18','a term that spans 29 February',[(T(22,9,30,2),'req',0,30000)],[T(22,10,0,2),T(29,0,0,2),T(1,0,0,3)],START=21215,DAYS=60,note='Seven days from 22 Feb 10:00 end on 29 Feb 10:00. The next day boundary is 1 Mar 00:00.')
ex('L19','a term that spans the end of the year',[(T(24,23,30,12),'req',0,30000)],[T(25,0,0,12),T(31,0,0,12),T(1,0,0,1,2029)],START=21519,DAYS=62)
ex('L20','the shortest term',[Q],[T(2),T(3)],HOLD=1)
ex('L21','the same stream under version 3',[Q],[T(9),T(31)],R=3,note='Version 3 has no term: the hold is kept to the end of the run.')
# ---- R=5
ex('P1','two parts, in order',[Q,(T(2,12,30),'clr',0,12000,0,1),(T(4,12,30),'clr',0,18000,1,0)],[T(2,13),T(4,13)],R=5)
ex('P2','the final part first',[Q,(T(2,12,30),'clr',0,18000,1,0),(T(4,12,30),'clr',0,12000,0,1)],[T(2,13),T(4,13)],R=5,note='The same two parts as in P1. `posted` ends at the same amount. The final part ended the approval, so the part it overtook is posted with `AFTER_END`.')
ex('P3','two parts in one window',[Q,(T(2,12,10),'clr',0,12000,0,1),(T(2,12,20),'clr',0,18000,1,0)],[T(2,13)],R=5,note='One step posts once for an approval, so `cycle_purchase_count` is 1.')
ex('P4','a posted part does not renew the term',[Q,(T(5,12,30),'clr',0,12000,0,1),(T(14,8,30),'clr',0,18000,1,0)],[T(5,13),T(9),T(14,9)],R=5,note='The term runs from the step that confirmed, 1 Jan 10:00, and `settled_s` keeps that time while the approval is open. The expiry releases the 18,000 still held and leaves what was posted.')
ex('P12','a part in the last window of the term',[Q,(T(8,23,30),'clr',0,12000,0,1)],[T(8,23),T(9)],R=5,note='The step of 9 Jan 00:00 posts the part and then expires the rest of the hold. The part came before the end, so `flags` is 0.')
ex('P13','parts in two cycles',[Q,(T(2,12,30),'clr',0,12000,0,1),(T(4,12,30),'clr',0,18000,1,0)],[T(4),T(4,13)],R=5,cd=3,stmt=0,note='The cycle closes on 3 January. The first part is on its statement, the second in the cycle after it.')
ex('P5','the final part is below the rest',[Q,(T(2,12,30),'clr',0,12000,0,1),(T(3,12,30),'clr',0,5000,1,0)],[T(3,13)],R=5,note='The final part releases the 13,000 that nobody claimed.')
ex('P6','parts without a final one exceed the approval',[Q,(T(2,12,30),'clr',0,20000,0,1),(T(3,12,30),'clr',0,20000,1,1)],[T(2,13),T(3,13)],R=5,note='Nothing is left to hold, so the approval is `CLEARED` without a final part.')
ex('P7','a repeated part',[Q,(T(2,12,30),'clr',0,12000,0,1),(T(3,12,30),'clr',0,9000,0,0)],[T(2,13),T(3,13)],R=5,note='Part 0 is taken already. The second leg has no effect, although its amount and its `more` differ.')
ex('P8','two final parts with one number',[Q,(T(2,12,30),'clr',0,30000,0,0),(T(3,12,30),'clr',0,30000,0,0)],[T(3,13)],R=5)
ex('P9','two final parts with two numbers',[Q,(T(2,12,30),'clr',0,30000,0,0),(T(3,12,30),'clr',0,30000,1,0)],[T(2,13),T(3,13)],R=5,note='`legs` 15 has bit 3, a second final part. Both claims are on the books.')
ex('P10','a part before its request',[(T(1,8,30),'clr',0,12000,0,1),Q,(T(2,12,30),'clr',0,18000,1,0)],[T(1,9),T(1,10),T(2,13)],R=5,note='A posting without a confirmed approval ends it, as in version 1. The approval that arrives later creates no hold, and the second part is posted with `NO_APPROVAL` and `AFTER_END`, `flags` 5.')
ex('P11','all 32 parts',[Q]+[(T(1,10,k),'clr',0,1000,k,1) for k in range(32)],[T(1,11)],R=5,note='32,000 is posted against 30,000. `cycle_purchase_count` is 1, because one step posted all of it.')
# reversals
ex('R1','a full reversal',[Q,(T(2,12,30),'rev',0,30000)],[T(2,12),T(2,13)],R=5)
ex('R2','a partial reversal, then the clearing',[Q,(T(2,12,30),'rev',0,10000),(T(3,12,30),'clr',0,20000,0,0)],[T(2,13),T(3,13)],R=5,note='The partial reversal lowers the hold and leaves `settled_s` alone.')
ex('R3','two reversals that change places',[Q,(T(2,12,30),'rev',0,12000),(T(2,14,30),'rev',0,8000)],[T(2,13),T(2,15)],R=5,note='The amounts are totals. The greater one holds, whatever the order.')
ex('R4','a reversal above the approval',[Q,(T(2,12,30),'rev',0,45000)],[T(2,13)],R=5,note='`reversed_amount` keeps the excess. The account gains nothing beyond the hold.')
ex('R5','a reversal after the last clearing',[Q,(T(2,12,30),'clr',0,30000,0,0),(T(3,12,30),'rev',0,10000)],[T(2,13),T(3,13)],R=5,note='No money goes back. `OVER_CLEARED` shows that more is posted than the approval still stands at, and `settled_s` keeps the time of the posting.')
ex('R6','a clearing after a full reversal',[Q,(T(2,12,30),'rev',0,30000),(T(3,12,30),'clr',0,30000,0,0)],[T(2,13),T(3,13)],R=5)
ex('R7','a reversal and a clearing in one window',[Q,(T(2,12,10),'rev',0,30000),(T(2,12,20),'clr',0,30000,0,0)],[T(2,13)],R=5,note='The step posts before it looks at what is left, so the approval is `CLEARED`, not `REVERSED`, and the claim did not come after an end.')
ex('R8','a partial reversal before its request',[(T(1,8,30),'rev',0,10000),Q],[T(1,9),T(1,10)],R=5)
ex('R9','a full reversal before its request',[(T(1,8,30),'rev',0,30000),Q],[T(1,9),T(1,10)],R=5,note='The request is confirmed and reversed in one step.')
ex('R10','a part and a reversal that together use up the approval',[Q,(T(2,12,30),'clr',0,20000,0,1),(T(3,12,30),'rev',0,10000)],[T(2,13),T(3,13)],R=5,note='Something was posted, so the end is `CLEARED`.')
ex('R11','a partial reversal does not renew the term',[Q,(T(7,12,30),'rev',0,10000)],[T(7,13),T(9)],R=5)
ex('R12','a reversal after the expiry',[Q,(T(9,8,30),'rev',0,30000)],[T(9),T(9,9)],R=5)
ex('R13','a reversal of a declined request',[(T(1,9,30),'req',0,60000),(T(2,12,30),'rev',0,60000)],[T(2,13)],R=5)
ex('R14','the credit that a reversal returns',[Q,(T(2,12,10),'rev',0,30000),(T(2,12,30),'req',1,40000),(T(2,13,30),'req',2,40000)],[T(2,13),T(2,14)],R=5,watch=(0,1,2),note='The reversal frees credit at the step that ends its window, not at intake.')
ex('R15','a part and an expiry, then a reversal',[Q,(T(2,12,30),'clr',0,20000,0,1),(T(12,12,30),'rev',0,15000)],[T(2,13),T(10),T(12,13)],R=5,note='The approval stands at 15,000 and 20,000 is posted. `OVER_CLEARED` stands without `AFTER_END`: the posting came before the end.')
# refusals
ex('X1','a part number above 31, a `more` above 1',[Q,(T(2,12,10),'clr',0,12000,32,1),(T(2,12,20),'clr',0,12000,0,2)],[T(2,13)],R=5)
ex('X2','a reversal and a part under version 4',[Q,(T(2,12,10),'rev',0,30000),(T(2,12,20),'clr',0,12000,0,1),(T(2,12,30),'clr',0,12000,1,0)],[T(2,13)],R=4,note='In version 4 kind 6 is unknown and payload bytes 16 to 63 of a `CLEARING` must be zero.')
def rec(seq,t,dom_,kind,x,pay):
    r=bytearray(struct.pack('<QQIHBBqQIBBH',seq,t,dom_,kind,1,0xA0,x,0,0,1,0,0)+bytes(16)+pay.ljust(64,b'\0')); c=zlib.crc32(bytes(r)); r[40:44]=struct.pack('<I',c); return bytes(r),c
def show(b): h=b.hex(); return '\n'.join(h[i:i+32] for i in range(0,192,32))
if __name__=='__main__':
    b,c=rec(1008,1830331800*10**9,42,2,12345,struct.pack('<IIIHH',42,13504,77,5411,2)); assert c==0x981BC068
    k1=rec(20,T(2,12,30),7,6,10000,struct.pack('<IIIHH',1,7,77,5411,1)); k2=rec(21,T(4,12,30),7,4,18000,struct.pack('<IIIHHBB',1,7,77,5411,1,1,0)); k3=rec(22,T(2,12,30),7,4,12000,struct.pack('<IIIHHBB',1,7,77,5411,1,0,1))
    for n,(b,c) in dict(rev=k1,final=k2,part=k3).items(): print(n,hex(c),T(2,12,30),T(4,12,30)); print(show(b))
    open('/home/claude/nc/scratch/sk-approval-life/model/ex.md','w').write('\n'.join(out)); print(len(out))
