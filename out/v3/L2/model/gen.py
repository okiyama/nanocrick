from base import *
from ed import after,ed,ROOT
c=lambda n:(f"{n:,}" if n>=0 else "−"+f"{-n:,}")
def T(t):
    x=dt.datetime(1970,1,1)+dt.timedelta(seconds=t//10**9); return x.strftime('%Y-%m-%dT%H:%MZ' if x.second==0 else '%Y-%m-%dT%H:%M:%SZ')
def intro(start,days,first,repeat,amt,pays,cd=1,mid=()):
    """the condition of a worked-example line with one purchase on the first day; pays: (time,number,amount[, 'mid'])"""
    C=Model(start,days).C; slot=1+4+2*C
    s=(f"Where the run parameters are `A = 2`, `START_DAY = {c(start)}`, `DAYS = {days}`, `N = 4`, `I = 4`, `R = 3`, `LATE_FEE_FIRST = {c(first)}` and `LATE_FEE_REPEAT = {c(repeat)}`, "
       f"when the stream consists of, all records accepted, `ACCOUNT_OPEN` for slot 1 (credit limit 1,000,000, cycle day {cd}, stamped {T(start*DAY-HOUR)}), one TICK at {T(start*DAY)} and at each following full hour up to `END_NS`, a CHECKPOINT after each TICK at 00:00Z, "
       f"on {date(start)} at 09:30 an `AUTH_DECIDE` and an `AUTH_RECORD` for approval slot {slot} ({c(amt)} cents, issuer 1) and at 15:15 a `CLEARING` for approval slot {slot} ({c(amt)} cents), and ")
    if not pays: return s+"no `PAYMENT` to slot 3"
    def one(p):
        w="directly after the TICK at " if p[-1]=='mid' else "at "
        z=" and before its CHECKPOINT" if p[-1]=='mid' else ""
        return f"a `PAYMENT` of {c(p[2])} cents (`payment_number` {c(p[1])}) {w}{T(p[0])}{z}"
    return s+"to slot 3 "+", ".join(map(one,pays))
def stm(m,i):
    t=m.acc[0].stm[i]
    return f"in slot {5+i} "+", ".join(f"`{k}` {c(t[k])}" for k in ('purchases','purchase_count','payments','late_fee','new_balance','minimum_due','closing_day','cut_day','due_day'))+f" and `flags` {t['flags']}"
def endpart(m,extra=()):
    l=m.ledger(0); ks=[*extra,'cycles_closed','past_due','cycle_late_fee']
    return "in slot 3 "+", ".join(f"`{k}` {c(l[k])}" for k in ks)+f" and `posted_balance` {c(l['posted_balance'])}, and in slot 1 `open_to_buy` {c(l['open_to_buy'])}"
def go(start,days,first,repeat,amt,pays,cd=1):
    ev=[openacc(start,cd)]+purchase(start,amt)+[(p[0],'pay',0,p[1],p[2])+(('mid',) if p[-1]=='mid' else ()) for p in pays]
    return run(start,days,ev,first,repeat)
def full(id,start,days,first,repeat,amt,pays,case,cd=1,extra=()):
    m=go(start,days,first,repeat,amt,pays,cd)
    return (f"- [ ] **NC-GYM-CARD-RULES-{id}** — "+intro(start,days,first,repeat,amt,pays,cd)+", the card year shall, after the TICK at `END_NS`, hold "
      +"; ".join(stm(m,i) for i in range(len(m.acc[0].stm)))+"; "+endpart(m,extra)+f" (case {case}).")
