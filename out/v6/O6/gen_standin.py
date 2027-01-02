#!/usr/bin/env python3
"""gen_standin.py REPO : writes gym/card-year/oracle/tests/standin_cases/examples.rs from
docs/intent/gym/card-year/rules/stand-in-examples.md. It reads the page and nothing of either program.
A cell it does not understand ends it with an error. What a row means is not decided here: the words
of a row of S42 are passed on as they stand, and so are the rows of S66."""
import re, sys
R = sys.argv[1]
page = open(R + '/docs/intent/gym/card-year/rules/stand-in-examples.md').read()
OUT = R + '/gym/card-year/oracle/tests/standin_cases/examples.rs'

def num(s):
    s = s.strip().strip('`').replace(',', '').replace('−', '-')
    return int(s, 16) if s.startswith('0x') else int(s)
def u(n):
    return f'{n:_}'
def ms(s):
    return 'NEVER' if s == 'never' else u(num(s))
def at(s):
    d, m, c = s.strip('*').split()
    c = ([int(x) for x in c.split(':')] + [0])[:3]
    return f'({m.upper()}, {int(d)}, {c[0]}, {c[1]}, {c[2]})'
N = r'([\d,]+)'
A = r'`answer_ms` (never|[\d,]+)'
RECORDS = [
    (rf'`ACCOUNT_OPEN` account (\d+), limit {N}, cycle day (\d+)$',
     lambda m: f'Open {{ account: {m[1]}, limit: {u(num(m[2]))}, cycle_day: {m[3]} }}'),
    (rf'`AUTH_DECIDE` account (\d+), request (\d+), {N}, {A}$',
     lambda m: f'Decide {{ account: {m[1]}, request: {m[2]}, amount: {u(num(m[3]))}, answer_ms: {ms(m[4])} }}'),
    (rf'`AUTH_RECORD` account (\d+), request (\d+), {N}, {A}$',
     lambda m: f'Record {{ account: {m[1]}, request: {m[2]}, amount: {u(num(m[3]))}, answer_ms: {ms(m[4])} }}'),
    (rf'request: account (\d+), request (\d+), {N}, {A}$',
     lambda m: f'Request {{ account: {m[1]}, request: {m[2]}, amount: {u(num(m[3]))}, answer_ms: {ms(m[4])}, issuer: None }}'),
    (rf'request: account (\d+), request (\d+), {N}, {A}, issuer (\d+)$',
     lambda m: f'Request {{ account: {m[1]}, request: {m[2]}, amount: {u(num(m[3]))}, answer_ms: {ms(m[4])}, issuer: Some({m[5]}) }}'),
    (rf'sixteen requests, (\d+) to (\d+): account (\d+), {N} each, {A}$',
     lambda m: f'Requests {{ first: {m[1]}, last: {m[2]}, account: {m[3]}, amount: {u(num(m[4]))}, answer_ms: {ms(m[5])} }}'),
    (rf'`ADVICE` account (\d+), request (\d+), {N}$',
     lambda m: f'Advice {{ account: {m[1]}, request: {m[2]}, amount: {u(num(m[3]))}, answer_ms: None }}'),
    (rf'`ADVICE` account (\d+), request (\d+), {N}, {A}$',
     lambda m: f'Advice {{ account: {m[1]}, request: {m[2]}, amount: {u(num(m[3]))}, answer_ms: Some({ms(m[4])}) }}'),
    (rf'`CLEARING` account (\d+), request (\d+), {N}$',
     lambda m: f'Clearing {{ account: {m[1]}, request: {m[2]}, amount: {u(num(m[3]))}, answer_ms: None }}'),
    (rf'`CLEARING` account (\d+), request (\d+), {N}, {A}$',
     lambda m: f'Clearing {{ account: {m[1]}, request: {m[2]}, amount: {u(num(m[3]))}, answer_ms: Some({ms(m[4])}) }}'),
    (rf'`PAYMENT` account (\d+), number (\d+), {N}$',
     lambda m: f'Payment {{ account: {m[1]}, number: {m[2]}, amount: {u(num(m[3]))} }}'),
    (r'`LIMIT_SET` account (\d+), (\d+) requests?$',
     lambda m: f'LimitSet {{ account: {m[1]}, requests: {m[2]} }}'),
    (r'TICK$', lambda m: 'Tick'),
    (r'CHECKPOINT, `sequence_id` (\d+)$', lambda m: f'Checkpoint {{ sequence_id: {m[1]} }}'),
    (rf'`ADVICE`, `domain_id` (\d+), `account_slot` (\d+), `approval_slot` (\d+), amount {N}$',
     lambda m: f'AdviceOf {{ domain_id: {m[1]}, account_slot: {m[2]}, approval_slot: {m[3]}, amount: {u(num(m[4]))} }}'),
]
FATES = {'dropped': 'Dropped', '**emitted**': 'Emitted', '**emitted**, each': 'EmittedEach', 'effective': 'Effective',
         'ignored': 'Ignored', 'commits': 'Commits'}
def fate(s):
    if s in FATES: return FATES[s]
    m = re.match(r'\*{0,2}dead letter, reason (\d+)\*{0,2}$', s)
    if m: return f'DeadLetter({m[1]})'
    sys.exit(f'no outcome: {s!r}')
def record(id, s):
    for pattern, form in RECORDS:
        m = re.match(pattern, s)
        if m: return form(m)
    if id == 'S42':   # one thing changed in a good record: the words of the page, without the backticks
        assert '"' not in s
        return 'Changed("' + s.replace('`', '') + '")'
    sys.exit(f'{id}: no record: {s!r}')
def state(id, s):
    cells, egress = [], 'None'
    for group in s.split('; '):
        m = re.match(r'(AUTH|LEDGER|STATEMENT|APPROVAL|WORLD) (\d+): (.*)$', group)
        if m:
            found = re.findall(r'`(\w+)` (`0x[0-9a-fA-F]+`|[−\d,]*\d)', m[3])
            if ', '.join(f'`{n}` {v}' for n, v in found) != m[3]: sys.exit(f'{id}: what is {m[3]!r}?')
            for n, v in found:
                v = v.strip('`')
                cells.append(f'("{m[1]}", {m[2]}, "{n}", {v.lower() if v.startswith("0x") else u(num(v))})')
            continue
        m = re.match(r'egress so far: (.*)$', group)
        if not m or egress != 'None': sys.exit(f'{id}: what is {group!r}?')
        pairs = []
        if m[1] != 'nothing':
            k = re.match(r'requests? (.*)$', m[1])
            for item in k[1].split(', '):
                i = re.match(r'(\d+)(?: to (\d+))?(?: of account (\d+))?$', item)
                pairs += [f'({i[3] or 0}, {n})' for n in range(int(i[1]), int(i[2] or i[1]) + 1)]
        egress = 'Some(&[' + ', '.join(pairs) + '])'
    return '&[' + ', '.join(cells) + '], ' + egress
def cells(line): return [c.strip() for c in line.strip()[1:-1].split('|')]
def settings(s): return [(n, num(v)) for n, v in re.findall(r'`(\w+) = ([\d,]+)`', s)]

common = re.search(r'^- (`A = 2`.*)$', page, re.M)[1]
out = ['// Typed by `gen_standin.py` from `stand-in-examples.md`; not edited by hand. A row is a row of the page.',
       'use super::{Example, Fate::*, Rec::*, Row::*, DEC, FEB, JAN, NEVER};', '',
       '/// "Common to all examples".', '#[rustfmt::skip]',
       'pub const COMMON: &[(&str, u64)] = &[' + ', '.join(f'("{n}", {u(v)})' for n, v in settings(common)) + '];', '']
made, special = [], {}
for id, title, body in re.findall(r'^### (S\d+)\. (.*?)\n(.*?)(?=^##|\Z)', page, re.M | re.S):
    made.append(id)
    if id in ('S44', 'S45', 'S66'):
        special[id] = body; continue
    prose = [l for l in body.split('\n') if l and not l.startswith('|')]
    differ, listed, bare = [], False, False
    for l in prose:
        if l.startswith('Parameters that differ: '): differ = settings(l)
        elif l == 'Only the TICKs listed stand in this stream.': listed = True
        elif l.startswith('Merchant, category and issuer are 0 in this example.'): bare = True
    rows = []
    table = [cells(l) for l in body.split('\n') if l.startswith('|')]
    assert table[0] == ['When', 'Record', 'Outcome'] and set(table[1][0]) == {'-'}, id
    for when, rec, outcome in table[2:]:
        if rec == '**state**':
            assert when.startswith('**'), (id, when)
            rows.append(f'State({at(when)}, {state(id, outcome)}),')
        elif when == '—':
            assert rec == 'the process is killed and resumed from the image' and outcome == '—', id
            rows.append('Resume,')
        else:
            assert not when.startswith('*'), (id, when)
            rows.append(f'Rec({at(when)}, {record(id, rec)}, {fate(outcome)}),')
    out += [f'    Example {{', f'        id: "{id}",', f'        title: "{title}",',
            '        differ: &[' + ', '.join(f'("{n}", {u(v)})' for n, v in differ) + '],',
            f'        listed_ticks: {str(listed).lower()},', f'        bare: {str(bare).lower()},', '        rows: &['] \
        + ['            ' + r for r in rows] + ['        ],', '    },']
assert made == [f'S{i:02}' for i in range(1, 73)], made
head = out[:7]
body = out[7:]
n = len(made) - len(special)
text = '\n'.join(head) + f'\n/// The {n} examples that are streams, in the order of the page.\n#[rustfmt::skip]\npub const EXAMPLES: [Example; {n}] = [\n' + '\n'.join(body) + '\n];\n'

# S44: run parameters. Each row: the settings it names, and whether the run is accepted.
rows = [cells(l) for l in special['S44'].split('\n') if l.startswith('|')][2:]
text += f'\n/// S44, "Run parameters": the values a row names, and whether the run is accepted.\n#[rustfmt::skip]\npub const S44: [(&[(&str, u64)], bool); {len(rows)}] = [\n'
for value, run in rows:
    assert run.split(';')[0] in ('accepted', 'refused'), run
    text += '    (&[' + ', '.join(f'("{n}", {u(v)})' for n, v in settings(value)) + f'], {str(run.startswith("accepted")).lower()}),\n'
text += '];\n'

# S45: known bytes.
b = special['S45']
blocks = re.findall(r'```\n(.*?)```', b, re.S)
assert len(blocks) == 2
def printed(block):
    lines = block.strip().split('\n')
    assert len(lines) == 7 and lines[6].endswith('(twice)')
    rows = [l.split()[0] for l in lines] + [lines[6].split()[0]]
    assert all(len(r) == 32 for r in rows)
    return '[' + ', '.join('0x' + r for r in rows) + ']'
m = re.search(rf'`AUTH_DECIDE` of account (\d+), request (\d+), {N} cents, `answer_ms` {N}, `sequence_id` {N}, 1 January 09:30 \(`timestamp_ns` {N}\), merchant (\d+), category (\d+), issuer (\d+)\. `record_crc32` is `(0x[0-9A-F]+)`\.', b)
e = re.search(r'The egress record differs in record byte 22, `(0x[0-9A-F]+)`, and in `record_crc32`, `(0x[0-9A-F]+)`\.', b)
a = re.search(rf'`ADVICE` of the same request, `sequence_id` {N}, 1 January 09:45 \(`timestamp_ns` {N}\)\. `record_crc32` is `(0x[0-9A-F]+)`\.', b)
text += f'''
/// S45, "Known bytes": the 128 bytes of each record as the page prints them, sixteen to a row.
#[rustfmt::skip]
pub const S45_DECIDE: [u128; 8] = {printed(blocks[0])};
/// Account, request, cents, `answer_ms`, `sequence_id`, `timestamp_ns`, merchant, category, issuer.
pub const S45_DECIDE_FIELDS: [u64; 9] = [{', '.join(u(num(m[i])) for i in range(1, 10))}];
pub const S45_DECIDE_CRC: u32 = {m[10].lower()};
/// Record byte 22 and `record_crc32` of the egress record.
pub const S45_EGRESS: (u8, u32) = ({e[1].lower()}, {e[2].lower()});
#[rustfmt::skip]
pub const S45_ADVICE: [u128; 8] = {printed(blocks[1])};
/// `sequence_id`, `timestamp_ns`.
pub const S45_ADVICE_FIELDS: [u64; 2] = [{u(num(a[1]))}, {u(num(a[2]))}];
pub const S45_ADVICE_CRC: u32 = {a[3].lower()};
'''

# S66: the manifest. The lines with a value, and the rows of the table as they stand.
b = special['S66']
lines = [l.split(' = ') for l in re.search(r'```\n(.*?)```', b, re.S)[1].split('\n') if l]
rows = [cells(l) for l in b.split('\n') if l.startswith('|')][2:]
text += f'\n/// S66, "Lines of a version 6 manifest": the lines of the block.\n#[rustfmt::skip]\npub const S66_LINES: [(&str, u64); {len(lines)}] = [' + ', '.join(f'("{n}", {u(num(v))})' for n, v in lines) + '];\n'
text += f'/// The rows of its table, in the words of the page, and whether the reader accepts the manifest.\n#[rustfmt::skip]\npub const S66: [(&str, bool); {len(rows)}] = [\n'
for manifest, reader in rows:
    assert reader in ('accepted', 'refused, exit code 65'), reader
    text += '    ("' + manifest.replace('`', '') + f'", {str(reader == "accepted").lower()}),\n'
text += '];\n'
open(OUT, 'w').write(text)
print(len(made), 'examples,', n, 'streams ->', OUT)
