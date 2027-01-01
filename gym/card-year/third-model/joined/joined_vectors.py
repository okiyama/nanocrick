"""The vectors.json of the folders whose own models lack what other versions bring, made with the joined models.

python3 joined_vectors.py write [FOLDER]     the streams that each folder's own script names, played on both joined models, which must agree
python3 joined_vectors.py check [FOLDER]     every vector again on both, from the bytes and parameters of the file alone, after every record that
                                             they agree, and every stream as the folder's script makes it now
python3 joined_vectors.py against REVISION   what differs from the files of that revision

Parameters: every one that the joined models take at the version of the stream, but for those of a year that changes its rules.  A worked example
has what its page says (joined_examples.py), a seeded stream what its generator was written for (joined_check.py): no place for refunds or disputes,
four equal days of a block, and in the folder card-numbers no entry limits.  Every purchase of stand-in-complete and of payments reads the
chip.  From version 15 on a payment stands at the place of its number."""
import collections
import importlib.util
import itertools
import json
import os
import re
import subprocess
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import joined_a
import joined_b
import joined_check as check
import joined_examples as ex

UP = os.path.join(HERE, '..')
FOLDERS = {'front-of-path': ('front_check', 40), 'tokens': ('tokens_check', 40), 'stand-in-complete': ('complete_check', 100),
           'entry-limits': ('entry_check', 100), 'card-numbers': ('numbers_check', 40), 'payments': ('pay_check', 133),
           'second-rate': ('rate_check', 80), 'openings': ('openings_check', 120)}
MODELS = joined_a, joined_b
MADE = ('Made with the two joined models of gym/card-year/third-model/joined/, which hold every rules version up to 21, by joined_vectors.py: '
        'the tables, egress records and dead letters are those of a program with every version up to that of the stream. params names every parameter. ')


def folder_script(folder):
    sys.path.insert(0, os.path.join(UP, folder))
    return importlib.import_module(FOLDERS[folder][0])


def pool(folder):
    for name, par, recs in streams_of(folder):
        if par['R'] >= 15 and folder not in ('second-rate', 'openings'):
            m = joined_a.Model(**complete(folder, name, par))
            recs = [ex.chip(bytes(r)) if folder == 'payments' else ex.at_its_place(m, bytes(r)) for r in recs]
        yield name, par, recs


def payments(c):
    """The examples of the page that are short, and streams of the folder's generator."""
    for s in c.ex.sections():
        if 'Run: ' in s and len(c.ex.records(s)[1]) < 300:
            yield s.split(':')[0], *c.ex.records(s)[:2]
    for name, par, recs in c.pool(10**4):
        if par['R'] == 15 and len(recs) <= 500:
            yield name, par, recs


def offers(c):
    """The examples of the page that are streams, streams of joined_rate.py with refunds, and streams of the folder's generator, at the slots of version 16 and with their places."""
    import joined_rate
    own = ((s.split(':')[0], *c.ex.records(s)[:2]) for s in c.ex.sections() if c.ex.is_run(s))
    beside = ((f'refunds {seed}', *joined_rate.drawn(seed)) for seed in range(40))
    for name, par, recs in itertools.islice((s for s in beside if len(s[2]) <= 500), 14):
        yield name, whole(joined_a.Model(**par)), recs
    for name, par, recs in (*own, *((f'credit {k}', *c.rate_streams.credit(k)) for k in range(6)), *c.pool(60)):
        lane = joined_rate.Lane(lambda p: None, par)
        if lane.g.R == 16 and len(recs) <= 500:
            yield name, whole(lane.g), [lane.there(r) for r in recs]


def openings(c):
    """The examples of the page that are one run of at most 100 days, streams of joined_openings.py and streams of the folder's generators, those of version 18 alone."""
    import joined_openings
    pages = ((s.split(':')[0], *got[:2]) for s in c.ex.sections() if (got := c.ex.records(s)) and len(got[2]) < 2 and got[0]['DAYS'] < 100 and got[0]['R'] >= 17)
    drawn = ((f'joined {seed}', *joined_openings.drawn(seed, 18)) for seed in range(30))
    for name, par, recs in pages:
        m = joined_a.Model(**{'F': 0, 'D': 0, **par})
        yield name, whole(m), [ex.at_its_place(m, ex.chip(bytes(r[0]))) for r in recs]
    for name, par, recs in drawn:
        yield name, whole(joined_a.Model(**par)), recs[:300]
    for seed in range(10**4):
        name, f = {9: ('regular', c.openings_streams.regular), 8: ('dated', c.openings_streams.dated)}.get(seed % 10, ('mixed', c.openings_streams.make))
        par, recs = f(seed)
        if par['R'] == 18:
            m = joined_a.Model(**check.parameters(par))
            yield f'{name} {seed}', whole(m), [ex.at_its_place(m, ex.chip(bytes(r))) for r in recs[:300]]


def whole(g): return {**{n: getattr(g, n) for n, _, _, _, first, last in joined_a.PARAMETERS if first <= g.R <= last}, 'R': g.R}


def streams_of(folder):
    c = folder_script(folder)
    if folder == 'payments':
        return payments(c)
    if folder == 'second-rate':
        return offers(c)
    if folder == 'openings':
        return openings(c)
    if folder != 'stand-in-complete':
        return c.pool()
    named = ((k, *c.ex.stream(c.ex.named(k))) for k in c.IN_VECTORS)
    seeded = ((f'seed {seed}', *c.streams.make(seed)) for seed in range(10**6))
    return ((name, d, [ex.chip(bytes(r)) for r in recs[:250 if name.startswith('seed') else None]] if d['R'] >= 10 else recs[:250 if name.startswith('seed') else None])
            for name, d, recs in (*named, *(next(seeded) for _ in range(FOLDERS[folder][1] - len(c.IN_VECTORS)))))


def complete(folder, name, par):
    """Every parameter of the stream, by name."""
    if folder == 'card-numbers':
        par = {**{n: 0 for n, *_ in joined_a.PARAMETERS if n.startswith('ENTRY_')}, **par}
    if folder in ('second-rate', 'openings'):
        return par
    p = check.parameters(par) if name.startswith('seed') or folder == 'payments' else {'F': 0, 'D': 0, **par}
    here = {n: v for n, v, _, _, first, last in joined_a.PARAMETERS if first <= p['R'] <= last}
    here = {'R': p['R'], **{n: p.get(n, v) for n, v in here.items()}}
    if p['R'] >= 15:
        here['PLACES'] = joined_a.Model(**here).PLACES      # the least that is allowed
    return {**here, **{k: p[k] for k in ('PRIOR_R', 'PRIOR_TAG', 'CHANGE_EPOCH') if k in p}}


def played(module, par, recs):
    m, files = module.Model(**par), []
    for i, r in enumerate(recs):
        m.push(r)
        if r[22] == 0xFF and m.R >= 21 and (not files or m.committed >= files[-1][1]) and m.epoch == int.from_bytes(r[:8], 'little'):
            files.append([i, m.committed])
    return m, files


def packed(folder, name, par, recs):
    from limit_check import pack
    got = []
    for module in MODELS:
        m, files = played(module, par, recs)
        v = pack((None, bytes(m.t), b''.join(m.egress), b''.join(m.dlq)), recs, par, name)
        if folder == 'card-numbers':
            v['numbers_bin'], v['committed'] = bytes(m.disk[:m.committed]).hex(), files
        got.append(v)
    assert got[0] == got[1], (folder, name, [k for k in got[0] if got[0][k] != got[1][k]])
    return got[0]


def text(whole):
    """The layout of the folders' own scripts: one vector to a line."""
    parts = []
    for k, v in whole.items():
        parts.append(json.dumps(k) + ': ' + (json.dumps(v) if isinstance(v, str) else
                     '[\n' + ',\n'.join(json.dumps(x, separators=(',', ':')) if k == 'vectors' else json.dumps(x) for x in v) + '\n]'))
    return '{' + ',\n'.join(parts) + '\n}\n'


def path(folder):
    return os.path.join(UP, folder, 'vectors.json')


def first(pool, n):
    return (v for v, _ in zip(pool, range(n)))


def write(only=''):
    for folder, (_, n) in FOLDERS.items():
        if not folder.startswith(only):
            continue
        whole = json.load(open(path(folder), encoding='utf-8'))
        whole['about'] = re.sub(r'Made (before the versions were joined|with the two joined models).*?(?=The (values|numbers) under|Synthetic data)', MADE, whole['about'])
        whole['about'] = re.sub(r' hold as they are\.', ' come from the folder\'s own script.', whole['about'])
        if MADE not in whole['about']:
            whole['about'] = whole['about'].replace('Synthetic data.', MADE + 'Synthetic data.')
        assert MADE in whole['about']
        whole['vectors'] = [packed(folder, name, complete(folder, name, par), [bytes(r) for r in recs]) for name, par, recs in first(pool(folder), n)]
        with open(path(folder), 'w', encoding='utf-8') as f:
            f.write(text(whole))
        print(folder, len(whole['vectors']), 'vectors,', sum(len(v['records']) for v in whole['vectors']), 'records', flush=True)
    return True


def records(v):
    return [bytes.fromhex(h).ljust(128, b'\0') for h in v['records']]


def recheck(only=''):
    ok = True
    for folder, (_, n) in FOLDERS.items():
        if not folder.startswith(only):
            continue
        vs, bad, versions = json.load(open(path(folder), encoding='utf-8'))['vectors'], [], collections.Counter()
        for v, (name, par, recs) in zip(vs, first(pool(folder), n)):
            old = records(v)
            versions[v['params']['R']] += 1
            if packed(folder, v['name'], v['params'], old) != v:
                bad.append((v['name'], 'the state'))
            if v['name'] != name or old != [bytes(r) for r in recs] or v['params'] != complete(folder, name, par):
                bad.append((v['name'], 'the stream'))
            a, b = (module.Model(**v['params']) for module in MODELS)
            for i, r in enumerate(old):
                a.push(r)
                b.push(r)
                if a.t != b.t or a.egress[-1:] != b.egress[-1:] or a.dlq[-1:] != b.dlq[-1:]:
                    bad.append((v['name'], 'A and B at record', i))
                    break
        ok &= not bad and len(vs) == n
        print(folder, len(vs), 'vectors,', len(bad), 'wrong', bad[:4], 'versions', dict(sorted(versions.items())), flush=True)
    return ok


def against(revision):
    for folder in FOLDERS:
        if subprocess.run(['git', '-C', HERE, 'cat-file', '-e', '%s:./../%s/vectors.json' % (revision, folder)], capture_output=True).returncode:
            continue
        old = json.loads(subprocess.run(['git', '-C', HERE, 'show', '%s:./../%s/vectors.json' % (revision, folder)], capture_output=True, check=True).stdout)
        new, seen, fields = json.load(open(path(folder), encoding='utf-8')), collections.Counter(), collections.Counter()
        assert [v['name'] for v in old['vectors']] == [v['name'] for v in new['vectors']]
        for k in ('values', 'numbers', 'evidence_key'):
            assert old.get(k) == new.get(k), k
        for x, y in zip(old['vectors'], new['vectors']):
            seen['another stream'] += x['records'] != y['records']
            seen['another egress'] += x['egress'] != y['egress']
            seen['other dead letters'] += x['dead_letters'] != y['dead_letters']
            seen['another table'] += x['slots'] != y['slots']
            seen['another file or commits'] += (x.get('numbers_bin'), x.get('committed')) != (y.get('numbers_bin'), y.get('committed'))
            seen['wholly equal but for the parameters named'] += all(x[k] == y[k] for k in x if k != 'params')
            g = joined_a.Model(**y['params'])
            for h in {*x['slots'], *y['slots']}:
                s, u = (bytes.fromhex(t['slots'].get(h, '')).ljust(64, b'\0') for t in (x, y))
                kind = g.kind(int(h))
                fields.update({kind + '.' + f for f, (o, w, _) in joined_a.F[kind].items() if s[o:o + w] != u[o:o + w]})
        print(folder, len(new['vectors']), dict(seen), '; slots by field:', dict(fields.most_common()), flush=True)
    return True


if __name__ == '__main__':
    command, *rest = sys.argv[1:] or ['check']
    sys.exit(not {'write': write, 'check': recheck, 'against': against}[command](*rest))
