from w import *
def judge(par,recs,money):
    a,b,c_=joined_a.Model(**par),joined_a.Model(**par),getattr(jp,"ByDay",joined_a.Model)(**par)
    a2=joined_a.Model(**par)
    for x in recs: a2.push(x)
    if a2.dlq: return None
    gone={a2.M0+k for k,y in a2.places(0) if y.state==2}
    if not gone: return None
    later=max(y.returned_day for _,y in a2.places(0) if y.state==2); bad=None
    for x in recs:
        a.push(x)
        if not(x[22]==1 and x[20] in(5,20) and int.from_bytes(x[16:20],'little') in gone): b.push(x); c_.push(x)
        t=int.from_bytes(x[8:16],'little')
        if x[22]==0xFC and t//DAY>later:
            l=lambda m:(m.ledger(0).posted_balance,)+(() if money else (m.ledger(0).interest_sum,m.ledger(0).grace))
            if l(a) not in (l(b),l(c_)): bad=bad or (t,l(a),l(b),l(c_))
    s=lambda m:([(q.state,q.credited_day,q.taken_back_day,q.stays) for q in m.refunds(0)],[(d.state,d.disputed,d.closed_cycle) for d in m.disputes(0)])
    return bad if s(a)==s(b) else None
def shrink(seed,money=True,fee=0):
    par,recs=jp.drawn(seed,15,fee)
    if not judge(par,recs,money): print(seed,'not by this measure'); return
    going=True
    while going:
        going=False
        for i in range(len(recs)-1,-1,-1):
            if i>=len(recs) or recs[i][22]!=1: continue
            q=recs[:i]+recs[i+1:]
            if judge(par,q,money): recs=q; going=True
    print('=== seed',seed,'shrunk; cycle/rate in the OPEN row; DAYS',par['DAYS'])
    for x in recs:
        if x[22]==1:
            d=(int.from_bytes(x[8:16],'little')-ns('1 Jan 00:00'))/DAY+1
            print('  day %.2f'%d,{1:'OPEN',2:'AUTH',3:'REC',4:'CLEAR',5:'PAY',9:'CLAIM',10:'VERDICT',11:'REFUND',15:'TAKEBACK',20:'RETURN'}[x[20]],int.from_bytes(x[16:20],'little'),int.from_bytes(x[24:32],'little'),x[64:80].hex())
    ts=[int.from_bytes(x[8:16],'little') for x in recs if x[22]==0xFC]
    print('  steps at days',[round((t-ns('1 Jan 00:00'))/DAY+1,2) for t in ts if t<max(int.from_bytes(x[8:16],'little') for x in recs if x[22]==1)+3*DAY])
    b=judge(par,recs,money); print('  first wrong at day',(b[0]-ns('1 Jan 00:00'))/DAY+1,'as is, without, by days:',b[1:],flush=True)
if __name__=='__main__':
    for s in sys.argv[2:]: shrink(int(s),sys.argv[1]=='money')
