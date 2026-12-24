"""One input per wrong implementation that tells it from the text; specs_check.py SPEC <name> shows which requirement lines notice it."""
from model import *; from mutdefs import V
T=ts
def show(n,base,**k):
    f=lambda m:[([s and s['late_fee'] for s in x.st],x.clf,x.posted) for x in m.a if x.status]
    print(n,'\n   text ',f(run(*base,**k)),'\n   wrong',f(run(*base,variant=V[n],**k)))
show('flags',(91,600000),F=0)
show('firstonly',(274,600000,[(T(f'2028-0{k}-20T12:00'),10000) for k in (2,3,4,5,6)]))
big=[(T('2028-02-03T09:30'),0,'auth',(0,1,600000)),(T('2028-02-03T15:15'),0,'clear',(0,1,600000)),(T('2028-02-20T12:00'),0,'pay',(0,0,5000))]
show('uncapped',(91,30000),extra=big)
ex=[(21184*DAY-3600,0,'open',(1,1000000,1)),(21184*DAY+34200,0,'auth',(1,0,600000)),(21184*DAY+54900,0,'clear',(1,0,600000)),(T('2028-01-20T12:00'),0,'pay',(1,0,10000))]
show('underflow',(91,600000),extra=ex)
show('noreset',(91,600000),gap=(T('2028-01-24T23:00'),T('2028-03-02T00:00')))
# two gaps: S0 cut late (15 Jan, due 24 Feb), then one step closes 1 Feb .. 25 Feb
def twogap(v):
    m=Model(2,21184,91,4,4,3,3000,4100,v); m.open(0,1000000,1); 
    t0=21184*DAY; m.tick(t0); m.auth(0,0,600000); m.tick(t0+36000); m.clear(0,0,600000); m.tick(t0+57600)
    for t in ('2028-01-15T00:00','2028-01-31T00:00','2028-02-26T00:00'): m.tick(T(t))
    return [(s['closing_day'],s['due_day'],s['late_fee'],s['new_balance'],s['minimum_due'],s['flags']) for s in m.a[0].st if s],m.a[0].posted
print('tests_first (all due tests of the step before all its closes)\n   text ',twogap({}),'\n   wrong',twogap(V['tests_first']))
# year to date by another day than closing_day: cycle day 28, October to January
m=run(123,600000,START=21458,cd=28)
print('ytd, cycle day 28:',[(str(date(s['closing_day'])),str(date(s['due_day'])),s['late_fee']) for s in m.a[0].st],'text',[m.ytd(0,c) for c in range(4)],'by due_day',[m.ytd(0,c,'due_day') for c in range(4)])
m=run(123,600000,START=21458,cd=1); print('ytd F11 by due_day',[m.ytd(0,c,'due_day') for c in range(4)],'by cut_day',[m.ytd(0,c,'cut_day') for c in range(4)])
