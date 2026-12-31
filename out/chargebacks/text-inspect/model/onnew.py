"""Point 7: model A of ad75ea3f over the disputes model of df5829d6 (an adapter of my own, ~30 lines, in tmj/). Examples; the pair; withdrawn late."""
import sys; sys.dont_write_bytecode=True
T='/tmp/claude-1000/s/932045526554/scratchpad/cbinsp.ooJH/tmj/gym/card-year/third-model/'
sys.path.insert(0,T+'chargebacks'); sys.path.insert(0,T+'disputes')
import chargebacks_a as A, chargebacks_examples as ex
import types; sys.modules['chargebacks_check']=types.ModuleType('chargebacks_check')
from cardrules import *; from cardrules.records import *
from pair import evs; from cases import P0,at,Y
from three import dic
def show(name,p,ev,days,skip=(),R=23,quiet=False):
    d=dic(p); 
    if R==11: d={k:v for k,v in d.items() if k not in('H','SEND_DAYS','ANSWER_DAYS','TIP_PERCENT')}; d['R']=11
    m=A.Model(**d); m.push(account_open(p,0,Y*DAY_NS,99999999,1,rate=0))
    for x in range(days):
        for dd,_,b in sorted(ev,key=lambda e:e[:2]):
            if dd==x: m.push(b)
        if x+1 not in skip: m.push(tick((Y+x+1)*DAY_NS)); m.push(checkpoint((Y+x+1)*DAY_NS,x+1))
    l=m.ledger(0); out=[('D',{f:getattr(e,f) for f in('state','disputed','credited','turn','beside','credited_on')}) for e in m.disputes(0)]+[('X',x.state,x.credited,x.left_out_0,x.left_of_0) for x in m.exchanges(0)]+[('S',c,m.statement(0,c).new_balance,m.statement(0,c).flags,m.statement(0,c).interest_sum) for c in range(l.cycles_closed)]+[('L',l.posted_balance,l.past_due,l.grace,l.interest_sum)]
    if not quiet: print('==',name,*out,sep='\n   ')
    return out
if __name__=='__main__':
    for old in (False,True):
        A.OLD129=old; ex.RUNS.clear() if hasattr(ex,'RUNS') else None; n=bad=0
        for s in ex.sections():
            r=ex.example(s,lambda d: A.Model(**d)); n+=r[0] if isinstance(r[0],int) else 0; bad+=len(r[1])
            if r[1]: print(s.split(':')[0],r[1][:2])
        print('129 as it stands' if old else '129 with the day of DISP-140',n,'values',bad,'wrong')
    A.OLD129=False; p=P0(DAYS=60); show('A',p,evs(p,3),60); show('B',p,evs(p,8),60)
    # no order at all: a claim withdrawn on 29 Jan, no TICK from 27 to 30 Jan. By hand, days 26 to 28 at 30,000 and 29, 30 at 90,000 by DISP-140; all five at 90,000 by 129 as it stands
    w=[(0,43200,part(p,0,0,at(0),60000,0,0)),(0,43201,part(p,0,1,at(0,43201),40000,0,0)),(4,43200,claim(p,0,0,at(4),60000,1,0,0,0,Y)),(9,43200,payment(p,0,0,at(9),10000)),(28,43200,verdict(p,0,0,at(28),60000,3))]
    p=P0(DAYS=30); skip=range(26,30)
    for R,old in((11,False),(23,False),(23,True)):
        A.OLD129=old; print(R,'129 as it stands' if old else 'DISP-140',show('',p,w,30,skip=skip,R=R)[-1])
