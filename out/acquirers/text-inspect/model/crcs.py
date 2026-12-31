import sys,re;sys.dont_write_bytecode=True
from cardrules.records import crc
t=open('/home/julian/Projects/nanocrick-acq-text/docs/intent/gym/card-year/rules/acquirers-specs.md').read()
for c,h in re.findall(r'record_crc32 = 0x([0-9A-F]{8})` for the 128-byte record `([0-9a-f ]+)` followed by 16 zero',t):
    b=bytes.fromhex(h)+bytes(16); print(len(b),c,'%08X'%crc(b), int.from_bytes(b[40:44],'little')==int(c,16), 'merchant',int.from_bytes(b[72:76],'little'),'acq',int.from_bytes(b[100:102],'little'),'cat',int.from_bytes(b[20:22],'little'),'amt',int.from_bytes(b[24:32],'little'),'dom',int.from_bytes(b[16:20],'little'))
