"""Streams no generator makes: random legs, TICKs and CHECKPOINTs, written with a manifest of kind `edited`.
fuzz.py LOG SECONDS SALT. Uses oracle.py for constants and the CRC only; the outcome is decided by the two programs."""
import hashlib, os, random, shutil, struct, subprocess, sys, time
R = os.path.expanduser('~/projects/card-year-run'); B = f'{R}/redteam/bin/card-year'; H = f'{R}/pyoracle-a'
os.chdir(H); sys.path.insert(0, H)
import oracle as o
DAY = o.DAY_NS; HOUR = DAY // 24
def sh(*a): return subprocess.run(a, capture_output=True, text=True)
def seal(r): return r[:40] + o.record_crc(r).to_bytes(4, 'little') + r[44:]
def rec(st, seq, t, dom=0, cat=0, lay=0, x=0, pl=b'', sec=0, fl=1):
    r = o.ENVELOPE.pack(seq & (2**64-1), t & (2**64-1), dom & 0xFFFFFFFF, cat, st, lay, x, sec, 0, fl, 0, 0) + bytes(16) + pl.ljust(64, b'\0')
    return seal(r) if fl & 1 else r
SHAPES = [  # A, start, end, N, I, R
  (3, '2028-01-01', '2028-03-20', 60, 4, 2), (2, '2027-12-20', '2028-05-10', 300, 1, 2), (5, '2028-02-01', '2028-03-01', 33, 2, 2),
  (3, '2028-01-01', '2028-03-20', 60, 4, 1), (1, '2028-01-31', '2028-06-01', 1000, 65535, 2), (4, '2028-02-28', '2028-02-29', 17, 3, 2),
  (2, '2099-06-01', '2099-12-31', 65535, 5, 2), (7, '2000-02-01', '2000-04-30', 40, 4, 1), (3, '2028-01-01', '2028-12-31', 120, 2, 2),
  (40, '2028-01-15', '2028-04-20', 400, 4, 2), (25, '2027-12-01', '2028-02-29', 300, 6, 1), (12, '2028-01-01', '2029-01-31', 900, 3, 2)]
def stream(rng, p, size):
    A, N = p.A, p.N
    amounts = [1, 2, 99, 2499, 2500, 2501, 10_000, 50_000, 250_100, 9_999_999, o.MAX_AMOUNT]
    amt = lambda: o.MAX_AMOUNT - rng.randint(0, 3) if huge and rng.random() < .8 else rng.randint(1, 900) if tiny and rng.random() < .9 else rng.choice(amounts) if rng.random() < .5 else rng.randint(1, 60_000)
    out = []; now = p.START_NS - rng.choice((0, 1, HOUR, DAY)); epoch = 0; nxt = [0]*A; pay = [0]*A; seen = [[] for _ in range(A)]; ticked = False
    legs_per_tick = rng.choice((3, 10, 40)); pace = max(1, (p.END_NS - p.START_NS) * (legs_per_tick + 2) // size // rng.choice((1, 2, 4)))
    if rng.random() < .5: pace = -(-pace // HOUR) * HOUR
    skips = rng.random() < .4; huge = rng.random() < .25; calm = rng.random() < .6; tiny = rng.random() < .2; owed = []; late_open = rng.random() < .3; junk = rng.choice((0, .02, .15))
    def stamp():
        q = rng.random()
        if q < .8: return min(max(now + rng.randint(0, HOUR), p.OPEN_NS), p.END_NS - 1)
        return rng.choice((p.OPEN_NS, p.END_NS - 1, p.OPEN_NS + 999_999_999, p.OPEN_NS + 10**9, rng.randint(p.OPEN_NS, p.END_NS - 1)))
    def tri(a, n, iss=None): return struct.pack('<IIIHH', p.auth(a), p.approval(a, n), rng.getrandbits(32), rng.getrandbits(16), p.issuer_of(a) if iss is None else iss)
    def leg():
        a = rng.randrange(A); q = rng.random(); s = rng.getrandbits(64)
        if owed and rng.random() < .1: return [owed.pop(0)]                    # the decision of a request recorded earlier
        if rng.random() < .02 and nxt[a] < N:                                   # AUTH_RECORD now, AUTH_DECIDE a window or more later
            n = nxt[a]; x = amt(); t = stamp(); pl = tri(a, n); seen[a].append(n)
            owed.append(rec(1, s, t, p.auth(a), 2, 0xA0, x, pl)); return [rec(1, s, t, p.approval(a, n), 3, 0xA0, x if rng.random() < .8 else amt(), pl)]
        if huge and rng.random() < .02 and N >= 300:                            # a balance above 100 times MAX_AMOUNT
            k = rng.randrange(N - 130); return [rec(1, s, stamp(), p.approval(a, n), 4, 0xA0, o.MAX_AMOUNT, tri(a, n)) for n in range(k, k + 130)]
        if q < .04: return [rec(1, s, stamp(), p.auth(a), 1, 0xA0, rng.choice((50_000, 300_000, o.MAX_AMOUNT, amt())), bytes([rng.randint(1, 28)]))]
        if q < .5:
            w = rng.random()
            if w < (.98 if calm else .8): n = nxt[a]; nxt[a] += 1
            elif w < .9: n = nxt[a] + rng.randint(1, 20); nxt[a] = n + 1 if rng.random() < .5 else nxt[a]
            else: n = rng.randint(max(0, nxt[a]-20), nxt[a])
            if n >= N: n = rng.randrange(max(0, N-20), N)
            seen[a].append(n); x = amt(); t = stamp(); pl = tri(a, n, None if rng.random() < .93 else rng.choice((0, 1, 65535, p.issuer_of(a)+1 & 0xFFFF)))
            d = rec(1, s, t, p.auth(a), 2, 0xA0, x, pl); r = rec(1, s, t, p.approval(a, n), 3, 0xA0, x if rng.random() < .9 else amt(), pl)
            w = rng.random()
            return [d, r] if w < .7 else [r, d] if w < .8 else [d] if w < .9 else [r] if w < .95 else [d, d, r, r]
        n = rng.choice(seen[a][-40:]) if seen[a] and rng.random() < .93 else rng.randrange(N)
        if q < .6: return [rec(1, s, stamp(), p.approval(a, n), 3, 0xA0, amt(), tri(a, n, rng.getrandbits(16)))]
        if q < .82 or p.R == 1 and rng.random() < .9: return [rec(1, s, stamp(), p.approval(a, n), 4, 0xA0, amt(), tri(a, n, rng.getrandbits(16)))]
        w = rng.random(); m = pay[a] if w < .75 else pay[a] + rng.randint(1, 5) if w < .85 else rng.randint(0, pay[a]) if w < .995 else rng.choice((65_534, 65_535))
        pay[a] = min(max(pay[a], m + 1), 65_534) if m < 60_000 else pay[a]
        return [rec(1, s, stamp(), p.ledger(a), 5, 0xA0, amt(), struct.pack('<IH', p.auth(a), m))]
    if rng.random() < .8 and not late_open: out += [rec(1, 1, stamp(), p.auth(a), 1, 0xA0, rng.choice((50_000, 300_000, 9_000_000, o.MAX_AMOUNT)), bytes([rng.randint(1, 28)])) for a in range(A)]
    def spoil(r):
        r = bytearray(r); q = rng.random()
        if q < .15: return bytes(rng.getrandbits(8) for _ in range(128))
        if q < .3: r[rng.randrange(128)] ^= 1 << rng.randrange(8); return bytes(r)
        if q < .45: r[44] = 0; r[40:44] = bytes(4) if rng.random() < .5 else r[40:44]; return bytes(r)
        if q < .6: r[rng.randrange(128)] ^= 1 << rng.randrange(8)
        elif q < .7: r[22] = rng.choice((0, 1, 2, 3, 0xEE, 0xFB, 0xFC, 0xFD, 0xFE, 0xFF))
        elif q < .75: r[23] = rng.choice((0, 1, 5, 6, 0x9F, 0xA1, 0xFF))
        elif q < .85: r[16:20] = rng.choice((0, 1, A, A+1, 2*A, 2*A+1, p.first_approval-1, p.first_approval, p.slot_count-1, p.slot_count, 2**32-1)).to_bytes(4, 'little')
        elif q < .9: r[24:32] = rng.choice((0, -1, 10**8, 2**63-1, -2**63)).to_bytes(8, 'little', signed=True)
        elif q < .95: r[8:16] = rng.choice((0, p.OPEN_NS-1, p.END_NS, 2**64-1)).to_bytes(8, 'little')
        elif q < .97: r[16:20] = p.slot_count.to_bytes(4, 'little'); r[40:45] = bytes(5); return bytes(r)
        else: k = rng.choice((64, 68)); r[k:k+4] = rng.choice((0, 1, A, A+1, p.first_approval, p.slot_count-1, p.slot_count, 2**32-1)).to_bytes(4, 'little')
        r = seal(bytes(r))
        return r
    while len(out) < size:
        for _ in range(rng.randint(0, legs_per_tick)):
            for r in leg():
                out.append(spoil(r) if rng.random() < junk else r)
        if late_open and len(out) > size // 3:                                  # openings after postings and payments, with a decision and a barrier in the window
            late_open = False
            for a in range(A):
                out.append(rec(1, 1, stamp(), p.auth(a), 1, 0xA0, rng.choice((50_000, 300_000, 9_000_000)), bytes([rng.randint(1, 28)])))
                for _ in range(3): out += leg()
            epoch += 1; out.append(rec(0xFF, epoch, now))
        q = rng.random()
        if q < .75: now += pace if rng.random() < .8 else rng.choice((1, HOUR, DAY - now % DAY, 5*DAY, 31*DAY, 70*DAY) if skips else (1, HOUR, DAY - now % DAY)); t = now
        elif q < .8: t = now                                                   # repeated
        elif q < .85: t = now - rng.randint(1, 3*DAY)                          # back
        elif q < .9: now += 1; t = now
        else: t = rng.choice((0, p.START_NS-1, p.START_NS, p.END_NS+1, 2**64-1)) if rng.random() < .5 or now < p.END_NS else p.END_NS
        if now > p.END_NS:
            now = t = rng.choice((p.END_NS, p.END_NS + 1)); pace = 1; size = min(size, len(out) + 60)
        r = rec(0xFC, rng.getrandbits(64), t, fl=rng.choice((1, 1, 1, 0)))
        out.append(spoil(r) if ticked and rng.random() < junk else r); ticked = True
        if rng.random() < 24 * legs_per_tick / size + .02:
            for _ in range(rng.randint(0, 3)): out += leg() if rng.random() < .3 else []
            q = rng.random(); e = epoch + 1 if q < .8 else epoch + rng.randint(2, 1000) if q < .9 else rng.randint(0, epoch)
            r = rec(0xFF, e, rng.choice((now, 0, rng.getrandbits(64))), fl=rng.choice((1, 1, 1, 0)))
            if rng.random() < junk: r = spoil(r)
            else: epoch = max(epoch, e)
            out.append(r)
        if rng.random() < .01: out.append(rec(0xFE, 0, 0, x=1))               # an END_OF_STREAM that fails its check
    out = [r for r in out if not (r[22] == 0xFE and not any(r[16:22]) and r[23] == 0 and not any(r[24:40]) and not any(r[45:128]))]
    out = [r for r in out if not (r[22] == 0xFF and int.from_bytes(r[:8], 'little') > 2**62)]
    out.append(rec(0xFC, 1, rng.choice((now, p.END_NS))))
    out += [rec(0xFF, 2**62 + 1, now), rec(0xFE, rng.getrandbits(64), 5)]
    return b''.join(out)
def manifest(shape, i):
    A, s, e, N, I, V = shape; d = f'base/fuzz-{i}'
    if not os.path.exists(d + '/ingress.manifest'):
        q = sh(B, 'generate', '--rules-version', str(V), '--accounts', str(A), '--start-date', s, '--end-date', e, '--approvals-per-account', str(N), '--issuers', str(I),
               '--activity-classes', '1:0', '--burst-permille', '0', '--settlement-period-s', '86400', '--dir', d)
        if q.returncode: raise SystemExit(q.stderr)
    return open(d + '/ingress.manifest').read()
def edited(text, data):
    kinds = {'account_open': 0, 'auth_decide': 0, 'auth_record': 0, 'clearing': 0, 'payment': 0, 'tick': 0, 'checkpoint': 0, 'end_of_stream': 0, 'other': 0}
    for i in range(len(data)//128):
        st = data[128*i+22]; c = int.from_bytes(data[128*i+20:128*i+22], 'little')
        k = {0xFC: 'tick', 0xFF: 'checkpoint', 0xFE: 'end_of_stream'}.get(st) or ({1: 'account_open', 2: 'auth_decide', 3: 'auth_record', 4: 'clearing', 5: 'payment'}.get(c, 'other') if st == 1 else 'other')
        kinds[k] += 1
    if 'records_payment' not in text: kinds['other'] += kinds.pop('payment')
    new = []; basesha = ''
    for l in text.splitlines():
        k, v = l.split(' = ')
        if k == 'kind': v = 'edited'
        elif k == 'records_total': v = len(data)//128
        elif k.startswith('records_'): v = kinds[k[8:]]
        elif k == 'ingress_bytes': v = len(data)
        elif k == 'ingress_sha256': basesha = v; v = hashlib.sha256(data).hexdigest()
        new.append(f'{k} = {v}')
    return '\n'.join(new + [f'base_ingress_sha256 = {basesha}', 'base_kind = well-formed', 'edit = fuzz']) + '\n'
def compare_dir(name, text, data, log, keep=False):
    r, u = f'runs/{name}', f'out/{name}'; shutil.rmtree(r, ignore_errors=True); os.makedirs(r)
    open(r+'/ingress.bin', 'wb').write(data); open(r+'/ingress.manifest', 'w').write(edited(text, data))
    q = sh(B, 'run', '--dir', r, '--keep-images', 'all')
    if q.returncode: print(name, 'PIPELINE', q.returncode, q.stderr.strip()[-400:], file=log, flush=True); return None
    m = sh('python3', 'oracle.py', r, '--out', u, '--epochs', 'all'); c = sh('./compare.sh', r, u)
    dg = [[l for l in t.splitlines() if l.startswith('digest')] for t in (q.stdout, m.stdout)]
    ok = m.returncode == 0 and c.returncode == 0 and dg[0] == dg[1]
    pick = [l for l in q.stdout.splitlines() if l.split()[0] in ('stream','responses','states','flags','statements','minimums','world','dlq')]
    print('equal' if ok else 'DIFFERENT', name, (c.stdout.splitlines() or [c.stderr])[-1], file=log)
    print('   ', ' | '.join(' '.join(l.split()) for l in pick)[:700], file=log, flush=True)
    if ok:
        v = sh(B, 'check', r)      # after the comparison: do the invariants of the text hold on the state both programs agree on?
        if v.returncode: print('INVARIANTS', name, v.returncode, v.stdout[-800:], v.stderr[-300:], file=log, flush=True); keep = True
    if not ok: print(m.stderr[-600:], '\n'.join(l for l in c.stdout.splitlines() if 'equal to' not in l)[:1500], file=log, flush=True)
    if ok and not keep: shutil.rmtree(r); shutil.rmtree(u)
    return ok
if __name__ == '__main__':
    log = open(sys.argv[1], 'a'); end = time.monotonic() + int(sys.argv[2]); salt = int(sys.argv[3]); k = good = 0
    while time.monotonic() < end:
        rng = random.Random(salt * 1_000_003 + k); i = k % len(SHAPES); text = manifest(SHAPES[i], i)
        p = o.read_params(edited(text, b'').encode())
        ok = compare_dir(f'fuzz-{salt}-{k}', text, stream(rng, p, rng.choice((300, 1500, 4000) if p.A < 10 else (6000, 20000, 40000))), log); good += ok is True; k += 1
    print(f'-- salt {salt}: {k} streams, {good} equal', file=log, flush=True)
