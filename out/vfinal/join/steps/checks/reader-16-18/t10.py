from h import *
def dump(ms,g,d1,d2):
    m=ms['A']; o=[]
    for d in range(m.START_DAY+d1-1,m.START_DAY+d2):
        s,k=m.figure(0,d); o.append((getattr(s,'balance%d'%k),getattr(s,'purchases%d'%k)))
    out=[];n=d1
    for i,v in enumerate(o):
        if i==0 or v!=o[i-1]: out.append(('day',d1+i,v))
    print('   days',out); print('   missing',[m.known(0,c,'missing') for c in range(m.ledger(0).cycles_closed)])
D=lambda n,h='12:10':(datetime.date(2028,1,1)+datetime.timedelta(n-1)).strftime('%-d %b ')+h
import datetime
def pr(t,x,p,looks,d1,d2,rate_par={}):
    for w in (1,0):
        print('==',t,'as is' if w else 'without')
        g,ms=go(x+(p if w else [])+[(l,) for l in looks],R=15,end='stop',DAYS=130,**rate_par); dump(ms,g,d1,d2)
x=[opened(rate=2400),part(D(1),0,30_000,0,1),part(D(4),0,30_000,1,0),part(D(34),1,10_000),claim(D(38),0,0,30_000,1,0),verdict(D(55),0,30_000)]
pr('1431',x,[pay(D(60),0,2500),bounce(D(63),0,2500,D(60))],[D(55,'14:00'),D(63,'14:00')],1,62)
