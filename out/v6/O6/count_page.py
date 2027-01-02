#!/usr/bin/env python3
"""count_page.py REPO : a second look at stand-in-examples.md, sharing nothing with gen_standin.py.
1. Every row of every table of the page as a list of words and numbers, in the order they stand, against
   the same list taken from examples.rs read as text. A row that differs is printed and the script fails.
2. Counts per example and in all: records a run pushes for the rows (a "request:" is two, "sixteen
   requests" thirty-two), hourly TICKs the page does not list, cells of rows of state, requests in
   "egress so far", resumptions. The totals stand in the oracle's test `the_page_is_run_whole`."""
import re, sys
R = sys.argv[1]
page = open(R + '/docs/intent/gym/card-year/rules/stand-in-examples.md').read()
rust = open(R + '/gym/card-year/oracle/tests/standin_cases/examples.rs').read()
MONTH = {'Dec': 'DEC', 'Jan': 'JAN', 'Feb': 'FEB'}
DAY0 = {'DEC': -31, 'JAN': 0, 'FEB': 31}          # days from 1 January 00:00 to the first of the month
KINDS = [('`ACCOUNT_OPEN`', 'Open'), ('`AUTH_DECIDE`', 'Decide'), ('`AUTH_RECORD`', 'Record'), ('request:', 'Request'),
         ('sixteen requests', 'Requests'), ('`ADVICE`,', 'AdviceOf'), ('`ADVICE`', 'Advice'), ('`CLEARING`', 'Clearing'),
         ('`PAYMENT`', 'Payment'), ('`LIMIT_SET`', 'LimitSet'), ('TICK', 'Tick'), ('CHECKPOINT', 'Checkpoint')]
PUSHES = {'Request': 2, 'Requests': 32}
def n(s):
    s = s.replace(',', '').replace('_', '').replace('−', '-')
    return 4294967295 if s in ('never', 'NEVER') else int(s, 16) if s.lower().startswith('0x') else int(s)
def when(cell):
    d, m, c = cell.strip('*').split(' ')
    c = [int(x) for x in c.split(':')]
    return [MONTH[m], int(d), c[0], c[1], c[2] if len(c) == 3 else 0]
def page_row(id, cells):
    w, r, o = cells
    if w == '—': return ['Resume']
    if r == '**state**':
        out = ['State'] + when(w)
        for group in o.split('; '):
            if group.startswith('egress so far: '):
                out.append('EGRESS')
                rest = group[len('egress so far: '):]
                if rest != 'nothing':
                    for item in rest.split(' ', 1)[1].split(', '):
                        words = item.split(' ')
                        account = int(words[-1]) if 'account' in words else 0
                        first, last = int(words[0]), int(words[2]) if len(words) > 1 and words[1] == 'to' else int(words[0])
                        for q in range(first, last + 1): out += [account, q]
            else:
                kind, slot = group.split(':')[0].split(' ')
                values = group.split(': ', 1)[1].split(', `')
                for v in values:
                    name, value = v.strip('`').split('` ', 1) if not v.startswith('`') else v[1:].split('` ', 1)
                    out += [kind, int(slot), name, n(value.strip('`'))]
        return out
    out = ['Rec'] + when(w)
    for words, kind in KINDS:
        if r.startswith(words):
            out.append(kind)
            out += [n(x) for x in re.findall(r'never|(?<![\w`])\d[\d,]*', r.replace('sixteen', ''))]
            break
    else:
        assert id == 'S42', (id, r)
        out += ['Changed', r.replace('`', '')]
    fate = o.strip('*')
    if fate.startswith('dead letter, reason '): out += ['DeadLetter', int(fate.split(' ')[-1])]
    else: out.append({'dropped': 'Dropped', 'emitted': 'Emitted', 'emitted**, each': 'EmittedEach', 'effective': 'Effective',
                      'ignored': 'Ignored', 'commits': 'Commits'}[fate])
    return out
def rust_row(line):
    line = line.strip().rstrip(',')
    if line == 'Resume': return ['Resume']
    m = re.match(r'Changed\("(.*)"\), (\w+)(?:\((\d+)\))?\)$', line.split(', ', 5)[5]) if line.startswith('Rec(') and 'Changed(' in line else None
    if m:
        head = re.findall(r'[A-Z]+|\d+', line.split('), ')[0][4:])
        return ['Rec', head[0]] + [int(x) for x in head[1:]] + ['Changed', m[1], m[2]] + ([int(m[3])] if m[3] else [])
    out = []
    for token in re.findall(r'"\w+"|0x[0-9a-f]+|-?\d[\d_]*|[A-Za-z]\w*', line):
        if token in ('Some', 'None', 'account', 'limit', 'cycle_day', 'request', 'amount', 'answer_ms', 'issuer', 'first', 'last',
                     'number', 'requests', 'sequence_id', 'domain_id', 'account_slot', 'approval_slot'): continue
        if token.startswith('"'): out.append(token.strip('"'))
        elif token[0].isdigit() or token[0] == '-' or token == 'NEVER': out.append(n(token))
        else: out.append(token)
    if out[0] == 'State':
        # State(at, &[cells], None | Some(&[pairs])): the pairs follow the last cell
        cells_end = line.index(']')
        out = []
        for token in re.findall(r'"\w+"|0x[0-9a-f]+|-?\d[\d_]*|[A-Za-z]\w*', line[:cells_end]):
            out.append(token.strip('"') if token.startswith('"') else n(token) if (token[0].isdigit() or token[0] == '-') else token)
        tail = line[cells_end:]
        if 'Some' in tail: out += ['EGRESS'] + [int(x) for x in re.findall(r'\d+', tail)]
    return out

sections = re.split(r'^### ', page, flags=re.M)[1:]
typed = {}
for part in rust.split('    Example {\n')[1:]:
    id = re.search(r'id: "(\w+)"', part)[1]
    body = part.split('rows: &[\n')[1].split('\n        ],')[0]
    typed[id] = (part, body.split('\n'))
total, bad = dict(records=0, unlisted=0, cells=0, egress=0, resumed=0), 0
print(f'{"id":4} {"rows":>4} {"records":>7} {"unlisted":>8} {"cells":>5} {"egress":>6} {"resumed":>7}')
streams = []
for section in sections:
    id = section[:3]
    lines = [l for l in section.split('\n') if l.startswith('|')]
    if id in ('S44', 'S45', 'S66'): continue
    streams.append(id)
    rows = [[c.strip() for c in l.strip()[1:-1].split('|')] for l in lines[2:]]
    part, rlines = typed[id]
    if len(rows) != len(rlines): print(f'{id}: {len(rows)} rows on the page, {len(rlines)} typed'); bad += 1; continue
    listed = 'Only the TICKs listed stand in this stream.' in section
    assert (f'listed_ticks: {str(listed).lower()}' in part), id
    differ = re.search(r'^Parameters that differ: (.*)\.$', section, re.M)
    want = [(a, n(b)) for a, b in re.findall(r'`(\w+) = ([\d,]+)`', differ[1])] if differ else []
    got = [(a, n(b)) for a, b in re.findall(r'\("(\w+)", ([\d_]+)\)', part.split('differ: ')[1].split('\n')[0])]
    if want != got: print(f'{id}: parameters {want} on the page, {got} typed'); bad += 1
    title = section.split('\n')[0][5:]
    if f'title: "{title}"' not in part: print(f'{id}: title'); bad += 1
    c = dict(records=0, unlisted=0, cells=0, egress=0, resumed=0)
    latest = -1
    for cells, rline in zip(rows, rlines):
        p, r = page_row(id, cells), rust_row(rline)
        if p != r: print(f'{id}: page  {p}\n     typed {r}'); bad += 1
        if p[0] == 'Resume': c['resumed'] += 1; continue
        hours = (DAY0[p[1]] + p[2] - 1) * 24 + p[3]
        if not listed and (hours * 60 + p[4]) * 60 + p[5] >= 0: latest = max(latest, hours)
        if p[0] == 'Rec': c['records'] += PUSHES.get(p[6], 1)
        else:
            at = p.index('EGRESS') if 'EGRESS' in p else len(p)
            c['cells'] += (at - 6) // 4; c['egress'] += (len(p) - at - 1) // 2 if at < len(p) else 0
    c['unlisted'] = latest + 1
    print(f'{id:4} {len(rows):4} {c["records"]:7} {c["unlisted"]:8} {c["cells"]:5} {c["egress"]:6} {c["resumed"]:7}')
    for k in total: total[k] += c[k]
assert streams == list(typed), 'the examples and their order'
print(f'{len(streams)} streams: ' + ', '.join(f'{k} {v}' for k, v in total.items()))

# The three examples that are no streams: every number and word of their tables and blocks, in order.
def sec(id): return next(s for s in sections if s.startswith(id))
def const(name):
    m = re.search(rf'pub const {name}: [^=]*= (.*?);\n', rust, re.S)
    return m[1]
s44 = [[c.strip() for c in l.strip()[1:-1].split('|')] for l in sec('S44').split('\n') if l.startswith('|')][2:]
want = [([(a, n(b)) for a, b in re.findall(r'`(\w+) = ([\d,]+)`', v)], r.startswith('accepted')) for v, r in s44]
got = [([(a, n(b)) for a, b in re.findall(r'\("(\w+)", ([\d_]+)\)', l)], l.rstrip('),').endswith('true')) for l in const('S44').split('\n')[1:-1]]
if want != got: print('S44 differs', want, got); bad += 1
s45 = sec('S45')
blocks = re.findall(r'```\n(.*?)```', s45, re.S)
for block, name in zip(blocks, ('S45_DECIDE', 'S45_ADVICE')):
    hexes = re.findall(r'\b[0-9a-f]{32}\b', block); hexes.append(hexes[-1])
    if hexes != re.findall(r'0x([0-9a-f]{32})', const(name)): print(name, 'differs'); bad += 1
words = s45.replace(blocks[0], '').replace(blocks[1], '')
want = [n(x) for x in re.findall(r'0x[0-9A-F]+|(?<![\w:])\d[\d,]*(?![\w:])', words.split('\n', 1)[1])]
got = [n(x) for name in ('S45_DECIDE_FIELDS', 'S45_DECIDE_CRC', 'S45_EGRESS', 'S45_ADVICE_FIELDS', 'S45_ADVICE_CRC') for x in re.findall(r'0x[0-9a-f]+|\d[\d_]*', const(name))]
# On the page: account, request, cents, answer_ms, sequence_id, "1 January", timestamp_ns, merchant, category, issuer, CRC;
# byte "22", its value, CRC; sequence_id, "1 January", timestamp_ns, CRC.
want = [x for i, x in enumerate(want) if i not in (5, 11, 15)]
if want != got: print('S45 differs', want, got); bad += 1
s66 = sec('S66')
lines = [(a, n(b)) for a, b in re.findall(r'^(\w+) = (\d+)$', re.search(r'```\n(.*?)```', s66, re.S)[1], re.M)]
if lines != [(a, n(b)) for a, b in re.findall(r'\("(\w+)", ([\d_]+)\)', const('S66_LINES'))]: print('S66 lines differ'); bad += 1
rows = [[c.strip() for c in l.strip()[1:-1].split('|')] for l in s66.split('\n') if l.startswith('|')][2:]
want = [(m.replace('`', ''), r == 'accepted') for m, r in rows]
got = [(a, b == 'true') for a, b in re.findall(r'\("(.*)", (true|false)\)', const('S66'))]
if want != got: print('S66 rows differ'); bad += 1
common = re.search(r'^- (`A = 2`.*)$', page, re.M)[1]
if [(a, n(b)) for a, b in re.findall(r'`(\w+) = ([\d,]+)`', common)] != [(a, n(b)) for a, b in re.findall(r'\("(\w+)", ([\d_]+)\)', const('COMMON'))]:
    print('the common parameters differ'); bad += 1
print(f'S44: {len(s44)} rows; S45: 2 records; S66: {len(lines)} lines, {len(rows)} rows')
print('the page and examples.rs agree' if not bad else f'{bad} DIFFERENCES')
sys.exit(1 if bad else 0)
