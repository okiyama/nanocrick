"""Byte-exact model of the card year rules, versions 1 to 4 (4 = stand-in). Written from the requirement lines."""
import struct, zlib, datetime
DAY=86_400_000_000_000; SEC=1_000_000_000; MAXA=99_999_999
def crc(b): return zlib.crc32(b[:40]+b'\0\0\0\0'+b[44:])&0xffffffff
def rec(cat,dom,amt,ts,seq=0,payload=b'',status=1,sec=0,flags=1,layout=0xA0):
    if status!=1: layout=0
    b=struct.pack('<QQIHBBqQIBBH',seq,ts,dom,cat,status,layout,amt,sec,0,flags,0,0)+bytes(16)+payload.ljust(64,b'\0')
    assert len(b)==128
    return b[:40]+struct.pack('<I',crc(b))+b[44:]
def date(d): return datetime.date(1970,1,1)+datetime.timedelta(days=d)
F={'W':dict(run_tag='Q0',last_settle_ns='Q8',windows_settled='I16',days_closed='I20',ticks_ignored='I24',recon_breaks='I28'),
 'A':dict(status='B0',cycle_day='B1',window_base='H2',window_next='H4',open_to_buy='q8',decision_log='Q16',credit_limit='I24',holds_window='I28',standin_sum='I32',network_next='H36',standin_count='B38'),
 'L':dict(posted_balance='q0',confirmed_holds='q8',cycle_purchases='q16',cycles_closed='H24',cycle_purchase_count='H26',payment_next='H38',cycle_payments='q48',past_due='B56',cycle_late_fee='H58'),
 'S':dict(previous_balance='q0',purchases='q8',new_balance='q16',closing_day='I24',cut_day='I28',due_day='I32',purchase_count='H36',cycle_index='H38',status='B40',flags='B41',late_fee='H42',minimum_due='I44',payments='q48'),
 'P':dict(legs='B0',mcc='H2',request_amount='I4',request_s='I8',merchant='I12',clearing_amount='I16',clearing_s='I20',state='B48',response='B49',flags='B50',hold='I52',posted='I56',settled_s='I60')}
class Refused(Exception): pass
class Model:
    def __init__(m,A=2,START_DAY=21184,DAYS=31,N=20,I=4,R=4,RUN_TAG=1,LATE_FEE_FIRST=3000,LATE_FEE_REPEAT=4100,
                 STANDIN_TIMER_MS=2000,STANDIN_MAX_AMOUNT=20000,STANDIN_DAY_SUM=50000,STANDIN_DAY_COUNT=5):
        def need(x):
            if not x: raise Refused()
        need(A>=1 and 1<=START_DAY<=60000 and 1<=DAYS<=3660 and 1<=N<=65535 and 1<=I<=65535 and R in(1,2,3,4) and RUN_TAG)
        if R>=3: need(0<=LATE_FEE_FIRST<=65535 and 0<=LATE_FEE_REPEAT<=65535)
        if R>=4: need(0<=STANDIN_TIMER_MS<=2**32-2 and 0<=STANDIN_MAX_AMOUNT<=MAXA and 0<=STANDIN_DAY_SUM<=MAXA and 0<=STANDIN_DAY_COUNT<=255)
        m.C=len({(date(d).year,date(d).month) for d in range(START_DAY,START_DAY+DAYS)})
        m.slots=1+A*(2+m.C+N); need(m.slots<2**32)
        m.__dict__.update(A=A,SD=START_DAY,DAYS=DAYS,N=N,I=I,R=R,TAG=RUN_TAG,F1=LATE_FEE_FIRST,F2=LATE_FEE_REPEAT,T=STANDIN_TIMER_MS,MX=STANDIN_MAX_AMOUNT,DS=STANDIN_DAY_SUM,DC=STANDIN_DAY_COUNT)
        m.START=START_DAY*DAY; m.END=(START_DAY+DAYS)*DAY; m.OPEN=m.START-DAY
        m.t=bytearray(64*m.slots); m.egress=[]; m.dlq=[]; m.epoch=0; m.done=False
    def au(m,a): return 1+a
    def le(m,a): return 1+m.A+a
    def st(m,a,c): return 1+2*m.A+a*m.C+c
    def ap(m,a,n): return 1+2*m.A+m.A*m.C+a*m.N+n
    def kind(m,s):
        return 'W' if s==0 else 'A' if s<=m.A else 'L' if s<=2*m.A else 'S' if s<m.ap(0,0) else 'P'
    def g(m,s,f):
        if f=='payments_window': return int.from_bytes(m.t[64*s+32:64*s+38],'little')
        x=F[m.kind(s)][f]; return struct.unpack_from('<'+x[0],m.t,64*s+int(x[1:]))[0]
    def p(m,s,f,v):
        if f=='payments_window': m.t[64*s+32:64*s+38]=v.to_bytes(6,'little'); return
        x=F[m.kind(s)][f]; struct.pack_into('<'+x[0],m.t,64*s+int(x[1:]),v)
    def add(m,s,f,v): m.p(s,f,m.g(s,f)+v)
    def dead(m,b,r,i): m.dlq.append(b[:45]+bytes([i])+struct.pack('<H',r)+b[48:]); return ('dead',r)
    def push(m,b):
        if m.done: return None
        seq,ts,dom,cat,st,lay,amt,sec,c,fl,oi,rs=struct.unpack_from('<QQIHBBqQIBBH',b)
        if fl&1 and c!=crc(b): return m.dead(b,4,255)
        if st not in(1,0xFC,0xFE,0xFF): return m.dead(b,{2:3,0xEE:1}.get(st,2),255)
        if fl>>1 or oi or rs or any(b[48:64]): return m.dead(b,5,255)
        if st!=1:
            if lay or dom or cat or amt or sec or any(b[64:]): return m.dead(b,10,255)
            if st==0xFF:
                if seq<=m.epoch: return m.dead(b,9,255)
                m.epoch=seq; return ('checkpoint',)
            if st==0xFE: m.done=True; return('eos',)
            return m.tick(ts)
        if lay!=0xA0: return m.dead(b,7 if 1<=lay<=5 else 6,255)
        if dom>=m.slots: return m.dead(b,8,255)
        if not m.ok(b,ts,dom,cat,amt,sec,fl): return m.dead(b,11,0)
        return getattr(m,'c%d'%cat)(b,ts,dom,amt)
    def ok(m,b,ts,dom,cat,amt,sec,fl):
        if not fl&1 or not m.OPEN<=ts<m.END or not 1<=amt<=MAXA or sec: return False
        k=m.kind(dom); hi={1:4,2:5,3:5,4:6}[m.R]
        if not 1<=cat<=hi: return False
        if cat==1: return k=='A' and 1<=b[64]<=28 and not any(b[65:])
        s1,s2=struct.unpack_from('<II',b,64)
        if cat==5:
            return k=='L' and s1+m.A==dom and struct.unpack_from('<H',b,68)[0]<=65534 and not any(b[70:])
        if not 1<=s1<=m.A or not m.ap(0,0)<=s2<m.slots or (s2-m.ap(0,0))//m.N!=s1-1: return False
        if dom!=(s1 if cat==2 else s2): return False
        return not any(b[84 if cat in(2,3) and m.R>=4 else 80:])
    def c1(m,b,ts,s,x):
        if m.g(s,'status')==0:
            m.p(s,'status',1); m.p(s,'cycle_day',b[64]); m.p(s,'credit_limit',x); m.add(s,'open_to_buy',x)
        return('dropped',)
    def c2(m,b,ts,s,x):
        a=s-1; h=struct.unpack_from('<I',b,68)[0]; n=(h-m.ap(0,0))%m.N; iss=struct.unpack_from('<H',b,78)[0]
        ans=struct.unpack_from('<I',b,80)[0] if m.R>=4 else 0
        code=None
        if iss!=1+a%m.I: code=4
        elif m.R>=4 and ans>m.T:
            su,cn=m.g(s,'standin_sum'),m.g(s,'standin_count')
            if n<m.g(s,'network_next') or x>m.MX or su+x>m.DS or cn+1>m.DC: code=6
            else: code=5; m.p(s,'standin_sum',su+x); m.p(s,'standin_count',cn+1)
        if m.R>=4: m.p(s,'network_next',max(m.g(s,'network_next'),n+1))
        i=n-m.g(s,'window_base')
        if i<0: return('dropped',)
        log=m.g(s,'decision_log')
        if i<16 and log>>4*i&15: return('dropped',)
        m.p(s,'window_next',max(m.g(s,'window_next'),n+1))
        if i>=16: return('dropped',)
        if code is None:
            code=3 if m.g(s,'status')!=1 else 2 if x>m.g(s,'open_to_buy')-m.g(s,'holds_window') else 1
        m.p(s,'decision_log',log|code<<4*i)
        if code==1: m.add(s,'holds_window',x)
        if code in(1,5):
            e=bytearray(b); e[22]=2; e[40:44]=struct.pack('<I',crc(bytes(e))); m.egress.append(bytes(e)); return('emitted',)
        return('dropped',)
    def c3(m,b,ts,s,x):
        if not m.g(s,'legs')&1:
            m.p(s,'legs',m.g(s,'legs')|1); me,mc=struct.unpack_from('<IH',b,72)
            m.p(s,'merchant',me); m.p(s,'mcc',mc); m.p(s,'request_amount',x); m.p(s,'request_s',(ts-m.OPEN)//SEC)
        return('dropped',)
    def c4(m,b,ts,s,x):
        if not m.g(s,'legs')&2:
            m.p(s,'legs',m.g(s,'legs')|2); m.p(s,'clearing_amount',x); m.p(s,'clearing_s',(ts-m.OPEN)//SEC)
        return('dropped',)
    def c5(m,b,ts,s,x):
        k=struct.unpack_from('<H',b,68)[0]
        if k>=m.g(s,'payment_next'): m.p(s,'payments_window',m.g(s,'payments_window')+x); m.p(s,'payment_next',k+1)
        return('dropped',)
    def c6(m,b,ts,s,x): m.p(s,'legs',m.g(s,'legs')|4); return('dropped',)
    def tick(m,S):
        m.p(0,'run_tag',m.TAG); last=m.g(0,'last_settle_ns')
        if not(m.START<=S<=m.END and S>last): m.p(0,'ticks_ignored',(m.g(0,'ticks_ignored')+1)%2**32); return('ignored',)
        now=(S-m.OPEN)//SEC; q=(last or m.START)//DAY; days=range(q,S//DAY)
        for a in range(m.A):
            au,le=m.au(a),m.le(a); B,X,log=m.g(au,'window_base'),m.g(au,'window_next'),m.g(au,'decision_log')
            for n in range(B,X): m.p(m.ap(a,n),'response',(log>>4*(n-B)&15 if n-B<16 else 0) or 15)
            T=sum(m.g(m.ap(a,B+i),'request_amount') for i in range(16) if log>>4*i&15==1 and B+i<m.N and m.g(m.ap(a,B+i),'legs')&1)
            if T!=m.g(au,'holds_window'): m.add(0,'recon_breaks',1)
            m.p(au,'decision_log',0); m.p(au,'holds_window',0); m.p(au,'window_base',X)
            for n in range(m.N):
                s=m.ap(a,n); l,r=m.g(s,'legs'),m.g(s,'response')
                if m.g(s,'state')==0 and l&1 and r:
                    if r==1 or (m.R>=4 and r==5 and l&4):
                        m.p(s,'state',1); h=m.g(s,'request_amount'); m.p(s,'hold',h); m.add(le,'confirmed_holds',h); m.p(s,'settled_s',now)
                    elif not(m.R>=4 and r==5): m.p(s,'state',3); m.p(s,'settled_s',now)
                if l&2 and not m.g(s,'posted'):
                    k=m.g(s,'clearing_amount'); z=m.g(s,'state')
                    if z==1:
                        m.add(le,'confirmed_holds',-m.g(s,'hold')); m.p(s,'hold',0); m.p(s,'flags',2 if k>m.g(s,'request_amount') else 0); m.p(s,'state',2)
                    else:
                        m.p(s,'flags',1)
                        if z==0: m.p(s,'state',2)
                    m.p(s,'posted',k); m.add(le,'posted_balance',k); m.add(le,'cycle_purchases',k); m.add(le,'cycle_purchase_count',1); m.p(s,'settled_s',now)
            if m.R>=2:
                k=m.g(le,'payments_window'); m.add(le,'posted_balance',-k); m.add(le,'cycle_payments',k); m.p(le,'payments_window',0)
        for d in days:
            for a in range(m.A):
                au,le=m.au(a),m.le(a); v=m.g(le,'cycles_closed')
                if m.R>=2 and v:
                    z=m.st(a,v-1); md=m.g(z,'minimum_due')
                    if m.g(z,'due_day')==d and m.g(le,'cycle_payments')<md:
                        m.p(le,'past_due',1)
                        if m.R>=3:
                            f=min(md,m.F2 if any(m.g(m.st(a,j),'late_fee') for j in range(max(0,v-6),v)) else m.F1)
                            m.p(le,'cycle_late_fee',f); m.add(le,'posted_balance',f)
                if m.g(au,'status')==1 and m.g(au,'cycle_day')==date(d).day and v<m.C:
                    s=m.st(a,v); nb=m.g(le,'posted_balance'); cd=m.g(au,'cycle_day')
                    m.p(s,'previous_balance',m.g(m.st(a,v-1),'new_balance') if v else 0)
                    m.p(s,'purchases',m.g(le,'cycle_purchases')); m.p(s,'purchase_count',m.g(le,'cycle_purchase_count'))
                    m.p(s,'new_balance',nb); m.p(s,'closing_day',d); m.p(s,'cut_day',S//DAY); m.p(s,'cycle_index',v); m.p(s,'status',1)
                    e=cd+23 if cd<=5 else cd-5; dd=S//DAY+21
                    while date(dd).day!=e: dd+=1
                    m.p(s,'due_day',dd)
                    if m.R>=2:
                        f=m.g(le,'cycle_late_fee'); m.p(s,'late_fee',f); m.p(s,'payments',m.g(le,'cycle_payments')); m.p(s,'flags',m.g(le,'past_due'))
                        m.p(s,'minimum_due',0 if nb<=0 else min(nb,MAXA,max(2500,nb//100+f)))
                        m.p(le,'cycle_payments',0); m.p(le,'past_due',0); m.p(le,'cycle_late_fee',0)
                    m.p(le,'cycle_purchases',0); m.p(le,'cycle_purchase_count',0); m.p(le,'cycles_closed',v+1)
        for a in range(m.A):
            if m.R>=4 and len(days): m.p(m.au(a),'standin_sum',0); m.p(m.au(a),'standin_count',0)
            m.p(m.au(a),'open_to_buy',m.g(m.au(a),'credit_limit')-m.g(m.le(a),'posted_balance')-m.g(m.le(a),'confirmed_holds'))
        m.p(0,'last_settle_ns',S); m.p(0,'windows_settled',(m.g(0,'windows_settled')+1)%2**32); m.add(0,'days_closed',len(days))
        return('effective',)
