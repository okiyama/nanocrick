import struct, zlib, datetime
def enc(seq,ts,dom,cat,amt,acct,appr,merch,mcc,iss,part=None,more=None):
    b=bytearray(128)
    struct.pack_into('<QQIHBBqQ',b,0,seq,ts,dom,cat,1,0xA0,amt,0)
    b[44]=1
    struct.pack_into('<IIIHH',b,64,acct,appr,merch,mcc,iss)
    if part is not None: b[80]=part; b[81]=more
    crc=zlib.crc32(bytes(b))&0xffffffff
    struct.pack_into('<I',b,40,crc); return bytes(b),crc
def want(h): return bytes.fromhex(h.replace(' ',''))
# base check WIRE-098
b,c=enc(1008,1830331800000000000,42,2,12345,42,13504,77,5411,2); print('base KAT crc %08X'%c, c==0x981BC068)
A=2;C=1;N=4
appr0=1+2*A+A*C; print('approval(0,0) =',appr0)
def ts(y,m,d,h,mi): return int((datetime.datetime(y,m,d,h,mi)-datetime.datetime(1970,1,1)).total_seconds())*10**9
cases=[('LIFE-028',enc(20,ts(2028,1,2,12,30),7,6,10000,1,7,77,5411,1),'140000000000000000d0923b7afd6619 07000000060001a01027000000000000 0000000000000000ca3814e401000000 00000000000000000000000000000000 01000000070000004d00000023150100 00000000000000000000000000000000',0xE41438CA,1830429000000000000),
 ('LIFE-029',enc(21,ts(2028,1,4,12,30),7,4,18000,1,7,77,5411,1,1,0),'150000000000000000d0305ea39a6719 07000000040001a05046000000000000 000000000000000027424fc601000000 00000000000000000000000000000000 01000000070000004d00000023150100 01000000000000000000000000000000',0xC64F4227,1830601800000000000),
 ('LIFE-030',enc(22,ts(2028,1,2,12,30),7,4,12000,1,7,77,5411,1,0,1),'160000000000000000d0923b7afd6619 07000000040001a0e02e000000000000 00000000000000005d6eb10401000000 00000000000000000000000000000000 01000000070000004d00000023150100 00010000000000000000000000000000',0x04B16E5D,1830429000000000000)]
for name,(b,c),h,wc,wts in cases:
    w=want(h)+bytes(32)
    print(name,'bytes equal',b==w,'crc %08X'%c,c==wc,'timestamp matches date',struct.unpack_from('<Q',b,8)[0]==wts)
