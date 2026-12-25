#!/usr/bin/env python3
"""score.py HARNESS GENERATOR(a|b) FIRST LAST [--rules 1|2|3] [--keep DIR]

Scores the Rust oracle against both Python models of rules version 3, on seeds FIRST ..= LAST of the
stream generator of one of them. Compared: the outcome of every record, the whole table after every accepted
CHECKPOINT and after the last record. Exit 1 on any difference; the stream is then kept.
"""
import argparse, importlib.util, os, subprocess, sys, tempfile
sys.dont_write_bytecode = True
NOTES = '/home/claude/nc/out/run-notes'
def load(which, name):
    sys.path.insert(0, f'{NOTES}/pyoracle-{which}')
    s = importlib.util.spec_from_file_location(name, f'{NOTES}/pyoracle-{which}/{name}.py')
    m = importlib.util.module_from_spec(s); sys.modules[name] = m; s.loader.exec_module(m)
    sys.path.pop(0); del sys.modules[name]
    return m
A, B = load('a', 'oracle'), load('b', 'oracle')
sys.modules['oracle'] = A; GA = load('a', 'rand3')
del sys.modules['oracle']; GB = load('b', 'rand3')
u16 = lambda b, at: int.from_bytes(b[at:at + 2], 'little')
def as_a(q, data):
    m = A.Model(A.Params(*q)); t = bytearray(64 * m.p.slot_count); out = bytearray()
    for i in range(0, len(data) // 128 * 128, 128):
        e, d, b = m.push(data[i:i + 128])
        out += bytes([e is not None, bool(b), u16(d, 46) if d else 0, (1 if d[45] == 0 else 255) if d else 0])
        if b: m.write_changes(t); out += t
    m.write_changes(t); return bytes(out + t)
def as_b(q, data):
    m = B.Model(*q[:7], False, *q[7:]); out = bytearray()
    for i in range(0, len(data) // 128 * 128, 128):
        e, d, b = m.push(data[i:i + 128])
        out += bytes([bool(e), bool(b), u16(d, 46) if d else 0, (1 if d[45] == 0 else 255) if d else 0])
        if b: out += m.table
    return bytes(out + m.table)
def stream(gen, seed, rules):
    """(A, START_DAY, DAYS, N, I, R, RUN_TAG, first, repeat), records. Both amounts are always stated."""
    if gen == 'a':
        data, _, m = GA.generate(seed); p = m.p
        return [p.A, p.START_DAY, p.DAYS, p.N, p.I, rules, 77, p.LATE_FEE_FIRST, p.LATE_FEE_REPEAT], data
    p, pair, _ = GB.generate(seed)
    return [p['A'], p['start_day'], p['days'], p['N'], p['I'], rules, 77, *pair], b''.join(p['records'])
if __name__ == '__main__':
    ap = argparse.ArgumentParser(); ap.add_argument('harness'); ap.add_argument('gen', choices='ab')
    ap.add_argument('first', type=int); ap.add_argument('last', type=int)
    ap.add_argument('--rules', type=int, default=3); ap.add_argument('--keep', default='.')
    o = ap.parse_args()
    bad = records = tables = fees = repeats = 0
    for seed in range(o.first, o.last + 1):
        q, data = stream(o.gen, seed, o.rules)
        with tempfile.TemporaryDirectory(dir=o.keep) as d:
            with open(d + '/in', 'wb') as f: f.write(data)
            r = subprocess.run([o.harness, d + '/in', d + '/out', *map(str, q)], capture_output=True, text=True)
            rust = open(d + '/out', 'rb').read() if r.returncode == 0 else (r.stderr.encode() or b'crash')
        a, b = as_a(q, data), as_b(q, data)
        size = 64 * A.Params(*q).slot_count
        records += len(data) // 128; tables += (len(a) - len(data) // 128 * 4) // size
        end = a[-size:]; C = A.Params(*q).C
        for s in range(1 + 2 * q[0], 1 + 2 * q[0] + q[0] * C): fees += u16(end, 64 * s + 42) != 0
        if not rust == a == b:
            bad += 1; print(f'DIFFERENT seed {seed} rust=a {rust == a} rust=b {rust == b} a=b {a == b} {q}')
            open(f'{o.keep}/different-{o.gen}-{seed}-R{o.rules}.bin', 'wb').write(data)
    print(f'generator {o.gen}, seeds {o.first}..{o.last}, R={o.rules}: {bad} streams differ; {records} records, '
          f'{tables} tables, {fees} statements with a late fee')
    sys.exit(bad > 0)
