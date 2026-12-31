"""The two further holes on the inspector's model with its fix, on the old text's model A and on the new one."""
import sys; sys.dont_write_bytecode=True
R='/tmp/claude-1000/s/932045526554/scratchpad/v11text/'; D='/home/julian/Projects/nanocrick-v11-text/gym/card-year/third-model/disputes'
sys.path[:0]=[R+'insp3',D]
from cardrules import Model, Params
import disputes_check as C, disputes_a, disputes_examples as X
KEEP=disputes_a.F['DISPUTE']; old=type(sys)('old'); old.__file__=D+'/disputes_a.py'; exec(compile(open(R+'r3/before/disputes_a.py').read(),'old','exec'),old.__dict__); disputes_a.F['DISPUTE']=KEEP
def go(n,sec):
    par,recs,_=X.records(sec); i=Model(par['R'],Params(**{x:y for x,y in par.items() if x!='R'})); a,o=C.new_a(par),old.Model(**par)
    for q in recs: i.apply(q); a.push(q); o.push(q)
    f=lambda m:(m.ledger(0).posted_balance,m.ledger(0).interest_sum)
    print(n,'inspector with its fix',f(i),'old text',f(o),'new',f(a))
for n in (92,93,94): go(f'E{n}',X.named(n))
s=X.named(94).replace('claim 0: purchase 0, 100,000','claim 0: purchase 0, 60,000').replace('stamped 12 Jan','stamped 6 Jan').replace('claim 1: purchase 0, 100,000','claim 1: purchase 0, 160,000').replace('upheld 100,000','upheld 160,000')
go('page case',s)
