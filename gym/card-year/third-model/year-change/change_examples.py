"""Reads year-change-examples.md and plays each example on a model: example(section, make) -> (values compared, mismatches).

The forms are those of ../stand-in/standin_examples.py, whose reader of rows and fields is used.  J27 (parameters) and J28 to J30
(manifest, starts and commands, change_dirs.py) have forms of their own.  A row "the process is killed" goes back to the last
CHECKPOINT with a new model, and cuts both outputs to what stood there.  VALUES says how many values each example compares."""
import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'stand-in'))
import change_a as A
import change_dirs as dirs
import standin_examples as six
from change_streams import hurt  # J32: "damaged:"
from standin_examples import H, field, given, num, raw, rows, slots, u, when

EXAMPLES = os.path.join(HERE, '../../../../docs/intent/gym/card-year/rules/year-change-examples.md')
BASE = {**six.BASE, 'PRIOR_R': 5, 'PRIOR_TAG': 1, 'CHANGE_EPOCH': 1, 'RUN_TAG': 2}
VALUES = {'J01': 57, 'J02': 45, 'J03': 26, 'J04': 25, 'J05': 23, 'J06': 43, 'J07': 46, 'J08': 38, 'J09': 37, 'J10':
          35, 'J11': 24, 'J12': 78, 'J13': 36, 'J14': 23, 'J15': 50, 'J16': 24, 'J17': 24, 'J18': 15, 'J19': 70,
          'J20': 28, 'J21': 28, 'J22': 27, 'J23': 40, 'J24': 20, 'J25': 37, 'J26': 35, 'J27': 17, 'J28': 9, 'J29': 33,
          'J30': 15, 'J31': 65, 'J32': 36, 'J33': 52}


def text():
    return open(EXAMPLES, encoding='utf-8').read()


def sections():
    return ['J' + re.split(r'^## ', s, flags=re.M)[0] for s in re.split(r'^### J', text(), flags=re.M)[1:]]


def named(n):
    return next(s for s in sections() if s.startswith(n + '.'))


def parameters(sec):
    line = re.search(r'^Parameters that differ: (.*?`)\.( |$)', sec, re.M)
    par = {**BASE, **{k: num(v) for k, v in re.findall(r'`(\w+) = ([\d,]+)`', line[1] if line else '')}}
    return par if par['R'] >= 6 else {k: v for k, v in par.items() if not k.startswith('STANDIN')}


def events(sec):
    """(parameters, [(time, row or None, kind, bytes)]): the records in stream order, the hourly TICKs among them."""
    par = parameters(sec)
    m, got = A.Model(**par), []
    stop = max(when(r[0]) for r in rows(sec) if r[0] != '—')
    ticks = [] if 'Only the TICKs listed' in sec else list(range(m.START_NS, stop + 1, H))
    high = 0
    for r in rows(sec):
        t = when(r[0]) if r[0] != '—' else high
        high = max(high, t)
        while ticks and ticks[0] <= high:
            got.append((ticks[0], None, 'tick', A.TICK(ticks.pop(0))))
        if r[0] == '—':
            got.append((t, r, 'kill', None))
        elif r[1] == '**state**':
            got.append((t, r, 'state', None))
        else:
            made = six.records(r[1].removeprefix('damaged: '), t, m, None)
            got += [(t, r, 'other', hurt(b)) if r[1].startswith('damaged: ') else (t, r, k, b) for k, b in made]
    return par, got


def example(sec, make):
    name = sec.split('.')[0]
    if name in SPECIAL:
        return SPECIAL[name](sec, make)
    err, count = [], 0

    def cmp(what, got, want):
        nonlocal count
        count += 1
        if got != want:
            err.append((what, 'model', got, 'example', want))
    par, evs = events(sec)
    m, g, last = make(par), A.Model(**par), None
    for t, row, kind, b in evs:
        if kind == 'kill':
            table, epoch, eg, dl = last
            m = make(par)
            m.load(table, epoch)
            m.egress, m.dlq = eg[:], dl[:]
        elif kind == 'state':
            fields, egress = slots(row[2])
            for k, h, f, v in fields:
                cmp((row[0], k, h, 'kind'), g.kind(h), k)
                if g.kind(h) == k:
                    cmp((row[0], k, h, f), field(m, g, h, f), v)
            if egress is not None:
                cmp((row[0], 'egress'), [divmod(u(r, 68, 4) - g.P0, g.N) for r in m.egress], egress)
        else:
            eg, dl, w = len(m.egress), len(m.dlq), raw(m, 0)
            m.push(b)
            if kind == 'checkpoint' and len(m.dlq) == dl:
                last = m.table() if hasattr(m, 'table') else bytes(m.t), u(b, 0, 8), m.egress[:], m.dlq[:]
            if row is None:
                continue
            out, what = row[2].strip('*'), (row[0], row[1][:50], kind)
            if kind == 'tick':
                cmp(what, 'ignored' if raw(m, 0)[24:28] != w[24:28] else 'effective', out)
                continue
            sent, dead = len(m.egress) > eg, m.dlq[dl] if len(m.dlq) > dl else None
            if out == 'commits':
                cmp(what, dead, None)
            elif out in ('emitted', 'dropped'):
                cmp(what, (sent, dead), (out == 'emitted' and kind == 'decide', None))
            else:
                cmp(what, (sent, dead and u(dead, 46, 2)), (False, int(re.fullmatch(r'dead letter, reason (\d+)', out)[1])))
    return count, err


def s_params(sec, make):
    err, rs = [], rows(sec)
    for cell, out in rs:
        try:
            make({**BASE, **given(cell)})
            got = 'accepted'
        except Exception as e:
            assert type(e).__name__ == 'Refused', e
            got = 'refused'
        if got != re.split('[;,]', out)[0]:
            err.append((cell, got, out))
    return len(rs), err


def table(sec):
    """Every row of the last table of an example with two columns: no blank form such as a time."""
    return [tuple(c.strip() for c in re.split(r' \| ', l.strip()[2:-2])) for l in sec.splitlines() if l.startswith('| ')][1:]


def told(sec, got):
    """Rows against {row: outcome}: every row there and none missing."""
    rs = table(sec)
    say = lambda x: 'resumes at %d' % x if isinstance(x, int) else 'written' if x == 'written' else '`%s`' % x
    want = {a: re.split(r':', b.replace('**', ''))[0].strip() for a, b in rs}
    return len(rs), [(k, 'model', got.get(k) and say(got[k]), 'example', want.get(k)) for k in {**got, **want} if k not in got or say(got[k]) != want.get(k)]


def s_manifest(sec, make):
    text = dirs.good(make)[3]['ingress.manifest']
    lines = dict(l.split(' = ') for l in text.splitlines())
    rs = table(sec)
    return len(rs), [(k, lines.get(k[1:-1]), v) for k, v in rs if lines.get(k[1:-1]) != v]


SPECIAL = {'J27': s_params, 'J28': s_manifest,
           'J29': lambda sec, make: told(sec, {k: dirs.said(dirs.start, *a) for k, a in dirs.cases(make).items()}),
           'J30': lambda sec, make: told(sec, dirs.commands(make))}


def stream(sec):
    """(parameters, records) of a played example, for the vectors and the misreadings: a record that is read again after a kill
    stands in it once."""
    par, evs = events(sec)
    got, mark = [], 0
    for _, row, kind, b in evs:
        if kind == 'kill':
            del got[mark:]
        elif b:
            got.append(b)
            mark = len(got) if kind == 'checkpoint' and row[2] == 'commits' else mark
    return par, got


def raised(make):
    """Raises each number in the state rows by one, one at a time: the example must then disagree."""
    n, silent = 0, []
    for sec in sections():
        if sec.split('.')[0] in SPECIAL:
            continue
        for line in re.finditer(r'^\| \*\*.*?\*\* \| \*\*state\*\* \| (.*) \|$', sec, re.M):
            for g in re.finditer(r'(?<=` )−?\d+(?:,\d{3})*|0x[0-9a-f]+|(?<=: requests )\d+|(?<=: request )\d+|(?<=, )\d+(?=,|;| \||$)|(?<= to )\d+', line[1]):
                old = g[0]
                v = num(old) + 1
                new = hex(v) if old.startswith('0x') else str(v).replace('-', '−')
                at = line.start(1) + g.start()
                n += 1
                if not example(sec[:at] + new + sec[at + len(old):], make)[1]:
                    silent.append((sec.split('.')[0], line[1][:60], old))
    return n, silent
