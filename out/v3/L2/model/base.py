from model import *
def openacc(start,cd=1,a=0): return (start*DAY-HOUR,'open',a,1_000_000,cd)
def purchase(start,amt,a=0,d=0,which='both'):
    return [((start+d)*DAY+ns('1970-01-01T09:30'),'auth',a,amt),((start+d)*DAY+ns('1970-01-01T15:15'),'clear',a,amt)]
def show(m,a=0):
    for c,t in enumerate(m.acc[a].stm): print(' S%d'%c,t,'ytd',m.ytd(a,c)); print('   ',m.text(a,c))
    print(' end',m.ledger(a))
