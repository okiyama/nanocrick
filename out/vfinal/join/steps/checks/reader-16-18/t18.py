from t10 import *
print('\n\n########')
def both(t,base,gone,looks,d1,d2,**k):
    for w in (1,0):
        print('==',t,'as is' if w else 'without')
        g,ms=go(base+(gone if w else [])+[(l,) for l in looks],R=15,end='stop',DAYS=130,**k); dump(ms,g,d1,d2)
# a cut one day late: closing day 61 (1 Mar), no step from 1 Mar 12:00 to 4 Mar
x=[opened(),part(D(1),0,1_000),claim(D(3),0,0,1_000,1,0),verdict(D(4),0,1_000,2),part(D(40),1,100_000)]
both('GAP',x,[pay(D(70),0,1_000),bounce(D(94),0,1_000,D(70))],[D(94,'14:00'),D(96,'14:00')],60,94,quiet=(D(61,'12:00'),D(64,'00:00')))
# PAY-201 : a half-denied claim is still set aside at the due day
y=[opened(),part(D(1),0,20_000),part(D(40),1,30_000),claim(D(41),0,0,20_000,1,0)]
# DISP-092, whole sum, due day still to come
z=[opened(),buy(D(1),0,30_000),buy(D(4),1,30_000),buy(D(34),2,10_000),claim(D(38),0,0,30_000,1,0),verdict(D(40),0,30_000)]
both('WHOLE SUM',z,[pay(D(60),0,1_000),bounce(D(61),0,1_000,D(60))],[D(38,'14:00'),D(40,'14:00'),D(61,'14:00'),D(62,'14:00')],30,61)
