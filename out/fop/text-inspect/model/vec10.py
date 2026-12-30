import sys,json,hmac,hashlib,struct,collections
from cardrules import *
from cardrules import front
T=sys.argv[1]
w=json.load(open(T+'/vectors.json'))
print(bytes.fromhex(w['evidence_key'])==front.KEY)
# own SHA-256: constants by integer roots
def iroot(n,k):
    lo,hi=0,1<<((n.bit_length()//k)+1)
    while lo<hi:
        m=(lo+hi+1)//2
        if m**k<=n: lo=m
        else: hi=m-1
    return lo
ps=[];n=2
while len(ps)<64:
    if all(n%q for q in ps): ps.append(n)
    n+=1
M=2**32-1
K=[iroot(q<<96,3)&M for q in ps]; H0=[iroot(q<<64,2)&M for q in ps[:8]]
def rr(x,n): return (x>>n|x<<32-n)&M
def sha(b):
    L=8*len(b); b=b+b'\x80'; b+=bytes(-(len(b)+8)%64)+struct.pack('>Q',L); h=H0[:]
    for o in range(0,len(b),64):
        W=list(struct.unpack('>16I',b[o:o+64]))
        for t in range(16,64):
            s0=rr(W[t-15],7)^rr(W[t-15],18)^W[t-15]>>3; s1=rr(W[t-2],17)^rr(W[t-2],19)^W[t-2]>>10; W.append((W[t-16]+s0+W[t-7]+s1)&M)
        a=h[:]
        for t in range(64):
            t1=(a[7]+(rr(a[4],6)^rr(a[4],11)^rr(a[4],25))+((a[4]&a[5])^(~a[4]&M&a[6]))+K[t]+W[t])&M
            t2=((rr(a[0],2)^rr(a[0],13)^rr(a[0],22))+((a[0]&a[1])^(a[0]&a[2])^(a[1]&a[2])))&M
            a=[(t1+t2)&M]+a[:3]+[(a[3]+t1)&M]+a[4:7]
        h=[(x+y)&M for x,y in zip(h,a)]
    return struct.pack('>8I',*h)
def mac(k,m):
    if len(k)>64:k=sha(k)
    k=k.ljust(64,b'\0'); return sha(bytes(x^0x5c for x in k)+sha(bytes(x^0x36 for x in k)+m))
print('abc',sha(b'abc').hex()=='ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad')
print('values bad',sum(mac(front.KEY,bytes.fromhex(m)).hex()!=v for m,v in w['values']), len(w['values']))
import inspect
v=w['vectors'][0]; print(v.keys(), v['params'], {k:(type(x),str(x)[:150]) for k,x in v.items()})
