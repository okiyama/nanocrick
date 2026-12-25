import re, sys, datetime
sys.path.insert(0,'/home/claude/nc/out/sk-approval-life/evidence/inspect-a')
from model import M, DAY
src=open(sys.argv[1]).read()
secs=re.split(r'\n## ',src)[1:]
MON=dict(Jan=1,Feb=2,Mar=3,Apr=4,May=5,Jun=6,Jul=7,Aug=8,Sep=9,Oct=10,Nov=11,Dec=12)
def num(x): return int(x.replace(',','').replace('−','-'))
tot=bad=0; done=[]
for sec in secs:
    name=sec.split(':')[0]
    if name=='X3': continue
    run=re.search(r'^Run: (.*)$',sec,re.M).group(1)
    R=int(re.search(r'`R = (\d)`',run).group(1))
    kw={}
    m=re.search(r'cycle day (\d+)',run);  cyc=int(m.group(1)) if m else 28
    m=re.search(r'`START_DAY = ([\d,]+)`',run); sd=num(m.group(1)) if m else 21184
    m=re.search(r'`DAYS = (\d+)`',run); days=int(m.group(1)) if m else 31
    m=re.search(r'`HOLD_DAYS = (\d+)`',run); hd=int(m.group(1)) if m else 7
    base=datetime.date.fromordinal(719163+sd)
    def ts(day,mon,hh,mm):
        y=base.year
        d=datetime.date(y,MON[mon],day)
        if d<base-datetime.timedelta(days=1): d=datetime.date(y+1,MON[mon],day)
        return (d.toordinal()-719163)*DAY+hh*3600+mm*60
    def pt(s):
        m=re.match(r'(\d+) (\w+) (\d+):(\d+)',s.strip()); return ts(int(m.group(1)),m.group(2),int(m.group(3)),int(m.group(4)))
    gap=None
    m=re.search(r'No TICK after (.*?) and before (.*?)\.',run)
    if m: gap=(pt(m.group(1)),pt(m.group(2)))
    first=9 if days in (60,62) else 7
    recs=[]; rows=[]; hdr=None; mode=None
    for line in sec.split('\n'):
        if not line.startswith('|') or line.startswith('|---'): continue
        c=[x.strip() for x in line.strip().strip('|').split('|')]
        if c[0]=='Record at': mode='rec'; continue
        if c[0]=='After the TICK': mode='res'; hdr=[x.strip('`') for x in c]; continue
        if mode=='rec':
            t=pt(c[0]); d=c[1]
            m=re.match(r'32 `CLEARING` records.*slot (\d+), ([\d,]+) each',d)
            if m:
                for k in range(32): recs.append((t+60*k,'C',int(m.group(1))-first,num(m.group(2)),k,1,c[2]))
                continue
            m=re.match(r'`(\w+)`(, then `AUTH_RECORD`| alone)?: slot (\d+), (\d[\d,]*\d)(?:, `part` (\d+), `more` (\d+))?',d)
            kind=m.group(1); both=m.group(2) or ''
            n=int(m.group(3))-first; x=num(m.group(4))
            if kind=='AUTH_DECIDE':
                recs.append((t,'D',n,x,0,0,c[2]))
                if 'then' in both: recs.append((t,'A',n,x,0,0,c[2]))
            elif kind=='AUTH_RECORD': recs.append((t,'A',n,x,0,0,c[2]))
            elif kind=='CLEARING': recs.append((t,'C',n,x,int(m.group(5) or 0),int(m.group(6) or 0),c[2]))
            elif kind=='REVERSAL': recs.append((t,'V',n,x,0,0,c[2]))
        elif mode=='res': rows.append(c)
    mdl=M(R,sd,days,4,hd)
    mdl.account_open(50000,cyc)
    want={}
    for r in rows: want.setdefault(pt(r[0]),[]).append(r)
    ri=0; errs=[]
    S=sd*DAY
    while S<=(sd+days)*DAY:
        if not(gap and gap[0]<S<gap[1]):
            mdl.tick(S)
            for r in want.get(S,[]):
                a=mdl.ap[int(r[1])-first]
                got=dict(state=a.state,response=a.resp,hold=a.hold,posted=a.posted,flags=a.flags,settled_s=a.settled,legs=a.legs,clearing_amount=a.ca,parts=a.parts,reversed_amount=a.rev,posted_balance=mdl.pb,confirmed_holds=mdl.ch,cycle_purchases=mdl.cp,cycle_purchase_count=mdl.cpc,open_to_buy=mdl.otb)
                for h,v in zip(hdr[2:],r[2:]):
                    v=v.split()[0]; w=int(v,16) if v.startswith('0x') else num(v)
                    tot+=1
                    if got[h]!=w: bad+=1; errs.append((r[0],r[1],h,'doc',w,'model',got[h]))
        while ri<len(recs) and recs[ri][0]<S+3600:
            t,k,n,x,part,more,outc=recs[ri]; ri+=1
            if k=='D':
                code=mdl.decide(n,x)
                exp = 1 if outc.startswith('approved') else int(re.search(r'code (\d)',outc).group(1))
                tot+=1
                if code!=exp: bad+=1; errs.append((name,'decide',n,'doc',outc,'model',code))
            elif k=='A': mdl.record(n,x,t)
            elif k=='C':
                o=mdl.clearing(n,x,t,part,more); tot+=1
                if (o=='dlq')!=('dead-lettered' in outc): bad+=1; errs.append((name,'clearing',outc,o))
            elif k=='V':
                o=mdl.reversal(n,x,t); tot+=1
                if (o=='dlq')!=('dead-lettered' in outc): bad+=1; errs.append((name,'reversal',outc,o))
        S+=3600
    extra=''
    m=re.search(r'`statement\(0, 0\)`, slot 5: .*?`purchases` ([\d,]+), `purchase_count` (\d+).*?`new_balance` ([\d,]+).*?`closing_day` ([\d,]+)',sec)
    if m:
        st=mdl.stmts[0]; tot+=4
        w=(num(m.group(1)),int(m.group(2)),num(m.group(3)),num(m.group(4)))
        g=(st['purchases'],st['count'],st['new_balance'],st['day'])
        if w!=g: bad+=1; errs.append((name,'statement doc',w,'model',g))
    m=re.search(r'recon_breaks` is (\d+)',sec)
    if m:
        tot+=1
        if mdl.recon!=int(m.group(1)): bad+=1; errs.append((name,'recon',mdl.recon))
    done.append(name)
    print(name,'R',R,'rows',len(rows),'OK' if not errs else errs)
print('examples',len(done),'values',tot,'mismatches',bad)
