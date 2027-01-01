from h import *
y=[opened(),buy('1 Jan 10:10',0,30_000),claim('26 Jan 10:10',0,0,28_000,1,0),verdict('27 Jan 10:10',0,28_000)]
def days(m,a,b):
    o=[]
    for d in range(m.START_DAY+a-1,m.START_DAY+b):
        s,k=m.figure(0,d); o.append((d-m.START_DAY+1,getattr(s,'balance%d'%k),getattr(s,'purchases%d'%k)))
    return o
for fee in (3000,0):
  for w in (1,0):
    for stop in ('25 Jan 12:00','27 Jan 12:00','28 Jan 12:00'):
        g,ms=go([r for r in y+([pay('25 Jan 10:10',0,2000),bounce('28 Jan 10:10',0,2000,'25 Jan 10:10')] if w else []) if T(r[0])<ns(stop)],R=15,LATE_FEE_FIRST=fee,LATE_FEE_REPEAT=fee,end='stop')
        for m in ms.values(): m.push(tick(ns(stop)))
        for n,m in [('A',ms['A'])]: print('fee',fee,'return' if w else 'none',stop,n,'sum',m.ledger(0).interest_sum,'bal',m.ledger(0).posted_balance,'missing',m.known(0,0,'missing') if n=='A' else '',days(m,23,27) if n=='A' else '')
