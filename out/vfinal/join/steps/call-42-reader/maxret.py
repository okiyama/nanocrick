"""Plant 2 of rplants.py: why the highest of the refunds counts in PAYOUT-151, not the last. R0 is taken back; R1 returned the dispute; then a part is posted and R2 comes."""
from rh import *
import cured,rplants_edits as e
rows=[opened(9_000_000,15,0),ask('1 Jan 10:10',0,300000),part('1 Jan 10:20',0,100000,0,1),claim('2 Jan 10:10',0,0,100000,1,0),refund('3 Jan 10:10',1,0,100000),part('4 Jan 10:10',0,200000,1,0),refund('5 Jan 10:10',2,0,10000),refund('6 Jan 10:10',0,0,10000),back('7 Jan 10:10',0,10000),('7 Jan 12:00',),verdict('8 Jan 10:10',0,100000),('9 Jan 00:00',)]
print('built'); go(rows,end='stop',R=14,F=3,D=1,DAYS=31)
joined_a.Model=cured.make(e.LAST); print('planted in A'); go(rows,end='stop',R=14,F=3,D=1,DAYS=31)
