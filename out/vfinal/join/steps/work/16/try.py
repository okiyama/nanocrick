import sys; sys.path.insert(0,'.')
import joined_cases as c, joined_a, joined_b, joined_rows as r
def show(par, rows, stops, fields):
    for M in (joined_a.Model, joined_b.Model):
        pass
    case=(par,None,[(t,r.reader(x),r.OUTCOMES[o],*[c.DROPPED]*x.startswith('request')) for t,x,o in rows])
    for M in (joined_a,joined_b):
        g=c.Geometry(**{**c.RUN,**par})
        for stop in stops:
            want={}
            for k,n,fs in fields:
                for f in fs: want[(k,0,f,n)]=-12345
            n,err=c.play(lambda p:M.Model(**p),(par,None,[x for x in case[2] if c.ns(x[0])<c.ns(stop)]+[(stop,want)]))
            print(M.__name__,stop,[e for e in err])
        base={'STATEMENT':g.S0,'APPROVAL':g.P0,'REFUND':g.Q0,'OFFER':g.O0,'OFFER_STATEMENT':g.Z0}
    print({k:v for k,v in base.items()})
O='`RATE_OFFER` account 0, promotional at 730, least 10,000, window 1, further 6'
A=[('31 Dec 23:00','`ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 1, rate 3,650','dropped'),('1 Jan 10:10',O,'dropped')]
def buy(t,n,x,t2,extra=''): return [(t,f'request: account 0, request {n}, {x}{extra}','**emitted**'),(t2,f'`CLEARING` account 0, request {n}, {x}, part 0, `more` 0','dropped')]
P={'R':16,'OFFERS':1,'F':1,'DAYS':61}
LO=[('LEDGER',0,('posted_balance',)),('OFFER',0,('offer_balance',))]
two=A+buy('10 Jan 10:10',0,'9,000','10 Jan 10:20')+buy('12 Jan 10:10',1,'60,000','12 Jan 10:20')+[('10 Feb 10:10','`PAYMENT` account 0, payment 0, 2,500','dropped')]
show(P,two+[('12 Feb 10:10','`REFUND` account 0, refund 0 of request 1, 60,000','dropped'),('13 Feb 10:10','`REFUND_TAKE_BACK` account 0, refund 0, 60,000, reason 1','dropped')],('12 Feb 10:00','12 Feb 11:00','13 Feb 11:00','2 Mar 00:00'),LO+[('OFFER_STATEMENT',2,('offer_paid','offer_balance','offer_interest_sum')),('STATEMENT',2,('interest_sum','new_balance','flags')),('OFFER',0,('offer_interest_sum','grace'))])
