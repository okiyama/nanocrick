"""Fork 1 in figures: take-backs that are whole, in time and with a reason, by what refuses them."""
import collections,sys
sys.path.insert(0,'/home/julian/Projects/nanocrick-v14-text/gym/card-year/third-model/credit-balance')
import credit_a as A, credit_check as C, credit_world as W
class M(A.Model):
    five=True; log=None
    def take_back(self,a,r,led,day):
        x=r.refund_amount
        whole=r.state==1 and r.take_back_amount==x and 1<=r.reason<=3 and day<=r.credited_day+1
        paid=bool(r.marks&A.PAID_SINCE); room=self.room(a)-x>=0
        if whole:
            cash=sum(self.payout(a,y).amount for y in range(1,self.Y) if self.payout(a,y).state and self.payout(a,y).day>=r.credited_day)
            self.log.append((paid,room,x,cash,max(0,led.posted_balance+x)))
        m=r.marks
        if not self.five: r.marks&=~A.PAID_SINCE
        super().take_back(a,r,led,day)
        r.marks|=m
def run(streams,five):
    c=collections.defaultdict(list)
    for d,recs in streams:
        if d['R']!=14: continue
        m=M(**d); m.five=five; m.log=[]
        for r in recs: m.push(r)
        for p,o,x,cash,owed in m.log: c[p,o].append((x,cash,owed))
    for k in sorted(c):
        v=c[k]; print('  payout since' if k[0] else '  no payout  ','room enough' if k[1] else 'over limit ',len(v),'take-backs, sum',sum(x for x,_,_ in v),'largest',max(x for x,_,_ in v),'median',sorted(x for x,_,_ in v)[len(v)//2],'| paid out, smallest',min(z for _,z,_ in v),'| owed after it, largest',max(w for *_,w in v))
S=[(d,recs) for _,d,recs in C.pool(120,0)]+[(d,recs) for _,d,recs in C.pool(120,1000)]
print('hostile streams',len(S)); 
for five in (True,False): print(' condition 5',five); run(S,five)
p={**W.credit_set,'accounts':12}; recs,par,_=W.generate(p); T=[]
n=0
for i,r in enumerate(recs):
    if r[22]==1 and r[20]==15:
        out=W.mutated(recs,par,90,i,n)
        if out is not None: T.append((par,out)); n+=1
    if n==40: break
print('take_back_after_payout, one at a time',len(T))
for five in (True,False): print(' condition 5',five); run(T,five)
