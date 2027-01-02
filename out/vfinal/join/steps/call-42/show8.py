from trial import *
from show7 import names, Rec
def show(seed,two,multi):
    rows=draw(random.Random(seed),two,multi); a=run(rows); gone=[i for i,q in enumerate(a.refunds(0)) if q.state==2]; b=run([x for x in rows if x[2] not in gone])
    print('=====',seed,'with',key(a),'without',key(b)); print('   '+'\n   '.join(names(rows)))
    for n,m in (('with',a),('without',b)):
        print('  ',n,[('st',d.state,d.disputed,'cred',d.credited,'refd',d.refunded,'on',d.opened_on+1,d.credited_on+1) for d in m.disputes(0)],[('st',q.state,q.refund_amount,'deb',q.debit,'posted',getattr(q,'posted_then',0),'stays',q.stays,q.credited_day-m.START_DAY+1) for q in m.refunds(0) if q.legs])
if __name__=='__main__':
    for s in sys.argv[3:]: show(int(s),int(sys.argv[1]),int(sys.argv[2]))
