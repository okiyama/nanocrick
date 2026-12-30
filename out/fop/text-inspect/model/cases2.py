from cases import *
from cardrules.records import *
import struct
p=P(); h=lambda b: bytes(b).rstrip(b'\0').hex() or '0'
r=[op(p),auth_decide(p,0,0,T,5000,merchant=77,mcc=5411),auth_record(p,0,0,T,5000,merchant=77,mcc=5411),clearing(p,0,0,T+H//4,5000,merchant=77,mcc=5411),tick(T+H//2,1)]
print('BARE: one purchase of 5,000 without presentation, cleared, then a TICK')
for R in (5,6,10):
    m,o=go(p,r,R); q=m.approval(0,0); l=m.ledger(0)
    print(R,o,'AUTH',h(m.auth(0).raw()),'APPROVAL',h(q.raw()),'state',q.state,'response',q.response,'flags',q.flags,'posted_balance',l.posted_balance,'holds',l.confirmed_holds,'open_to_buy',m.auth(0).open_to_buy,'egress',len(m.egress),'dead',[(d[45],d[46]) for d in m.dead])
print('FORK 1: silent issuer; forged 20,000, 20,000, 10,000; genuine 5,000')
import cardrules.model as M
src=open(M.__file__).read()
def variant(a,b):
    import types,sys
    assert src.count(a)==1; m=types.ModuleType('cardrules.modelv'); m.__package__='cardrules'; sys.modules['cardrules.modelv']=m; exec(compile(src.replace(a,b),'v','exec'),m.__dict__); m.Refused=Refused; return m.Model
seq=[(20000,1),(20000,1),(10000,1),(5000,0)]
rr=[op(p)]+[(bad if f else good)(p,0,n,T,x,answer=NEVER) for n,(x,f) in enumerate(seq)]
DEC='network = 8 if refused else m._network(s, n, x)'
for name,mk in (('as written',None),('issuer corrects afterwards: network counts, code 8',variant(DEC,'network = m._network(s, n, x)\n            if routed and late and refused: network = 8')),('nobody checks when late',variant(DEC,'network = m._network(s, n, x)'))):
    m,o=go(p,rr,10,mk); s=show(m); print(' ',name,'codes',s['log'][:4],'sum',s['sum'],'count',s['cnt'],'network_next',s['nn'],'sent',[int.from_bytes(e[24:32],'little') for e in m.egress])
print('FORK 2: limit 2, forged, forged, genuine 100, and with a claim over credit')
W='within = m._within(a, n) if m.R >= 5 else True'
nc=variant(W,'within = m._within(a, n) if m.R >= 5 and not refused else True')
for name,mk in (('counted',None),('not counted',nc)):
    for what,kinds in (('two wrong values',('b','b')),('two typed claims of 100,001',('c','c')),('fifteen wrong values then two genuine',('b',)*15)):
        rec=[op(p),limit_set(p,0,T,2)]
        for n,k in enumerate(kinds): rec.append(bad(p,0,n,T,100) if k=='b' else present(p,auth_decide(p,0,n,T,100001),4,0))
        k=len(kinds); rec+=[good(p,0,k,T,100),good(p,0,k+1,T,100)]
        m,o=go(p,rec,10,mk); s=show(m); print(' ',name,'|',what,'| codes',s['log'],'cycle_requests',s['cr'])
print('FORK 3: a chip forged 5,000, then swiped 5,000, then online tried without a result 90,000')
rec=[op(p),bad(p,0,0,T,5000),present(p,auth_decide(p,0,1,T,5000),3,0),present(p,auth_decide(p,0,2,T,90000),6,2)]; m,o=go(p,rec); print(' ',show(m)['log'][:3],'hold',show(m)['hold'],'sent',len(m.egress))
print('ATTACK: a proven request of 15,000 by chip, one field changed and the CRC computed again; before it nothing, after it the genuine one')
b=good(p,0,0,T,15000,merchant=77,mcc=5411)
F=[('account_slot',64,4),('approval_slot',68,4),('merchant',72,4),('primary_value',24,8),('mode to contactless',84,1),('evidence to 5',85,1),('mcc',76,2),('issuer',78,2),('timestamp',8,8),('sequence_id',0,8),('answer_ms to never',80,4)]
for name,o_,n_ in F:
    w=bytearray(b); v=int.from_bytes(w[o_:o_+n_],'little'); v={'mode to contactless':2,'evidence to 5':5,'answer_ms to never':NEVER}.get(name,v+1); w[o_:o_+n_]=v.to_bytes(n_,'little')
    if name=='account_slot': w[16:20]=w[64:68]; w[68:72]=struct.pack('<I',p.approval(1,0)); w[78:80]=struct.pack('<H',2)
    seal(w); m,o=go(p,[op(p),op(p,1),bytes(w),b]); a=1 if name=='account_slot' else 0
    print(f'  {name:22}',o[2:],'log of the account',show(m,a)['log'][:2],'log of account 0',show(m)['log'][:2],'sent',len(m.egress))
m,o=go(p,[op(p),b,b,tick(T+H//2,1),b]); print('  replay: twice in the window and once after the TICK',o,'sent',len(m.egress),show(m)['log'][:2],m.approval(0,0).response)
u=[op(p),op(p,1)]; v=bytearray(good(p,1,0,T,15000,merchant=77,mcc=5411)); v[88:96]=b[88:96]; seal(v); m,o=go(p,u+[bytes(v)]); print("  another card's value",show(m,1)['log'][:1])
n=0
for k in range(64):
    w=bytearray(b); w[88+k//8]^=1<<k%8; seal(w); m,o=go(p,[op(p),bytes(w)]); n+=show(m)['log'][0]==8
print('  64 single bits refused:',n)
c=bytearray(b); c[86]=1; seal(c); m,o=go(p,[op(p),bytes(c)]); print('  a counter of 1 in byte 86:',o[-1])
