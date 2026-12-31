#!/usr/bin/env python3
"""The inspector's model of rules version 3, written from rules-design.md (sections 2-6) and the
RULES lines alone, before any program, oracle or earlier model was opened.
Books only: LEDGER (all fields except confirmed_holds) and STATEMENT; intake of PAYMENT keeps a SET of
numbers per account, not bits. Usage: latefee_model.py ingress.bin manifest [table.bin]"""
import struct, sys, zlib, datetime
DAY=86_400_000_000_000; MAXA=99_999_999
def dom(d): return (datetime.date(1970,1,1)+datetime.timedelta(days=d)).day
def ymd(d): return (datetime.date(1970,1,1)+datetime.timedelta(days=d))
class Run:
    def __init__(s,A,START,DAYS,N,I,R,F1=0,F2=0,tag=0):
        s.A,s.START,s.DAYS,s.N,s.I,s.R,s.F1,s.F2=A,START,DAYS,N,I,R,F1,F2
        s.C=len({(ymd(d).year,ymd(d).month) for d in range(START,START+DAYS)})
        s.slots=1+A*(2+s.C+N); s.t0=START*DAY; s.t1=(START+DAYS)*DAY; s.last=0; s.lastcp=0
        s.open={}; s.limit={}
        s.L=[dict(bal=0,pur=0,cnt=0,closed=0,cpay=0,pd=0,fee=0,win=0,had=set()) for _ in range(A)]
        s.ST=[[] for _ in range(A)]; s.cleared=set(); s.pend=[[] for _ in range(A)]
        s.events=[]; s.lost=[]; s.ooo=[]; s.ended=False; s.dead=0
    def feed(s,b):
        if s.ended: return None
        (seq,ts,dom_,cat,st,lay,pv,sv,crc,rf,di,dr)=struct.unpack_from('<QQIHBBqQIBBH',b,0)
        if rf&1 and zlib.crc32(b[:40]+b'\0\0\0\0'+b[44:])!=crc: return s.rej()
        if st not in(1,0xFC,0xFE,0xFF): return s.rej()
        if rf&0xFE or di or dr or any(b[48:64]): return s.rej()
        if st!=1:
            if lay or dom_ or cat or pv or sv or any(b[64:]): return s.rej()
            if st==0xFF:
                if seq<=s.lastcp: return s.rej()
                s.lastcp=seq; return('cp',seq)
            if st==0xFE: s.ended=True; return('end',0)
            return s.tick(ts)
        if lay!=0xA0 or dom_>=s.slots: return s.rej()
        if not rf&1 or not(s.t0-DAY<=ts<s.t1) or not(1<=cat<=(5 if s.R>=2 else 4)) or not 1<=pv<=MAXA or sv: return s.rej()
        A=s.A; p=b[64:]; ap0=1+2*A+A*s.C
        if cat==1:
            if not 1<=dom_<=A or not 1<=p[0]<=28 or any(p[1:]): return s.rej()
            a=dom_-1
            if a not in s.open: s.open[a]=p[0]; s.limit[a]=pv
        elif cat==5:
            acs,m=struct.unpack_from('<IH',p,0)
            if not 1+A<=dom_<=2*A or acs+A!=dom_ or m>65534 or any(p[6:]): return s.rej()
            a=dom_-1-A; l=s.L[a]; top=max(l['had'],default=-1)
            if m>top: ok=True
            elif m in l['had']: ok=False
            else:
                ok=s.R>=3 and top-m<=5
                (s.ooo if ok else s.lost).append((a,m,pv,top))
            if ok: l['win']+=pv
            l['had'].add(m)
        else:
            acs,aps=struct.unpack_from('<II',p,0)
            if not 1<=acs<=A or not ap0<=aps<s.slots or (aps-ap0)//s.N!=acs-1 or any(p[16:]) or dom_!=(acs if cat==2 else aps): return s.rej()
            if cat==4 and aps not in s.cleared: s.cleared.add(aps); s.pend[acs-1].append(pv)
        return('data',cat)
    def rej(s): s.dead+=1; return('dead',0)
    def minimum(s,b,f):
        return 0 if b<=0 else min(b,MAXA,max(2500,b//100+(f if s.R>=3 else 0)))
    def fee(s,a):
        z=s.ST[a][-1]; rep=any(x['fee'] for x in s.ST[a][-6:])   # the six statements before the current cycle
        return min(s.F2 if rep else s.F1, z['min']),('repeat' if rep else 'first')
    def tick(s,S):
        if not(s.t0<=S<=s.t1 and S>s.last): return('ignored',0)
        for a in range(s.A):
            l=s.L[a]
            for k in s.pend[a]: l['bal']+=k; l['pur']+=k; l['cnt']+=1
            s.pend[a]=[]
            l['bal']-=l['win']; l['cpay']+=l['win']; l['win']=0
        p=s.last or s.t0
        for d in range(p//DAY,S//DAY):
            for a in range(s.A):
                l=s.L[a]
                if s.R>=2 and s.ST[a] and s.ST[a][-1]['due']==d and l['cpay']<s.ST[a][-1]['min']:
                    l['pd']=1
                    if s.R>=3:
                        l['fee'],w=s.fee(a); l['bal']+=l['fee']; s.events.append((a,d,l['fee'],w,s.ST[a][-1]['min'],l['cpay']))
            for a in range(s.A):
                l=s.L[a]
                if a in s.open and s.open[a]==dom(d) and l['closed']<s.C:
                    cd=s.open[a]; e=cd+23 if cd<=5 else cd-5; cut=S//DAY; u=cut+21
                    while dom(u)!=e: u+=1
                    s.ST[a].append(dict(prev=s.ST[a][-1]['new'] if s.ST[a] else 0,pur=l['pur'],new=l['bal'],close=d,cut=cut,due=u,
                        cnt=l['cnt'],c=l['closed'],flags=l['pd'],fee=l['fee'],min=s.minimum(l['bal'],l['fee']) if s.R>=2 else 0,pay=l['cpay']))
                    l.update(pur=0,cnt=0,cpay=0,pd=0,fee=0,closed=l['closed']+1)
        s.last=S; return('tick',S)
    def ledger_bytes(s,a,holds):
        l=s.L[a]; nx=max(l['had'],default=-1)+1; owed=0
        if s.R>=3:
            for k in range(5):
                if nx-2-k>=0 and nx-2-k not in l['had']: owed|=1<<k
        return struct.pack('<qqqHHI',l['bal'],holds,l['pur'],l['closed'],l['cnt'],0)+(l['win']+(owed<<43)).to_bytes(6,'little')+struct.pack('<HQqBBHI',nx,0,l['cpay'],l['pd'],0,l['fee'],0)
    def st_bytes(s,z):
        return struct.pack('<qqqIIIHHBBHIqQ',z['prev'],z['pur'],z['new'],z['close'],z['cut'],z['due'],z['cnt'],z['c'],1,z['flags'],z['fee'],z['min'],z['pay'],0)
    def text(s,a):
        out=[]; hi=max(s.F1,s.F2)
        for z in s.ST[a]:
            y=sum(x['fee'] for x in s.ST[a] if x['c']<=z['c'] and ymd(x['close']).year==ymd(z['close']).year)
            t=f"statement account {a} cycle {z['c']} closed {ymd(z['close'])} due {ymd(z['due'])} previous {z['prev']} purchases {z['pur']} in {z['cnt']} postings, new balance {z['new']}"
            if s.R>=2: t+=f", payments {z['pay']}, minimum due {z['min']}"
            if s.R>=3: t+=f", late fee {z['fee']}, fees this year {y}, late fee up to {hi}"
            out.append(t+(' PAST_DUE' if z['flags'] else ''))
        return out
def compare_table(r,t):
    """ledger (holds taken from the table, not modelled) and statement slots, byte for byte"""
    bad=0; n=0
    for a in range(r.A):
        o=(1+r.A+a)*64; g=t[o:o+64]; w=r.ledger_bytes(a,struct.unpack_from('<q',g,8)[0]); n+=1
        if g!=w: bad+=1; print('LEDGER',a,g.hex(),w.hex())
        for c in range(r.C):
            o=(1+2*r.A+a*r.C+c)*64; g=t[o:o+64]; w=r.st_bytes(r.ST[a][c]) if c<len(r.ST[a]) else bytes(64); n+=1
            if g!=w: bad+=1; print('STATEMENT',a,c,g.hex(),w.hex())
    return n,bad
