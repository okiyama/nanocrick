from h import *
for day,posted in (('1 Jan 10:10',1),('5 Jan 15:00',5)):
  for cl in ('6 Jan 10:10','8 Jan 10:10'):
    print('##### A posted',day,'claimed',cl)
    x=[opened(at='5 Jan 14:00',day=15),part(day,0,10_000),buy('5 Jan 16:00',1,20_000),claim(cl,0,0,10_000,posted,0),('9 Jan 09:00',),verdict('9 Jan 10:10',0,10_000),('9 Jan 12:00',),('25 Jan 12:00',),('16 Feb 12:00',)]
    go(x,R=18)
