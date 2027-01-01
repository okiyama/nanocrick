from t10 import *
print('\n\n########')
x=[opened(99_999_999,rate=9999),part(D(1),0,30_000,0,1),part(D(1),1,30_000),claim(D(13),1,1,30_000,1,0),verdict(D(19,'23:30'),1,15_000),refund(D(21,'02:30'),0,0,30_000),part(D(34),0,30_000,1,0),pay(D(53),0,40_000),claim(D(72),0,0,30_000,34,2,1,1),pay(D(74),1,40_000)]
# the verdict of 15,000 for the cardholder, claim reasons as drawn
pr('3248',x,[],[D(93,'11:00')],33,92)
