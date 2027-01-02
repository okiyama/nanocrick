"""PAYOUT-104 counts what the take-back puts on, after stays: 60,000 refunded, 30,000 of them won; 30,000 to put on; room 40,000, 30,000 or 29,999."""
from rh import *
import cured
bad=cured.make(("r.marks & PAID_SINCE or room < off:","r.marks & PAID_SINCE or room < off + stays:"))
# the limit is 100,000 and the first purchase stands in it until the refund, so the other purchase comes after the refund
def play(other): go([opened(100000,15,0),buy('1 Jan 10:10',0,60000),claim('5 Jan 13:10',0,0,30000,1,0),refund('10 Jan 10:10',0,0,60000),buy('10 Jan 14:10',1,other),verdict('11 Jan 10:10',0,30000),back('11 Jan 11:10',0,60000),('11 Jan 12:00',)],end='stop',R=14,F=2,D=2,DAYS=60)
for o in (60000,70000,70001): print('other purchase',o); play(o)
joined_a.Model=bad; print('planted in A'); play(60000)
