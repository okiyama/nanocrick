import sys; sys.dont_write_bytecode=True
sys.path.insert(0,'v11/gym/card-year/third-model/disputes')
import disputes_check as DC, disputes_examples as E, disputes_a as A, disputes_b as B
def sec(x,y,pay,day,fees='late fees 3,000 and 4,100, '):
    return f"""EX: x

Run: rate 0, `DAYS = 60`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of {x:,} |
| 1 Jan 12:00 | purchase 1 of {y:,} |
| {day} Jan 12:00 | payment of {pay:,} |
| 26 Jan 12:00 | claim 0: purchase 0, {x:,}, not as agreed, posted 1 Jan, statement 0 |
| 27 Jan 12:00 | verdict 0: upheld {x:,} |

"""
for x,y in ((27500,2500),(28000,2000),(27501,2499)):
    for name,mk in (('a',DC.new_a),('b',DC.new_b)):
        r=E.run_of(sec(x,y,y,25),mk); g=r.g; led=1+g.A; T=lambda h,f:r.get(h,f)
        print(x,y,name,'dead',len(r.dlq),'S0 min',T(g.S0,'minimum_due'),'S1 fee printed',T(g.S0+1,'late_fee'),'fee back',T(g.Q0,'fee_credited'),'balance at end',T(led,'posted_balance'))
