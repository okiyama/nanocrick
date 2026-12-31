"""The 29 misreadings that pass every invariant of the text: how many cents each moves on the examples, and which further check on tables sees it.
S  the four holders of a purchase's money (money.py)
J  an order judged by this step, against the tables on both sides of one TICK (what DV11 is for claims)
C  not_covered of a posting, against the table one TICK earlier
O  what a due test left out, against the table after the step that closed the due day
N  the new part of a credit, against the table after the step"""
import sys,re; from three import *; from money import Shadow; from cardrules import v23; from cardrules.v23 import *; import stated_v23 as SV
import chargebacks_examples as ex
TXT=open(SV.DOC).read(); B=dict(SV.examples(TXT))
def rows():
    d=open(SV.DOC.replace('-examples','-design')).read(); s=d[d.index('### 12.1'):d.index('## 13.')]
    return [m[1].strip() for m in re.finditer(r'^\| (.+?) \| (RB\d+) \|',s,re.M)]
names=rows(); W={w[0].lower():w for w in cc.W}
def tab(t,p): m=Model(23,p); m.table=bytearray(t); return m
def checks(o,n,p,S0ns,Sns):
    """o, n: my views of the table before and after one effective TICK from second-stamps S0ns to Sns."""
    r=set(); first=S0ns//DAY_NS; last=(Sns-1)//DAY_NS
    n.p0=S0ns; n.S=Sns; n.OPEN_NS=(p.START_DAY-1)*DAY_NS
    for a in range(p.A):
        ch=[k for k in range(p.H) if bytes(o.chargeback(a,k).fields().__repr__(),'ascii')!=bytes(n.chargeback(a,k).fields().__repr__(),'ascii')]
        new=[k for k in range(p.H) if o.chargeback(a,k).state==0 and n.chargeback(a,k).state in (1,5,6,7)]; ended=[k for k in range(p.H) if o.chargeback(a,k).state in(0,1) and n.chargeback(a,k).state in(2,3,4)]
        dend=[k for k in range(p.D) if o.dispute(a,k).state in(0,1) and n.dispute(a,k).state in(2,3,4,5,6)]
        if new and not ended:                                                       # one after another, each as if the later ones had not been judged
            for z in range(len(new)):
                t=tab(n.table,p); t.p0,t.S,t.OPEN_NS=n.p0,n.S,n.OPEN_NS; w=None
                for y in new[z:]:
                    s=t.chargeback(a,y); w=w or (s.state,s.answer_by); s.state=0; s.answer_by=0
                v23._judge(t,a,new[z],first,last); s=t.chargeback(a,new[z])
                if (s.state,s.answer_by)!=w: r.add('J')
        for k in range(p.H):                                                        # an order that waits must wait for something
            s=n.chargeback(a,k)
            if s.legs&1 and s.state==0 and o.chargeback(a,k).legs&1 and not n.slot(s.dispute_slot).state==1: r.add('J')
            if new.count(k) and s.reason==1 and n.slot(s.dispute_slot).state==1 and n.slot(s.dispute_slot).approval_slot==s.approval_slot: r.add('J')
        l0,l1=o.ledger(a),n.ledger(a); v=l0.cycles_closed; q1=o.auth(a).open_to_buy
        for j in range(p.N):
            q,z=o.approval(a,j),n.approval(a,j); x=z.posted-q.posted
            if x>0:
                late=q.state==4 or q.state in(2,5) and q.settled_s<=n.stored(S0ns)-p.HOLD_DAYS*86400; good=True
                if v: st=o.statement(a,v-1); good=not(l0.past_due if st.due_day<first else st.flags&1)
                if z.not_covered-q.not_covered!=(x if late and not(good or x<=q1) or q.flags&64 else 0): r.add('C')
            elif z.not_covered!=q.not_covered: r.add('C')
        v1=l1.cycles_closed
        if v1 and v1==v and n.statement(a,v1-1).due_day==last and first==last and not dend:
            t=tab(n.table,p); mine={}
            for k in range(p.H):
                s=t.chargeback(a,k)
                for f in range(3):
                    if getattr(s,f'left_of{f}')==v1: mine[s.approval_slot]=getattr(s,f'left_out{f}'); setattr(s,f'left_of{f}',0); setattr(s,f'left_out{f}',0)
            v23._leave_out(t,a,v1-1); his={}
            for k in range(p.H):
                s=t.chargeback(a,k)
                for f in range(3):
                    if getattr(s,f'left_of{f}')==v1: his[s.approval_slot]=getattr(s,f'left_out{f}')
            if mine!=his: r.add('O')
        if len(ended)==1 and not dend and v1==v:
            s=n.chargeback(a,ended[0]); t=tab(n.table,p); u=t.chargeback(a,ended[0]); c=u.credited; u.credited=0; u.new_part=0; P=Purchase(t,a,s.approval_slot)
            if s.credited and s.new_part!=max(0,c-P.old): r.add('N')
            if bool(s.marks&8)!=bool(c and v and n.statement(a,v-1).due_day<(s.ended_day+p.START_DAY if s.state==2 else first)): r.add('N')
    return r
def tables(card,recs):
    out=[]
    for r in recs: 
        card.push(r)
        if r[22]==0xFC: out.append((int.from_bytes(r[8:16],'little'),bytes(cc.table(card))))
    return out
def main():
    ok=set(); tot={}; miss=[]
    streams={}
    for nme,body in B.items():
        if re.search(r'^Run: ',body,re.M) and nme not in('RB22',):
            try: p,ev=SV.stream(body)
            except StopIteration: continue
            streams[nme]=(p,[b for _,_,b,_ in ev])
    def judge(make,who):
        big=(0,'');bank=(0,'');seen=set();ref={}
        for nme in who:
            if nme not in streams: continue
            p,recs=streams[nme]; right=tables(cc.new_a(dic(p)),recs); got=tables(make(dic(p)),recs); prev=(p.START_DAY*DAY_NS,None); sh=Shadow()
            for (t,x),(_,y) in zip(right,got):
                m=tab(y,p); rr=tab(x,p)
                d=abs(m.ledger(0).posted_balance-rr.ledger(0).posted_balance)
                if d>big[0]: big=(d,nme)
                h=lambda M: sum(Purchase(M,0,p.approval(0,j)).held for j in range(p.N))
                e=abs(h(m)-h(rr)); 
                if e>bank[0]: bank=(e,nme)
                try:
                    sh.step(m,nme)
                except Exception: seen.add('S!')
                if prev[1] is not None: seen|=checks(tab(prev[1],p),m,p,prev[0],t)
                prev=(t,y)
            if sh.bad: seen.add('S')
        return big,bank,seen
    print('right program:',judge(cc.new_a,list(streams)),flush=True)
    res=[]
    only=sys.argv[1:]
    for w in names:
        if only and not any(o in w for o in only): continue
        what,*pairs=W[w.lower()]; mk=cc.planted_card(cc.plant(pairs)); hit=[]
        for nme,(p,recs) in streams.items():
            try:
                if tables(cc.new_a(dic(p)),recs)[-1]!=tables(mk(dic(p)),recs)[-1] : hit.append(nme)
            except Exception: hit.append(nme)
        big,bank,seen=judge(mk,hit or list(streams)); res.append((max(big[0],bank[0]),w,big,bank,sorted(seen),len(hit),hit[:4])); print(*res[-1],sep=' | ',flush=True)
main()
