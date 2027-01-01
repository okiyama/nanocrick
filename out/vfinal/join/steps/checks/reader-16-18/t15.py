from t10 import *
print('\n\n########')
x=[opened(300_000,rate=3650),part(D(5),0,20_000),claim(D(25),0,0,20_000,5,1),part(D(44),1,300_000)]
for name,gap in (('hourly',None),('82-84',(D(82,'00:00'),D(84,'00:00'))),('91-93',(D(91,'00:00'),D(93,'00:00')))):
  for R in (11,15):
    print('==',name,R); g,ms=go(x+[(D(84,'14:00'),),(D(86,'14:00'),),(D(93,'14:00'),)],quiet=gap,R=R,end='stop',DAYS=130)
