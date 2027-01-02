"""The known bytes of ACQUIRER-016 to -018 and NUMBER-026 with a CRC written here. python3 crcs.py <docs/intent/gym/card-year>"""
import re,sys,glob
def crc(b,poly):
    c=0xffffffff
    for x in b:
        c^=x
        for _ in range(8): c=c>>1^(poly if c&1 else 0)
    return c^0xffffffff
def zero(b): return b[:40]+bytes(4)+b[44:]
t=''.join(open(f).read() for f in glob.glob(sys.argv[1]+'/rules/*specs.md'))
for i in ('ACQUIRER-016','ACQUIRER-017','ACQUIRER-018','NUMBER-026'):
    l=re.search(r'RULES-'+i+r'\*\*.*',t)[0]
    h=max(re.findall(r'`((?:[0-9a-f]{8,32} ?)+)`',l),key=len).replace(' ','')
    b=bytes.fromhex(h).ljust(128,b'\0')
    for n,p in ('crc32',0xEDB88320),('crc32c',0x82F63B78):
        print(i,len(h)//2,'merchant',int.from_bytes(b[72:76],'little'),'bank',int.from_bytes(b[100:102],'little'),n,hex(crc(zero(b),p)),'stored',b[40:44][::-1].hex(),'text',re.findall(r'0x[0-9A-F]{8}',l))
    if i=='NUMBER-026':
        r=bytearray(b); r[16:20]=(1).to_bytes(4,'little'); r[64:68]=(1).to_bytes(4,'little'); r[68:72]=(10).to_bytes(4,'little')
        print('  resolved',[hex(crc(zero(bytes(r)),p)) for p in (0xEDB88320,0x82F63B78)], 'with the number out:',[hex(crc(zero(bytes(r[:32]+bytes(8)+r[40:])),p)) for p in (0xEDB88320,0x82F63B78)])
