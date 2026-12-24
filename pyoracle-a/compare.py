import glob, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import oracle as o

HEADER = [(0,8,'magic'),(8,2,'layout_version'),(10,2,'header_size'),(12,2,'slot_size'),(14,2,'profile_id'),(16,4,'chunk_size'),
          (20,4,'chunk_count'),(24,8,'slot_count'),(32,8,'epoch_id'),(40,8,'ingress'),(48,8,'egress'),(56,8,'dlq'),(64,32,'state_root'),
          (96,8,'barrier_timestamp_ns'),(104,8,'slab_write_offset'),(112,12,'reserved'),(124,4,'header_crc32')]
RECORD = [(0,8,'sequence_id'),(8,8,'timestamp_ns'),(16,4,'domain_id'),(20,2,'category_code'),(22,1,'status_flag'),(23,1,'layout_id'),
          (24,8,'primary_value'),(32,8,'secondary_value'),(40,4,'record_crc32'),(44,1,'record_flags'),(45,1,'dlq_op_index'),(46,2,'dlq_reason'),(48,16,'op_scratch'),(64,64,'payload')]

def field(fields, off):
    return next((f for f in fields if f[0] <= off < f[0]+f[1]), (off, 1, 'reserved'))
def first(a, b):
    """Offset of the first difference, or None."""
    if a == b: return None
    n = min(len(a), len(b)); lo, step = 0, 1 << 16
    while lo < n and a[lo:lo+step] == b[lo:lo+step]: lo += step
    return next((i for i in range(lo, n) if a[i] != b[i]), n)
def value(raw, f, signed=False):
    b = raw[f[0]:f[0]+f[1]]
    return b.hex() if f[1] > 8 else int.from_bytes(b, 'little', signed=signed)
def kind(p, s):
    if s == 0: return o.World, 'WORLD'
    if p.is_auth(s): return o.Auth, f'AUTH account {s-1}'
    if p.is_ledger(s): return o.Ledger, f'LEDGER account {s-p.first_ledger}'
    if s < p.first_approval: a, c = divmod(s-p.first_statement, p.C); return o.Statement, f'STATEMENT account {a} cycle {c}'
    a, n = p.request_of(s); return o.Approval, f'APPROVAL account {a} request {n}'

def main(run, out):
    p = o.read_params(open(os.path.join(run,'ingress.manifest'),'rb').read())
    bad = compared = 0
    files = [('egress.bin','egress.bin'),('dlq.bin','dlq.bin')]
    ours = sorted(glob.glob(os.path.join(out,'export-*.bin')), key=lambda f: int(f.rsplit('-',1)[1][:-4]))
    for f in ours:
        e = f.rsplit('-',1)[1][:-4]
        files.append((os.path.basename(f), f'images/epoch-{e}.img' if os.path.exists(os.path.join(run,f'images/epoch-{e}.img')) else 'export.bin'))
    for mine, theirs in files:
        a = open(os.path.join(out,mine),'rb').read()
        try: b = open(os.path.join(run,theirs),'rb').read()
        except FileNotFoundError: print(f'{mine}: the run has no {theirs}'); bad += 1; continue
        compared += 1
        i = first(a, b)
        if i is None: print(f'{mine}: equal to {theirs}, {len(a)} bytes'); continue
        bad += 1
        where = f'{mine}: DIFFERENT from {theirs} at byte {i} (lengths: model {len(a)}, pipeline {len(b)})'
        if not mine.startswith('export'):
            k, off = divmod(i, 128); f = field(RECORD, off); print(where, f'record {k}, field {f[2]}: model {value(a[128*k:],f)}, pipeline {value(b[128*k:],f)}'); continue
        end = 4096 + 64*p.slot_count
        if a[4096:end] != b[4096:end]:
            slots = [s for s in range(p.slot_count) if a[4096+64*s:4160+64*s] != b[4096+64*s:4160+64*s]]
            print(where); print(f'  slots differing: {len(slots)}: {slots[:12]}')
            for s in slots[:3]:
                x, y = a[4096+64*s:4160+64*s], b[4096+64*s:4160+64*s]; cls, name = kind(p, s)
                for f in sorted({field(cls.FIELDS, j) for j in range(64) if x[j] != y[j]}):
                    g = f[2] in cls.SIGNED; print(f'  slot {s}, {name}, {f[2]} (bytes {f[0]}..{f[0]+f[1]}): model {value(x,f,g)}, pipeline {value(y,f,g)}')
        elif i < 4096: f = field(HEADER, i); print(where, f'header field {f[2]}: model {value(a,f)}, pipeline {value(b,f)}; every slot equal')
        else: print(where, 'Merkle trailer or padding; every slot equal')
    print(f'{compared} files compared, {bad} not equal')
    return 1 if bad else 0
sys.exit(main(*sys.argv[1:3]))
