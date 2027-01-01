"""Own worked cases: writes stream + manifest (kind edited) from a template manifest; then checks an export against hand values.
usage: mycases.py make TEMPLATE OUTROOT | judge OUTROOT"""
import sys,struct,zlib,hashlib,datetime,os
E0=datetime.date(1970,1,1).toordinal()
def d(y,m,dd): return datetime.date(y,m,dd).toordinal()-E0
def rec(seq,ts,dom,cat,flag,lay,val,pay=b''):
    b=bytearray(128); struct.pack_into('<QQIHBBqQIBBH',b,0,seq,ts,dom,cat,flag,lay,val,0,0,1,0,0); b[64:64+len(pay)]=pay
    struct.pack_into('<I',b,40,zlib.crc32(bytes(b))); return bytes(b)
class W:
    def __init__(s,start,end,hold,A=2,N=4,I=4):
        s.start,s.end,s.hold,s.A,s.N,s.I=start,end,hold,A,N,I
        s.days=end-start+1; a=datetime.date.fromordinal(start+E0); b=datetime.date.fromordinal(end+E0)
        s.C=(b.year-a.year)*12+b.month-a.month+1; s.ev=[]; s.n=0; s.skip=lambda ts:False; s.extra=[]
    def ts(s,day,h,m=0): return (day*86400+h*3600+m*60)*10**9
    def put(s,ts,dom,cat,val,pay): s.n+=1; s.ev.append((ts,1,s.n,cat,rec(s.n,ts,dom,cat,1,0xA0,val,pay)))
    def open(s,a,limit,cyc): s.put(s.ts(s.start-1,23),1+a,1,limit,bytes([cyc]))
    def ap(s,a,n): return 1+2*s.A+s.A*s.C+a*s.N+n
    def pl(s,a,n): return struct.pack('<IIIHH',1+a,s.ap(a,n),77,5411,1+a%s.I)
    def req(s,a,n,t,x): s.put(t,1+a,2,x,s.pl(a,n)); s.put(t,s.ap(a,n),3,x,s.pl(a,n))
    def clr(s,a,n,t,x): s.put(t,s.ap(a,n),4,x,s.pl(a,n))
    def pay(s,a,m,t,x): s.put(t,1+s.A+a,5,x,struct.pack('<IH',1+a,m))
    def write(s,tmpl,dir,name):
        ticks=[t for t in [s.ts(s.start,h) for h in range(24*s.days+1)] if not s.skip(t)]+s.extra
        ev=list(s.ev); ep=0
        for k,t in enumerate(sorted(ticks)):
            ev.append((t,0,k*2+1,'t',rec(k+1,t,0,0,0xFC,0,0)))
            if t%(86400*10**9)==0: ep+=1; ev.append((t,0,k*2+2,'c',rec(ep,t,0,0,0xFF,0,0)))
        ev.sort(key=lambda e:e[:3]); out=b''.join(e[4] for e in ev)+rec(0,s.ts(s.end+1,0),0,0,0xFE,0,0)
        cnt=lambda c:sum(e[3]==c for e in ev)
        v=dict(kind='edited',accounts=s.A,start_date=datetime.date.fromordinal(s.start+E0),end_date=datetime.date.fromordinal(s.end+E0),
          approvals_per_account=s.N,issuers=s.I,hold_days=s.hold,statements_per_account=s.C,slot_count=1+s.A*(2+s.C+s.N),
          clearing_lag_weights=','.join(['1']*min(s.hold,3)),late_fee_first=3000,late_fee_repeat=4100,settlement_period_s=3600,
          records_total=len(ev)+1,records_account_open=cnt(1),records_auth_decide=cnt(2),records_auth_record=cnt(3),records_clearing=cnt(4),
          records_payment=cnt(5),records_tick=cnt('t'),records_checkpoint=cnt('c'),records_end_of_stream=1,records_other=0,
          ingress_bytes=len(out),ingress_sha256=hashlib.sha256(out).hexdigest())
        L=[]
        for l in open(tmpl):
            k=l.split(' = ')[0]
            if k=='identity': continue
            L.append(f'{k} = {v[k]}\n' if k in v else l)
        L+=[f"base_ingress_sha256 = {'0'*64}\n","base_kind = well-formed\n",f"edit = {name}\n"]
        t=''.join(L); t+=f'identity = {hashlib.sha256(t.encode()).hexdigest()}\n'
        os.makedirs(dir); open(dir+'/ingress.bin','wb').write(out); open(dir+'/ingress.manifest','w').write(t)
J=d(2028,1,1)
def caseA(hold):
    w=W(J,J+30,hold); D=lambda n:J+n-1; w.open(0,60000,5)
    w.req(0,0,w.ts(D(2),5,15),25000); w.req(0,1,w.ts(D(4),12,10),40000); w.req(0,2,w.ts(D(5),0,10),60000)
    w.clr(0,0,w.ts(D(5),3,20),26000); w.pay(0,0,w.ts(D(20),10,5),1000); return w
def caseB():
    s=d(2028,12,20); w=W(s,s+30,7); D=lambda n:s+n-20; w.open(0,50000,28)
    w.req(0,0,w.ts(D(24),22,30),10000); w.req(0,1,w.ts(D(24),23,59),11000); w.req(0,2,w.ts(D(25),0,5),12000)
    w.clr(0,0,w.ts(D(31),23,40),10000); w.clr(0,1,w.ts(D(32),0,20),11500); return w
def caseC():
    w=W(J,J+30,1); D=lambda n:J+n-1; w.open(1,50000,10)
    w.skip=lambda t: w.ts(D(9),14)<t<w.ts(D(11),14); w.extra=[w.ts(D(11),13,30)]
    w.req(1,0,w.ts(D(8),10,30),5000); w.req(1,1,w.ts(D(9),13,30),6000); w.clr(1,1,w.ts(D(11),9),7000)
    w.clr(1,0,w.ts(D(11),13,45),5000); w.req(1,2,w.ts(D(11),20,10),38000); return w
# hand values, worked from the rules text before any code was read
# approvals: state,response,flags,hold,posted,settled_s ; ledger: balance,holds,cyc purchases,cycles,count,past_due,fee ; otb ; statement: prev,purch,new,closing,cut,due,count,min
H={
'a2':(0,[(4,1,6,0,26000,446400),(3,2,0,0,0,388800+4*0),(4,1,0,0,0,691200)],(27500,0,0,1,0,1,2500),32500,[(0,26000,26000,J+4,J+5,J+27,1,2500)]),
'a4':(0,[(2,1,2,0,26000,446400),(3,2,0,0,0,392400),(3,2,0,0,0,435600)],(27500,0,0,1,0,1,2500),32500,[(0,26000,26000,J+4,J+5,J+27,1,2500)]),
'a3660':(0,[(2,1,2,0,26000,446400),(3,2,0,0,0,392400),(3,2,0,0,0,435600)],(27500,0,0,1,0,1,2500),32500,[(0,26000,26000,J+4,J+5,J+27,1,2500)]),
'b':(0,[(2,1,0,0,10000,1123200),(4,1,6,0,11500,1126800),(4,1,0,0,0,1209600)],(21500,0,21500,1,2,0,0),28500,[(0,0,0,d(2028,12,28),d(2028,12,29),d(2029,1,23),0,0)]),
'c':(1,[(4,1,4,0,5000,1000800),(2,1,2,0,7000,999000),(4,1,0,0,0,1123200)],(12000,0,5000,1,1,0,0),38000,[(0,7000,7000,J+9,J+10,J+35,1,2500)]),
}
H['a2'][1][1]=(3,2,0,0,0,392400)  # 4 Jan 13:00 = 4*86400+13*3600
CASES={'a2':lambda:caseA(2),'a4':lambda:caseA(4),'a3660':lambda:caseA(3660),'b':caseB,'c':caseC}
def judge(root,name,f='export.bin'):
    w=CASES[name](); a,aps,led,otb,sts=H[name]; t=open(f'{root}/{name}/{f}','rb').read(); n=1+w.A*(2+w.C+w.N); t=t[4096:4096+64*n]  # page of the header, then the table, padded to whole pages
    S=lambda i:t[64*i:64*i+64]; bad=0
    def eq(what,g,h):
        nonlocal bad
        ok=g==h; bad+=not ok; print(' ','ok ' if ok else 'BAD',what,g,'' if ok else f'hand {h}')
    for k,h in enumerate(aps):
        s=S(w.ap(a,k)); eq(f'approval {k}',(s[48],s[49],s[50])+struct.unpack_from('<III',s,52),h)
    s=S(1+w.A+a); g=struct.unpack_from('<qqqHH',s,0); eq('ledger',g[:5]+(s[56],struct.unpack_from('<H',s,58)[0]),led)
    eq('open_to_buy',struct.unpack_from('<q',S(1+a),8)[0],otb)
    for c,h in enumerate(sts):
        s=S(1+2*w.A+a*w.C+c); eq(f'statement {c}',struct.unpack_from('<qqqIIIH',s,0)+struct.unpack_from('<I',s,44),h)
    return bad
if __name__=='__main__':
    if sys.argv[1]=='make':
        for n,f in CASES.items(): f().write(sys.argv[2],f'{sys.argv[3]}/{n}',f'whole-{n}')
    else:
        bad=0
        for n in CASES: print(n); bad+=judge(sys.argv[2],n)
        print('differences from the hand values:',bad)
