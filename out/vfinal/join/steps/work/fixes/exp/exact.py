"""Trial: from 15 on the running cycle is formed from the day figures when a dispute gives something back."""
import sys, collections; J='/tmp/claude-1000/s/932045526554/scratchpad/join/wfix/gym/card-year/third-model/joined'; sys.path.insert(0,J)
import joined_payouts as jp, joined_a, joined_examples as ex, joined_rows as jr, joined_cases as jc
A=joined_a.Model; old_set,old_end=A.set_right,A.end_dispute; n=collections.Counter()
def formed(s,a,summed):
    led=s.ledger(a); v=led.cycles_closed; z=s.statement(a,v-1) if v else None
    on=lambda d,name:(lambda t,k:getattr(t,name+str(k)))(*s.figure(a,d)); days=range(s.first_day(a),summed+1)
    if led.grace&1: q=sum(max(0,on(d,'balance')) for d in days)
    elif led.grace&2:
        u=max(0,s.known(a,v-1,'missing')); q=u*(z.due_day+1-z.cut_day)-s.lent(a,v-1,z.due_day,u)+sum(on(d,'purchases') if d<=z.due_day else max(0,on(d,'balance')) for d in days)
    else: q=sum(on(d,'purchases') for d in days)
    return max(0,q)
def end(s,a,d,state,wrong,day,summed):
    old_end(s,a,d,state,wrong,day,summed)
    if wrong and s.R>=15:
        led=s.ledger(a); q=formed(s,a,summed); n['ends']+=1
        if q!=led.interest_sum: n['other sum']+=1; n['cent-days']+=q-led.interest_sum; n['most']=max(n['most'],q-led.interest_sum); n['least']=min(n['least'],q-led.interest_sum)
        if EX: led.interest_sum=q
EX=sys.argv[1]=='1'; A.end_dispute=end
if sys.argv[2]=='without': jp.without(int(sys.argv[3]),int(sys.argv[4]),15,0)
else:
    k=lambda p:A(**{**p,'R':p.get('R',11)})
    for page in sys.argv[2:]:
        _,sections,example=ex.PAGES[page]; named=ex.named_by_the_page(page,ex.placed(A)) if 0 else None
print(dict(n))
