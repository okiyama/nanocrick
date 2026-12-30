"""The two directories of a changed year, from engine-design 5.4/5.8 and ENGINE-RUN-235 to -252 alone: J28, J29, J30 and more edits of the ten lines.
A manifest is an ordered list of lines; an image is its header fields and its table; a sink is a list of records.  Paths, locks and syncs are not modelled."""
import hashlib, copy, sys
from yearmodel import *
H = 3600 * 10 ** 9; T0 = 21184 * DAY_NS; NEVER = 2 ** 32 - 1
sha = lambda b: hashlib.sha256(b).hexdigest()
at = lambda h, m=0: T0 + h * H + m * 60 * 10 ** 9
P0 = dict(A=2, START_DAY=21184, DAYS=31, N=20, I=4, LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100, HOLD_DAYS=7, STANDIN_TIMER_MS=2000, STANDIN_MAX_AMOUNT=20000, STANDIN_DAY_SUM=50000, STANDIN_DAY_COUNT=5)
COMMON = ('accounts', 'start_date', 'end_date', 'approvals_per_account', 'issuers', 'late_fee_first', 'late_fee_repeat', 'hold_days')
TEN = ('predecessor_rules_version', 'predecessor_identity', 'change_epoch', 'change_records', 'change_sha256', 'change_state_root', 'change_egress_records', 'change_egress_sha256', 'change_dlq_records', 'change_dlq_sha256')
class No(Exception): pass
def text(lines): return ''.join(f'{k} = {v}\n' for k, v in lines)
def seal(lines): b = [x for x in lines if x[0] != 'identity']; return b + [('identity', sha(text(b).encode()))]
def ordinary(R, stream, **over):
    v = dict(accounts=2, start_date=21184, end_date=21214, approvals_per_account=20, issuers=4, late_fee_first=3000, late_fee_repeat=4100, hold_days=7); v.update(over)
    names = [n for n in COMMON if R >= 4 or n != 'hold_days']
    new = [('standin_timer_ms', 2000), ('standin_max_amount', 20000), ('standin_day_sum', 50000), ('standin_day_count', 5)] if R >= 6 else []
    b = b''.join(stream)
    return seal([('format', 1), ('rules_version', R), ('kind', 'edited')] + [(n, v[n]) for n in names] + new + [('ingress_bytes', len(b)), ('ingress_sha256', sha(b))])
def read(lines):
    """The reader: identity first, then the form."""
    if lines[-1] != seal(lines)[-1]: raise No('CARD-E-MANIFEST')
    d = [k for k, _ in lines[:-1]]; ten = [k for k in d if k in TEN]
    f = lines[0][1]
    if len(set(d)) != len(d) or f not in (1, 2): raise No('CARD-E-MANIFEST')
    if f == 1 and ten: raise No('CARD-E-MANIFEST')
    if f == 2 and d[-10:] != list(TEN): raise No('CARD-E-MANIFEST')
    m = dict(lines)
    if f == 2 and (m['change_epoch'] < 1 or m['change_records'] < 1): raise No('CARD-E-MANIFEST')
    return m
def tag(identity): return int.from_bytes(bytes.fromhex(identity)[:8], 'little') or 1
def params(m): return Params(**{**P0, 'A': m['accounts'], 'HOLD_DAYS': m['hold_days'], 'RUN_TAG': tag(m['identity'])})
def image(m, off, ts): t = bytes(m.table); return dict(valid=True, epoch=m.last_epoch, off=off, eg=len(m.egress), dl=len(m.dead), root=sha(t), ts=ts, table=t)
def is_cp(r): return r[22] == 0xFF
def scan(stream):
    """Accepted control records: a list of ('T'|'C', index, sequence_id)."""
    last = 0; out = []
    for i, r in enumerate(stream):
        if r[22] == 0xFC: out.append(('T', i, 0))
        if is_cp(r) and U(r, 0, 8) > last: last = U(r, 0, 8); out.append(('C', i, last))
    return out
def run(lines, stream, stop=None, table=None, resume=None, before=None):
    """An ordinary process, or the second part: every image it commits, and the sinks."""
    mf = dict(lines); p = params(mf); R = mf['rules_version']; ims = []
    if resume is None: m = Model(R, p); lo = 0
    else:
        m = Second(R, p); m.levels = mf.get('predecessor_rules_version') == 5; m.table = bytearray(resume['table']); m.last_epoch = resume['epoch']
        m.egress, m.dead = list(before[0][:resume['eg']]), list(before[1][:resume['dl']]); lo = resume['off']
    for i in range(lo, len(stream)):
        if m.apply(stream[i]) == 'checkpoint':
            ims.append(image(m, i + 1, U(stream[i], 8, 8)))
            if m.last_epoch == stop: break
    return ims, m
def closed(im, A): return all(U(im['table'], 64 * (1 + a) + 2, 2) == U(im['table'], 64 * (1 + a) + 4, 2) for a in range(A))
def checks(d, apply_version=None, manifest=None):
    """Steps 4 to 9 of 5.4.  Gives the image the engine resumes from, or None."""
    lines = manifest or d['ingress.manifest']; m = read(lines); R = m['rules_version']; f = None; own = tag(m['identity'])
    if m['format'] == 2:
        if 'first.manifest' not in d: raise No('NC-E-INPUT-MISSING')
        f = read(d['first.manifest']); g = tag(m['predecessor_identity'])
        if f['format'] == 2 or f['identity'] != m['predecessor_identity'] or f['rules_version'] != m['predecessor_rules_version'] or (f['rules_version'], R) not in PAIRS or any(f[c] != m[c] for c in COMMON) or g == own: raise No('CARD-E-PREDECESSOR')
    if apply_version not in (None, R): raise No('CARD-E-VERSION')
    s = d['ingress.bin']; b = b''.join(s)
    if len(b) != m['ingress_bytes'] or sha(b) != m['ingress_sha256']: raise No('CARD-E-INGRESS-MISMATCH')
    if f:
        n, E = m['change_records'], m['change_epoch']; sc = scan(s)
        if len(s) < n or ('C', n - 1, E) not in sc or sha(b''.join(s[:n])) != m['change_sha256']: raise No('CARD-E-PREDECESSOR')
        after = [k for k, i, _ in sc if i >= n]
        if 'C' not in after or after[0] != 'T': raise No('CARD-E-PREDECESSOR')
    ok = []
    for name in ('sp.a', 'sp.b'):
        im = d.get(name)
        if im is None or not im['valid']: continue
        slots = m['accounts'] * (2 + 1 + m['approvals_per_account']) + 1
        if len(im['table']) != 64 * slots or im['epoch'] == 0 or not 1 <= im['off'] <= len(s) or U(s[im["off"] - 1], 8, 8) != im['ts']: raise No('CARD-E-IMAGE-FOREIGN')
        t = U(im['table'], 0, 8)
        if f and im['epoch'] <= m['change_epoch']:
            fits = im['epoch'] == m['change_epoch'] and im['root'] == m['change_state_root'] and im['off'] == m['change_records'] and t == g
            if d.get('strict') and fits: fits = im['eg'] == m['change_egress_records'] and im['dl'] == m['change_dlq_records']
            if not fits: raise No('CARD-E-IMAGE-UNTAGGED' if t == 0 else 'CARD-E-IMAGE-FOREIGN')
            if f['rules_version'] == 5 and not closed(im, m['accounts']): raise No('CARD-E-PREDECESSOR')
        elif t != own: raise No('CARD-E-IMAGE-UNTAGGED' if t == 0 else 'CARD-E-IMAGE-FOREIGN')
        ok.append(im)
    if f and 'sp.a' not in d and 'sp.b' not in d: raise No('CARD-E-PREDECESSOR')
    if ok:
        for k in ('egress.bin', 'dlq.bin'):
            if k not in d: raise No('CARD-E-SINK-MISSING')
        if f:
            for k, c, h in (('egress.bin', 'change_egress_records', 'change_egress_sha256'), ('dlq.bin', 'change_dlq_records', 'change_dlq_sha256')):
                if len(d[k]) < m[c] or sha(b''.join(d[k][:m[c]])) != m[h]: raise No('CARD-E-PREDECESSOR')
    elif 'sp.a' in d or 'sp.b' in d: raise No('NC-E-SAVEPOINT-INVALID')
    if not ok: return None
    if len(ok) == 2 and ok[0]['epoch'] == ok[1]['epoch']: raise No('NC-E-INVARIANT')
    im = max(ok, key=lambda i: i['epoch']); r = s[im['off'] - 1]
    if not is_cp(r) or U(r, 0, 8) != im['epoch']: raise No('NC-E-INPUT-MISMATCH')
    if len(d['egress.bin']) < im['eg'] or len(d['dlq.bin']) < im['dl']: raise No('NC-E-SINK-SHORT')
    return im
def offered(first, version):
    im = checks(first); m = read(first['ingress.manifest'])
    if m['format'] == 2: raise No('CARD-E-PREDECESSOR')
    if (m['rules_version'], version) not in PAIRS: raise No('CARD-E-VERSION')
    if im is None: raise No('CARD-E-PREDECESSOR')
    if version == 6 and not closed(im, m['accounts']): raise No('CARD-E-PREDECESSOR')
    return dict(E=im['epoch'], n=im['off'], sha=sha(b''.join(first['ingress.bin'][:im['off']])), im=im, eg=first['egress.bin'][:im['eg']], dl=first['dlq.bin'][:im['dl']])
def successor(own, fm, c, **over):
    v = dict(zip(TEN, (dict(fm)['rules_version'], dict(fm)['identity'], c['E'], c['n'], c['sha'], c['im']['root'], len(c['eg']), sha(b''.join(c['eg'])), len(c['dl']), sha(b''.join(c['dl']))))); v.update(over)
    return seal([('format', 2)] + own[1:-1] + [(k, v[k]) for k in TEN])
def succeed(first, version, stream2, **over):
    c = offered(first, version); own = ordinary(version, stream2, **over); man = successor(own, first['ingress.manifest'], c)
    d = {'ingress.bin': stream2, 'first.manifest': first['ingress.manifest'], 'sp.a': c['im'], 'egress.bin': list(c['eg']), 'dlq.bin': list(c['dl'])}
    checks(d, manifest=man); d['ingress.manifest'] = man; return d
def stream(Rp=P0, late=False, cut=None, noTICK=False):
    p = Params(**{**P0, 'RUN_TAG': 1}); an = NEVER if late else 0
    def rq(n, t, x, ans=0): return [auth_decide(p, 0, n, t, x, answer=ans, merchant=77, mcc=5411), auth_record(p, 0, n, t, x, answer=ans, merchant=77, mcc=5411)]
    s = [account_open(p, 0, at(-1), 100000, 15)] + [tick(at(h)) for h in range(9)] + rq(0, at(8, 30), 100) + [tick(at(9)), checkpoint(at(9), 1)] + rq(1, at(9, 30), 15000)
    s += ([] if cut == 'window' else [tick(at(10))]) + [checkpoint(at(10), 2)] + rq(3, at(10, 30), 20000, an) + ([checkpoint(at(10, 45), 3)] if noTICK else [])
    s += [tick(at(11))] + ([] if noTICK else [checkpoint(at(11), 3)]) + rq(4, at(11, 30), 500, an) + [tick(at(12)), checkpoint(at(12), 4)]
    return s + [eos(at(12))]
def first_dir(R, s, stop):
    man = ordinary(R, s); d = {'ingress.manifest': man, 'ingress.bin': s}
    if stop == 0: return d
    ims, m = run(man, s, stop); d['egress.bin'], d['dlq.bin'] = list(m.egress), list(m.dead)
    d['sp.a'] = ims[-1]
    if len(ims) > 1: d['sp.b'] = ims[-2]
    return d
def start(d, **k):
    try: im = checks(d, **k); return 'resumes at %s' % (im['epoch'] if im else 0)
    except No as e: return str(e)
def tryit(f):
    try: f(); return 'written'
    except No as e: return str(e)
def edit(lines, again=True, **over): b = [(k, over.get(k, v)) for k, v in lines]; return seal(b) if again else b[:-1] + [lines[-1]]
if __name__ == '__main__':
    bad = 0; count = 0
    def eq(what, got, want):
        global bad, count; count += 1; bad += got != want; print(('  ' if got == want else '!!'), what, '|', got, '' if got == want else f'| the text: {want}')
    s1, s2 = stream(), stream(late=True); F = first_dir(5, s1, 2); D = succeed(F, 6, s2); m = dict(D['ingress.manifest'])
    print('J28'); bytesum = len(b''.join(s2))
    for k, w in dict(format=2, rules_version=6, ingress_bytes=3456, predecessor_rules_version=5, change_epoch=2, change_records=18, change_egress_records=2, change_dlq_records=0, change_dlq_sha256='e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855').items(): eq(k, m[k], w)
    second, _ = run(D['ingress.manifest'], s2, resume=D['sp.a'], before=(D['egress.bin'], D['dlq.bin'])); sm = _
    full = {**D, 'egress.bin': list(sm.egress), 'dlq.bin': list(sm.dead)}
    on1, m1 = run(F['ingress.manifest'], s1); flip = lambda b, i=0: bytes([b[i] ^ 1]) + b[1:] if i == 0 else b[:i] + bytes([b[i] ^ 1]) + b[i + 1:]
    M = D['ingress.manifest']; fm = F['ingress.manifest']; X = 'CARD-E-PREDECESSOR'; FO = 'CARD-E-IMAGE-FOREIGN'
    print('J29'); eq('nothing', start(D), 'resumes at 2')
    eq('epoch 4 of the second part in place of E', start({**full, 'sp.a': second[1]}), 'resumes at 4'); eq('epoch 3 beside E', start({**full, 'sp.b': second[0]}), 'resumes at 3')
    eq('first.manifest gone', start({k: v for k, v in D.items() if k != 'first.manifest'}), 'NC-E-INPUT-MISSING')
    eq('a line, identity not', start({**D, 'ingress.manifest': edit(M, False, change_epoch=3)}), 'CARD-E-MANIFEST'); eq('a line of first, identity not', start({**D, 'first.manifest': edit(fm, False, hold_days=8)}), 'CARD-E-MANIFEST')
    eq('first manifest of another run', start({**D, 'first.manifest': edit(fm, hold_days=8)}), X)
    for what, over, want in (('predecessor version 4', dict(predecessor_rules_version=4), X), ('hold_days 8', dict(hold_days=8), X), ('change_epoch 3', dict(change_epoch=3), X), ('root of another table', dict(change_state_root='0' * 64), FO), ('format 1', dict(format=1), 'CARD-E-MANIFEST')):
        eq(what, start({**D, 'ingress.manifest': edit(M, **over)}), want)
    eq('format 2 without the ten', start({**D, 'ingress.manifest': seal([x for x in M if x[0] not in TEN])}), 'CARD-E-MANIFEST')
    s3 = [s2[0][:60] + bytes([s2[0][60] ^ 1]) + s2[0][61:]] + s2[1:]
    eq('a byte of ingress', start({**D, 'ingress.bin': s3}), 'CARD-E-INGRESS-MISMATCH'); eq('the same, hashes again', start({**D, 'ingress.bin': s3, 'ingress.manifest': edit(M, ingress_sha256=sha(b''.join(s3)))}), X)
    eq('a byte of egress', start({**D, 'egress.bin': [flip(D['egress.bin'][0], 60)] + D['egress.bin'][1:]}), X); eq('no image', start({k: v for k, v in D.items() if k != 'sp.a'}), X)
    im = D['sp.a']; bent = flip(im['table'], 64 + 9); eq('a byte of the image', start({**D, 'sp.a': {**im, 'table': bent, 'valid': False}}), 'NC-E-SAVEPOINT-INVALID')
    b2 = {**im, 'table': bent, 'root': sha(bent)}; eq('root again', start({**D, 'sp.a': b2}), FO); eq('and the manifest', start({**D, 'sp.a': b2, 'ingress.manifest': edit(M, change_state_root=sha(bent))}), 'resumes at 2')
    eq('epoch 1 of the first run beside E', start({**D, 'sp.b': on1[0]}), FO); eq('epoch 3 of the first run in place of E', start({**D, 'egress.bin': list(m1.egress), 'sp.a': on1[2]}), FO)
    n1, n2 = stream(noTICK=True), stream(noTICK=True, late=True); NF = first_dir(5, n1, 2); c = offered(NF, 6); nm = successor(ordinary(6, n2), NF['ingress.manifest'], c)
    ND = {'ingress.bin': n2, 'ingress.manifest': nm, 'first.manifest': NF['ingress.manifest'], 'sp.a': c['im'], 'egress.bin': c['eg'], 'dlq.bin': c['dl']}
    eq('CHECKPOINT 3 before the next TICK', start(ND), X); on, mm = run(NF['ingress.manifest'], n1); eq('with the image of epoch 3 of the first run', start({**ND, 'sp.a': on[2], 'egress.bin': list(mm.egress)}), X)
    w1, w2 = stream(cut='window'), stream(cut='window', late=True); WF = first_dir(5, w1, 2); wi = WF['sp.a']; wc = dict(E=2, n=wi['off'], sha=sha(b''.join(w1[:wi['off']])), im=wi, eg=WF['egress.bin'], dl=WF['dlq.bin'])
    WD = {'ingress.bin': w2, 'ingress.manifest': successor(ordinary(6, w2), WF['ingress.manifest'], wc), 'first.manifest': WF['ingress.manifest'], 'sp.a': wi, 'egress.bin': wc['eg'], 'dlq.bin': wc['dl']}
    eq('a first run stopped inside a window', start(WD), X); eq('--apply-rules 5', start(D, apply_version=5), 'CARD-E-VERSION'); eq('epoch 3 of the second part in the first directory', start({**F, 'sp.a': second[0], 'egress.bin': list(sm.egress)}), FO)
    print('J30'); F4 = first_dir(4, s1, 2)
    eq('5 at 2; 6', tryit(lambda: succeed(F, 6, s2)), 'written'); eq('4 at 2; 5', tryit(lambda: succeed(F4, 5, s1)), 'written'); eq('4 inside a window; 5', tryit(lambda: succeed(first_dir(4, w1, 2), 5, w1)), 'written')
    eq('5 inside a window; 6', tryit(lambda: succeed(WF, 6, w2)), X); eq('4; 6', tryit(lambda: succeed(F4, 6, s2)), 'CARD-E-VERSION'); eq('5; 4', tryit(lambda: succeed(F, 4, s1)), 'CARD-E-VERSION'); eq('5; 5', tryit(lambda: succeed(F, 5, s1)), 'CARD-E-VERSION')
    eq('5, no savepoint', tryit(lambda: succeed(first_dir(5, s1, 0), 6, s2)), X); eq('5, finished', tryit(lambda: succeed(first_dir(5, s1, 4), 6, s1)), X)
    eq('no TICK before CHECKPOINT 3', tryit(lambda: succeed(NF, 6, n2)), X); eq('another record before E', tryit(lambda: succeed(F, 6, s3)), X); eq('a second directory', tryit(lambda: succeed(D, 6, s2)), X)
    print('Beyond the examples: each of the ten lines changed, the identity computed again')
    for k, v in (('predecessor_identity', '1' * 64), ('change_epoch', 1), ('change_records', 17), ('change_records', 19), ('change_records', 10 ** 6), ('change_sha256', '0' * 64), ('change_egress_records', 3), ('change_egress_records', 1), ('change_egress_sha256', '0' * 64), ('change_dlq_records', 1), ('change_dlq_sha256', '0' * 64)): print('  ', k, str(v)[:8], '|', start({**D, 'ingress.manifest': edit(M, **{k: v})}))
    for n in (0, 1):
        low = edit(M, change_egress_records=n, change_egress_sha256=sha(b''.join(D['egress.bin'][:n]))); print(f'   change_egress_records {n} with the hash of {n} records |', start({**D, 'ingress.manifest': low}), '| with the counts in the image check |', start({**D, 'ingress.manifest': low, 'strict': 1}))
    print('   header of E counts 1 egress record less, header sum again, manifest untouched |', start({**D, 'sp.a': {**im, 'eg': 1}}), '| with the counts in the image check |', start({**D, 'sp.a': {**im, 'eg': 1}, 'strict': 1}))
    for i, k in enumerate(TEN): 
        a = start({**D, 'ingress.manifest': seal([x for x in M if x[0] != k])}); j = [x[0] for x in M].index(k); b = start({**D, 'ingress.manifest': seal(M[:j] + [M[j]] + M[j:])}); print('  ', k, 'missing |', a, '| twice |', b)
    z = Model(5, Params(**{**P0, 'RUN_TAG': 1})); print(count, 'rows of J28 to J30,', bad, 'differ')
