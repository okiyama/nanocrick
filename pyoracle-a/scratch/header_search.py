"""Find the savepoint header layout from the known-answer CRC of state-design 11, without reading any code or image.
Fixed by the text: magic at 0, slab_write_offset at 104, 12 reserved bytes at 112, header_crc32 at 124."""
import itertools, zlib
root=bytes.fromhex('acc48b091384483de0592359a827dcb0f22131a953f6bc6d62b299da1197f7cd')
F={'layout_version':1,'header_size':128,'slot_size':64,'chunk_size':65536,'slot_count':1000000,'chunk_count':977,'profile_id':1,
   'epoch':1,'ingress':250001,'egress':0,'dlq':0,'barrier':1_700_000_000_250_000_000}
small=['layout_version','header_size','slot_size','chunk_size','chunk_count','profile_id','slot_count']
def le(v,w): return v.to_bytes(w,'little')
n=0
# order of the 64-bit cursors: egress and dlq are both 0, so swapping them cannot be seen
bigs=set()
for sc_in_big in (0,1):
  names=['epoch','ingress','egress','dlq','barrier']+(['slot_count'] if sc_in_big else [])
  for p in itertools.permutations(names):
    if p.index('egress')<p.index('dlq'): bigs.add((sc_in_big,p))
smallsets={0:[],1:[]}
for sc in (0,1):
  names=[x for x in small if not(sc and x=='slot_count')]
  room=104-8-32-8*(6 if sc else 5)
  for ws in itertools.product((2,4,8),repeat=len(names)):
    if sum(ws)>room: continue
    w=dict(zip(names,ws))
    if any(F[k]>=1<<(8*w[k]) for k in names): continue
    pad=room-sum(ws)
    for p in itertools.permutations(names):
      # natural alignment only
      off=8; b=b''; ok=True
      for k in p:
        if off%w[k]: ok=False;break
        b+=le(F[k],w[k]); off+=w[k]
      if ok: smallsets[sc].append((b+bytes(pad),[(k,w[k]) for k in p],pad))
import sys
print({k:len(v) for k,v in smallsets.items()},len(bigs))
tail=bytes(8)+bytes(12)
hits=0
for sc,p in sorted(bigs):
  B=b''.join(le(F[k],8) for k in p)
  for rpos in (0,1):
    mid=B+root if rpos==0 else root+B
    # crc linear: precompute crc over the prefix, append mid+tail
    for s,desc,pad in smallsets[sc]:
      if zlib.crc32(mid+tail,zlib.crc32(b'NCRKSVPT'+s))==0xc902d889:
        print('small first',desc,'pad',pad,'then',p,'root last' if rpos==0 else 'root first'); hits+=1
print('hits',hits)
