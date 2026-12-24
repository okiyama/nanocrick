"""Known answers of the text: rules-design 3.6 and 10, rules-specs, proof-design 9.3 (P0 to P21), state-design 11."""
import datetime, struct, sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import oracle as o

H = 3_600_000_000_000
def ts(text):
    d = datetime.datetime.fromisoformat(text); return ((d.toordinal()-o.EPOCH)*86400+d.hour*3600+d.minute*60+d.second)*10**9
def rec(status, seq, t, domain=0, cat=0, layout=0, primary=0, payload=b'', secondary=0, flags=1, crc=True):
    r = o.ENVELOPE.pack(seq, t, domain, cat, status, layout, primary, secondary, 0, flags, 0, 0)+bytes(16)+payload.ljust(64, b'\0')
    return r[:40]+(o.record_crc(r) if crc else 0).to_bytes(4,'little')+r[44:]
def leg(cat, dom, t, x, payload, seq=1): return rec(1, seq, t, dom, cat, 0xA0, x, payload)
def tri(acct, appr, merchant=1, mcc=2, issuer=1): return struct.pack('<IIIHH', acct, appr, merchant, mcc, issuer)
def pay(x, m, t, dom=3, acct=1): return (t, leg(5, dom, t, x, struct.pack('<IH', acct, m)))
def tick(t, k=1): return rec(0xFC, k, t)
def cp(t, e): return rec(0xFF, e, t)

n = 0
def eq(what, got, want):
    global n; n += 1
    if got != want: print('FAIL', what, 'got', got, 'want', want); sys.exit(1)

# 3.6
r = leg(2, 42, 1_830_331_800_000_000_000, 12345, tri(42, 13504, 77, 5411, 2), 1008)
X = lambda *rows: bytes.fromhex(''.join(rows)) + bytes(48)
eq('KAT', r, X('f00300000000000000f0191813a56619', '2a000000020001a03930000000000000', '000000000000000068c01b9801000000',
   '00000000000000000000000000000000', '2a000000c03400004d00000023150200'))
eq('egress crc', o.egress_record(r)[40:44].hex(), '9904c709')
eq('ids', (o.Params(1000,21184,31,256,4,1,1).approval(41,7), o.Params(1000,21184,31,256,4,1,1).C), (13504, 1))
eq('payment', leg(5, 3, 1_832_351_400_000_000_000, 10000, struct.pack('<IH', 1, 0), 9), X('09000000000000000090b0dce3d16d19',
   '03000000050001a01027000000000000', '0000000000000000efcdb29701000000', '00000000000000000000000000000000', '01000000000000000000000000000000'))
eq('dom', (o.dom(21184), o.dom(21243)), (1, 29))
eq('minimum', [o.minimum_payment(b) for b in (-1,0,1,2499,2500,250000,250099,250100,9999999900,9999999999)],
   [0,0,1,2499,2500,2500,2500,2501,99999999,99999999])
# state-design 11
root = bytes.fromhex('acc48b091384483de0592359a827dcb0f22131a953f6bc6d62b299da1197f7cd')
eq('header', o.header_bytes(1000000,977,1,1,250001,0,0,1_700_000_000_250_000_000,root)[124:].hex(), (0xc902d889).to_bytes(4,'little').hex())
parts = o.export_image(bytes(64*3000), 3000, 1,1,0,0,0)
eq('root 3000', parts[0][64:96].hex(), '54812d574e387ec5c3598322003ca1324e1ec1dc5de30bef96e7e098e08e35bb')
# slot layouts: struct formats against the field tables, and pack/unpack both ways
for cls in (o.World,o.Auth,o.Ledger,o.Statement,o.Approval):
    raw = bytearray(64); s = cls(); v = 1
    for off,w,name in cls.FIELDS:
        val = int.from_bytes(bytes((v+j)%120+1 for j in range(w)),'little'); v += w
        raw[off:off+w] = val.to_bytes(w,'little'); setattr(s,name,val)
    eq(cls.KIND, s.pack(), bytes(raw)); eq(cls.KIND+' back', cls.unpack(bytes(raw)).pack(), bytes(raw)); eq(cls.LAYOUT.size, cls.LAYOUT.size, 64)

class Run:
    def __init__(self, days, R, extra, limit=50000, buys=((30000,True),(25000,False)), missing=(), appr0=None, A=2, N=4):
        """`extra`: (window end, record) puts a record directly before that TICK; (None, ...) uses its own time."""
        self.p = p = o.Params(A, 21184, days, N, 4, R, 77); self.m = o.Model(p); self.eg = 0; self.dead = []; self.at = {}
        base = p.first_approval
        day = 21184*o.DAY_NS
        ev = []
        t = ts('2027-12-31T23:00:00'); ev.append((t, 0, leg(1,1,t,limit,bytes([1]))))
        hm = [ts('2028-01-01T09:30:00'), ts('2028-01-01T09:40:00')]
        for i,(x,clear) in enumerate(buys):
            pl = tri(1, base+i); ev += [(hm[i],1,leg(2,1,hm[i],x,pl)), (hm[i],1,leg(3,base+i,hm[i],x,pl))]
            if clear: t = ts('2028-01-01T15:15:00'); ev.append((t,1,leg(4,base+i,t,x,pl)))
        ev += [(t,1,r) for t,r in extra]
        e = 0
        for k in range(days*24+1):
            t = day+k*H
            if t not in missing: ev.append((t,-2,tick(t,k+1)))
            if k%24==0: e += 1; ev.append((t,0.5 if False else -1,cp(t,e)))
        ev.sort(key=lambda z:(z[0],z[1]))
        for t,_,r in ev:
            a,d,b = self.m.push(r); self.eg += a is not None
            if d: self.dead.append(d)
            if r[22]==0xFC: self.at[('t',int.from_bytes(r[8:16],'little'))] = self.snap()
            if b: self.at[self.m.last_epoch] = self.snap()
    def snap(self):
        w = {}
        for s,ob in [(0,self.m.world)]+[(1+i,u) for i,u in enumerate(self.m.auths)]+[(self.p.first_ledger+i,l) for i,l in enumerate(self.m.ledgers)]+list(self.m.statements.items())+list(self.m.approvals.items()):
            w[s] = ob.unpack(ob.pack())
        return w
    def on(self, date): return self.at[(ts(date+'T00:00:00') - 21184*o.DAY_NS)//o.DAY_NS + 1]
def check(name, slot, **kw):
    for k,v in kw.items(): eq(name+' '+k, getattr(slot,k), v)

# 10.1
for R in (1,2):
    q = Run(31, R, []); a = q.at[('t',ts('2028-01-01T10:00:00'))]
    check('10.1', a[7], state=1,response=1,hold=30000,posted=0,settled_s=122400); check('10.1', a[8], state=3,response=2,hold=0,posted=0,settled_s=122400)
    check('10.1', a[3], confirmed_holds=30000,posted_balance=0); check('10.1', a[1], decision_log=0,window_base=2,window_next=2,holds_window=0,open_to_buy=20000)
    a = q.at[('t',ts('2028-01-01T16:00:00'))]
    check('10.1', a[7], state=2,response=1,flags=0,hold=0,posted=30000,settled_s=144000); check('10.1', a[3], posted_balance=30000,confirmed_holds=0,cycle_purchases=30000,cycle_purchase_count=1)
    a = q.on('2028-01-02')
    check('10.1', a[5], previous_balance=0,purchases=30000,new_balance=30000,closing_day=21184,cut_day=21185,due_day=21207,purchase_count=1,cycle_index=0,status=1,minimum_due=2500 if R==2 else 0)
    check('10.1', a[0], days_closed=1,windows_settled=25,ticks_ignored=0,recon_breaks=0); check('10.1', a[3], posted_balance=30000,cycle_purchases=0,cycle_purchase_count=0,cycles_closed=1)
    eq('egress', q.eg, 1)

T = ts
LED, S0, S1 = 3, 5, 6
def P(extra, **kw): return Run(60, 2, extra, **kw)
# 10.2
q = P([pay(10000,0,T('2028-01-24T18:30:00')), pay(10000,0,T('2028-01-24T20:30:00'))])
for h in ('19','21'):
    a = q.at[('t',T(f'2028-01-24T{h}:00:00'))]; check('10.2',a[3],payments_window=0,payment_next=1,cycle_payments=10000,posted_balance=20000,past_due=0); check('10.2',a[1],open_to_buy=30000)
check('10.2', q.on('2028-01-25')[3], past_due=0)
a = q.on('2028-02-02'); check('10.2',a[6],previous_balance=30000,purchases=0,payments=10000,new_balance=20000,minimum_due=2500,closing_day=21215,cut_day=21216,due_day=21238,purchase_count=0,cycle_index=1,status=1,flags=0); check('10.2',a[3],cycle_payments=0,cycles_closed=2)
a = q.on('2028-02-25'); check('10.2',a[3],past_due=1,posted_balance=20000,cycle_payments=0); check('10.2',a[1],open_to_buy=30000)

def before(x,m,stamp,tick_,**k): return (T(tick_)-1, pay(x,m,T(stamp),**k)[1])          # directly before that TICK
def after(x,m,stamp,tick_): return (T(tick_)-0, pay(x,m,T(stamp))[1])
DUE='2028-01-25T00:00:00'; IN='2028-01-24T23:30:00'
q=P([]); check('P0',q.on('2028-01-25')[3],past_due=1); check('P0',q.on('2028-02-02')[6],flags=1,minimum_due=2500); check('P0',q.on('2028-02-02')[3],past_due=0); eq('P0 eg',(q.eg,q.dead),(1,[]))
q=P([before(2500,0,IN,DUE)]); check('P1',q.on('2028-01-25')[3],past_due=0,cycle_payments=2500); check('P1',q.on('2028-02-02')[6],flags=0); P1=q
# P2: directly after the TICK and before its CHECKPOINT. Events at one instant are ordered TICK (-2), CHECKPOINT (-1), legs (1)
class Run2(Run): pass
q0=o.Model(o.Params(2,21184,60,4,4,2,77))
def p2():
    r=Run.__new__(Run); 
    orig=o.Model.push; hit=[False]
    late=pay(2500,0,T(IN))[1]
    def push(self,x):
        out=orig(self,x)
        if x[22]==0xFC and int.from_bytes(x[8:16],'little')==T(DUE) and not hit[0]: hit[0]=True; orig(self,late)
        return out
    o.Model.push=push
    try: r.__init__(60,2,[])
    finally: o.Model.push=orig
    return r
q=p2(); check('P2',q.on('2028-01-25')[3],past_due=1,payments_window=2500,payment_next=1,cycle_payments=0); check('P2',q.on('2028-01-26')[3],past_due=1,cycle_payments=2500); check('P2',q.on('2028-02-02')[6],payments=2500,new_balance=27500,flags=1)
q=P([before(2499,0,IN,DUE)]); check('P3',q.on('2028-01-25')[3],past_due=1)
q=P([before(1250,0,'2028-01-24T11:30:00','2028-01-24T12:00:00'),before(1250,1,IN,DUE)]); check('P4',q.on('2028-01-25')[3],past_due=0)
q=P([before(2500,0,'2028-01-25T00:30:00',DUE)]); check('P5',q.on('2028-01-25')[3],past_due=0,cycle_payments=2500)
q=P([before(2500,0,'2028-02-01T23:30:00','2028-02-02T00:00:00')]); check('P6',q.on('2028-02-02')[6],payments=2500,new_balance=27500,flags=1); check('P6',q.on('2028-02-02')[3],cycle_payments=0)
q=P([pay(2500,0,T('2028-02-02T00:30:00'))]); check('P7',q.on('2028-02-02')[6],payments=0,new_balance=30000,flags=1); check('P7',q.on('2028-02-03')[3],cycle_payments=2500)
miss={T(DUE)+k*H for k in range(24)}
q=P([pay(2500,0,T('2028-01-25T12:00:00'))],missing=miss); check('P8',q.on('2028-01-26')[3],past_due=0)
q=P([pay(2499,0,T('2028-01-25T12:00:00'))],missing=miss); check('P8t',q.on('2028-01-25')[3],past_due=0); check('P8t',q.on('2028-01-26')[3],past_due=1)
J='2028-01-10T10:30:00'
q=P([pay(40000,0,T(J))]); check('P9',q.on('2028-01-11')[3],posted_balance=-10000); check('P9',q.on('2028-01-11')[1],open_to_buy=60000); check('P9',q.on('2028-02-02')[6],new_balance=-10000,minimum_due=0); check('P9',q.on('2028-02-25')[3],past_due=0)
q=P([pay(2500,0,T(J)),pay(2500,0,T(J)),(T(J)+24*H,pay(2500,0,T(J))[1])]); check('P10',q.on('2028-01-12')[3],cycle_payments=2500,payment_next=1)
q=P([pay(2500,5,T(J)),pay(1000,3,T(J)),pay(1000,4,T(J))]); check('P11',q.on('2028-01-11')[3],cycle_payments=2500,payment_next=6)
q=P([pay(2500,65534,T(J)),pay(1000,65534,T(J))]); check('P12',q.on('2028-01-11')[3],cycle_payments=2500,payment_next=65535)
q=P([pay(1000,0,T(J),4,2)]); check('P13',q.on('2028-01-11')[4],posted_balance=-1000,cycle_payments=1000)
q=P([pay(99999999,m,T(J)) for m in range(43)]); check('P14',q.on('2028-01-11')[3],cycle_payments=4299999957,posted_balance=-4299969957,payment_next=43)
for nm,x,d in (('P15',2501,0),('P16',2500,1)):
    q=P([before(x,0,IN,DUE)],limit=500000,buys=((250100,True),)); check(nm,q.on('2028-01-25')[3],past_due=d); check(nm,q.on('2028-01-25')[5],new_balance=250100,minimum_due=2501)
for nm,x,d in (('P17',1000,0),('P18',999,1)):
    q=P([before(x,0,IN,DUE)],buys=((1000,True),)); check(nm,q.on('2028-01-25')[3],past_due=d); check(nm,q.on('2028-01-25')[5],new_balance=1000,minimum_due=1000)
t=T('2028-01-11T09:30:00'); q=P([pay(40000,0,T(J)),(t,leg(2,1,t,55000,tri(1,11))),(t,leg(3,11,t,55000,tri(1,11)))]); check('P19',q.on('2028-01-12')[1],open_to_buy=5000); check('P19',q.on('2028-01-12')[11],response=1); eq('P19',q.eg,2)
pp=o.Params(2,21184,60,4,4,2,77)
q=P([(T(J),pay(1,0,pp.OPEN_NS)[1]),(T(J),pay(1,1,pp.END_NS-1)[1])]); check('P20',q.on('2028-01-11')[3],cycle_payments=2,payment_next=2)
miss={T('2028-01-10T01:00:00')+k*H for k in range(48)}
q=P([pay(2500,0,T('2028-01-11T12:00:00'))],missing=miss); check('P21',q.on('2028-01-12')[3],payments_window=2500,payment_next=1,cycle_payments=0); check('P21',q.on('2028-01-13')[3],cycle_payments=2500)
# rejected cases
def body(acct=1,num=1,x=2500,dom=3,t=T(J),sec=0,poke=None,crc=1):
    pl=bytearray(struct.pack('<IH',acct,num).ljust(64,b'\0'))
    if poke: pl[poke-64]=1
    return (T(J),rec(1,1,t,dom,5,0xA0,x,bytes(pl),sec,crc,bool(crc)))
last=lambda r:{s:v.pack() for s,v in r.at[61].items()}
for kw in (dict(num=65535),dict(acct=2),dict(dom=1),dict(dom=5,acct=3),dict(dom=2,acct=0),dict(poke=70),dict(poke=127),dict(x=0),dict(x=-1),dict(x=10**8),dict(sec=1),dict(t=pp.OPEN_NS-1),dict(t=pp.END_NS),dict(crc=0)):
    q=P([before(2500,0,IN,DUE),body(**kw)]); eq(str(kw),([d[45:48] for d in q.dead],last(q)==last(P1)),([b'\0\x0b\0'],True))
print('self test: all', n, 'checks hold')
