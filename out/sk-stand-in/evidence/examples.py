"""Worked examples of stand-in: expected values are written by hand below and asserted against model.py; the document is printed from the same data."""
import sys
from model import *
NEVER=4294967295; H=3600
OUT=[]; CNT=[0]
def tm(s):
    d,h=s.split(' '); p=[int(x) for x in h.split(':')]+[0,0]
    return 21183*DAY+(int(d)*86400+p[0]*3600+p[1]*60+p[2])*SEC      # day 0 = 31 December 2027
def show(s):
    d,h=s.split(' '); return ('31 Dec' if d=='0' else f'{int(d)} Jan')+' '+h
def slotname(m,s): return {'W':'WORLD','A':'AUTH','L':'LEDGER','S':'STATEMENT','P':'APPROVAL'}[m.kind(s)]+f' {s}'
class X:
    def __init__(x,title,why='',par=None,open=(('0 23:00',0,100000,15),),ticks=True):
        CNT[0]+=1; x.id=f'S{CNT[0]:02d}'; x.par=par or {}; x.m=Model(**x.par); x.rows=[]; x.next=x.m.START; x.ticks=ticks; x.title=title; x.why=why; x.k=0
        for o in open: x.open(*o)
    def upto(x,t):
        while x.ticks and x.next<=t and x.next<=x.m.END: x.k+=1; x.m.push(rec(0,0,0,x.next,x.k,status=0xFC)); x.next+=H*SEC
    def push(x,s,b,txt,want):
        x.upto(tm(s)); r=x.m.push(b); got=r[0] if r[0]!='dead' else f'dead {r[1]}'
        assert got==want,(x.id,txt,got,want)
        x.rows.append((show(s),txt,'**emitted**' if got=='emitted' else f'dead letter, reason {r[1]}' if r[0]=='dead' else got))
    def open(x,s,a,lim,cd): x.push(s,rec(1,1+a,lim,tm(s),0,bytes([cd])),f'`ACCOUNT_OPEN` account {a}, limit {lim:,}, cycle day {cd}','dropped')
    def pl(x,a,n,iss=None,ans=0): return struct.pack('<IIIHHI',1+a,x.m.ap(a,n),77,5411,1+a%x.m.I if iss is None else iss,ans)
    def dec(x,s,n,amt,ans,want,a=0,iss=None,word='`AUTH_DECIDE`'):
        t='never' if ans==NEVER else f'{ans:,}'
        x.push(s,rec(2,1+a,amt,tm(s),0,x.pl(a,n,iss,ans)),f'{word} account {a}, request {n}, {amt:,}, `answer_ms` {t}'+(f', issuer {iss}' if iss is not None else ''),want)
    def rc(x,s,n,amt,a=0,ans=0): x.push(s,rec(3,x.m.ap(a,n),amt,tm(s),0,x.pl(a,n,None,ans)),f'`AUTH_RECORD` account {a}, request {n}, {amt:,}, `answer_ms` '+('never' if ans==NEVER else f'{ans:,}'),'dropped')
    def req(x,s,n,amt,ans,want,a=0,iss=None):
        x.dec(s,n,amt,ans,want,a,iss,'request:'); assert x.m.push(rec(3,x.m.ap(a,n),amt,tm(s),0,x.pl(a,n,iss,ans)))[0]=='dropped'
    def adv(x,s,n,amt,a=0): x.push(s,rec(6,x.m.ap(a,n),amt,tm(s),0,x.pl(a,n)),f'`ADVICE` account {a}, request {n}, {amt:,}','dropped')
    def clr(x,s,n,amt,a=0): x.push(s,rec(4,x.m.ap(a,n),amt,tm(s),0,x.pl(a,n)),f'`CLEARING` account {a}, request {n}, {amt:,}','dropped')
    def tick(x,s,want='effective'): x.k+=1; x.push(s,rec(0,0,0,tm(s),x.k,status=0xFC),'TICK',want)
    def see(x,s,exp,egress=None):
        x.upto(tm(s)); m=x.m; parts=[]
        for sl,f in exp.items():
            for k,v in f.items():
                got=m.g(sl,k); assert got==v,(x.id,s,slotname(m,sl),k,'model',got,'hand',v)
            parts.append(f'{slotname(m,sl)}: '+', '.join(f"`{k}` "+(f'`{hex(v)}`' if k=='decision_log' else f'{v:,}'.replace('-','−')) for k,v in f.items()))
        if egress is not None:
            got=[divmod(struct.unpack_from('<I',e,68)[0]-m.ap(0,0),m.N) for e in m.egress]
            assert got==[(0,g) if isinstance(g,int) else g for g in egress],(x.id,got,egress)
            parts.append('egress so far: '+('nothing' if not egress else 'requests 0 to 15 of account 0' if egress==list(range(16)) else 'request'+('s ' if len(egress)>1 else ' ')+', '.join(str(g) if isinstance(g,int) else f'{g[1]} of account {g[0]}' for g in egress)))
        x.rows.append(('**'+show(s)+'**','**state**','; '.join(parts)))
    def end(x):
        inv(x.m); OUT.append(f'### {x.id}. {x.title}\n')
        if x.why: OUT.append(x.why+'\n')
        if x.par: OUT.append('Parameters that differ: '+', '.join(f'`{k} = {v:,}`' for k,v in x.par.items())+'.\n')
        if not x.ticks: OUT.append('Only the TICKs listed stand in this stream.\n')
        OUT.append('| When | Record | Outcome |\n|---|---|---|'); OUT.extend(f'| {a} | {b} | {c} |' for a,b,c in x.rows); OUT.append('')
def inv(m):
    if m.R<4: return
    ids=[]
    for a in range(m.A):
        s=m.au(a); assert m.g(s,'network_next')==m.g(s,'window_next')
        u,c=m.g(s,'standin_sum'),m.g(s,'standin_count'); assert u<=m.DS and c<=m.DC and u<=c*m.MX and c<=u
        L=m.g(s,'decision_log'); b=m.g(s,'window_base'); assert not any(m.t[64*s+39:64*s+64])
        ids+=[m.ap(a,b+i) for i in range(16) if L>>4*i&15 in(1,5)]; h=0
        for n in range(m.N):
            p=m.ap(a,n); st,r,l,hd,po,fl=(m.g(p,k) for k in('state','response','legs','hold','posted','flags'))
            if r in(1,5): ids.append(p)
            assert bool(hd)==(st==1); h+=hd; assert (r!=0)==(n<b)
            if st==1: assert l&1 and hd==m.g(p,'request_amount') and (r==1 or r==5 and l&4)
            if st==3: assert l&1 and r not in(0,1,5) and bool(po)==bool(fl&1)
            if fl&2: assert st==2 and (r==1 or r==5 and l&4) and po>m.g(p,'request_amount') and not fl&1
        assert h==m.g(m.le(a),'confirmed_holds')
    e=[struct.unpack_from('<I',x,68)[0] for x in m.egress]; assert len(set(e))==len(e) and sorted(e)==sorted(ids)
def sec(t): OUT.append(f'## {t}\n')
P=lambda n,a=0:7+20*a+n     # approval slot with C = 1, N = 20
def main(dest):
    sec('The timer')
    x=X('An answer at the last millisecond','30,000 is above the stand-in limit of 20,000. The issuer answers, so that limit does not matter.')
    x.dec('1 09:30',0,30000,2000,'emitted'); x.see('1 09:30',{1:dict(decision_log=1,holds_window=30000,window_next=1,standin_sum=0,network_next=1,standin_count=0)},[0]); x.rc('1 09:30',0,30000,ans=2000)
    x.see('1 10:00',{P(0):dict(state=1,response=1,hold=30000,legs=1),1:dict(open_to_buy=70000,standin_sum=0,network_next=1)}); x.end()
    x=X('An answer one millisecond late, advised in the same window')
    x.dec('1 09:30',0,15000,2001,'emitted'); x.see('1 09:30',{1:dict(decision_log=5,holds_window=0,window_next=1,standin_sum=15000,network_next=1,standin_count=1,open_to_buy=100000)},[0])
    x.rc('1 09:30',0,15000,ans=2001); x.adv('1 09:45',0,15000); x.see('1 09:45',{P(0):dict(legs=5,state=0,response=0,hold=0)})
    x.see('1 10:00',{P(0):dict(state=1,response=5,hold=15000,settled_s=122400),3:dict(confirmed_holds=15000,posted_balance=0),1:dict(open_to_buy=85000,decision_log=0,window_base=1,standin_sum=15000,standin_count=1),0:dict(recon_breaks=0)}); x.end()
    x=X('An issuer that never answers')
    x.req('1 09:30',0,100,NEVER,'emitted'); x.see('1 10:00',{P(0):dict(state=0,response=5,hold=0,legs=1,settled_s=0),1:dict(standin_sum=100,standin_count=1,open_to_buy=100000)},[0]); x.end()
    x=X('A timer of 0',par=dict(STANDIN_TIMER_MS=0)); x.req('1 09:30',0,100,0,'emitted'); x.req('1 09:31',1,100,1,'emitted')
    x.see('1 09:31',{1:dict(decision_log=0x51,holds_window=100,standin_sum=100,standin_count=1)},[0,1]); x.end()
    x=X('A late request with the wrong issuer number','The network finds no route, so it asks nobody and stands in for nobody. Account 0 belongs to issuer 1.')
    x.req('1 09:30',0,100,NEVER,'dropped',iss=2); x.see('1 09:30',{1:dict(decision_log=4,standin_sum=0,standin_count=0,network_next=1)},[]); x.see('1 10:00',{P(0):dict(state=3,response=4)}); x.end()
    x=X('The answer time on the record leg is not read','The two legs disagree. The one on `AUTH_DECIDE` counts.')
    x.dec('1 09:30',0,100,0,'emitted'); x.rc('1 09:30',0,100,ans=NEVER); x.see('1 10:00',{P(0):dict(state=1,response=1,hold=100),1:dict(standin_count=0)}); x.end()
    sec('The limits')
    x=X('One amount on its limit and one a cent above')
    x.req('1 09:30',0,20000,2001,'emitted'); x.req('1 09:31',1,20001,2001,'dropped'); x.see('1 09:31',{1:dict(decision_log=0x65,standin_sum=20000,standin_count=1,window_next=2,network_next=2)},[0])
    x.see('1 10:00',{P(1):dict(state=3,response=6,hold=0,settled_s=122400)}); x.end()
    x=X('A sum that ends exactly on the limit','The last request is for one cent.')
    for i,(a,w) in enumerate([(20000,'emitted'),(20000,'emitted'),(10000,'emitted'),(1,'dropped')]): x.req(f'1 09:3{i}',i,a,NEVER,w)
    x.see('1 09:33',{1:dict(decision_log=0x6555,standin_sum=50000,standin_count=3)},[0,1,2]); x.end()
    x=X('A declined request uses nothing up','Request 2 would end one cent above the limit. Request 3 fits.')
    for i,(a,w) in enumerate([(20000,'emitted'),(20000,'emitted'),(10001,'dropped'),(10000,'emitted')]): x.req(f'1 09:3{i}',i,a,NEVER,w)
    x.see('1 09:33',{1:dict(decision_log=0x5655,standin_sum=50000,standin_count=3)},[0,1,3]); x.end()
    x=X('The fifth and the sixth approval')
    for i in range(6): x.req(f'1 09:3{i}',i,1000,NEVER,'emitted' if i<5 else 'dropped')
    x.see('1 09:35',{1:dict(decision_log=0x655555,standin_sum=5000,standin_count=5)},[0,1,2,3,4]); x.end()
    x=X('The limits hold across the windows of a day and end with it','The request at 23:59:59 is the last of 1 January; the one at 00:00:00 stands after the TICK of that instant.')
    x.req('1 09:30',0,20000,NEVER,'emitted'); x.req('1 14:30',1,20000,NEVER,'emitted'); x.req('1 23:59:59',2,10001,NEVER,'dropped')
    x.see('1 23:59:59',{1:dict(standin_sum=40000,standin_count=2,decision_log=6)},[0,1]); x.see('2 00:00',{1:dict(standin_sum=0,standin_count=0,network_next=3,window_next=3),P(2):dict(response=6,state=3)})
    x.req('2 00:00',3,20000,NEVER,'emitted'); x.see('2 00:00',{1:dict(standin_sum=20000,standin_count=1,network_next=4)},[0,1,3]); x.end()
    x=X('The step at the start of the range closes no day','The day before the range and its first day share one set of limits.')
    x.req('0 23:30',0,20000,NEVER,'emitted'); x.req('0 23:31',1,20000,NEVER,'emitted'); x.see('1 00:00',{1:dict(standin_sum=40000,standin_count=2),0:dict(days_closed=0)})
    x.req('1 09:30',2,20000,NEVER,'dropped'); x.see('2 00:00',{1:dict(standin_sum=0,standin_count=0),0:dict(days_closed=1)}); x.end()
    x=X('A missing TICK at midnight','The day ends for the limits with the step that closes it, not with the time on a request. The ignored TICK resets nothing.',ticks=False)
    x.tick('1 00:00'); x.req('1 22:30',0,20000,NEVER,'emitted'); x.req('1 22:31',1,20000,NEVER,'emitted'); x.tick('1 23:00'); x.req('2 00:30',2,20000,NEVER,'dropped')
    x.see('2 00:30',{1:dict(standin_sum=40000,standin_count=2)}); x.tick('1 23:00','ignored'); x.see('2 00:30',{1:dict(standin_sum=40000,standin_count=2),0:dict(ticks_ignored=1)}); x.tick('2 01:00')
    x.see('2 01:00',{1:dict(standin_sum=0,standin_count=0),0:dict(days_closed=1)}); x.req('2 01:30',3,20000,NEVER,'emitted'); x.see('2 01:30',{1:dict(standin_sum=20000,standin_count=1)},[0,1,3]); x.end()
    x=X('A limit of 0','The network never approves. It still answers.',par=dict(STANDIN_DAY_COUNT=0)); x.req('1 09:30',0,1,NEVER,'dropped'); x.see('1 09:30',{1:dict(decision_log=6,standin_sum=0,standin_count=0,network_next=1)},[]); x.end()
    x=X('Each account has limits of its own',open=(('0 23:00',0,100000,15),('0 23:00',1,100000,15)))
    x.req('1 09:30',0,20000,NEVER,'emitted'); x.req('1 09:31',0,20000,NEVER,'emitted',a=1); x.see('1 09:31',{1:dict(standin_sum=20000,standin_count=1),2:dict(standin_sum=20000,standin_count=1,decision_log=5)},[0,(1,0)]); x.end()
    sec('The late answer, repeats and order')
    x=X('Stand-in has answered, then the same request comes with an answer in time','Whatever the issuer would say now, the first answer stands, and one record reaches egress.')
    x.req('1 09:30',0,15000,NEVER,'emitted'); x.dec('1 09:31',0,15000,0,'dropped'); x.see('1 09:31',{1:dict(decision_log=5,holds_window=0,standin_sum=15000,standin_count=1,network_next=1)},[0]); x.end()
    x=X('The issuer has answered, then the same request comes late')
    x.req('1 09:30',0,15000,0,'emitted'); x.dec('1 09:31',0,15000,NEVER,'dropped'); x.see('1 09:31',{1:dict(decision_log=1,holds_window=15000,standin_sum=0,standin_count=0)},[0])
    x.dec('1 10:30',0,15000,NEVER,'dropped'); x.see('1 11:00',{P(0):dict(state=1,response=1,hold=15000),1:dict(standin_count=0)},[0]); x.end()
    x=X('Stand-in declined, then the same request comes in time','A decline is an answer too.')
    x.req('1 09:30',0,20001,NEVER,'dropped'); x.dec('1 09:31',0,20001,0,'dropped'); x.see('1 09:31',{1:dict(decision_log=6,holds_window=0)},[]); x.see('1 10:00',{P(0):dict(response=6,state=3)}); x.end()
    x=X('A late request repeated in its own window and in a later one')
    x.req('1 09:30',0,15000,NEVER,'emitted'); x.dec('1 09:31',0,15000,NEVER,'dropped'); x.dec('1 10:30',0,15000,NEVER,'dropped')
    x.see('1 10:30',{1:dict(standin_sum=15000,standin_count=1,network_next=1,window_next=1,decision_log=0)},[0]); x.end()
    x=X('A late request overtaken by a higher number','Request 1 comes first. The network has not seen request 0, but it cannot tell it from a repeat and declines it. The issuer has the log and still answers request 2 after request 3.')
    x.req('1 09:30',1,1000,NEVER,'emitted'); x.req('1 09:31',0,1000,NEVER,'dropped'); x.req('1 09:32',3,1000,0,'emitted'); x.req('1 09:33',2,1000,0,'emitted')
    x.see('1 09:33',{1:dict(decision_log=0x1156,standin_sum=1000,standin_count=1,holds_window=2000,network_next=4,window_next=4)},[1,3,2]); x.end()
    x=X('The issuer returns in the middle of a burst','Each request has one answer, from whoever answered it.')
    for i,(a,t,w) in enumerate([(5000,NEVER,'emitted'),(5000,2001,'emitted'),(60000,2000,'emitted'),(5000,NEVER,'emitted'),(60000,0,'dropped')]): x.req(f'1 09:3{i}',i,a,t,w)
    x.see('1 09:34',{1:dict(decision_log=0x25155,holds_window=60000,standin_sum=15000,standin_count=3,window_next=5,network_next=5)},[0,1,2,3])
    for i in(0,1,3): x.adv('1 09:50',i,5000)
    x.see('1 10:00',{3:dict(confirmed_holds=75000),1:dict(open_to_buy=25000),P(4):dict(state=3,response=2),0:dict(recon_breaks=0)}); x.end()
    x=X('A request beyond the decision log','Sixteen answers in time fill the log. The network cannot see that, so its approval counts against the limits although nothing is logged and nothing reaches egress.')
    for i in range(16): x.req('1 09:30',i,100,0,'emitted')
    x.rows[1:]=[('1 Jan 09:30','sixteen requests, 0 to 15: account 0, 100 each, `answer_ms` 0','**emitted**, each')]
    x.req('1 09:31',16,100,NEVER,'dropped'); x.see('1 09:31',{1:dict(decision_log=0x1111111111111111,holds_window=1600,window_next=17,network_next=17,standin_sum=100,standin_count=1)},list(range(16)))
    x.see('1 10:00',{P(16):dict(response=15,state=3,hold=0),1:dict(open_to_buy=98400,standin_sum=100)}); x.end()
    sec('The disagreement')
    x=X('Stand-in approves what the issuer would have refused for lack of credit',open=(('0 23:00',0,5000,15),))
    x.req('1 09:30',0,20000,NEVER,'emitted'); x.adv('1 10:30',0,20000); x.see('1 10:30',{1:dict(open_to_buy=5000)}); x.see('1 11:00',{P(0):dict(state=1,hold=20000,settled_s=126000),3:dict(confirmed_holds=20000),1:dict(open_to_buy=-15000)})
    x.req('1 11:30',1,1,0,'dropped'); x.see('1 11:30',{1:dict(decision_log=2)},[0]); x.end()
    x=X('Before the advice the issuer lends the same money again','The issuer does not know of the 20,000 and approves the whole limit.',open=(('0 23:00',0,30000,15),))
    x.req('1 09:10',0,20000,NEVER,'emitted'); x.req('1 09:20',1,30000,0,'emitted'); x.adv('1 09:40',0,20000); x.see('1 09:40',{1:dict(decision_log=0x15,holds_window=30000)},[0,1])
    x.see('1 10:00',{3:dict(confirmed_holds=50000),1:dict(open_to_buy=-20000),0:dict(recon_breaks=0)}); x.end()
    x=X('Stand-in approves for an account that is not open','The day ends for an account that is not open as for any other. The hold stays when the account opens, and counts against its limit.',open=())
    x.req('1 09:30',0,15000,NEVER,'emitted'); x.adv('1 09:40',0,15000); x.see('1 10:00',{P(0):dict(state=1,response=5,hold=15000),3:dict(confirmed_holds=15000),1:dict(status=0,open_to_buy=-15000)},[0])
    x.see('2 00:00',{1:dict(status=0,standin_sum=0,standin_count=0,network_next=1)}); x.open('2 10:30',0,50000,15); x.see('2 10:30',{1:dict(status=1,open_to_buy=35000)}); x.end()
    x=X('Stand-in declines what the issuer would have approved')
    x.req('1 09:30',0,25000,NEVER,'dropped'); x.req('1 09:31',1,25000,2000,'emitted'); x.see('1 10:00',{P(0):dict(state=3,response=6),P(1):dict(state=1,response=1,hold=25000),1:dict(open_to_buy=75000)},[1]); x.end()
    sec('The advice')
    x=X('Lost: the clearing is posted in full and flagged')
    x.req('1 09:30',0,15000,NEVER,'emitted'); x.see('1 10:00',{P(0):dict(state=0,response=5,legs=1),1:dict(open_to_buy=100000)}); x.clr('3 12:30',0,15000)
    x.see('3 13:00',{P(0):dict(state=2,response=5,legs=3,flags=1,hold=0,posted=15000,settled_s=306000),3:dict(posted_balance=15000,confirmed_holds=0,cycle_purchases=15000,cycle_purchase_count=1),1:dict(open_to_buy=85000)}); x.end()
    x=X('Repeated in the same and in a later window')
    x.req('1 09:30',0,15000,NEVER,'emitted'); x.adv('1 09:40',0,15000); x.adv('1 09:41',0,15000); x.see('1 10:00',{P(0):dict(state=1,hold=15000,settled_s=122400),3:dict(confirmed_holds=15000)})
    x.adv('1 10:30',0,15000); x.see('1 11:00',{P(0):dict(state=1,legs=5,hold=15000,settled_s=122400),3:dict(confirmed_holds=15000)}); x.end()
    x=X('In the window of the clearing, after it','The step confirms first and posts second, so the approval was known in time.')
    x.req('1 09:30',0,15000,NEVER,'emitted'); x.clr('1 12:30',0,15000); x.adv('1 12:40',0,15000); x.see('1 13:00',{P(0):dict(state=2,legs=7,flags=0,hold=0,posted=15000,settled_s=133200),3:dict(confirmed_holds=0,posted_balance=15000)}); x.end()
    x=X('One window after the clearing')
    x.req('1 09:30',0,15000,NEVER,'emitted'); x.clr('1 12:30',0,15000); x.see('1 13:00',{P(0):dict(state=2,flags=1,settled_s=133200)}); x.adv('1 13:30',0,15000)
    x.see('1 14:00',{P(0):dict(state=2,legs=7,flags=1,hold=0,posted=15000,settled_s=133200),3:dict(confirmed_holds=0,posted_balance=15000)}); x.end()
    x=X('One window before the clearing')
    x.req('1 09:30',0,15000,NEVER,'emitted'); x.adv('1 11:30',0,15000); x.see('1 12:00',{P(0):dict(state=1,hold=15000,settled_s=129600)}); x.clr('1 12:30',0,14000)
    x.see('1 13:00',{P(0):dict(state=2,flags=0,hold=0,posted=14000,settled_s=133200),3:dict(confirmed_holds=0,posted_balance=14000),1:dict(open_to_buy=86000)}); x.end()
    x=X('Before its own request')
    x.adv('1 09:30',0,15000); x.see('1 10:00',{P(0):dict(state=0,legs=4,response=0,hold=0)}); x.req('1 10:30',0,15000,NEVER,'emitted'); x.see('1 11:00',{P(0):dict(state=1,legs=5,response=5,hold=15000,settled_s=126000)}); x.end()
    x=X('For requests the issuer decided, and for a stand-in decline','An advice confirms a stand-in approval and does nothing else.')
    x.req('1 09:30',0,15000,0,'emitted'); x.req('1 09:31',1,99999,0,'dropped'); x.req('1 09:32',2,20001,NEVER,'dropped')
    for i,a in enumerate((15000,99999,20001)): x.adv(f'1 09:4{i}',i,a)
    x.see('1 10:00',{P(0):dict(state=1,response=1,legs=5,hold=15000),P(1):dict(state=3,response=2,legs=5,hold=0),P(2):dict(state=3,response=6,legs=5,hold=0),3:dict(confirmed_holds=15000)},[0]); x.end()
    x=X('For a request that never comes'); x.adv('1 09:30',9,15000); x.see('1 10:00',{P(9):dict(state=0,legs=4,response=0,hold=0,settled_s=0),3:dict(confirmed_holds=0),1:dict(network_next=0)}); x.end()
    x=X('With another amount than the request','The amount of record is that of the `AUTH_RECORD` leg, here 15,000.')
    x.req('1 09:30',0,15000,NEVER,'emitted'); x.adv('1 09:40',0,99999999); x.see('1 10:00',{P(0):dict(state=1,request_amount=15000,hold=15000),3:dict(confirmed_holds=15000)}); x.end()
    x=X('Two advices in reverse order')
    x.req('1 09:30',0,15000,NEVER,'emitted'); x.req('1 09:31',1,5000,NEVER,'emitted'); x.adv('1 10:30',1,5000); x.see('1 11:00',{P(0):dict(state=0,hold=0),P(1):dict(state=1,hold=5000),3:dict(confirmed_holds=5000),1:dict(open_to_buy=95000)})
    x.adv('1 11:30',0,15000); x.see('1 12:00',{P(0):dict(state=1,hold=15000,settled_s=129600),P(1):dict(state=1,settled_s=126000),3:dict(confirmed_holds=20000),1:dict(open_to_buy=80000)}); x.end()
    x=X('A missing record leg','The advice alone makes no hold: the amount of record is not known.')
    x.dec('1 09:30',0,15000,NEVER,'emitted'); x.adv('1 09:40',0,15000); x.see('1 10:00',{P(0):dict(state=0,response=5,legs=4,hold=0)}); x.rc('1 10:30',0,15000); x.see('1 11:00',{P(0):dict(state=1,legs=5,hold=15000,settled_s=126000)}); x.end()
    x=X('A clearing above the approved amount, advised and not advised')
    for i in(0,1): x.req(f'1 09:3{i}',i,10000,NEVER,'emitted')
    x.adv('1 09:40',0,10000); x.clr('1 12:30',0,10001); x.clr('1 12:31',1,10001); x.see('1 13:00',{P(0):dict(state=2,flags=2,posted=10001),P(1):dict(state=2,flags=1,posted=10001),3:dict(posted_balance=20002,cycle_purchase_count=2)}); x.end()
    x=X('Legs that disagree on the amount of a stand-in approval','The hold is the recorded amount. The comparison behind `recon_breaks` looks at the issuer\'s own approvals only, so nothing is counted.')
    x.dec('1 09:30',0,15000,NEVER,'emitted'); x.rc('1 09:30',0,16000); x.adv('1 09:40',0,15000); x.see('1 10:00',{P(0):dict(state=1,hold=16000),1:dict(standin_sum=15000),0:dict(recon_breaks=0)}); x.end()
    sec('Outages, statements and stops')
    x=X('A silence across a cycle close','Request 0 is cleared on the closing day without an advice and stands on the statement. Request 1 is approved on the same day and leaves no trace on it.',open=(('0 23:00',0,100000,1),))
    x.req('1 09:30',0,15000,NEVER,'emitted'); x.req('1 09:31',1,20000,NEVER,'emitted'); x.clr('1 20:30',0,15000)
    x.see('2 00:00',{5:dict(new_balance=15000,purchases=15000,purchase_count=1,minimum_due=2500,closing_day=21184,cut_day=21185,due_day=21207,status=1),P(0):dict(flags=1,state=2),P(1):dict(state=0,response=5),1:dict(open_to_buy=85000,standin_sum=0,standin_count=0)})
    x.adv('5 09:30',1,20000); x.see('5 10:00',{P(1):dict(state=1,hold=20000,settled_s=468000),3:dict(confirmed_holds=20000,posted_balance=15000,cycle_purchases=0),1:dict(open_to_buy=65000)}); x.end()
    x=X('A stop in the middle of a day','The CHECKPOINT commits counters above 0, a log entry of 5 and an approval without its advice. A run resumed from it ends like one that never stopped: request 2 is declined only if the counters came back.')
    x.req('1 09:30',0,20000,NEVER,'emitted'); x.req('1 10:30',1,20000,NEVER,'emitted'); x.push('1 10:40',rec(0,0,0,tm('1 10:40'),1,status=0xFF),'CHECKPOINT 1','checkpoint'); x.rows[-1]=('1 Jan 10:40','CHECKPOINT, `sequence_id` 1','commits')
    x.see('1 10:40',{1:dict(standin_sum=40000,standin_count=2,network_next=2,window_next=2,window_base=1,decision_log=5),P(0):dict(state=0,response=5,legs=1),P(1):dict(state=0,response=0,legs=1)},[0,1])
    x.rows.append(('—','the process is killed and resumed from the image','—')); x.adv('1 10:50',0,20000); x.dec('1 10:51',1,20000,NEVER,'dropped'); x.req('1 10:52',2,10001,NEVER,'dropped')
    x.see('1 11:00',{P(0):dict(state=1,hold=20000),P(1):dict(state=0,response=5),P(2):dict(state=3,response=6),3:dict(confirmed_holds=20000),1:dict(open_to_buy=80000,standin_sum=40000,standin_count=2)},[0,1]); x.end()
    sec('Records and parameters that are refused')
    x=X('Malformed advices and answer times','Merchant, category and issuer are 0 in this example. Each row after the first advice changes one thing in a good record.')
    A=lambda acc=1,ap=7,tail=b'':struct.pack('<IIIHH',acc,ap,0,0,0)+tail
    t='1 09:30'; T=tm(t); bad='dead 11'
    for b,txt,w in [(rec(6,7,100,T,0,A()),'`ADVICE`, `domain_id` 7, `account_slot` 1, `approval_slot` 7, amount 100','dropped'),
      (rec(6,1,100,T,0,A()),'`domain_id` 1, an AUTH slot',bad),(rec(6,7,100,T,0,A(acc=2)),'`account_slot` 2, another account',bad),(rec(6,7,100,T,0,A(acc=3)),'`account_slot` 3, a LEDGER slot',bad),
      (rec(6,8,100,T,0,A()),'`domain_id` 8, `approval_slot` 7',bad),(rec(6,7,100,T,0,A(ap=6)),'`approval_slot` 6, a STATEMENT slot',bad),(rec(6,7,0,T,0,A()),'amount 0',bad),(rec(6,7,100000000,T,0,A()),'amount 100,000,000',bad),
      (rec(6,7,100,T,0,A(tail=b'\1')),'record byte 80 is 1',bad),(rec(6,7,100,T,0,A(),flags=0),'without `CRC_PRESENT`',bad),(rec(6,7,100,x.m.END,0,A()),'stamped `END_NS`',bad),(rec(6,47,100,T,0,A(ap=47)),'`domain_id` and `approval_slot` 47, which is `slot_count`','dead 8'),
      (rec(7,7,100,T,0,A()),'`category_code` 7',bad),(rec(2,1,100,T,0,A(tail=b'\0\0\0\0\1')),'an `AUTH_DECIDE` for slot 1, approval slot 7, with record byte 84 = 1',bad),(rec(4,7,100,T,0,A(tail=b'\1')),'a `CLEARING` for slot 7 with record byte 80 = 1',bad)]: x.push(t,b,txt,w)
    x.see(t,{P(0):dict(legs=4),1:dict(window_next=0,network_next=0)},[]); assert len(x.m.dlq)==14; x.end()
    x=X('The same kinds of record under rules version 3',par=dict(R=3))
    x.dec('1 09:30',0,15000,1,bad); x.push('1 09:31',rec(6,P(0),15000,tm('1 09:31'),0,x.pl(0,0)),'`ADVICE` account 0, request 0, 15,000',bad); x.dec('1 09:32',0,15000,0,'emitted')
    x.see('1 09:32',{1:dict(decision_log=1,network_next=0,standin_sum=0,standin_count=0)},[0]); x.end()
    i=CNT[0]+1; OUT.append(f'### S{i:02d}. Run parameters\n\nWith the other parameters of this file:\n\n| Value | Run |\n|---|---|')
    for k,v,w in [('STANDIN_TIMER_MS',0,1),('STANDIN_TIMER_MS',4294967294,1),('STANDIN_TIMER_MS',4294967295,0),('STANDIN_MAX_AMOUNT',0,1),('STANDIN_MAX_AMOUNT',99999999,1),('STANDIN_MAX_AMOUNT',100000000,0),('STANDIN_DAY_SUM',99999999,1),('STANDIN_DAY_SUM',100000000,0),('STANDIN_DAY_COUNT',255,1),('STANDIN_DAY_COUNT',256,0),('R',5,0)]:
        try: Model(**{k:v}); g=1
        except Refused: g=0
        assert g==w; OUT.append(f'| `{k} = {v:,}` | {"accepted" if w else "refused"} |')
    Model(R=3,STANDIN_TIMER_MS=2**32-1,STANDIN_DAY_COUNT=999); OUT.append('| `R = 3`, `STANDIN_TIMER_MS = 4,294,967,295`, `STANDIN_DAY_COUNT = 999`, handed over other than by a manifest | accepted; the values are not read |\n')
    m=Model(); hx=lambda b:'\n'.join(b[r:r+16].hex() for r in range(0,96,16))
    d=rec(2,1,15000,tm('1 09:30'),1008,struct.pack('<IIIHHI',1,7,77,5411,1,2001)); assert m.push(d)[0]=='emitted'; a=rec(6,7,15000,tm('1 09:45'),1009,struct.pack('<IIIHH',1,7,77,5411,1)); assert m.push(a)[0]=='dropped'
    OUT.append(f'### S{i+1:02d}. Known bytes\n\n`AUTH_DECIDE` of account 0, request 0, 15,000 cents, `answer_ms` 2,001, `sequence_id` 1,008, 1 January 09:30 (`timestamp_ns` {tm("1 09:30"):,}), merchant 77, category 5411, issuer 1. `record_crc32` is `0x{crc(d):08X}`.\n\n```\n{hx(d)}\n{"0"*32}   (twice)\n```\n\nStand-in approves it. The egress record differs in record byte 22, `0x02`, and in `record_crc32`, `0x{crc(m.egress[0]):08X}`.\n')
    OUT.append(f'`ADVICE` of the same request, `sequence_id` 1,009, 1 January 09:45 (`timestamp_ns` {tm("1 09:45"):,}). `record_crc32` is `0x{crc(a):08X}`.\n\n```\n{hx(a)}\n{"0"*32}   (twice)\n```\n')
    open(dest,'w').write(open('examples_head.md').read()+'\n'.join(OUT).rstrip()+'\n'); print(i+1,'examples, all expected values agree')
if __name__=='__main__': main(sys.argv[1])
