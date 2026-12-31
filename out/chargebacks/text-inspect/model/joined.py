"""One purchase, no days: chargebacks, a dispute and refunds together, by CHARGEBACK-038..040, 058, 059, 069, 074, 075, 110, 111, 113..115.
Every sequence of up to LEN events over a purchase of 6 units (a unit stands for 10,000 cents) without approval. Written from the lines alone."""
import sys, itertools, collections
class S:
    __slots__=('posted','ref','debit','disp','xs','bal','bank_moves','log')
    def __init__(s,posted=6): s.posted=posted; s.ref=0; s.debit=0; s.disp=[]; s.xs=[]; s.bal=posted; s.log=[]
    def copy(s):
        n=S(); n.posted=s.posted; n.ref=s.ref; n.debit=s.debit; n.disp=[list(d) for d in s.disp]; n.xs=[list(x) for x in s.xs]; n.bal=s.bal; n.log=s.log[:]; return n
    # dispute: [state 1 open/2 ended, disputed, credited]; exchange: [state 1 open 2 ended, amount, taken, credited, dispute or None]
    def standing(s): return sum(d[2] for d in s.disp)+sum(x[3] for x in s.xs)-s.debit
    def left(s): return max(0,s.posted-s.standing()-s.ref)
    def rawleft(s): return s.posted-s.standing()-s.ref
    def indisp(s): return sum(d[1] for d in s.disp if d[0]==1)
    def given(s): return sum(x[1]-x[2] for x in s.xs if x[0]==2)
    def held(s): return s.given()+sum(x[1] for x in s.xs if x[0]==1)
    def owes(s): return s.posted-s.ref-sum(x[1] for x in s.xs if x[0]==1)-min(s.given(),s.standing()+min(s.indisp(),s.left()))
    def claim(s,a):
        room=s.left()-s.indisp()
        if room<=0 or len(s.disp)>1: return False
        s.disp.append([1,min(a,room),0]); return True
    def verdict(s,a):
        for d in s.disp:
            if d[0]==1:
                base=min(a,d[1]); c=max(base,min(d[1],s.given()-s.standing())); c=max(0,min(c,s.left())); d[0]=2; d[2]=c; s.bal-=c; return True
        return False
    def order(s,a,why):
        if len(s.xs)>1: return False
        allx=sum(x[1] for x in s.xs)
        if why=='own': lim=min(s.posted-sum(x[1] for x in s.xs if x[4] is None),s.posted-s.ref-allx)
        else:
            i=next((i for i,d in enumerate(s.disp) if d[0]==2 and d[2]),None)
            if i is None: return False
            lim=min(s.disp[i][2]-sum(x[1] for x in s.xs if x[4]==i),s.standing()-s.held(),s.posted-s.ref-allx)
        if a>lim: return False
        s.xs.append([1,a,0,0,None if why=='own' else i]); return True
    def end(s,t):
        for x in s.xs:
            if x[0]==1:
                if t>x[1]: return False
                x[0]=2; x[2]=t; c=max(0,min(s.given()-s.standing(),s.left()-s.indisp())); x[3]=c; s.bal-=c; return True
        return False
    def refund(s,a):
        if s.ref>=9: return False
        s.ref+=a; s.bal-=a; st=s.standing(); d=max(0,min(st,s.ref+st-s.posted)); s.debit+=d; s.bal+=d; return True
EV=[('claim',2),('claim',3),('claim',6),('verdict',0),('verdict',2),('verdict',6),('own',3),('own',6),('ord',2),('ord',3),('ord',6),('end',0),('end',2),('end',3),('end',6),('refund',1),('refund',3),('refund',6)]
def do(s,e):
    k,a=e
    return s.claim(a) if k=='claim' else s.verdict(a) if k=='verdict' else s.order(a,'own') if k=='own' else s.order(a,'disp') if k=='ord' else s.end(a) if k=='end' else s.refund(a)
bad=collections.OrderedDict(); n=0; worst=collections.Counter()
def check(s):
    global n; n+=1
    card=s.posted-s.bal; bank=s.owes(); issuer=-(card-s.posted+0)-0
    # cardholder got back card; bank holds owes (net of refunds); issuer = posted by cardholder still owed... issuer loss = bank - bal
    loss=bank-s.bal; opened=sum(x[1] for x in s.xs if x[0]==1)
    def need(ok,w):
        if not ok and w not in bad: bad[w]=(s.log[:],dict(card=card,bank=bank,loss=loss,standing=s.standing(),given=s.given(),ref=s.ref,debit=s.debit,left=s.rawleft()))
    need(s.standing()>=0,'standing below 0'); need(card==s.ref+s.standing(),'balance is posted less refunds less standing')
    need(card<=max(s.posted,s.ref),'cardholder gets more than max(posting, refunds)')
    need(-loss<=opened+min(s.indisp(),s.left()),'issuer holds money nobody can claim')
    if not opened and not s.indisp():
        need(loss>=0,'issuer gains at rest'); need(bank<=s.posted-s.ref,'bank regains more than posting less refunds')
        need(-bank<=max(0,s.ref-s.posted),'bank pays more than its refunds above the posting')
        fnd=sum(d[2] for d in s.disp); need(loss<=max(0,fnd),'issuer loses more than it found')
        if s.ref+s.standing()>s.posted and s.standing()>0: need(False,'refunds and standing credit above the posting')
    # invariants of VB3/VB4 on the joined line
    need(sum(x[1] for x in s.xs)<=s.posted,'VB3'); need(s.standing()+s.indisp()<=s.posted,'VB4a: standing+in dispute <= posted')
    need(s.given()<=s.standing()+s.indisp(),'VB4b: given up <= standing+in dispute (as written)')
    need(sum(x[3] for x in s.xs)<=s.given(),'VB4c')
def rec(s,l):
    check(s)
    if not l: return
    for e in EV:
        t=s.copy()
        if do(t,e): t.log.append(e); rec(t,l-1)
L=int(sys.argv[1]); rec(S(),L); print(n,'states;',len(bad),'kinds of failure')
for k,v in bad.items(): print(' ',k,v)
# order of refund and dispute credit: same total?
dif=[]
for d in range(1,7):
    for r in range(1,7):
        for v in range(1,d+1):
            a=S(); a.claim(d); a.verdict(v); a.refund(r); b=S(); b.claim(d); b.refund(r); b.verdict(v); 
            c=S(); c.refund(r); ok=c.claim(d); ok and c.verdict(v)
            if a.bal!=b.bal: dif.append(('refund after the claim',d,v,r,a.bal,b.bal))
            if a.bal!=c.bal: dif.append(('refund before the claim',d,v,r,a.bal,c.bal))
print('order of refund and credit changes the balance in',len(dif),'of 252:',dif[:5])
