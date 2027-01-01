from t10 import *
print('\n\n########')
def both(t,base,gone,looks,d1,d2):
    for w in (1,0):
        print('==',t,'as is' if w else 'without')
        g,ms=go(base+(gone if w else [])+[(l,) for l in looks],R=15,end='stop',DAYS=130); dump(ms,g,d1,d2)
x=[opened(300_000,rate=3650),part(D(5),0,20_000),claim(D(25),0,0,20_000,5,1),part(D(44),1,300_000)]
both('2924',x,[pay(D(53),0,40_000),bounce(D(93),0,40_000,D(53))],[D(91,'14:00'),D(92,'14:00'),D(93,'14:00'),D(95,'14:00')],53,94)
y=[opened(99_999_999,rate=2400),part(D(1),0,1500,0,1),part(D(4),0,1500,1,0),claim(D(44),0,0,1500,4,1,1)]
both('3340',y,[pay(D(21),1,150_000),bounce(D(81),1,150_000,D(21))],[D(81,'14:00'),D(93,'14:00')],1,92)
