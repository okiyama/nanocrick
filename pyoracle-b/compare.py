"""compare.py RUN_DIR OUT_DIR: used by compare.sh. Names the first difference of each file by the rules' layout."""
import glob
import os
import re
import sys

import oracle as o

KINDS = {'WORLD': o.WORLD, 'AUTH': o.AUTH, 'LEDGER': o.LEDGER, 'STATEMENT': o.STATEMENT, 'APPROVAL': o.APPROVAL}
PAYLOADS = {1: o.P_OPEN, 2: o.P_LEG, 3: o.P_LEG, 4: o.P_LEG, 5: o.P_PAY}


def first(a, b):
    if a == b:
        return None
    lo, hi = 0, min(len(a), len(b))
    if a[:hi] == b[:hi]:
        return hi
    while hi - lo > 1:
        mid = (lo + hi) // 2
        if a[lo:mid] == b[lo:mid]:
            lo = mid
        else:
            hi = mid
    return lo


def field_at(table, k):
    for name, (off, width, signed) in table.items():
        if off <= k < off + width:
            return name, (off, width, signed)
    return 'reserved', (k, 1, False)


def account(m, slot):
    kind = m.kind_of(slot)
    if kind == 'WORLD':
        return kind
    if kind == 'STATEMENT':
        return 'STATEMENT account %d cycle %d' % divmod(slot - m.statement0, m.C)
    if kind == 'APPROVAL':
        return 'APPROVAL account %d number %d' % divmod(slot - m.approval0, m.N)
    return f'{kind} account {slot - (m.auth0 if kind == "AUTH" else m.ledger0)}'


def image(m, name, theirs, mine):
    at = first(theirs, mine)
    if at is None:
        print(f'{name}: EQUAL ({len(mine)} bytes)')
        return 0
    region = m.slot_count * 64
    if len(theirs) != len(mine):
        print(f'{name}: DIFFERENT lengths, pipeline {len(theirs)}, model {len(mine)}')
    ta, tb = theirs[4096:4096 + region], mine[4096:4096 + region]
    slots = [s for s in range(m.slot_count) if ta[s * 64:s * 64 + 64] != tb[s * 64:s * 64 + 64]] if ta != tb else []
    if at < 4096 and not slots:
        f, spec = field_at(o.HEADER, at)
        print(f'{name}: DIFFERENT only outside the slots, byte {at}, header field {f}')
        return 1
    if not slots:
        print(f'{name}: DIFFERENT outside the slots, byte {at}')
        return 1
    s = slots[0]
    k = first(ta[s * 64:s * 64 + 64], tb[s * 64:s * 64 + 64])
    f, spec = field_at(KINDS[m.kind_of(s)], k)
    print(f'{name}: DIFFERENT at byte {4096 + s * 64 + k}, slot {s} ({account(m, s)}), field {f} at {spec[0]}: '
          f'pipeline {o.rd(ta, s * 64, spec)}, model {o.rd(tb, s * 64, spec)}; {len(slots)} slots differ: {slots[:8]}')
    return 1


def sink(name, theirs, mine, sources):
    at = first(theirs, mine)
    if at is None:
        print(f'{name}: EQUAL ({len(mine) // 128} records)')
        return 0
    r, k = divmod(at, 128)
    f, _ = field_at(o.RECORD, k)
    if k >= 64 and mine[r * 128 + 20:r * 128 + 21]:
        f, _ = field_at(PAYLOADS.get(mine[r * 128 + 20], {}), k)
    print(f'{name}: DIFFERENT at byte {at}, record {r}, field {f}; pipeline {len(theirs) // 128} records, '
          f'model {len(mine) // 128}; model took record {r} from ingress {sources.get(r)}')
    print('  pipeline', theirs[r * 128:r * 128 + 128].hex())
    print('  model   ', mine[r * 128:r * 128 + 128].hex())
    return 1


def main():
    run, out = sys.argv[1:]
    params, _ = o.read_manifest(run)
    m = o.Model(**params)
    read = lambda *p: open(os.path.join(*p), 'rb').read()
    bad = 0
    sources = {'egress': {}, 'dlq': {}}
    for line in open(os.path.join(out, 'sources.tsv')):
        s, r, i = line.split()
        sources[s][int(r)] = int(i)
    for s in ('egress', 'dlq'):
        bad += sink(f'{s}.bin', read(run, f'{s}.bin'), read(out, f'{s}.bin'), sources[s])
    mine = sorted(int(re.search(r'export-(\d+)\.bin$', p)[1]) for p in glob.glob(os.path.join(out, 'export-*.bin')))
    equal = compared = 0
    pair = {}
    for p in ('export.bin', 'sp.a', 'sp.b'):
        if os.path.exists(os.path.join(run, p)):
            with open(os.path.join(run, p), 'rb') as f:
                pair.setdefault(o.rd(f.read(128), 0, o.HEADER['epoch_id']), p)
    for e in mine:
        path = os.path.join('images', f'epoch-{e}.img')
        if not os.path.exists(os.path.join(run, path)):
            path = pair.get(e)
        if path is None:
            print(f'export-{e}.bin: the run holds no image of this epoch')
            bad += 1
            continue
        a, b = read(run, path), read(out, f'export-{e}.bin')
        compared += 1
        if a == b:
            equal += 1
        else:
            bad += image(m, f'export-{e}.bin ({path})', a, b)
    print(f'exports: {equal} of {compared} compared are EQUAL; epochs {mine[0]}..{mine[-1]}' if mine else 'exports: none')
    images = glob.glob(os.path.join(run, 'images', 'epoch-*.img'))
    extra = {int(re.search(r'(\d+)\.img', p)[1]) for p in images} - set(mine)
    if images and extra:
        print(f'epochs the run has and the model does not: {sorted(extra)}')
        bad += 1
    print('RESULT', 'equal' if not bad else 'DIFFERENT')
    return 1 if bad else 0


sys.exit(main())
