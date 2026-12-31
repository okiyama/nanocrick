"""Rules version 21 written from card-numbers-design.md, card-numbers-specs.md and engine-design.md 13 alone, before the author's page, Python or vectors.
Two things: Year (the list from the input, what a run must equal) and Run (the wrapper with its buffer, its file, commits and kills)."""
import struct, zlib
from cardrules import *
from cardrules import cred, front
from cardrules.records import *
U = lambda b, o, f: struct.unpack_from('<' + f, b, o)[0]
def host_ok(b, slots):
    """The engine's checks (abi 5), without the barrier regression, which no source can judge."""
    if b[44] & 1 and U(b, 40, 'I') != crc(b): return False
    if b[22] not in (1, TICK, EOS, CHECKPOINT) or b[44] & 0xFE or b[45] or any(b[46:64]): return False
    if b[22] != 1: return not (b[23] or any(b[16:22]) or any(b[24:40]) or any(b[64:128]))
    return b[23] == 0xA0 and U(b, 16, 'I') < slots
def creation(b, p):
    """(account slot, class, number, binds) or None: what card.edge accepts of kinds 1 and 12.  rules 3.4 with NUMBER-007 to -010."""
    if b[22] != 1 or not host_ok(b, p.slot_count) or not b[44] & 1: return None
    k = U(b, 20, 'H')
    if k not in (1, 12): return None
    s = U(b, 16, 'I'); ts = U(b, 8, 'Q')
    if not 1 <= s <= p.A or not (p.START_DAY - 1) * DAY_NS <= ts < (p.START_DAY + p.DAYS) * DAY_NS: return None
    v = U(b, 32, 'Q'); c = cred.class21(v, s - 1, p.I)
    if k == 1:
        if c != 0 or not 1 <= U(b, 24, 'q') <= 99_999_999 or not 1 <= b[64] <= 28 or any(b[65:128]): return None
        return s, 0, v, True
    if not c or cred.bad_credential(b, s - 1, p.I, 21): return None
    return s, c, v, b[64] == 1
class List:
    def __init__(l): l.places, l.bound = set(), {}
    def enter(l, c):
        """None when the place was settled; otherwise whether the number was bound."""
        s, k, v, binds = c
        if (s, k) in l.places: return None
        l.places.add((s, k)); now = binds and v not in l.bound
        if now: l.bound[v] = s
        return now
def resolve(b, l, p):
    if b[22] != 1 or U(b, 20, 'H') not in (2, 3) or not host_ok(b, p.slot_count) or not b[44] & 1: return bytes(b)
    dom, v, acct, n = U(b, 16, 'I'), U(b, 32, 'Q'), U(b, 64, 'I'), U(b, 68, 'I'); g = bytearray(b)
    s = l.bound.get(v)
    if s is not None and not dom and not acct and n < p.N:
        ap = p.approval(s - 1, n); g[16:20] = struct.pack('<I', s if b[20] == 2 else ap); g[64:72] = struct.pack('<II', s, ap)
    elif dom: g[16:20] = bytes(4)
    else: return bytes(b)
    seal(g); return bytes(g)
def entry(tag, k, s, c, v, bound, idx):
    e = struct.pack('<QIBBHQ', v, s, c, bound, 0, idx); return e + struct.pack('<II', zlib.crc32(struct.pack('<QQ', tag, k) + e), 0)
class Damaged(Exception): pass
def read(data, tag, p):
    l = List()
    for k in range(len(data) // 32):
        e = data[32 * k:32 * k + 32]; v, s, c, bd, z, idx = struct.unpack_from('<QIBBHQ', e)
        if z or bd > 1 or any(e[28:]) or U(e, 24, 'I') != zlib.crc32(struct.pack('<QQ', tag, k) + e[:24]): raise Damaged(k)
        l.places.add((s, c))
        if bd: l.bound[v] = s
    return l
class Year:
    """No file, no batches, no kills: the reference.  `m` is the version 12 model with the number test of 21, fed resolved records."""
    def __init__(y, p, R=21): y.p, y.m, y.l, y.file, y.i, y.resolved, y.commits = p, Model(R, p), List(), b'', 0, [], []
    def push(y, b):
        r = bytes(b) if y.m.ended else resolve(b, y.l, y.p); y.resolved.append(r); o = y.m.apply(r)
        if o == 'accepted' and U(r, 20, 'H') in (1, 12):                    # what the operators accepted, not `creation`: a second opinion on it
            v, s = U(r, 32, 'Q'), U(r, 16, 'I'); c = (s, int(str(v)[1]), v, r[20] == 1 or r[64] == 1); got = y.l.enter(c)
            if got is not None: y.file += entry(y.p.RUN_TAG, len(y.file) // 32, s, c[1], v, got, y.i)
        y.i += 1
        if o == 'checkpoint': y.commits.append((len(y.m.egress), len(y.m.dead), y.file, bytes(y.m.table), y.i))
        return o
def vn(file, m, p, src=None, prev=None, cps=None):
    """VN1 to VN6 of design 8 / NUMBER-037 to -043.  file: the committed bytes; m: the model at the barrier; src: the input before the barrier (CHECKPOINT included)."""
    bad = set(); es = [struct.unpack_from('<QIBBHQII', file, o) for o in range(0, len(file) - 31, 32)]
    if len(file) % 32 or len(file) > 128 * p.A: bad.add('VN1')
    last = -1; places, nums = {}, {}
    for k, (v, s, c, bd, z, i, ck, z2) in enumerate(es):
        if z or z2 or bd > 1 or ck != zlib.crc32(struct.pack('<QQ', p.RUN_TAG, k) + file[32 * k:32 * k + 24]): bad.add('VN1')
        if not 1 <= s <= p.A or cred.class21(v, s - 1, p.I) != c or i <= last or (src is not None and i >= len(src) - 1): bad.add('VN1')
        last = i
        if (s, c) in places or (bd and v in nums): bad.add('VN1')
        places[s, c] = bd
        if bd: nums[v] = s
    for a in range(p.A):
        s = m.auth(a)
        if ((a + 1, 0) in places) != (s.status == 1): bad.add('VN2')
        for c, f in cred.FIELD.items():
            w = getattr(s, f)
            if ((a + 1, c) in places) != (cred.state(w) != 0) or (cred.kind(w) == 0 and places.get((a + 1, c))): bad.add('VN2')
    for e in m.egress:
        a, ap = U(e, 64, 'I'), U(e, 68, 'I')
        if nums.get(U(e, 32, 'Q')) != a or not p.approval(a - 1, 0) <= ap < p.approval(a - 1, 0) + p.N: bad.add('VN4')
    if src is not None:
        y = Year(p)
        for b in src: y.push(b)
        if y.file != file: bad.add('VN3')
        l = List(); order = sorted(es, key=lambda e: e[5]); j = 0; dead = list(m.dead); q = 0; ended = False
        for i, b in enumerate(src):                                         # VN5: legs resolved by the FILE, dead letters taken in order
            while j < len(order) and order[j][5] < i:
                if order[j][3]: l.bound[order[j][0]] = order[j][1]
                j += 1
            if b[22] == 1 and U(b, 20, 'H') in (2, 3) and host_ok(b, p.slot_count) and b[44] & 1:
                r = resolve(b, l, p); ok = U(r, 16, 'I') != 0
                hit = [d for d in dead if d[:16] == r[:16] and d[20:22] == r[20:22] and d[46] == 11 and d[32:40] == r[32:40]]
                if not ok and not any(U(d, 16, 'I') == 0 for d in hit): bad.add('VN5')
                if ok and hit and all(U(d, 16, 'I') == 0 for d in hit): bad.add('VN5')
    if prev is not None and (len(file) < len(prev) or file[:len(prev)] != prev): bad.add('VN6')
    return bad
