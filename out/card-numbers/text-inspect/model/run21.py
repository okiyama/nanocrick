"""The wrapper, its file, commits, kills and power cuts, from engine-design.md 13 alone.  run21.py RUNS SEED
Every side effect is one numbered step; a life dies before step K (or inside a write).  FAULT: names of planted defects (see FAULTS)."""
import sys, collections, random
from gen21 import *
class Kill(Exception): pass
FAULTS = {}
class Disk:
    """a, b: images as (valid, dict); num: numbers.bin as the process sees it; dur: as the platter has it; both sinks likewise."""
    def __init__(d): d.img = [None, None]; d.num = b''; d.dur = b''; d.eg = []; d.dl = []; d.eg_d = 0; d.dl_d = 0; d.next = 0
class Life:
    def __init__(f, p, src, disk, die, batch, z, fault=(), power=False): f.p, f.src, f.d, f.die, f.batch, f.z, f.fault, f.power, f.step, f.log = p, src, disk, die, batch, z, set(fault), power, 0, []
    def act(f, name, torn=None):
        """One side effect is about to happen."""
        f.log.append(name); w = f.die and (f.die[0] is None or name.startswith(f.die[0]))
        if w: f.step += 1
        if w and f.step == f.die[1]:
            if torn and f.z.random() < .7: torn()
            raise Kill(name)
    # ---- storage of numbers.bin
    def write_at(f, off, data):
        def torn(): k = f.z.randrange(len(data) + 1); f.d.num = f.d.num[:off] + data[:k]
        f.act('num write', torn); f.d.num = f.d.num[:off].ljust(off, b'\0') + data
    def sync(f): f.act('num sync'); f.d.dur = f.d.num
    # ---- the engine
    def newest(f):
        v = [i for i in f.d.img if i and i['valid']]; return max(v, key=lambda i: i['epoch']) if v else None
    def run(f):
        d, p = f.d, f.p; im = f.newest(); f.start = im; L = im['len'] if im else 0; off = im['offset'] if im else 0
        f.tail = len(d.num) - L; f.m = Model(21, p)
        if im: f.m.table = bytearray(im['table']); f.m.last_epoch = im['epoch']
        f.act('cut egress'); d.eg = d.eg[:im['eg'] if im else 0]
        f.act('cut dlq'); d.dl = d.dl[:im['dl'] if im else 0]
        # start check, step 9, then restore_sidecar(L), 13.3
        if len(d.num) < L and 'short file taken' not in f.fault: raise Damaged('short')
        full = d.num
        if len(d.num) > L and 'no cut' not in f.fault and not ('no cut at 0' in f.fault and L == 0):
            f.act('num cut'); d.num = d.num[:L] if 'cut to entries not length' not in f.fault else d.num[:len(d.num) // 32 * 32]; f.sync()
        data = d.num[:L]
        if 'read whole then cut' in f.fault: data = full[:len(full) // 32 * 32]
        if 'no cut' in f.fault or 'cut to entries not length' in f.fault or ('no cut at 0' in f.fault and L == 0): data = d.num[:len(d.num) // 32 * 32]
        if 'last entry not read' in f.fault: data = data[:-32]
        if 'list empty after restart' in f.fault: data = b''
        l = read(data, p.RUN_TAG, p); f.list = l
        if 'unbound places forgotten' in f.fault: l.places = set((s, int(str(v)[1])) for v, s in l.bound.items())
        f.entries = L // 32; f.new = []; f.held = []; f.pos = off; f.idx = off if 'index restarts' not in f.fault else 0; f.ended = False; f.written = L
        if len(d.num) > L: f.entries = len(d.num) // 32; f.written = f.entries * 32
        while True:
            recs = f.pull()
            if not recs: return 'eof'
            for j, r in enumerate(recs):
                e0, d0 = len(f.m.egress), len(f.m.dead); o = f.m.apply(r); d.eg += f.m.egress[e0:]; d.dl += f.m.dead[d0:]; f.seen = f.seen + 1 if hasattr(f, 'seen') else off + 1
                if o == 'checkpoint': f.commit(f.sidecar(), off_ := f.seen)
                if o == 'end': return 'end'
    def sidecar(f): return f.written if 'length before the write' not in f.fault else f.before
    def pull(f):
        p = f.p
        if not f.held: f.held = f.src[f.pos:f.pos + f.batch]; f.pos += len(f.held)
        out = []; f.before = f.written; stop = False
        late = f.new if 'written with the next pull' in f.fault else []
        if late: f.flush()
        while f.held:
            b = f.held.pop(0); i = f.idx; f.idx += 1
            if f.ended: out.append(b); continue
            c = creation(b, p)
            if c:
                s, k, v, binds = c
                if 'places not looked at' in f.fault: f.list.places.discard((s, k))
                g = f.list.enter(c)
                if g is not None: f.new.append((s, k, v, g, i))
            out.append(resolve(b, f.list, p))
            if b[22] == EOS and host_ok(b, p.slot_count): f.ended = True
            if b[22] == 0xFF and 'nothing held back' not in f.fault: stop = True; break
        if (stop or ('nothing held back' in f.fault and any(b[22] == 0xFF for b in out))) and 'written with the next pull' not in f.fault: f.flush()
        return out
    def flush(f):
        if not f.new: return
        data = b''.join(entry(f.p.RUN_TAG, f.entries + j, *(e[:3]), e[3], e[4]) for j, e in enumerate(f.new)); f.write_at(f.written, data)
        if 'never synced' not in f.fault: f.sync()
        f.entries += len(f.new); f.written += len(data); f.new = []
    def commit(f, length, offset):
        d = f.d; f.act('egress sync'); d.eg_d = len(d.eg); f.act('dlq sync'); d.dl_d = len(d.dl); w = d.next; keep = f.newest()
        if keep and d.img[w] is keep: w = 1 - w
        im = dict(valid=False, epoch=f.m.last_epoch, table=bytes(f.m.table), eg=len(d.eg), dl=len(d.dl), offset=offset, len=length)
        f.act('image write'); d.img[w] = im; f.act('image header'); im['valid'] = True; f.act('after the commit'); d.next = 1 - w
        if hasattr(f, 'watch'): f.watch(f, offset, d.num[:length])
        f.commits.append((im['epoch'], length, d.num[:length], im['table'], offset))
def power_cut(d, z):
    """What was not synced may be gone: the file keeps a prefix, or old bytes, or zeros."""
    if d.num != d.dur:
        k = z.randrange(3)
        if k == 0: d.num = d.dur
        elif k == 1 and len(d.num) > len(d.dur): d.num = d.dur + bytes(len(d.num) - len(d.dur))
    d.dur = d.num
def whole(p, src, seed, kills=4, fault=(), power=False, aimed=False, stat=None):
    """One run under kills against the year without any.  Returns the first difference or None."""
    z = random.Random(f'kill {seed}'); y = Year(p); lists = [(set(), {})]; want = {}
    for b in src:
        o = y.push(b); lists.append((set(y.l.places), dict(y.l.bound)))
        if o == 'checkpoint': want[y.m.last_epoch] = (y.file, bytes(y.m.table), y.i)
    d = Disk(); n = 0; total = None; at = early(p, src); stat = stat if stat is not None else collections.Counter()
    while True:
        batch = z.choice((1, 2, 3, 5, 8, 21, 64, 4096)); life = Life(p, src, d, None, batch, z, fault, power); life.commits = []
        if n < kills:
            left = max(1, len(want) - (life.start_epoch() if hasattr(life, 'start_epoch') else 0)); cls = z.choice(('num write', 'num write', 'num sync', 'num sync', 'num cut', 'image write', 'image header', 'image header', 'egress sync', 'cut dlq', 'after the commit', None)); life.die = (cls, z.choice((1, 1, 2, 3, z.randint(1, left))) if cls else z.randint(1, 8 * left))
        n += 1; r = None
        try: r = life.run()
        except Kill as k: stat['killed at ' + str(k)] += 1
        except Damaged as e: return 'refused', str(e)
        L = life.start['len'] if life.start else 0; stat['restart: tail ' + ('none' if life.tail <= 0 else 'whole entries' if life.tail % 32 == 0 else 'torn')] += 1
        for ep, ln, fl, tb, of in life.commits:
            if (fl, tb, of) != want.get(ep): return 'commit differs', ep, 'length', ln, len(want.get(ep, (b'',))[0])
        if life.start and life.tail > 0:
            o0 = life.start['offset']
            stat['restart with a tail that holds a number used before its creation'] += any(o0 <= i < j for v, i, j in at)
        if r: break
        if power: power_cut(d, z)
    if d.eg != y.m.egress: return 'egress'
    if d.dl != y.m.dead: return 'dead letters'
    if bytes(life.m.table) != bytes(y.m.table): return 'table at the end'
    return None
def copy_(d):
    import copy
    return copy.deepcopy(d)
if __name__ == '__main__':
    n, s0 = int(sys.argv[1]), int(sys.argv[2]); st = collections.Counter(); bad = []; pw = 0
    for s in range(s0, s0 + n):
        p, src, _ = make(s, small=True); power = s % 3 == 0; pw += power
        r = whole(p, src, s, power=power, stat=st)
        if r: bad.append((s, r))
    for k, v in sorted(st.items()): print(f'{k:70} {v}')
    print(n, 'runs,', pw, 'with power cuts,', len(bad), 'faults'); print(bad[:10])
