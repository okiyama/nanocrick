"""roots.py RUN_DIR: every epoch without images. The 128-byte savepoint header the model predicts for each barrier (Merkle root
over every slot, the three cursors, the timestamp) against the header the run recorded in epochs.tsv (proof-design 2.1)."""
import hashlib, os, sys
import oracle as o
run = sys.argv[1]
p = o.read_params(open(run+'/ingress.manifest','rb').read()); data = open(run+'/ingress.bin','rb').read()
lines = [l.split('\t') for l in open(run+'/epochs.tsv').read().splitlines()[1:]]
theirs = {int(l[3]): l for l in lines if l[0] == 'epoch'}
m = o.Model(p); t = bytearray(64*p.slot_count); eg = dl = 0; ours = {}
leaf = lambda c: hashlib.sha256(b'\0'+memoryview(t)[c*o.CHUNK:(c+1)*o.CHUNK]).digest()
leaves = [leaf(c) for c in range(-(-len(t)//o.CHUNK))]
for i in range(len(data)//128):
    r = data[128*i:128*i+128]; a, b, c = m.push(r); eg += a is not None; dl += b is not None
    if c:
        touched = {s >> 10 for s in m.dirty}; m.write_changes(t)
        for k in touched: leaves[k] = leaf(k)
        root = hashlib.sha256(b'\1'+b''.join(leaves)).digest()
        ours[m.last_epoch] = o.header_bytes(p.slot_count, len(leaves), o.PROFILE, m.last_epoch, i+1, eg, dl, int.from_bytes(r[8:16],'little'), root)
bad = [e for e in sorted(ours) if e not in theirs or theirs[e][8] != ours[e].hex()]
print(f'{run}: {len(ours)} epochs in the model, {len(theirs)} in the run; headers with state_root equal at {len(ours)-len(bad)}; first different epoch: {bad[0] if bad else "none"}')
sys.exit(1 if bad or set(ours) != set(theirs) else 0)
