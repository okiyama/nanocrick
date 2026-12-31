"""Run directories of a changed year in memory: what `card-year succeed` writes, and what a start says to a directory that somebody
has altered (engine-design.md section 5.8).  A directory is a dict of names and bytes; an image is a header of named fields and the
bytes of the slots, with the root that the engine computes.  The runs are those of the model that `make` builds from parameters by
name, model A where none is given; the checks of the directories exist once, here.

first(records) and second(directory, records) make good ones, start(directory) gives the epoch it goes on from or a code name, and
CASES alters a good one.  The rows of the examples J29 and J30 name the cases."""
import hashlib
import os
import sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import change_a as A
from change_a import CHECKPOINT, DECIDE, END, LIMIT, NEVER, OPENACC, RECORD, TICK, u

H = 3_600 * 10**9
COMMON = dict(accounts='A', start_day='START_DAY', days='DAYS', approvals_per_account='N', issuers='I', late_fee_first='LATE_FEE_FIRST',
              late_fee_repeat='LATE_FEE_REPEAT', hold_days='HOLD_DAYS')
ADDED = {6: dict(standin_timer_ms='STANDIN_TIMER_MS', standin_max_amount='STANDIN_MAX_AMOUNT', standin_day_sum='STANDIN_DAY_SUM',
                 standin_day_count='STANDIN_DAY_COUNT')}
BLOCK = ('predecessor_rules_version', 'predecessor_identity', 'change_epoch', 'change_records', 'change_sha256', 'change_state_root',
         'change_egress_records', 'change_egress_sha256', 'change_dlq_records', 'change_dlq_sha256')
sha = lambda b: hashlib.sha256(b).hexdigest()


class Refusal(Exception):
    pass


def root(slots):
    leaves = [hashlib.sha256(b'\0' + slots[i:i + 65_536]).digest() for i in range(0, len(slots), 65_536)]
    return hashlib.sha256(b'\1' + b''.join(leaves)).hexdigest()


# -- manifests -------------------------------------------------------------------------------------------------------------
def write(lines):
    body = ''.join('%s = %s\n' % l for l in lines)
    return body + 'identity = %s\n' % sha(body.encode())


def tag(text):
    return int.from_bytes(bytes.fromhex(sha(text[:text.rindex('identity')].encode()))[:8], 'little') or 1


def ordinary(par, recs, form=1, block=()):
    R, data = par['R'], b''.join(recs)
    lines = [('format', form), ('rules_version', R)] + [(k, par[v]) for k, v in COMMON.items()]
    lines += [(k, par[v]) for r in ADDED if r <= R for k, v in ADDED[r].items()]
    return write(lines + [('ingress_bytes', len(data)), ('ingress_sha256', sha(data)), *block])


def read(text):
    """The lines of a manifest, or a refusal: the hash first, then the form."""
    at = text.rfind('identity = ')
    if at < 0 or text[at:] != 'identity = %s\n' % sha(text[:at].encode()):
        raise Refusal('CARD-E-MANIFEST')
    names = [l.split(' = ')[0] for l in text.splitlines()]
    m = dict(l.split(' = ') for l in text.splitlines())
    want = ['format', 'rules_version', *COMMON, *(k for r in ADDED if m.get('rules_version', '0') >= str(r) for k in ADDED[r]), 'ingress_bytes',
            'ingress_sha256', *(BLOCK if m.get('format') == '2' else ()), 'identity']
    if m.get('format') not in ('1', '2') or names != want:
        raise Refusal('CARD-E-MANIFEST')
    return m


def parameters(m, t):
    R = int(m['rules_version'])
    return {**{v: int(m[k]) for k, v in {**COMMON, **ADDED.get(R, {})}.items()}, 'R': R, 'RUN_TAG': t}


# -- runs ------------------------------------------------------------------------------------------------------------------
new = lambda par: A.Model(**par)


def played(model, recs, stop=None, begin=0):
    """Images by epoch, and the outputs."""
    images = {}
    for i, r in enumerate(recs[begin:], begin):
        dead = len(model.dlq)
        model.push(r)
        if r[22] == 0xFF and len(model.dlq) == dead:
            t, e = model.table() if hasattr(model, 'table') else bytes(model.t), u(r, 0, 8)
            images[e] = dict(epoch=e, offset=i + 1, egress=len(model.egress), dlq=len(model.dlq), root=root(t), slots=t)
            if e == stop:
                break
    return images, b''.join(model.egress), b''.join(model.dlq)


def first(par, recs, stop=None, make=new):
    """The directory of the first run, stopped at an epoch, with its newest image, and all its images."""
    text = ordinary(par, recs)
    images, eg, dl = played(make({**par, 'RUN_TAG': tag(text)}), recs, stop)
    return {'ingress.bin': b''.join(recs), 'ingress.manifest': text, 'sp.a': images[max(images)], 'egress.bin': eg, 'dlq.bin': dl,
            'epochs.tsv': 'format 1\nlife\t0\t0\t0\n'}, images               # its epoch lines are left out: no check here reads them


def split(data):
    return [data[i:i + 128] for i in range(0, len(data), 128)]


def stretch(recs, E):
    """Whether an accepted TICK stands between the CHECKPOINT of E and the next accepted one, and there is a next one."""
    at = next((i for i, r in enumerate(recs) if r[22] == 0xFF and u(r, 0, 8) == E), None)
    if at is None:
        return False
    for i, r in enumerate(recs[at + 1:]):
        if r[22] == 0xFC:
            return any(q[22] == 0xFF and u(q, 0, 8) > E for q in recs[at + 1 + i:])
        if r[22] == 0xFE or r[22] == 0xFF and u(r, 0, 8) > E:
            return False
    return False


def closed(slots, A_):
    return all(slots[64 * h + 2:64 * h + 4] == slots[64 * h + 4:64 * h + 6] for h in range(1, A_ + 1))


def succeed(d1, R, recs, extra, epoch=None):
    """What `card-year succeed` writes, or a refusal."""
    m = read(d1['ingress.manifest'])
    if 'epochs.tsv' not in d1 or '\napplied\t' in d1['epochs.tsv'] or m['format'] != '1':    # SWITCH-093, PROOF-1445
        raise Refusal('CARD-E-PREDECESSOR')
    if (int(m['rules_version']), R) not in A.PAIRS:
        raise Refusal('CARD-E-VERSION')
    im = d1.get('sp.a')
    if im is None:
        raise Refusal('CARD-E-PREDECESSOR')
    if not any(im['slots'][:8]):
        raise Refusal('CARD-E-IMAGE-UNTAGGED')
    old, k = split(d1['ingress.bin']), im['offset']
    if recs[:k] != old[:k] or not stretch(recs, im['epoch']) or R == 6 and not closed(im['slots'], int(m['accounts'])):
        raise Refusal('CARD-E-PREDECESSOR')
    par = {**parameters(m, 1), 'R': R, **extra}
    eg, dl = d1['egress.bin'][:128 * im['egress']], d1['dlq.bin'][:128 * im['dlq']]
    block = list(zip(BLOCK, (m['rules_version'], m['identity'], im['epoch'], k, sha(b''.join(recs[:k])), im['root'], im['egress'], sha(eg), im['dlq'], sha(dl))))
    return {'ingress.bin': b''.join(recs), 'first.manifest': d1['ingress.manifest'], 'sp.a': im, 'egress.bin': eg, 'dlq.bin': dl,
            'ingress.manifest': ordinary(par, recs, 2, block)}


def start(d, apply=None):
    """The epoch that a start goes on from, 0 for a run from the first record, or a refusal: the order of the steps of 5.4 and 5.8."""
    text = d['ingress.manifest']
    m = read(text)
    two = m['format'] == '2'
    if two and 'first.manifest' not in d:
        raise Refusal('NC-E-INPUT-MISSING')
    own, E = tag(text), None
    if two:
        f = read(d['first.manifest'])
        E, R0, R = int(m['change_epoch']), int(f['rules_version']), int(m['rules_version'])
        if (f['format'] != '1' or f['identity'] != m['predecessor_identity'] or f['rules_version'] != m['predecessor_rules_version'] or (R0, R) not in A.PAIRS
                or any(f[k] != m[k] for k in COMMON) or tag(d['first.manifest']) == own):
            raise Refusal('CARD-E-PREDECESSOR')
    if apply is not None and apply != int(m['rules_version']) and (two or (apply, int(m['rules_version'])) != (4, 5)):
        raise Refusal('CARD-E-VERSION')
    data = d['ingress.bin']
    if len(data) != int(m['ingress_bytes']) or sha(data) != m['ingress_sha256']:
        raise Refusal('CARD-E-INGRESS-MISMATCH')
    recs = split(data)
    if [r[22] for r in recs[-2:]] != [0xFF, 0xFE]:
        raise Refusal('CARD-E-STREAM-END')
    if two:
        k = int(m['change_records'])
        if not 0 < k <= len(recs) or sha(data[:128 * k]) != m['change_sha256'] or recs[k - 1][22] != 0xFF or u(recs[k - 1], 0, 8) != E or not stretch(recs, E):
            raise Refusal('CARD-E-PREDECESSOR')
    files = [d[n] for n in ('sp.a', 'sp.b') if n in d]
    good = [im for im in files if im['root'] == root(im['slots'])]
    for im in good:
        k, t = im['offset'], int.from_bytes(im['slots'][:8], 'little')
        there = 0 < k <= len(recs) and recs[k - 1][22] == 0xFF and u(recs[k - 1], 0, 8) == im['epoch']
        if two and im['epoch'] <= E:
            mine = (im['epoch'] == E and im['root'] == m['change_state_root'] and t == tag(d['first.manifest'])
                    and [k, im['egress'], im['dlq']] == [int(m['change_%s' % n]) for n in ('records', 'egress_records', 'dlq_records')])
            if there and mine and R == 6 and not closed(im['slots'], int(m['accounts'])):
                raise Refusal('CARD-E-PREDECESSOR')
        else:
            mine = t == own
        if not there or not mine:
            raise Refusal('CARD-E-IMAGE-FOREIGN' if t else 'CARD-E-IMAGE-UNTAGGED')
    if two and not files:
        raise Refusal('CARD-E-PREDECESSOR')
    if good and not ('egress.bin' in d and 'dlq.bin' in d):
        raise Refusal('CARD-E-SINK-MISSING')
    if two and good and any(sha(d[n + '.bin'][:128 * int(m['change_%s_records' % n])]) != m['change_%s_sha256' % n] for n in ('egress', 'dlq')):
        raise Refusal('CARD-E-PREDECESSOR')
    if files and not good:
        raise Refusal('NC-E-SAVEPOINT-INVALID')
    return max((im['epoch'] for im in good), default=0)


def finish(d, make=new):
    """Runs the second part from the newest image: images by epoch, egress, dead letters."""
    m = read(d['ingress.manifest'])
    f = read(d['first.manifest'])
    par = {**parameters(m, tag(d['ingress.manifest'])), 'PRIOR_R': int(f['rules_version']), 'PRIOR_TAG': tag(d['first.manifest']), 'CHANGE_EPOCH': int(m['change_epoch'])}
    im = d['sp.a']
    x = make(par)
    x.load(im['slots'], im['epoch'])
    x.egress, x.dlq = split(d['egress.bin']), split(d['dlq.bin'])
    return played(x, split(d['ingress.bin']), begin=im['offset']), par


# -- the good pair of directories and what is done to it ---------------------------------------------------------------------
PAR = dict(A=2, START_DAY=21_184, DAYS=31, N=20, I=4, R=5, LATE_FEE_FIRST=3_000, LATE_FEE_REPEAT=4_100, HOLD_DAYS=7)
STANDIN = dict(STANDIN_TIMER_MS=2_000, STANDIN_MAX_AMOUNT=20_000, STANDIN_DAY_SUM=50_000, STANDIN_DAY_COUNT=5)


def streams(gap=False, inside=False, last=4):
    """(first, second): CHECKPOINT 1 at 09:00, 2 at 10:00, 3 at 11:00, 4 at 12:00.  gap: CHECKPOINT 3 stands before the TICK of 11:00.
    inside: CHECKPOINT 2 stands inside a window.  last: the number of the last CHECKPOINT."""
    g = A.Model(**PAR)
    t, app = lambda h, mi=0: g.START_NS + (h * 60 + mi) * 60 * 10**9, lambda n: g.P0 + n
    both = lambda n, x, at, ms: [DECIDE(1, app(n), x, at, answer_ms=ms), RECORD(1, app(n), x, at, answer_ms=ms)]
    head = [OPENACC(1, 100_000, 15, t(-1))] + [TICK(t(h)) for h in range(9)] + both(0, 100, t(8, 30), 0) + [TICK(t(9)), CHECKPOINT(1, t(9))]
    head += both(1, 15_000, t(9, 30), 0) + [TICK(t(10))] + (both(2, 100, t(10, 10), 0) if inside else []) + [CHECKPOINT(2, t(10))]

    def tail(ms):
        rest = both(3, 20_000, t(10, 30), ms) + ([CHECKPOINT(3, t(11)), TICK(t(11))] if gap else [TICK(t(11)), CHECKPOINT(3, t(11))])
        return rest + both(4, 500, t(11, 30), ms) + [TICK(t(12)), CHECKPOINT(last, t(12)), END()]
    return head + tail(0), head + tail(NEVER)


def again(d, **change):
    """A manifest with lines changed and the identity computed again."""
    lines = [tuple(l.split(' = ')) for l in d['ingress.manifest'].splitlines()[:-1]]
    return {**d, 'ingress.manifest': write([(k, change.get(k, v)) for k, v in lines])}


def good(make=new):
    old, later = streams()
    d1, _ = first(PAR, old, 2, make)
    return old, later, d1, succeed(d1, 6, later, STANDIN)


def flip(b, i):
    return b[:i] + bytes([b[i] ^ 1]) + b[i + 1:]


def cases(make=new):
    """{name of the row: what a start says}: an epoch or a code name."""
    old, _, d1, d2 = good(make)
    _, images = first(PAR, old, make=make)                             # the first run, had it gone on
    (seconds, eg, _), _ = finish(d2, make)
    other, _ = first({**PAR, 'HOLD_DAYS': 8}, old, 2, make)
    wrong = dict(d2['sp.a'], slots=flip(d2['sp.a']['slots'], 64 + 24))
    wrong['root'] = root(wrong['slots'])
    data = flip(d2['ingress.bin'], 24)
    gold, gnew = streams(gap=True)
    g1, gimages = first(PAR, gold, 3, make)
    g1 = {**g1, 'sp.a': gimages[2]}
    keep = globals()['stretch']
    globals()['stretch'] = lambda *_: True                  # a command that does not look for the TICK
    try:
        g2 = succeed(g1, 6, gnew, STANDIN)
    finally:
        globals()['stretch'] = keep
    wold, wnew = streams(inside=True)
    w1, _ = first(PAR, wold, 2, make)
    globals()['closed'], shut = (lambda *_: True), globals()['closed']
    try:
        w2 = succeed(w1, 6, wnew, STANDIN)
    finally:
        globals()['closed'] = shut
    none = [r for i, r in enumerate(streams(last=2)[1]) if not (r[22] == 0xFF and u(r, 0, 8) == 3)]    # behind E one CHECKPOINT, numbered 2 again
    globals()['stretch'] = lambda *_: True
    try:
        n2 = succeed(d1, 6, none, STANDIN)
    finally:
        globals()['stretch'] = keep
    text, short = d2['ingress.manifest'], sha(d2['egress.bin'][:128])
    lines = [tuple(l.split(' = ')) for l in text.splitlines()[:-1]]
    without = lambda d, *names: {k: v for k, v in d.items() if k not in names}
    return {
        'nothing': (d2,),
        'the image of epoch 4 of the second part in place of that of `E`': ({**d2, 'sp.a': seconds[4], 'egress.bin': eg},),
        'the image of epoch 3 of the second part beside that of `E`': ({**d2, 'sp.b': seconds[3], 'egress.bin': eg},),
        '`first.manifest` is gone': (without(d2, 'first.manifest'),),
        'a line of `ingress.manifest` changed, the identity not': ({**d2, 'ingress.manifest': text.replace('change_epoch = 2', 'change_epoch = 3')},),
        'a line of `first.manifest` changed, the identity not': ({**d2, 'first.manifest': d2['first.manifest'].replace('hold_days = 7', 'hold_days = 8')},),
        'the manifest of another first run, with `hold_days = 8`, as `first.manifest`': ({**d2, 'first.manifest': other['ingress.manifest']},),
        '`predecessor_rules_version = 4`, the identity computed again': (again(d2, predecessor_rules_version=4),),
        '`hold_days = 8`, the identity computed again': (again(d2, hold_days=8),),
        '`change_epoch = 3`, the identity computed again': (again(d2, change_epoch=3),),
        '`change_state_root` of another table, the identity computed again': (again(d2, change_state_root=images[1]['root']),),
        '`issuers = 5`, the identity computed again': (again(d2, issuers=5),),
        '`change_dlq_sha256` of another text, the identity computed again': (again(d2, change_dlq_sha256=sha(b'x')),),
        '`change_egress_records = 1` with the hash of that one record, the identity computed again': (again(d2, change_egress_records=1, change_egress_sha256=short),),
        '`format = 1`, the identity computed again': (again(d2, format=1),),
        '`format = 2` without the ten lines': ({**d2, 'ingress.manifest': write([l for l in lines if l[0] not in BLOCK])},),
        'a byte of the first record of `ingress.bin`': ({**d2, 'ingress.bin': data},),
        'the same byte, `ingress_sha256` and the identity computed again': (again({**d2, 'ingress.bin': data}, ingress_sha256=sha(data)),),
        'a byte of the first record of `egress.bin`': ({**d2, 'egress.bin': flip(d2['egress.bin'], 24)},),
        'no image': (without(d2, 'sp.a'),),
        'a byte of the image, its root not computed again': ({**d2, 'sp.a': dict(d2['sp.a'], slots=wrong['slots'])},),
        'a byte of the image, its root computed again': ({**d2, 'sp.a': wrong},),
        'the same, `change_state_root` and the identity computed again': (again({**d2, 'sp.a': wrong}, change_state_root=wrong['root']),),
        'the count of egress in the header of the image one lower, the header\'s checksum computed again': ({**d2, 'sp.a': dict(d2['sp.a'], egress=1)},),
        'the count of dead letters there one higher, the same': ({**d2, 'sp.a': dict(d2['sp.a'], dlq=1)},),
        'the image of epoch 1 of the first run beside that of `E`': ({**d2, 'sp.b': images[1]},),
        'the image of epoch 3 of the first run, had it gone on, in place of that of `E`': ({**d2, 'sp.a': images[3]},),
        'a stream whose CHECKPOINT 3 stands before the next TICK, every line made for it': (g2,),
        'the same, with the image of epoch 3 of the first run, which has the tag of the first part': ({**g2, 'sp.a': gimages[3]},),
        'a stream with one CHECKPOINT after that of `E`, which has the number 2 again, every line made for it': (n2,),
        'a first run stopped inside a window, every line made for it': (w2,),
        '`--apply-rules 5`': (d2, 5),
        'the image of epoch 3 of the second part in the directory of the first run': ({**d1, 'sp.a': seconds[3]},),
    }


def said(f, *a):
    try:
        got = f(*a)
        return got if isinstance(got, int) else 'written'
    except Refusal as e:
        return str(e)


def commands(make=new):
    """{name of the row: what `succeed` says}."""
    old, later, d1, d2 = good(make)
    gold, gnew = streams(gap=True)
    wold, wnew = streams(inside=True)
    four = {**PAR, 'R': 4}
    soon = [old[0], CHECKPOINT(1, u(old[1], 8, 8))] + [r for r in old[1:] if r[22] != 0xFF or u(r, 0, 8) > 1]
    lim = later[:1] + [LIMIT(1, 2, u(later[0], 8, 8))] + later[1:]
    s = lambda d, R, recs, extra=STANDIN: said(succeed, d, R, recs, extra)
    return {
        'version 5, stopped at epoch 2; version 6': s(d1, 6, later),
        'version 4, stopped at epoch 2; version 5': s(first(four, old, 2, make)[0], 5, old, {}),
        'version 4, stopped inside a window; version 5': s(first(four, wold, 2, make)[0], 5, wold, {}),
        'version 5, stopped inside a window; version 6': s(first(PAR, wold, 2, make)[0], 6, wnew),
        'version 4; version 6': s(first(four, old, 2, make)[0], 6, later),
        'version 5; version 4': s(d1, 4, old, {}),
        'version 5; version 5': s(d1, 5, old, {}),
        'version 5, stopped before the first TICK; version 6': s(first(PAR, soon, 1, make)[0], 6, soon),
        'version 5, no savepoint yet; version 6': s({k: v for k, v in d1.items() if k != 'sp.a'}, 6, later),
        'version 5, finished; version 6': s(first(PAR, old, make=make)[0], 6, later),
        'version 5, stopped at epoch 2, a new stream without a TICK before CHECKPOINT 3; version 6': s(first(PAR, gold, 2, make)[0], 6, gnew),
        'version 5, stopped at epoch 2, a new stream with another record before `E`; version 6': s(d1, 6, lim),
        'the second directory of a changed year; version 6': s({**d2, 'epochs.tsv': d1['epochs.tsv']}, 6, later),
        'version 5, stopped at epoch 2, its `epochs.tsv` with a line `applied 0 4`; version 6': s({**d1, 'epochs.tsv': d1['epochs.tsv'] + 'applied\t0\t4\n'}, 6, later),
        'version 5, stopped at epoch 2, without an `epochs.tsv`; version 6': s({k: v for k, v in d1.items() if k != 'epochs.tsv'}, 6, later),
    }


def after():
    """The images of the second part and the outputs are those of a run that knows both parts; the tags differ.  -> number of checks"""
    _, later, d1, d2 = good()
    (images, eg, dl), par = finish(d2)
    whole, geg, gdl = played(new(par), later)
    assert {k: v['root'] for k, v in images.items()} == {k: v['root'] for k, v in whole.items() if k > 2} and (eg, dl) == (geg, gdl)
    assert whole[2]['root'] == d1['sp.a']['root'] and par['PRIOR_TAG'] != par['RUN_TAG']
    assert all(int.from_bytes(i['slots'][:8], 'little') == par['RUN_TAG'] for i in images.values())
    return 4


if __name__ == '__main__':
    after()
    for name, args in cases().items():
        print(said(start, *args), '|', name)
    print()
    for name, got in commands().items():
        print(got, '|', name)
