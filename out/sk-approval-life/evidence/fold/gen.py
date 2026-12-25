import sys,datetime
T='/home/claude/nc/wt/sk-approval-life/gym/card-year/third-model/approval-life'
sys.path.insert(0,T)
from model_a import *
import check
D='/home/claude/nc/wt/sk-approval-life/docs/intent/gym/card-year/rules/approval-life-examples.md'
t=open(D,encoding='utf8').read()
H4='| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |'
H5='| After the TICK | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` | `legs` | `clearing_amount` | `parts` | `reversed_amount` | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` | `open_to_buy` |'
REQ=lambda at,sl=7,x='30,000',o='approved, emitted':(at,'`AUTH_DECIDE`, then `AUTH_RECORD`: slot %d, %s'%(sl,x),o)
CL=lambda at,x,p=None,m=None,sl=7:(at,'`CLEARING`: slot %d, %s'%(sl,x)+('' if p is None else ', `part` %d, `more` %d'%(p,m)),'dropped')
RV=lambda at,x,sl=7:(at,'`REVERSAL`: slot %d, %s'%(sl,x),'dropped')
def section(name,run,recs,ticks,text,slot=7,stmts=()):
    R=5 if 'R = 5' in run else 4
    head=H4 if R==4 else H5
    n=head.count('|')-1
    o='## '+name+'\n\nRun: '+run+'\n\n| Record at | Record | Outcome at intake |\n|---|---|---|\n'
    o+=''.join('| %s | %s | %s |\n'%r for r in recs)
    o+='\n'+head+'\n|'+'---|'*n+'\n'
    # play model A with an empty expectation to find the values
    vals={}
    body=o
    got=play(body,ticks,slot,stmts)
    for k,row in got[0]: o+='| '+' | '.join([k,str(slot)]+row)+' |\n'
    for s in got[1]: o+='\n'+s+'\n'
    return o+'\n'+text+'\n\n'
F=lambda v:format(v,',').replace('-','−')
ST=['PENDING','OPEN','CLEARED','DECLINED','EXPIRED','REVERSED']
def play(body,ticks,slot,stmts):
    # run the checker's own player with rows of zeros and read the model's values from the mismatches
    cap={}
    class Cap(Model): pass
    head=[h.strip(' `') for h in body.strip().split('\n')[-2].strip('|').split('|')]
    names=head[2:]
    dummy=body+''.join('| '+' | '.join([k,str(slot)]+['−7']*len(names))+' |\n' for k in ticks)
    for c in stmts: dummy+='\n`statement(0, %d)`, slot %d: '%(c,5+c)+', '.join('`%s` 999999999'%f for f in SF)+'.\n'
    n,err=check.example(dummy[3:],check.new_a)
    d={(e[0]):e[2] for e in err}
    rows=[]
    for k in ticks:
        r=[]
        for h in names:
            z=1 if h=='open_to_buy' else 3 if h in check.LED else slot
            v=d[(k,z,h)]
            r.append('%d `%s`'%(v,ST[v]) if h=='state' else hex(v) if h=='parts' else F(v))
        rows.append((k,r))
    ss=['`statement(0, %d)`, slot %d: '%(c,5+c)+', '.join('`%s` %s'%(f,F(d[('statement slot %d'%(5+c),f)])) for f in SF)+'.' for c in stmts]
    for e in err:
        if not isinstance(e[0],tuple): print('ATTENTION',body[:30],e)
    return rows,ss
SF='previous_balance purchases purchase_count payments new_balance minimum_due late_fee closing_day cut_day due_day flags'.split()
def add(before,s):
    global t
    k='\n## '+before+':'
    assert t.count(k)==1,before
    t=t.replace(k,'\n'+s.rstrip('\n')+'\n'+k)
print_=[]
def put(before,*a,**k):
    s=section(*a,**k); print_.append(s); add(before,s)
put('P1','L22: the confirming step is not on a full second','`R = 4`. The TICK of 2 Jan 00:00 is stamped 0.9 seconds later.',[REQ('1 Jan 23:30')],['2 Jan 00:00','9 Jan 00:00'],
 'The term is counted on stored seconds, which are truncated. The stored seconds are 604,800 apart, although only 604,799.1 seconds passed.')
put('P1','L23: no TICK for days after the request','`R = 4`. No TICK after 1 Jan 09:00 and before 5 Jan 05:00.',[REQ('1 Jan 09:30')],['5 Jan 05:00','9 Jan 00:00','12 Jan 00:00','13 Jan 00:00'],
 'The term runs from the step that confirms, 5 Jan 05:00, however old the request is. Counted from the request it would end at 9 Jan 00:00.')
put('P1','L24: expiry at the last TICK of the range','`R = 4`.',[REQ('24 Jan 09:30')],['31 Jan 00:00','1 Feb 00:00'],
 'The TICK at `END_NS` closes 31 January and expires like any other.')
put('R1','P14: parts in two cycles, with both statements','`R = 5`, `DAYS = 60`, cycle day 3.',[REQ('1 Jan 09:30',9),CL('2 Jan 12:30','12,000',0,1,9),CL('4 Jan 12:30','18,000',1,0,9)],['4 Jan 00:00','4 Jan 13:00','4 Feb 00:00'],
 'Each statement has only what its own cycle added: 12,000 and 18,000. The slot holds their sum, 30,000, and the second statement does not repeat it. Its balance is 12,000 + 18,000 and a late fee of 2,500 for the first statement, which nobody paid.',slot=9,stmts=(0,1))
put('R1','P15: two parts of one window on the statement','`R = 5`, cycle day 3.',[REQ('1 Jan 09:30'),CL('2 Jan 12:10','12,000',0,1),CL('2 Jan 12:20','18,000',1,0)],['4 Jan 00:00'],
 'One step posted both parts, so `purchase_count` is 1.',stmts=(0,))
put('R1','P16: two final parts in one window','`R = 5`.',[REQ('1 Jan 09:30'),CL('2 Jan 12:10','10,000',0,0),CL('2 Jan 12:20','10,000',1,0)],['2 Jan 13:00'],
 '`legs` 15 has bit 3, a second final part. The approval was open when the step posted both, so `flags` is 0. In two windows the second would carry `AFTER_END`, as in P9.')
put('R1','P17: a part after the expiry above the approved amount','`R = 5`.',[REQ('1 Jan 09:30'),CL('9 Jan 00:30','35,000',0,0)],['9 Jan 00:00','9 Jan 01:00'],
 'As L7 in version 4.')
put('R1','P18: two parts on a declined request','`R = 5`.',[REQ('1 Jan 09:30',x='60,000',o='declined, code 2'),CL('2 Jan 12:30','12,000',0,1),CL('3 Jan 12:30','18,000',1,0)],['2 Jan 13:00','3 Jan 13:00'],
 'Both are posted with `NO_APPROVAL`. A declined approval gets no `AFTER_END`.')
put('R1','P19: a second part after the term, within seven days of the first','`R = 5`.',[REQ('1 Jan 09:30'),CL('5 Jan 12:30','12,000',0,1),CL('10 Jan 12:30','18,000',1,0)],['8 Jan 00:00','9 Jan 00:00','10 Jan 13:00'],
 'The first part does not renew the term, so the hold ends at 9 Jan 00:00 and the second part comes after the end. If a part renewed the term, the approval would be `OPEN` with a hold of 18,000 until this part and end as `CLEARED` with `flags` 0 (`approval-life-design.md` §9, question 7).')
put('X1','R16: a second reversal after the full one','`R = 5`.',[REQ('1 Jan 09:30'),RV('2 Jan 12:30','30,000'),RV('3 Jan 12:30','45,000')],['2 Jan 13:00','3 Jan 13:00'],
 'Intake raises the total. The approval has ended, so nothing else changes.')
put('X1','R17: a reversal of a slot that was never requested','`R = 5`.',[RV('2 Jan 12:30','10,000')],['2 Jan 13:00','20 Jan 00:00'],
 'The reversal waits in the slot for a request.')
put('X1','R18: a part, then a reversal that leaves a rest','`R = 5`.',[REQ('1 Jan 09:30'),CL('2 Jan 12:30','12,000',0,1),RV('4 Jan 12:30','10,000')],['2 Jan 13:00','4 Jan 13:00','9 Jan 00:00'],
 'The approval stands at 20,000, of which 12,000 is posted, so 8,000 stays held. Neither the part nor the reversal renews the term: the 8,000 are released seven days after the confirming step.')
put('X1','R19: a reversal below what is posted','`R = 5`.',[REQ('1 Jan 09:30'),CL('2 Jan 12:30','20,000',0,1),RV('3 Jan 12:30','15,000')],['2 Jan 13:00','3 Jan 13:00'],
 'The approval stands at 15,000 and 20,000 is posted. Nothing is left to hold, and no money goes back.')
def rep(a,b):
    global t
    assert t.count(a)==1,a; t=t.replace(a,b)
rep('L1 to L21 belong to expiry (version 4), P1 to P13 to clearing in parts, R1 to R15 to reversal','L1 to L24 belong to expiry (version 4), P1 to P19 to clearing in parts, R1 to R19 to reversal')
rep('The first part is on its statement, the second in the cycle after it.','The first part is on its statement, the second in the cycle after it. P14 shows both statements.')
open(D,'w',encoding='utf8').write(t)
print('\n'.join(print_))
