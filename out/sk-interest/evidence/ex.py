import sys; sys.path.insert(0,'/home/claude/nc/out/sk-interest/evidence')
from model import *
f=lambda n:f"{n:,}".replace('-','−')
MON='Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec'.split()
def dd(d): x=EP+D.timedelta(d); return f"{x.day} {MON[x.month-1]}"
def tt(t):
    s=f"{dd(t//DAY)} {t%DAY//3600:02}:{t%3600//60:02}"; return s+(f":{t%60:02}" if t%60 else '')
out=[];facts={}
def ex(id,title,shows,ev,rate=3650,days=60,sd=21184,cyc=1,first=0,repeat=0,ledger=(),gaps=(),limit=1_000_000,note=None,opened=None,only=None,txt=None):
    r=Run(sd,days,cyc,rate,ev,gaps=gaps,first=first,repeat=repeat,limit=limit,opened=opened); check(r)
    L=[f"**{id}, {title}.** "]
    p=[f"rate {f(rate)}",f"`DAYS = {days}` (`C = {r.C}`)"]
    if sd!=21184: p.append(f"`START_DAY = {f(sd)}` ({ds(sd)})")
    if cyc!=1: p.append(f"cycle day {cyc}")
    if first or repeat: p.append(f"late fees {f(first)} and {f(repeat)}")
    if limit!=1_000_000: p.append(f"limit {f(limit)}")
    if opened is not None: p.append(f"opened {tt(opened)}")
    pu='; '.join(f"{f(x)} cleared {tt(t)}" for t,k,x in r.events if k=='c') or 'none'
    pa='; '.join(f"{f(x)} at {tt(t)}" for t,k,x in r.events if k=='p') or 'none'
    L[0]+=(', '.join(p)+f". Purchases: {pu}. Payments: {pa}.")
    for a,b in gaps: L[0]+=f" No TICK after {tt(a)} and before {tt(b)}."
    if note: L[0]+=' '+note
    L+=['','| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` | `due_day` |','|'+'---|'*10]
    for i,z in enumerate(r.st):
        L.append(f"| S{i} (closes {dd(z['closing_day'])}"+(f", cut {dd(z['cut_day'])}" if z['cut_day']!=z['closing_day']+1 else '')+f") | {f(z['purchases'])} | {f(z['payments'])} | {f(z['late_fee'])} | {f(z['interest_sum'])} | {f(z['interest'])} | {f(z['new_balance'])} | {f(z['minimum_due'])} | {z['flags']} | {f(z['due_day'])} ({dd(z['due_day'])}) |")
    for t in ledger:
        g=r.log[t]; L+=['',f"After the TICK at {tt(t)}, LEDGER: `posted_balance` {f(g['posted_balance'])}, `cycle_purchases` {f(g['cycle_purchases'])}, `cycle_payments` {f(g['cycle_payments'])}, `past_due` {g['past_due']}, `cycle_late_fee` {f(g['cycle_late_fee'])}, `interest_sum` {f(g['interest_sum'])}, `grace` {g['grace']}, `cycles_closed` {g['cycles_closed']}."]
    L+=['','Shows: '+shows,'']
    out.append('\n'.join(L)); facts[id]=r; return r
c=lambda y,m,d,x,h=15,mi=15:(ts(y,m,d,h,mi),'c',x)
p=lambda y,m,d,x,h=12,mi=0,s=0:(ts(y,m,d,h,mi,s),'p',x)
J=c(2028,1,1,30000)
END=(21184+60)*DAY
out.append("## 2. Grace: kept, lost, and lost in part\n")
ex('E1','nothing paid','the whole balance on each of the 31 days from the cut to the close: 30,000 × 31. 23 days (2 to 24 January) are added at once at the due test, 8 days one by one.',[J],ledger=[ts(2028,1,24),ts(2028,1,25),ts(2028,1,26),ts(2028,2,2)])
ex('E2','paid in full in the last window of the due day','grace is kept; no interest.',[J,p(2028,1,24,30000,23,59,59)],ledger=[ts(2028,1,25)])
ex('E3','the same payment one second later','grace is lost: 30,000 × 23 days up to and including the due day. On 25 January the payment is credited and the account owes nothing.',[J,p(2028,1,25,30000,0,0,0)],ledger=[ts(2028,1,25),ts(2028,1,26)])
ex('E4','one cent short','one cent on 31 days. The interest truncates to 0; `interest_sum` and `flags` alone show that grace was lost.',[J,p(2028,1,24,29999)])
ex('E5','part paid in time','the part repaid before grace expired costs nothing on any day: 20,000 × 31. A plain sum of daily balances is 30,000 × 8 + 20,000 × 23 = 700,000 and is wrong. The minimum of 2,500 was paid, so `PAST_DUE` is 0 while `NO_GRACE` is 1.',[J,p(2028,1,10,10000)])
ex('E6','part paid after the due day','a payment that comes after grace expired counts only from its own day: 30,000 × 24 (2 to 25 January) + 20,000 × 7.',[J,p(2028,1,26,10000)])
ex('E7','part paid, with a new purchase','the pattern of comment 54(a)(1)-6.i: the unpaid 10,000 for all 31 days of the cycle (6 March to 5 April), the new purchase for the 22 days from its posting day. 310,000 + 330,000.',[c(2028,3,1,60000),c(2028,3,15,15000),p(2028,3,28,50000)],rate=1500,sd=day(2028,3,1),cyc=5,days=61)
ex('E8','grace kept, new purchase not charged','a cycle that stays free adds its purchases to the running sum and drops the sum at the close.',[J,c(2028,1,15,12000),p(2028,1,20,30000)],ledger=[ts(2028,1,25),ts(2028,2,1),ts(2028,2,2)])
ex('E9','a statement in credit','S0 shows a credit balance and passes the full-balance test with no payment.',[c(2028,1,1,5000),p(2028,1,1,8000,16),c(2028,1,20,4000)])
out.append("## 3. A cycle that begins charged, and regaining grace\n")
ex('E10','lost, then paid in full','S2 is charged from its first day although S1 is paid in full: 30,930 on the 8 days 2 to 9 February, then 7,000 on the 15 days 16 February to 1 March. S2 is paid in full with its interest, so the cycle of S3 is free, and its purchase with it.',[J,p(2028,2,10,30930),c(2028,2,16,7000),p(2028,3,20,7352),c(2028,3,5,9000)],days=121,ledger=[ts(2028,2,25),ts(2028,3,2)],)
ex('E11','the interest left out of the payment','S1 is paid without its interest: 30,000 instead of 30,930. Grace is not regained, and the cycle of S3 is charged too.',[J,p(2028,2,10,30000)],days=91)
ex('E12','a credit balance in a charged cycle','the days on which the account is in credit add 0, never a negative amount: 30,930 × 8 + 0 × 10 + 6,000 × 11.',[J,p(2028,2,10,34930),c(2028,2,20,10000)],days=91)
ex('E13','interest on interest','nothing is ever paid and the rate is 100%. The interest of S1 is in the balance on which S2 is charged.',[J],rate=10000,days=121)
out.append("## 4. The division\n")
ex('E14','999 cent-days','31 + 968 on the last day of the cycle. 999 × 3,650 / 3,650,000 truncates to 0.',[J,p(2028,1,24,29999),c(2028,2,1,968)])
ex('E15','1,000 cent-days','one cent-day more is one cent. A program that forms the average first gets 1,000 / 31 = 32, then 32 × 31 = 992, and charges 0.',[J,p(2028,1,24,29999),c(2028,2,1,969)])
ex('E16','one division, not 31','310,000 × 2,499 = 774,690,000; / 3,650,000 = 212.24. Truncating each day (10,000 × 2,499 / 3,650,000 = 6.84) gives 6 × 31 = 186.',[c(2028,1,1,10000)],rate=2499)
ex('E17','the product before the division','620,013 × 9,973 / 3,650,000 = 1,694.07. Dividing by 365 first gives 1,698, and 1,698 × 9,973 / 10,000 is 1,693.',[J,p(2028,1,20,10000),c(2028,2,1,13)],rate=9973)
ex('E18','the smallest rate','31,000,000 / 3,650,000 = 8.49: a rate of 0.01% is a rate.',[c(2028,1,1,1000000)],rate=1)
ex('E19','a rate of 0','the sum is kept and the flag is set, the interest is 0.',[J],rate=0)
ex('E20','the highest rate','31 × 30,000 × 10,000 / 3,650,000 = 2,547.94.',[J],rate=10000)
ex('E21','a cycle with 29 February','the cycle of S2 has 29 days (2 February to 1 March 2028) and the divisor stays 3,650,000.',[J],days=91,rate=2499)
out.append("## 5. With late fees\n")
ex('E22','a late fee bears interest','the fee of 3,000 is charged at the test of 24 January and owed from 25 January: 600,000 × 31 + 3,000 × 8. The minimum of S1 is 6,152 + 3,000 + 12,245.',[c(2028,1,1,600000)],rate=2400,first=3000,repeat=4100,ledger=[ts(2028,1,25),ts(2028,1,26)],days=91)
ex('E23','minimum paid, balance not','no fee, no `PAST_DUE`, and interest all the same.',[c(2028,1,1,200000),p(2028,1,20,2500)],rate=2400,first=3000,repeat=4100)
ex('E24','the full balance contains the fee and the interest','S1 is paid to the cent, fee and interest included; S2 still carries the residual interest of 2 to 19 February; S3 is free.',[J,p(2028,2,20,33450),p(2028,3,10,602)],rate=3650,first=3000,repeat=4100,days=121)
ex('E25','the year to date','three statements close in 2028 and one on 1 January 2029. The totals of interest for the calendar year to date are 0, 950, 1,979 and 1,218; those of fees are 0, 2,500, 6,284 and 4,100.',[c(2028,10,1,30000)],sd=day(2028,10,1),days=123,first=3000,repeat=4100)
out.append("## 6. Days, windows and missing TICKs\n")
ex('E26','a purchase in the last window of a day','the clearing is posted by the TICK at 00:00 that ends 10 February, so it is owed on 10 February: 21 days, 10 February to 1 March.',[J,(ts(2028,2,10,23,59,59),'c',5000),p(2028,2,5,30930)],days=91)
ex('E27','the same purchase in the first window of the next day','one day less.',[J,(ts(2028,2,11,0,0,0),'c',5000),p(2028,2,5,30930)],days=91)
ex('E28','one step closes several days, S at midnight','the TICK at 15 Feb 00:00 closes 5 to 14 February. The purchase it posts is owed on the last of these days only; the payment it credits counts on all ten. (30,930 × 3) + (930 × 9) + (930 + 5,000) + 5,930 × 16.',[J,p(2028,2,12,30000),c(2028,2,8,5000)],days=91,gaps=[(ts(2028,2,5,0),ts(2028,2,15))])
ex('E29','one step closes several days, S after midnight','as E28, but the step stands at 01:00. The window ends on 15 February, so the purchase is owed on none of the closed days.',[J,p(2028,2,12,30000),c(2028,2,8,5000)],days=91,gaps=[(ts(2028,2,5,0),ts(2028,2,15,1))])
ex('E30','the due day inside a step','one step closes 21 to 27 January. The test of 24 January finds the payment of 26 January and passes; grace is kept, in the cardholder\'s favour.',[J,p(2028,1,26,30000)],gaps=[(ts(2028,1,21),ts(2028,1,28))])
ex('E31','the due day inside a step, nothing paid','the purchase that the step posts at midnight is owed on 27 January only: 30,000 × 31 + 1,000 × 6 (27 January to 1 February).',[J,c(2028,1,22,1000)],gaps=[(ts(2028,1,21),ts(2028,1,28))])
ex('E32','a statement cut late','S0 is cut on 6 January and due on 24 February, 49 days later and after the next close. It is never tested, so the cycle of S1 and that of S2 begin free.',[J],days=60,gaps=[(ts(2028,1,1,23),ts(2028,1,6))])
ex('E33','a statement cut late and tested','S0 closes on 1 January, is cut on 3 January and due on 24 January. The days before the cut are free: 30,000 × 22 + 30,000 × 8.',[J],gaps=[(ts(2028,1,1,23),ts(2028,1,3))])
ex('E34','days after the last close of the range','the sum of 2 to 29 February stays on LEDGER and is on no statement: 30,930 × 28.',[J],ledger=[END])
out.append("## 7. Openings and accounts\n")
ex('E35','an opening after a purchase','the account is not open when the request arrives, so the request is declined and the clearing is posted with `NO_APPROVAL`. It is part of S0 like any purchase and costs nothing in the first cycle.',[J],opened=ts(2028,1,1,20),days=60)
ex('E36','a long first cycle','the opening cycle runs from 1 to 28 January and is free however long it is; the next has 31 days (29 January to 28 February).',[J],cyc=28,days=91)
ex('E37','one step closes two cycles','the TICK at 2 March closes 24 January to 1 March: the test of S0 fails, S1 is cut and then S2. The purchase is on S1, because the step posts it, but is owed on 1 March only, the last day of S2: S1 is 30,000 × 31; S2 is 30,930 × 28 + 34,930. S1 is due on 24 March like S2 and is never tested, so S2 has `flags` 0.',[J,c(2028,2,10,4000)],days=91,gaps=[(ts(2028,1,24,23),ts(2028,3,2))])
ex('E38','grace lost twice, minimum paid each time','S1 and S2 are each paid the minimum: no fee, and the balance falls by more than the interest. The cycle of S2 began charged, so its failed test adds nothing at the due day.',[c(2028,1,1,200000),p(2028,1,20,2500),p(2028,2,20,6040)],rate=2400,days=91,first=3000,repeat=4100,ledger=[ts(2028,2,24),ts(2028,2,25)])
if __name__=='__main__':
    for o in out: print(o)
