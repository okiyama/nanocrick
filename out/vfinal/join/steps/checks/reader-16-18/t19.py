from t10 import *
print('\n\n########')
x=[opened(),part(D(1),0,1_000),claim(D(3),0,0,1_000,1,0),verdict(D(4),0,1_000,2),part(D(40),1,100_000),pay(D(112),3,106_405)]
g=[pay(D(70),0,1_000),bounce(D(94),0,1_000,D(70))]
for w in (1,0):
    print('== GAP paid in full on day 112','as is' if w else 'without'); gg,ms=go(x+(g if w else [])+[(D(112,'14:00'),),(D(124,'14:00'),)],quiet=(D(61,'12:00'),D(64,'00:00')),R=15,end='stop',DAYS=130)
