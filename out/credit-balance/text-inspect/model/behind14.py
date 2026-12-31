"""PROOF-1492: a REFUND addressed to the slot behind the last REFUND slot, at versions 9 and 14."""
import struct
from hard14 import *
for R in (9,14):
    p=P(DAYS=20); m=Model(R,p); S=p.START_DAY*DAY_NS; m.apply(account_open(p,0,S-H,100000,1)); m.apply(tick(S)); b=bytearray(refund(p,0,p.F-1,S+H,5000)); d=struct.unpack_from('<I',b,16)[0]; struct.pack_into('<I',b,16,d+1)
    import cardrules.records as r
    c=getattr(r,'crc',None) or crc; struct.pack_into('<I',b,40,0)
    try: struct.pack_into('<I',b,40,c(bytes(b)))
    except Exception as e: print(e)
    print(R,'slot',d+1,m.apply(bytes(b)))
