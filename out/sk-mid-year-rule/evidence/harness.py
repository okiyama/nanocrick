import sys,struct,hashlib,copy
sys.path.insert(0,'/home/claude/nc/scratch/sk-mid-year-rule')
import model4 as o
import datetime
H=3_600_000_000_000; D=24*H
def day(t): return datetime.date.fromisoformat(t).toordinal()-o.EPOCH
def ts(t):
    d,_,h=t.partition('T'); q=(list(map(int,h.split(':'))) if h else [])+[0,0,0]
    return day('2028-'+d)*D+(q[0]*3600+q[1]*60+q[2])*10**9 if len(d)==5 else day(d)*D+(q[0]*3600+q[1]*60+q[2])*10**9
def rec(status,seq,t,dom=0,cat=0,layout=None,x=0,payload=b'',sec=0):
    if layout is None: layout=0xA0 if status==1 else 0
    r=o.ENVELOPE.pack(seq,t,dom,cat,status,layout,x,sec,0,1,0,0)+bytes(16)+payload.ljust(64,b'\0')
    return r[:40]+o.record_crc(r).to_bytes(4,'little')+r[44:]
def P(R=4,N=32,A=2,days=60): return o.Params(A,21184,days,N,4,R,77,3000,4100)
def opn(p,t,a=0,limit=1_000_000,cd=10): return (ts(t),1,dict(dom=1+a,cat=1,x=limit,payload=bytes([cd])))
def lim(p,t,a,v,**k): return (ts(t),1,dict(dom=1+a,cat=6,x=v,**k))
def pl(p,a,n,iss=None): return struct.pack('<IIIHH',1+a,p.approval(a,n),7,5411,iss or p.issuer_of(a))
def dec(p,t,a,n,x,iss=None): return [(ts(t),1,dict(dom=1+a,cat=2,x=x,payload=pl(p,a,n,iss)))]
def req(p,t,a,n,x,iss=None): return dec(p,t,a,n,x,iss)+[(ts(t),1,dict(dom=p.approval(a,n),cat=3,x=x,payload=pl(p,a,n,iss)))]
def clr(p,t,a,n,x): return [(ts(t),1,dict(dom=p.approval(a,n),cat=4,x=x,payload=pl(p,a,n)))]
def pay(p,t,a,m,x): return [(ts(t),1,dict(dom=p.ledger(a),cat=5,x=x,payload=struct.pack('<IH',1+a,m)))]
def stream(p,ev,gaps=(),extra_cp=()):
    e=list(ev); t0=p.START_NS
    for k in range(24*p.DAYS+1):
        t=t0+k*H
        if any(ts(a)<t<ts(b) for a,b in gaps): continue
        e.append((t,-2,dict(status=0xFC)))
        if k%24==0: e.append((t,-1,dict(status=0xFF)))
    for c in extra_cp: e.append((ts(c),5,dict(status=0xFF)))
    e.sort(key=lambda z:z[:2]); out=[]; cp=0
    for q,(t,_,f) in enumerate(e,1):
        f=dict(f); st=f.pop('status',1)
        if st==0xFF: cp+=1
        out.append((t,rec(st,cp if st==0xFF else q,t,**f)))
    out.append((p.END_NS,rec(0xFE,0,p.END_NS)))
    return out
class Run:
    """plan: list of (upto epoch, R); last has None. Restores from bytes at each switch."""
    def __init__(s,p,st,plan=None,reload_every=False):
        s.p=p; s.eg=[]; s.dl=[]; s.tab={}; s.at={}; plan=plan or [(None,p.R)]
        s.eg_at={}
        k=0; q=P(plan[0][1],p.N,p.A,p.DAYS); m=o.Model(q); table=bytearray(64*p.slot_count); s.trace=[]
        for i,(t,r) in enumerate(st):
            e,d,b=m.push(r)
            if e: s.eg.append((i,e))
            if d: s.dl.append((i,d))
            m.write_changes(table); s.at[i]=None
            s.trace.append((t,r[22],bytes(table[64:192])))
            if r[22]==0xFC: s.tab[('tick',t)]=bytes(table)
            if b:
                g=m.last_epoch; s.tab[g]=bytes(table); s.eg_at[g]=(len(s.eg),len(s.dl))
                if plan[k][0]==g: k+=1; m=load(P(plan[k][1],p.N,p.A,p.DAYS),table,g)
                elif reload_every: m=load(m.p,table,g)
        s.end=bytes(table)
    def slot(s,key,n): 
        t=s.tab[key] if not isinstance(key,str) else s.tab[('tick',ts(key))]
        return t[64*n:64*n+64]
def load(p,table,epoch):
    m=o.Model(p); m.last_epoch=epoch; get=lambda i:bytes(table[64*i:64*i+64])
    m.world=o.World.unpack(get(0))
    for a in range(p.A):
        m.auths[a]=o.Auth.unpack(get(p.auth(a))); m.ledgers[a]=o.Ledger.unpack(get(p.ledger(a)))
        m.window[a]=set(range(p.N))
        for c in range(p.C): 
            if any(get(p.statement(a,c))): m.statements[p.statement(a,c)]=o.Statement.unpack(get(p.statement(a,c)))
        for n in range(p.N):
            if any(get(p.approval(a,n))): m.approvals[p.approval(a,n)]=o.Approval.unpack(get(p.approval(a,n)))
    return m
def show(cls,raw):
    v=cls.unpack(raw); return {f[2]:getattr(v,f[2]) for f in cls.FIELDS if getattr(v,f[2])}
sha=lambda b:hashlib.sha256(b).hexdigest()
