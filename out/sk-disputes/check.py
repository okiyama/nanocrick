import sys,os; sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from model import *
import struct,zlib
J=ed(2028,1,1)
def f(days,ev): a=A(J,days,1,4); run(a,[(J*DAY+15*H+900,'clearing',(0,600000))]+ev); return a
a=f(91,[]); assert (a.bal,a.cf,a.pd,[z['min'] for z in a.st])==(611200,4100,1,[6000,9030,10171])           # F0, F1
p=[(t(2028,m,20),'payment',(10000,)) for m in (2,3,4,5,6)]
a=f(274,p); assert (a.bal,a.st[7]['fee'],a.st[8]['fee'],a.st[8]['min'])==(565300,4100,4100,9712)             # F2
a=f(274,p+[(t(2028,7,20),'payment',(10000,))]); assert (a.bal,a.st[8]['fee'],a.st[8]['min'])==(550100,3000,8460) # F3
b=bytearray(struct.pack('<QQIHBBqQIBBH',9,1832351400*10**9,3,5,1,0xA0,10000,0,0,1,0,0)+bytes(16)+struct.pack('<IH',1,0)+bytes(58))
assert zlib.crc32(bytes(b))==0x97B2CDEF
print('version 3 cases F0 to F3 and the PAYMENT known answer agree')
