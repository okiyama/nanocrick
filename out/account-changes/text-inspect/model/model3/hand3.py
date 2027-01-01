# Third look: cases worked by hand first (the numbers in `want`), then on my model. (payout limit, credit, room, paid)
import sys; sys.dont_write_bytecode=True
src=open('/tmp/claude-1000/s/932045526554/scratchpad/insp24.D0Rw/cases.py').read().split("print('--- bound")[0].replace("/model'","/model3'").replace('"/model"','"/model3"')
exec(src)
def show(name,m,want):
    g=tuple(m.asked(0).values()); print(name,'hand',want,'model',g,'OK' if g==want else 'DIFFERS')
# first case
p,m=world(N=8); ask(m,p,0,60000); step(m); step(m,lambda t:change(p,0,0,t,10000)); step(m,lambda t:reversal(p,0,0,t,60000,merchant=7,mcc=5411)); step(m,lambda t:payment(p,0,0,t,50000)); print(ask(m,p,1,60000)); step(m); show('first case',m,(10000,50000,0,0))
# 1: three cuts, a purchase under each limit: 100,000 (holds 40,000) -> 60,000 (20,000) -> 30,000 (10,000) -> 5,000; 50,000 in credit from the start
p,m=world(N=8); step(m,lambda t:payment(p,0,0,t,50000)); ask(m,p,0,40000); step(m); step(m,lambda t:change(p,0,0,t,60000)); ask(m,p,1,20000); step(m); step(m,lambda t:change(p,0,1,t,30000)); ask(m,p,2,10000); step(m); step(m,lambda t:change(p,0,2,t,5000))
show('1 three cuts',m,(75000,50000,55000,50000)); step(m,lambda t:reversal(p,0,0,t,40000,merchant=7,mcc=5411)); show('1 after the first hold is gone',m,(35000,50000,55000,50000)); print(ask(m,p,3,25000)); step(m); show('1 after a new purchase of 25,000',m,(35000,50000,30000,30000))
# 2: a cut, a raise, a cut: 100,000 (50,000 held) -> 10,000 -> 40,000 (60,000 more, out of 70,000 credit) -> 0
p,m=world(N=8); ask(m,p,0,50000); step(m); step(m,lambda t:change(p,0,0,t,10000)); step(m,lambda t:payment(p,0,0,t,70000)); step(m,lambda t:change(p,0,1,t,40000)); print(ask(m,p,1,60000)); step(m); show('2 before the last cut',m,(90000,70000,50000,50000)); step(m,lambda t:change(p,0,2,t,0)); show('2 after it',m,(90000,70000,50000,50000)); step(m,lambda t:reversal(p,0,0,t,50000,merchant=7,mcc=5411)); show('2 first hold gone',m,(40000,70000,50000,50000))
# 3: a raise by mistake, taken back in the next step: 100,000 -> 10,000, then credit 50,000 and a purchase of 60,000 (pays 0), then 100,000, then 10,000
p,m=world(N=8); step(m,lambda t:change(p,0,0,t,10000)); step(m,lambda t:payment(p,0,0,t,50000)); print(ask(m,p,0,60000)); step(m); show('3 before the raise',m,(10000,50000,0,0)); step(m,lambda t:change(p,0,1,t,100000)); show('3 raised',m,(100000,50000,90000,50000)); step(m,lambda t:change(p,0,2,t,10000)); show('3 cut back',m,(70000,50000,60000,50000))
