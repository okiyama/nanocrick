"""Point 6: the author's stream `affair 1671`, whole and without its exchanges, judged by the author's checker and by version 11 of three bases. vi5.py ROOT [plain]"""
import sys,os; sys.dont_write_bytecode=True
root,mode=sys.argv[1],sys.argv[2]
B='/tmp/claude-1000/s/932045526554/scratchpad/cbinsp.ooJH/'
import pickle
if mode=='make':
    sys.path.insert(0,B+'tm2/gym/card-year/third-model/chargebacks'); import chargebacks_check as cc
    d,recs=cc.streams.affair(1671); print(d); 
    m=cc.new_a(d); [m.push(r) for r in recs]
    for a in range(m.A):
        for x in m.disputes(a): print('dispute',a,{f:getattr(x,f) for f in('state','verdict','reason','approval_slot','part','disputed','credited','shown_on','closed_cycle','opened_on','credited_on')})
        for x in m.exchanges(a): print('exchange',a,x.state,x.approval_slot,x.amount,x.credited)
    print('version 23 judged:',cc.judged(d,recs))
    plain=[r for r in cc.without(m,recs)]; print('without orders:',len(recs),len(plain),cc.judged(d,plain))
    d11={k:v for k,v in d.items() if k not in('H','SEND_DAYS','ANSWER_DAYS','TIP_PERCENT')}; d11['R']=11
    pickle.dump((d11,plain),open(B+'vi5.pickle','wb'))
else:
    sys.path.insert(0,B+root+'/gym/card-year/third-model/disputes'); import disputes_check as dc
    d,recs=pickle.load(open(B+'vi5.pickle','rb')); a,b=dc.new_a(d),dc.new_b(d); print(root,'models a and b differ at:',dc.life.differ(a,b,recs),'violations:',dc.judged(d,recs))
