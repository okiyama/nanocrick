from t10 import *
print('\n\n########')
def both(t,base,gone,looks,d1,d2):
    for w in (1,0):
        print('==',t,'as is' if w else 'without')
        g,ms=go(base+(gone if w else [])+[(l,) for l in looks],R=15,end='stop',DAYS=130); dump(ms,g,d1,d2)
x=[opened(99_999_999,rate=9999),part(D(1),0,30_000,0,1),part(D(1),1,30_000),claim(D(13),1,1,30_000,1,0),verdict(D(19,'23:30'),1,15_000),refund(D(21,'02:30'),0,0,30_000),part(D(34),0,30_000,1,0),claim(D(72),0,0,30_000,34,2,1,3),pay(D(74),1,40_000)]
both('3248',x,[pay(D(53),0,40_000),bounce(D(93,'11:30'),0,40_000,D(53))],[D(72,'14:00'),D(74,'14:00'),D(93,'14:00')],33,92)
y=[opened(99_999_999,rate=2400),part(D(1),0,1500,0,1),part(D(4),0,1500,1,0),claim(D(44),0,0,1500,4,1,1),pay(D(65),0,2500)]
both('3340',y,[pay(D(21),1,150_000),bounce(D(81),1,150_000,D(21))],[D(44,'14:00'),D(65,'14:00'),D(81,'14:00'),D(93,'00:00')],2,92)
