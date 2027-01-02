"""CD20 as printed, and the same case with every amount times 20: the limit of section 17 item 11 has no upper end in the text."""
from rh import *
for f in (1,20):
    print('CD20 times',f)
    for w in (1,0):
        rows=[opened(90_000_000,15,0),ask('1 Jan 10:10',0,300000*f),part('1 Jan 10:20',0,200000*f,0,1),claim('3 Jan 10:10',0,0,50000*f,1,0),claim('3 Jan 11:10',1,0,150000*f,1,0,reason=1),verdict('5 Jan 12:10',0,50000*f),refund('5 Jan 14:10',1,0,50000*f),part('7 Jan 10:10',0,100000*f,1,0),verdict('8 Jan 10:10',1,150000*f),('9 Jan 00:00',)]
        if w: rows+=[refund('5 Jan 10:10',0,0,100000*f),back('6 Jan 10:10',0,100000*f)]
        print('with' if w else 'without'); go(rows,end='stop',R=14,F=3,D=3,DAYS=31)
