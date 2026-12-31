"""The four holders of one purchase's money, kept from events seen in the slots and the ingress, and what must hold at every step."""
from cardrules import *
from cardrules.v23 import Purchase, contestable
class Shadow:
    def __init__(s): s.seen={}; s.pos={}; s.pay={}; s.bad=[]; s.n=0; s.stat={}
    def ingress(s, m, r):
        if r[22]==1 and int.from_bytes(r[20:22],'little')==5: pass
    def step(s, m, tag=''):
        p=m.p
        def need(ok, what, *w):
            s.n+=1
            if not ok: s.bad.append((what,tag)+w)
        for a in range(p.A):
            tot=0; l=m.ledger(a); charges=0
            for n in range(p.N):
                ap=p.approval(a,n); q=m.slot(ap); P=s.pos.setdefault(ap,dict(card=0,issuer=0,bank=0,transit=0)); old=s.seen.get(ap,0)
                if q.posted!=old: P['card']-=q.posted-old; P['bank']+=q.posted-old; s.seen[ap]=q.posted
            for k in range(p.H):
                h=p.chargeback(a,k); x=m.slot(h); P=s.pos.get(x.approval_slot); was=s.seen.get(h,(0,0)); now=(x.state,x.credited)
                if now==was: continue
                s.seen[h]=now
                if was[0] in (0,) and x.state in (1,2,3,4): P['bank']-=x.amount; P['issuer']+=x.amount
                if was[0] in (0,1) and x.state in (3,4): y=min(x.amount,x.answer_amount); P['issuer']-=y; P['bank']+=y
                need(was[0] in (0,1) and (was[0]!=1 or x.state in (2,3,4)),'exchange moved after its end',h,was,now)
                P['issuer']-=x.credited-was[1]; P['card']+=x.credited-was[1]
            for k in range(p.D):
                h=p.dispute(a,k); d=m.slot(h); was=s.seen.get(h,0); charges+=d.fee_credited+d.interest_credited
                if d.reason==4: tot-=d.credited; continue
                if d.credited!=was: P=s.pos[d.approval_slot]; P['issuer']-=d.credited-was; P['card']+=d.credited-was; s.seen[h]=d.credited
            fees=sum(m.statement(a,c).late_fee+m.statement(a,c).interest_sum*m.auth(a).rate//3650000-m.statement(a,c).payments for c in range(l.cycles_closed))+l.cycle_late_fee-l.cycle_payments
            for n in range(p.N):
                ap=p.approval(a,n); P=s.pos[ap]; tot-=P['card']; U=Purchase(m,a,ap); q=m.slot(ap)
                need(P['card']+P['issuer']+P['bank']==0,'sum',ap,P)
                need(-P['card']==U.left and P['card']<=0,'the cardholder bears what is left',ap,dict(P),U.left)
                need(0<=P['bank']<=q.posted,'the bank has between nothing and the posting',ap,dict(P))
                need(P['bank']==q.posted-U.held,'bank',ap)
                op=sum(x.amount for x in U.xs if x.is_open)
                need(P['issuer']<=op+min(U.in_dispute,U.left),'the issuer is out of pocket or holds money in flight',ap,dict(P),op,U.in_dispute)
                if not op and not U.in_dispute: need(P['issuer']<=0,'the issuer keeps nothing',ap,dict(P)); s.stat['settled purchase']=s.stat.get('settled purchase',0)+(q.posted>0 and bool(U.xs))
                # what the issuer lost: never more than its own findings
                own=sum(min(d.credited,d.verdict_amount) if d.state in (2,3) and d.verdict==1 else d.credited if d.state==5 else 0 for d in (m.dispute(a,k) for k in range(p.D)) if d.reason!=4 and d.approval_slot==ap)
                need(-P['issuer']<=own,'a loss without a finding or a lapse',ap,dict(P),own)
                if P['issuer']<0: s.stat['issuer bears']=s.stat.get('issuer bears',0)+1
            need(l.posted_balance==tot+fees-charges,'balance',a,l.posted_balance,tot+fees-charges)
