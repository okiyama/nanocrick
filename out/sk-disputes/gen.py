import sys,struct,zlib,re
from model import *
J=ed(2028,1,1)
MON='Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec'.split()
def ts(x):
  d=dat(x//DAY); r=x%DAY; s=f'{d.day} {MON[d.month-1]} {d.year} {r//H:02}:{r%H//60:02}'; return s+(f':{r%60:02}' if r%60 else '')
n_=lambda v:f'{v:,}'.replace('-','−')
OUT=[]; P=OUT.append
STN={0:'0',1:'1 `OPEN`',2:'2 `CREDITED`',3:'3 `CREDITED_PART`',4:'4 `DENIED`',5:'5 `LAPSED`',6:'6 `REFUSED_NOT_OPEN`',7:'7 `REFUSED_NOT_POSTED`',8:'8 `REFUSED_DUPLICATE`',9:'9 `REFUSED_LATE`'}
def case(id,title,ev,at,days=60,start=J,cd=1,opened=True,skip=None,intro='',note='',stm=()):
  a=A(start,days,cd,4,opened=opened); full=[]
  for e in ev:
    k=e[0]
    if k=='buy': full.append((ed(*e[1])*DAY+15*H+900,'clearing',(e[2],e[3])))
    elif k=='pay': full.append((e[1],'payment',(e[2],)))
    elif k=='claim': full.append((e[1],'claim',e[2:]))
    elif k=='ver': full.append((e[1],'verdict',e[2:]))
  sn=run(a,full,skip=skip or (lambda t:False),snaps=at)
  C=a.C; ds=lambda k:21+2*C+k
  P(f'### {id}. {title}\n')
  s=[]
  if start!=J or days!=60 or cd!=1: s.append(f'`START_DAY = {n_(start)}` ({ts(start*DAY)[:-6]}), `DAYS = {days}` (`C = {C}`), cycle day {cd}.')
  if intro: s.append(intro)
  if s: P(' '.join(s)+'\n')
  P('| Input | |\n|---|---|')
  for e in ev:
    k=e[0]
    if k=='buy': P(f'| purchase, request number {e[2]} | {n_(e[3])}, {ts(ed(*e[1])*DAY)[:-6]} |')
    elif k=='pay': P(f'| `PAYMENT` | {n_(e[2])}, {ts(e[1])} |')
    elif k=='claim': P(f'| `DISPUTE_CLAIM` to `dispute(0, {e[2]})` (slot {ds(e[2])}) | request number {e[3]}, {n_(e[4])}, reason {e[5]}, {ts(e[1])} |')
    else: P(f'| `DISPUTE_VERDICT` to `dispute(0, {e[2]})` (slot {ds(e[2])}) | {"`UPHELD`" if e[3]==1 else "`DENIED`"}, {n_(e[4])}, {ts(e[1])} |')
  P('\n| After the TICK at | Result |\n|---|---|')
  for S in at:
    b=sn[S]; r=[]
    for k,q in enumerate(b.d):
      if q['claim'] or q['verdict']:
        x=f'`dispute(0, {k})`: `state` {STN[q["state"]]}'
        if 1<=q['state']<=5: x+=f', `opened_day` {n_(q["opened_day"])} ({ts(q["opened_day"]*DAY)[:-6]}), `resolve_by` {n_(q["resolve_by"])} ({ts(q["resolve_by"]*DAY)[:-6]}), `closed_cycle` {q["closed_cycle"]}, `credited` {n_(q["credited"])}, `fee_credited` {n_(q["fee"])}'
        r.append(x)
    r.append(f'`ledger(0)`: `posted_balance` {n_(b.bal)}, `past_due` {b.pd}, `cycle_late_fee` {n_(b.cf)}, `cycles_closed` {b.v}')
    if b.open: r.append(f'`auth(0)`: `open_to_buy` {n_(1000000-b.bal)}')
    P(f'| {ts(S)} | '+'. '.join(r)+' |')
  a=sn[at[-1]]
  if a.st and stm is not None:
    P('\n| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |\n|---|---|---|---|---|---|---|---|---|---|')
    for c,z in enumerate(a.st): P(f'| S{c} | {n_(z["prev"])} | {n_(z["pur"])} | {n_(z["pay"])} | {n_(z["fee"])} | {n_(z["new"])} | {n_(z["min"])} | {z["flags"]} | {n_(z["cut"])} | {n_(z["due"])} |')
  if note: P('\n'+note)
  P('')
  return a
B=lambda n,x,d=(2028,1,1):('buy',d,n,x)
def T(m,d,h=0,y=2028): return t(y,m,d,h)
exec(open('cases.py').read())
