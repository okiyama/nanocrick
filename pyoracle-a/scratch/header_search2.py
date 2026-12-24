import itertools, zlib
root=bytes.fromhex('acc48b091384483de0592359a827dcb0f22131a953f6bc6d62b299da1197f7cd')
F={'layout_version':1,'header_size':128,'slot_size':64,'chunk_size':65536,'slot_count':1000000,'chunk_count':977,'profile_id':1,
   'epoch':1,'ingress':250001,'egress':0,'dlq':0,'barrier':1_700_000_000_250_000_000}
small=['layout_version','header_size','slot_size','chunk_size','chunk_count','profile_id','slot_count']
le=lambda v,w: v.to_bytes(w,'little')
crc=zlib.crc32
# small sequences: total <= 24 bytes, naturally aligned, zero padding allowed only inside/at end to fill 24
seqs={}
for ws in itertools.product((2,4,8),repeat=7):
  if sum(ws)>24: continue
  w=dict(zip(small,ws))
  if any(F[k]>=1<<(8*w[k]) for k in small): continue
  for p in itertools.permutations(small):
    b=b''; d=[]
    for k in p:
      while len(b)%w[k]: b+=b'\0'
      b+=le(F[k],w[k]); d.append(k+':'+str(w[k]*8))
    if len(b)<=24:
      seqs.setdefault(b+bytes(24-len(b)),(d,24-len(b)))
print(len(seqs))
bigs=[p for p in itertools.permutations(['epoch','ingress','egress','dlq','barrier']) if p.index('egress')<p.index('dlq')]
tail=bytes(20); hits=0
P=crc(b'NCRKSVPT')
# split small bytes (3 qwords) at any qword boundary into the sequence of bigs+root, keeping order
import collections
for p in bigs:
  for rp in range(6):
    items=[le(F[k],8) for k in p]; items.insert(rp,root); names=list(p); names.insert(rp,'ROOT')
    for pos in itertools.combinations_with_replacement(range(7),3):
      if pos.count(pos[0])<3 and False: pass
      parts=[b''.join(items[a:b]) for a,b in zip((0,)+pos,pos+(6,))]
      a,b,c,d=parts
      A=crc(a,P); D=d+tail
      if not b and not c:
        for s,desc in seqs.items():
          if crc(D,crc(s,A))==0xc902d889: print(names,pos,desc); hits+=1
      elif pos in ((0,0,6),(0,0,1),(0,0,5),(0,1,1),(0,1,6),(0,0,2),(0,0,3),(0,0,4),(0,2,2),(0,5,5),(0,3,3),(0,4,4)):
        for s,desc in seqs.items():
          if crc(D,crc(s[16:],crc(c,crc(s[8:16],crc(b,crc(s[:8],A))))))==0xc902d889: print(names,pos,desc); hits+=1
print('hits',hits)
