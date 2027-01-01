"""Checks the documents of rules version 6 against the models, the world and themselves. Standard library only.

python3 standin_docs.py lines    every requirement line of the four leaves: ids unique, every cited id there, every id of version 6
                                 cited by a design document and bound to its version, one "shall", no network's name in a specs file
python3 standin_docs.py facts    the numbers and names in the prose and tables of the documents and in the requirement lines of
                                 STANDIN that this file lists, each worked out from code or runs (requirements() has those of the
                                 lines).  What it does not list it does not see: a sentence without a number, a figure of a
                                 source, most lines of the engine, world and proof leaves
python3 standin_docs.py planted  changes each of these numbers and names in a copy of the text, one at a time: each is noticed
"""
import collections
import os
import re
import sys
import standin_check as c
import standin_examples as ex
import standin_streams as streams
import standin_world as w
from standin_a import ADVICE, CHECKPOINT, DECIDE, F, NEVER, OPENACC, TICK, Model, Refused, u
ROOT = os.path.normpath(os.path.join(c.HERE, '../../../../docs/intent/gym/card-year'))
LEAVES = 'rules', 'engine', 'world', 'proof'
NEW = {'RULES-STANDIN': (1, 91), 'ENGINE-OPS': (79, 99), 'ENGINE-TICK': (39, 45), 'ENGINE-SETTLE': (89, 92), 'ENGINE-RUN': (228, 234),
       'WORLD': (465, 538), 'PROOF': (1318, 1377)}
# the numbers up to here are kept for version 6: one that is used and not in NEW was added without this file; what lies above belongs to others
KEPT = {'ENGINE-OPS': 104, 'ENGINE-TICK': 50, 'ENGINE-SETTLE': 97, 'ENGINE-RUN': 239, 'WORLD': 553, 'PROOF': 1392}
# lines of version 6 that do not begin with the condition "6 or higher": two versions, a lower one, or one record
OTHER = {'RULES-STANDIN-011': 'is 6 to 9, the', 'RULES-STANDIN-012': 'is 6 to 9, if', 'RULES-STANDIN-005': 'is 6, every', 'RULES-STANDIN-008': 'is 5 or lower', 'RULES-STANDIN-009': 'is 5 in one and 6 in',
         'RULES-STANDIN-010': 'with `R` 6 or higher', 'RULES-STANDIN-025': 'and `R = 6`', 'RULES-STANDIN-090': None, 'RULES-STANDIN-091': None}
LATER, LATER_PART = '-complete', '\n## Stand-in completed (rules version 17)\n'   # the files and the parts of version 17, whose ids go on
WORDS = 'zero one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen'.split()


def documents():
    return {os.path.relpath(os.path.join(d, f), ROOT): open(os.path.join(d, f), encoding='utf-8').read()
            for d, _, fs in os.walk(ROOT) for f in fs if f.endswith('.md')}


def lines(docs):
    specs = {k: v for k, v in docs.items() if k.endswith('-specs.md')}
    all_ = [(f, *m.groups()) for f, t in specs.items() for m in re.finditer(r'^- \[(.)\] \*\*NC-GYM-CARD-([A-Z]+(?:-[A-Z]+)?-\d+)\*\* — (.*)$', t, re.M)]
    ids = collections.Counter(i for _, _, i, _ in all_)
    err = [('twice', i) for i, n in ids.items() if n > 1]
    new = {'%s-%03d' % (k, n) for k, (a, b) in NEW.items() for n in range(a, b + 1)}
    err += [('missing', i) for i in new - set(ids)]
    later = {i for f, t in specs.items() for i in re.findall(r'^- \[.\] \*\*NC-GYM-CARD-([A-Z]+(?:-[A-Z]+)?-\d+)', t if LATER in f else ''.join(t.split(LATER_PART)[1:]), re.M)}
    err += [('above the range', i) for i in set(ids) - later for k, e in KEPT.items() if re.fullmatch(k + r'-\d+', i) and NEW[k][1] < int(i[-4:].strip('-')) <= e]
    for f, t in docs.items():
        err += [('cited and not there', f, m) for m in re.findall(r'NC-GYM-CARD-((?:RULES|ENGINE)-[A-Z]+-\d+|(?:WORLD|PROOF)-\d+)', t) if m not in ids]
        names = '|'.join(sorted({i.split('-')[1] for i in ids if i.startswith('RULES')}))
        err += [('cited and not there', f, m) for m in re.findall(r'`((?:%s)-\d{3})`' % names, t) if 'RULES-' + m not in ids and 'ENGINE-' + m not in ids]
    cited = set()
    for f, t in docs.items():
        if f.endswith('-design.md'):
            cited |= set(re.findall(r'NC-GYM-CARD-([A-Z]+(?:-[A-Z]+)?-\d+)', t))
    named = docs['rules/stand-in-design.md'].split('## 16. Specification Map')[1].split('## 17')[0]
    cited |= {'RULES-STANDIN-' + n for n in re.findall(r'\b(\d{3}) ', named)}
    err += [('not cited by a design', i) for i in sorted(new - cited)]
    table = docs['rules/stand-in-specs.md'].split('\n## Lines that end at version 6\n')[1].split('\n## ')[0]
    ended = {'RULES-' + a: re.findall(r'`([A-Z]+-\d+)`', b) for a, b in re.findall(r'^\| `(STANDIN-\d+)` \| (.*) \|$', table, re.M)}
    if not ended or not all(ended.values()):
        err.append(('counterpart', 'none'))
    replaced = {'RULES-' + i for row in re.findall(r'^\| (`.*?) \| `TOKEN-', docs['rules/tokens-specs.md'], re.M) for i in re.findall(r'STANDIN-\d+', row)}   # they end below version 12
    for f, mark, i, text in all_:
        if i in new:
            if len(re.findall(r'\bshall\b', text)) != 1 or re.search(r'\b(should|may|might)\b', text) or mark != ' ':
                err.append(('form', i))
            if i.startswith('RULES-STANDIN'):
                begin = 'Where the run parameter `R` is 6' + (',' if i in ended else ' to 11' if i in replaced else '')
                if not ((OTHER[i] or '') in text if i in OTHER else text.startswith(begin)):
                    err.append(('version', i))
    # version 6 goes on above it, but for the lines that the table at the end of its specs gives a counterpart for 7 or higher
    err += [('counterpart', i, o) for i, others in ended.items() for o in others
            if not any(k == 'RULES-' + o and re.search(r'`R` is 7(?! or lower)', t) for _, _, k, t in all_)]
    for f in ('rules/stand-in-specs.md', 'rules/stand-in-design.md'):
        err += [('version', f, m) for m in re.findall(r'`R` is 6(?! or higher| to 16)[^.;]{0,30}', docs[f]) if f.endswith('-design.md')
                and not m.startswith('`R` is ' + OTHER['RULES-STANDIN-005'][3:])]
    err += [('a network is named', f, m) for f, t in specs.items() for m in re.findall(r'(?i)mastercard|\bvisa\b|discover card|american express', t)]
    print(len(all_), 'lines,', len(new), 'of version 6')
    return err


def noon():
    """`standin` with a CHECKPOINT after each TICK that has none: barriers, those with a counter above 0, those on which an answer depends."""
    recs, par, _ = w.generate(w.standin)
    out, e = [], 0
    for r in recs:
        mark = r[22] == 0xFF
        e += mark or r[22] == 0xFC and u(r, 8, 8) // 10**6 % w.DAY > 0
        out += [CHECKPOINT(e, u(r, 8, 8))] if mark else [r]
        if r[22] == 0xFC and u(r, 8, 8) // 10**6 % w.DAY:
            out.append(CHECKPOINT(e, u(r, 8, 8)))
    m, above, needed = Model(**par), 0, 0

    def again(zero):
        z = Model(**par)
        for h, s in m.slots.items():
            z.slot(h).b[:] = s.b
        for a in range(m.A) if zero else ():
            z.auth(a).b[32:36], z.auth(a).b[38] = bytes(4), 0
        return z
    for i, r in enumerate(out):
        m.push(r)
        if r[22] == 0xFF and any(m.auth(a).standin_count for a in range(m.A)):
            above += 1
            x, y, differ = again(False), again(True), False
            for q in out[i + 1:]:
                differ |= x.push(q) != y.push(q) and q[22] == 1
                if q[22] == 0xFF:
                    break
            needed += differ
    return sum(r[22] == 0xFF for r in out), above, needed


def relation(at, above):
    """The sign that belongs between a value and its limit, from what the model does at the limit and one above it."""
    return {(True, False): '>', (False, False): '>='}.get((at, above), '?')


def ask(x, answer_ms=NEVER, before=(), **par):
    """The answer to a request for x cents after the requests `before`."""
    m = Model(**{**ex.BASE, **par})
    t = m.START_NS + 9 * ex.H
    m.push(OPENACC(1, 100_000, 15, t))
    for n, y in enumerate((*before, x)):
        got = m.push(DECIDE(1, m.P0 + n, y, t, answer_ms=answer_ms if n == len(before) else NEVER, issuer=1))
    return got


def requirements():
    """What the requirement lines of STANDIN state, from the layouts, the parameters the model accepts and what it does."""
    out, S = [], 'rules/stand-in-specs.md'
    text = open(os.path.join(ROOT, S), encoding='utf-8').read()
    comma = lambda v: format(v, ',')

    def says(n, pattern, *want):
        out.append((S, r'STANDIN-%03d\*\*[^\n]*?%s' % (n, pattern), tuple(str(x) for x in want)))
    def each(pattern, wanted):                              # every place of the pattern: one entry for each
        found = list(re.finditer(pattern, text))
        out.extend((S, pattern, tuple(map(str, wanted(g))), i, len(found)) for i, g in enumerate(found))
    # every field with its type and byte, wherever a line names them together
    field = r'`(AUTH|APPROVAL|LEDGER|WORLD)\.(\w+)` \(`([iu]\d+)` at byte (\d+)\)'
    each(field, lambda g: (g[1], g[2], 'iu'[not F[g[1]][g[2]][2]] + str(8 * F[g[1]][g[2]][1]), F[g[1]][g[2]][0]))
    r = DECIDE(0x01020304, 0x05060708, 0x1112, 0x2122232425262728, answer_ms=0x31323334, issuer=0x4142, merchant=0x51525354, mcc=0x6162)
    at = lambda v, n, first=64: r.index(v.to_bytes(n, 'little'), first)
    record = {'account_slot': ('u32', at(0x01020304, 4)), 'approval_slot': ('u32', at(0x05060708, 4)), 'merchant': ('u32', at(0x51525354, 4)),
              'mcc': ('u16', at(0x6162, 2)), 'issuer': ('u16', at(0x4142, 2)), 'answer_ms': ('u32', at(0x31323334, 4)),
              'domain_id': ('u32', at(0x01020304, 4, 0)), 'primary_value': ('i64', at(0x1112, 8, 0)), 'category_code': ('u16', 20)}
    field = r'`(\w+)` \(`([iu]\d+)` at record byte (\d+)\)'
    each(field, lambda g: (g[1], *record[g[1]]))
    # every code, state and flag that stands beside its name
    A = ex.A
    codes = dict(APPROVED=1, DECLINED_FUNDS=2, DECLINED_NOT_OPEN=3, DECLINED_NO_ROUTE=4, DECLINED_LIMIT=A.DECLINED_LIMIT, STANDIN_APPROVED=A.STANDIN_APPROVED,
                 STANDIN_DECLINED=A.STANDIN_DECLINED, UNLOGGED=15, **{k: getattr(A, k) for k in ('PENDING', 'OPEN', 'CLEARED', 'DECLINED', 'EXPIRED')})
    bits = {k: getattr(A, k).bit_length() - 1 for k in ('NO_APPROVAL', 'OVER_CLEARED', 'AFTER_END')}
    for name, v in {**codes, **bits}.items():
        each(r'(?:bit )?\b(\d+) \(?`%s`' % name, lambda g: (v if name in codes or g[0].startswith('bit') else 1 << v,))
    # the parameters: what the model accepts and what it refuses
    names = 'STANDIN_TIMER_MS', 'STANDIN_MAX_AMOUNT', 'STANDIN_DAY_SUM', 'STANDIN_DAY_COUNT'
    hi = {}

    def takes(k, v):
        try:
            return bool(Model(**{**ex.BASE, k: v}))
        except Refused:
            return False
    for n, k in enumerate(names, 1):
        lo, hi[k] = w.ACCEPTED[k.lower()]
        assert takes(k, lo) and takes(k, hi[k]) and not takes(k, lo - 1) and not takes(k, hi[k] + 1), k
        says(n, r'`%s` [^`]*`(\d+) \.\.= ([\d,]+)`' % k, lo, comma(hi[k]))
    says(5, r'`STANDIN_TIMER_MS` is in `(\d+) \.\.= ([\d,]+)`, `STANDIN_MAX_AMOUNT` and `STANDIN_DAY_SUM` are in `(\d+) \.\.= ([\d,]+)` and `STANDIN_DAY_COUNT` is in `(\d+) \.\.= (\d+)`',
         0, comma(hi[names[0]]), 0, comma(hi[names[1]]), 0, hi[names[3]])
    assert hi[names[1]] == hi[names[2]]
    s = w.STANDIN
    says(6, ', '.join(r'([\d,]+) for a missing `%s`' % k for k in names[:3]) + r' and (\d+) for a missing `STANDIN_DAY_COUNT`',
         comma(s['timer']), comma(s['max_amount']), comma(s['day_sum']), s['day_count'])
    # the signs at the limits
    no = lambda x, before=(), **k: ask(x, before=before, **k) != 'code 6'
    signs = (('x', 'STANDIN_MAX_AMOUNT', 36, relation(not no(500, STANDIN_MAX_AMOUNT=500), not no(501, STANDIN_MAX_AMOUNT=500))),
             ('standin_sum \\+ x', 'STANDIN_DAY_SUM', 37, relation(not no(300, (200,), STANDIN_DAY_SUM=500), not no(301, (200,), STANDIN_DAY_SUM=500))),
             ('standin_count \\+ 1', 'STANDIN_DAY_COUNT', 38, relation(not no(9, (9,), STANDIN_DAY_COUNT=2), not no(9, (9, 9), STANDIN_DAY_COUNT=2))))
    late = relation(ask(9, 700, STANDIN_TIMER_MS=700) == 'code 1', ask(9, 701, STANDIN_TIMER_MS=700) == 'code 1')
    for left, k, n, sign in signs:
        says(n, r'`%s (\S+) %s`' % (left, k), sign)
        says(39, r'`%s (\S+) %s`' % (left, k), {'>': '<=', '>=': '<'}[sign])
    D = 'rules/stand-in-design.md'
    out.append((D, r'\| 4 \| ' + ', or '.join(r'`%s (\S+) %s`' % x[:2] for x in signs) + r' \| (\d) `STANDIN_DECLINED`', (*(x[3] for x in signs), '7')))
    out.append((D, r'\| 2 \| `answer_ms (\S+) STANDIN_TIMER_MS`', ({'>': '<=', '>=': '<'}[late],)))
    out.append((S, r'`answer_ms (>=?) STANDIN_TIMER_MS`', (late,)))
    out.append((S, r'`answer_ms (<=?) STANDIN_TIMER_MS`', ({'>': '<=', '>=': '<'}[late],)))
    none = {ask(1, **{k: 0}) for k in names[1:]}
    out.append((D, r'A limit of 0 means that the network (\w+) approves', ('never' if none == {'code 7'} else 'not never',)))
    # which bytes are whose
    A_ = F['AUTH']
    end = lambda k, t=A_: t[k][0] + t[k][1] - 1
    first, last_ = A_['standin_sum'][0], end('standin_count')
    says(29, r'other than bytes (\d+) to (\d+) and (\d+) to (\d+) of an AUTH', first, last_, A_['request_limit'][0], end('limit_next'))
    says(51, r'other than bytes (\d+) to (\d+) unchanged', A_['cycle_requests'][0], end('limit_next'))
    says(52, r'bytes (\d+) to (\d+), `AUTH\.network_next`', A_['cycle_requests'][0], end('limit_next'))
    P_, L_ = F['APPROVAL'], F['LEDGER']
    says(57, r'for an `ACCOUNT_OPEN`, bytes (\d+), (\d+), (\d+) to (\d+) and (\d+) to (\d+); for an `AUTH_DECIDE`, bytes (\d+) to (\d+), (\d+) to (\d+), (\d+) to (\d+) and (\d+) to (\d+); '
         r'for an `AUTH_RECORD`, bytes (\d+) and (\d+) to (\d+); for a `CLEARING`, bytes (\d+) and (\d+) to (\d+); for a `PAYMENT`, bytes (\d+) to (\d+); for a `LIMIT_SET`, bytes (\d+) to (\d+); for an `ADVICE`, byte (\d+)',
         A_['status'][0], A_['cycle_day'][0], A_['open_to_buy'][0], end('open_to_buy'), A_['credit_limit'][0], end('credit_limit'),
         A_['window_next'][0], end('window_next'), A_['decision_log'][0], end('decision_log'), A_['holds_window'][0], last_, A_['cycle_requests'][0], end('limit_next'),
         P_['legs'][0], P_['mcc'][0], end('merchant', P_), P_['legs'][0], P_['clearing_amount'][0], end('clearing_s', P_),
         L_['payments_u48'][0], end('payment_next', L_), A_['request_limit'][0], end('request_limit'), P_['legs'][0])
    says(72, r'bytes (\d+) to (\d+) of AUTH slots and bytes (\d+) to (\d+) and (\d+) of AUTH', A_['cycle_requests'][0], end('cycle_requests'), first, end('standin_sum'), A_['standin_count'][0])
    for k, by in (('standin_sum', 'I, S'), ('network_next', 'I'), ('standin_count', 'I, S')):
        out.append((D, r'\| (\d+) \| u(\d+) \| `%s` \| (\w+(?:, \w+)?) \|' % k, (str(A_[k][0]), str(8 * A_[k][1]), by)))
    out.append((D, r'\| (\d+) \| u8 \| reserved \|', (str(last_ + 1),)))
    out.append((D, r'Payload `(\d+)\.\.(\d+)` of `AUTH_DECIDE` and `AUTH_RECORD` \(record bytes (\d+) to (\d+)\)',
                tuple(str(record['answer_ms'][1] + x) for x in (-64, -60, 0, 3))))
    # response codes: what seeded streams show
    seen, become = collections.defaultdict(set), collections.defaultdict(set)
    for seed in range(120):
        d, recs = streams.make(seed)
        if d['R'] < 6:
            continue
        m = Model(**d)
        for r in recs:
            sent = len(m.egress)
            got = m.push(r)
            if got.startswith('code'):
                a, n = divmod(u(r, 68, 4) - m.P0, m.N)
                kind = 'no route' if u(r, 78, 2) != 1 + a % m.I else 'late' if u(r, 80, 4) > m.TIMER else 'in time'
                seen[kind].add(int(got[5:]))
                seen['logged'].add(int(got[5:]))
                if len(m.egress) > sent:
                    seen['emitted'].add(int(got[5:]))
        for a in range(m.A):
            for n in range(m.N):
                q = m.approval(a, n)
                if q.legs & 1 and q.response:
                    become[q.state].add(q.response)
                if q.state in (1, 4):
                    seen['held', q.response].add(q.legs >> 2 & 1)
    route, intime, late_, logged, sent = (sorted(seen[k]) for k in ('no route', 'in time', 'late', 'logged', 'emitted'))
    yes, no_ = [k for k in late_ if k in sent], [k for k in late_ if k not in sent]
    own = [k for k in sent if k not in yes]
    down = sorted(become[3])
    says(30, r'shall take (\d) \(`DECLINED_NO_ROUTE`\)', *route)
    says(31, r'use its response code \((\d), (\d), (\d) or (\d)\)', *intime)
    says(33, r'response code (\d) when the network approves and (\d) when the network declines, never (\d), (\d), (\d) or (\d)\.', *yes, *no_, *intime)
    says(44, r"the network's answer, (\d) or (\d), stand", *late_)
    says(45, r'given response code (\d) or (\d),', *late_)
    says(46, r'gives \((\d) to (\d)\) into log entry', logged[0], logged[-1])
    says(47, r'when response code (\d) is written', *yes)
    says(48, r'when response code (\d) is written', *no_)
    for n in (49, 50):
        says(n, r'when response code (\d) or (\d) is written', *late_)
    says(53, r'writes response code (\d) or (\d) into', *sent)
    code = r'`APPROVAL\.response` \(`u8` at byte 49\)'
    says(58, r'bits (\d) and (\d) of `APPROVAL\.legs` \(`u8` at byte 0\) set and %s (\d), the card' % code, A.RECORDED.bit_length() - 1, A.ADVISED.bit_length() - 1, *yes)
    for n in (59, 60, 61, 67):
        says(n, r'%s (\d) ' % code, *yes)
    for n in (62, 65):
        says(n, r'%s (\d) (?:and|that)' % code, *yes)
    issuer = [k for k in down if k < min(late_)]
    says(63, r'%s of (\d) to (\d) or (\d) to (\d+) \((\d) to (\d+), which' % code, issuer[0], issuer[-1], no_[0], down[-1], max(late_) + 1, down[-1] - 1)
    says(67, r'has for an approval with `response` (\d)\.', *own)
    says(71, r'entries that are (\d) only, so that an entry that is (\d) never', *own, *yes)
    for n in (76,):
        says(n, r'%s (\d), bit' % code, *yes)
    says(77, r'%s other than (\d) and (\d+) shall have a `response` of (\d) or (\d) if' % code, *route, down[-1], *late_)
    assert seen['held', yes[0]] == {1} and set(become[1]) == set(sent)
    for n in (79, 81, 84):
        says(n, r'%s either (\d), or (\d) with' % code, *own, *yes)
    says(80, r'%s that is none of (\d), (\d) and (\d),' % code, 0, *own, *yes)
    says(82, r'only if `response` is (\d) and bit (\d) of', *yes, A.ADVISED.bit_length() - 1)
    says(83, r'%s (\d) or (\d) together' % code, *sent)
    says(83, r'`u64` at byte 16\) is (\d) or (\d); an entry `i` that is (\d) or (\d) with', *sent, *sent)
    says(85, r'%s is not (\d), and (\d) or (\d) where it is (\d)\.' % code, *yes, 0, A.NO_APPROVAL, *yes)
    # the known bytes of an advice
    r = ADVICE(1, 7, 15_000, A.ts('2028-01-01T09:45:00'), issuer=1, merchant=77, mcc=5411, seq=1_009)
    says(25, r'as the record bytes `([0-9a-f ]+)` followed by (\d+) zero bytes, with `record_crc32 = 0x([0-9A-F]+)`',
         ' '.join(r[i:i + 16].hex() for i in range(0, 80, 16)), 48, '%08X' % u(r, 40, 4))
    assert not any(r[80:])
    return out


def versions():
    """('1, 2, 3, 4 or 5', '6'): the versions without stand-in and those with it, by whether a request may carry an answer time."""
    with_ = []
    for v in range(1, 7):
        m = Model(**{**ex.BASE, 'R': v})
        m.push(DECIDE(1, m.P0, 100, m.START_NS, answer_ms=1, issuer=1))
        with_ += [v] * (not m.dlq)
    without = [str(v) for v in range(1, 7) if v not in with_]
    return ', '.join(without[:-1]) + ' or ' + without[-1], ' or '.join(map(str, with_))


def world():
    """What the world leaf states of version 6: settings, the set `standin`, draws and the citations of its floor."""
    out, W_, S = [], 'world/world-design.md', 'world/world-specs.md'
    comma = lambda v: format(v, ',')
    for name, k in w.LINES.items():
        lo, hi = w.ACCEPTED[name]
        out.append((W_, r'\| `%s` \| ([\d,]+) \| `(\d+) … ([\d,]+)`' % name, (comma(w.STANDIN[k]), str(lo), str(hi) if hi == 1000 else comma(hi))))
    out.append((W_, r'With the defaults they are:\n\n```\n' + ''.join(r'%s = (\d+)\n' % n for n in w.LINES) + '```', tuple(str(w.STANDIN[k]) for k in w.LINES.values())))
    p, q = w.standin, {**w.old.limits, **w.STANDIN}
    iso = lambda d: (w.old.E0 + w.old.datetime.timedelta(days=d)).isoformat()
    names = dict(rules_version='R', accounts='accounts', settlement_period_s='P', burst_permille='burst', uncleared_permille='uncleared', request_limit_permille='limit_permille',
                 request_limit_first_day='limit_first', request_limit_spread_days='limit_spread', **{n: k for n, k in w.LINES.items()})
    value = {n: str(p[k]) for n, k in names.items() if p[k] != q[k]}
    value['end_date'] = iso(p['end'])
    for n, k in (('cycle_day', 'cycle_day'), ('burst_size', 'burst_size'), ('request_limit', 'limit_range')):
        value.update({n + '_min': str(p[k][0]), n + '_max': str(p[k][1])})
    known = {*names.values(), 'end', 'cycle_day', 'burst_size', 'limit_range', 'limit_bands', 'classes'}
    assert {k for k in p if p[k] != q.get(k)} <= known
    the_set = r'\*\*The set `standin`\*\*[^\n]*?'
    for n, v in value.items():
        out.append((W_, the_set + r'`%s = ([\d-]+)`' % n, (v,)))
    band = lambda b: ', '.join(comma(x) for x in b)
    out.append((W_, the_set + r'`limit_bands` \(([\d, ]+)\)', (band(p['limit_bands'][0]),)))
    out.append((W_, the_set + r'`activity_classes` \(([\d, ]+)\), \(([\d, ]+)\)', tuple(band(b) for b in p['classes'])))
    line = r'WORLD-465\*\*[^\n]*?'
    out.append((S, line + r'rules version (\d), (\d+) accounts, dates ([\d-]+) to ([\d-]+), ', (str(p['R']), str(p['accounts']), iso(p['start']), iso(p['end']))))
    for n in ('settlement_period_s', 'standin_timer_ms', 'standin_max_amount', 'standin_day_sum', 'standin_day_count', 'outage_permille', 'outage_max_s', 'advice_delay_max_s'):
        out.append((S, line + r'`%s = (\d+)`' % n, (str(p[{**names}[n]]),)))
    # the draws, in the order in which the generator makes them
    made = {}

    class Told(w.old.Draw):
        def __init__(self, seed, *key):
            super().__init__(seed, *key)
            self.calls = made.setdefault(key[0], set())
            self.mine = ()

        def chance(self, x): self.mine += (('chance', x),); return super().below(1000) < x

        def below(self, x): self.mine += (('below', x),); self.calls.add(self.mine); return super().below(x)
    keep, w.Draw = w.Draw, Told
    try:
        recs, _, n = w.generate(p)
    finally:
        w.Draw = keep
    word = {('chance', p['outage_permille']): 'chance(outage_permille)', ('below', w.DAY): 'below(86,400,000)', ('below', p['outage_s']): 'below(outage_max_s)',
            ('chance', p['slow_permille']): 'chance(answer_slow_permille)', ('below', p['slow']): 'below(answer_slow_max_ms)', ('below', p['usual']): 'below(answer_usual_max_ms)',
            ('below', p['advice_s']): 'below(advice_delay_max_s)'}
    longest = max(made[14], key=len)
    silence = [word[c_] for c_ in longest]
    slow, usual = sorted((word[x[-1]] for x in made[15]), key=lambda x: 'slow' not in x)
    assert all(word[x[0]] == 'chance(answer_slow_permille)' for x in made[15]) and [word[x[0]] for x in made[16]] == ['below(advice_delay_max_s)']
    draws = r'`(\w+\([\w,]+\))`'
    out.append((W_, r'\| `OUTAGE` \| (\d+) \|[^|]*\| ' + '; '.join([draws] * 3) + r' \|', ('14', *silence)))
    out.append((W_, r'\| `ANSWER` \| (\d+) \|[^|]*\| %s; %s when slow, else %s \|' % (draws, draws, draws), ('15', 'chance(answer_slow_permille)', slow, usual)))
    out.append((W_, r'\| `ADVICE_DELAY` \| (\d+) \|[^|]*\| ' + draws + r' \|', ('16', 'below(advice_delay_max_s)')))
    out.append((S, r'WORLD-478\*\*[^\n]*?`OUTAGE`, number (\d+),[^\n]*?the draws %s, %s and %s,' % (draws, draws, draws), ('14', *silence)))
    out.append((S, r'WORLD-479\*\*[^\n]*?`ANSWER`, number (\d+),[^\n]*?in this order, %s and `(below)\(w\)`, with `w = (\w+)` where the first hits and `(\w+)` otherwise' % draws,
                ('15', 'chance(answer_slow_permille)', 'below', slow[6:-1], usual[6:-1])))
    out.append((S, r'WORLD-483\*\*[^\n]*?`1 \+ %s` seconds, drawn from the stream keyed by the concern `ADVICE_DELAY`, number (\d+)' % draws.replace('`', ''), ('below(advice_delay_max_s)', '16')))
    out.append((W_, r'There are ([\d,]+) records, and (\w+) settlement steps a day', (comma(len(recs)), WORDS[86_400 // p['P']])))
    # what a clearing repeats of its request, and at which versions that is less than the whole payload
    asked = {u(r, 68, 4): r for r in recs if r[22] == 1 and r[20] == 2}
    pairs = [(r, asked[u(r, 68, 4)]) for r in recs if r[22] == 1 and r[20] == 4]
    cut = min(i for r, q_ in pairs for i in range(64) if r[64 + i] != q_[64 + i])
    assert not any(any(r[64 + cut:]) for r, _ in pairs)
    lower, higher = versions()
    for n, start in (('059', 'Where the rules version is'), ('171', 'Where the base stream has rules version')):
        out.append((S, r'WORLD-%s\*\* — %s ([\d, or]+), ' % (n, start), (lower,)))
    top = re.search(r'RULES_VERSIONS: \[u32; \d+\] = \[([\d, ]+)\];', open(os.path.join(ROOT, 'engine/engine-design.md'), encoding='utf-8').read())[1]
    from_six = [v for v in top.split(', ') if int(v) >= int(higher)]
    top = from_six[-1]
    out.append((S, r"WORLD-127\*\* — Where the manifest's rules version is none of ([\d, and]+), if", (', '.join(from_six[:-1]) + ' and ' + top,)))
    for n, start in (('536', 'Where the rules version is'), ('537', "Where the manifest's rules version is"), ('538', 'Where the base stream has rules version')):
        out.append((S, r'WORLD-%s\*\* — %s ([\d, or]+), [^\n]*?payload bytes `(\d+)\.\.(\d+)`' % (n, start), (higher if n != '538' else ', '.join(from_six[:-1]) + ' or ' + top, '0', str(cut))))
    for n in ('536', '538'):
        out.append((S, r'WORLD-%s\*\*[^\n]*?zero in its payload bytes `(\d+)\.\.(\d+)`' % n, (str(cut), '64')))
    for start in (r"3\. \*\*Clearing\.\*\*[^\n]*?with the request's amount and its", r'\| W14 \|[^\n]*? at version 6', r'\| 20 \| `orphan_clearing` \|[^\n]*? amount and'):
        out.append((W_, start + r' payload bytes `(\d+)\.\.(\d+)`', ('0', str(cut))))
    # each row of the stand-in floor cites the line that asks for it
    specs = open(os.path.join(ROOT, S), encoding='utf-8').read()
    for row, asks in (('The network lends what is not there', 'above what its account had left'), ('The network does not know the limit', '`request_limit` was above 0 and used up'),
                      ('Each limit refuses alone', 'for each of the three limits of the network'), ('The gap at a barrier', 'there shall be a CHECKPOINT at which an approval with `response` 6'),
                      ('All ends', 'there shall be at the end an approval with `response` 6 in `state` 0'), ('An advice behind its clearing', 'after its clearing and in a later window'),
                      ('The issuer is back on the same day', 'the network had approved another request since'), ('On the bill', 'a `late_fee` above 0 on a statement and a posted approval')):
        at, = [g[1] for g in re.finditer(r'WORLD-(\d+)\*\*([^\n]*)', specs) if asks in g[2]]
        out.append((W_, r'\| %s \(`NC-GYM-CARD-WORLD-(\d+)`\) \|' % row, (at,)))
    at, = [g[1] for g in re.finditer(r'WORLD-(\d+)\*\*([^\n]*)', specs) if 'shall draw the clearing of a request that the network approved' in g[2]]
    out.append((W_, r'\*\*The clearing\*\* of an approval by the network is drawn like any other \(`NC-GYM-CARD-WORLD-(\d+)`\)', (at,)))
    return out


def facts():
    """[(document, pattern, the groups wanted[, which of the pattern's places in the document, how many there are])]"""
    out = requirements() + world()
    comma = lambda v: format(v, ',')

    def says(doc, pattern, *want):
        out.append((doc, pattern, tuple(str(x) for x in want)))
    D, E, P, W_ = 'rules/stand-in-design.md', 'rules/stand-in-examples.md', 'proof/proof-design.md', 'world/world-design.md'
    base, m = ex.BASE, Model(**ex.BASE)
    says(E, r'Then `C = (\d+)` and `slot_count = (\d+)`: WORLD 0; AUTH (\d+), (\d+); LEDGER (\d+), (\d+); STATEMENT (\d+), (\d+); APPROVAL (\d+) to (\d+) for account 0 and (\d+) to (\d+) for account 1',
         m.C, m.slot_count, 1, 2, 3, 4, 5, 6, m.P0, m.P0 + m.N - 1, m.P0 + m.N, m.slot_count - 1)
    says(E, r'has slot `(\d+) \+ n`', m.P0)
    for k in ('A', 'DAYS', 'N', 'I', 'R', 'RUN_TAG', 'LATE_FEE_FIRST', 'LATE_FEE_REPEAT', 'HOLD_DAYS', *c.NAMES):
        if k in base:
            says(E, r'(?s)Common to all.*?`%s = ([\d,]+)`' % k, comma(base[k]))
    # who answers on which day, counted from the runs
    played = {}
    for s in ex.sections():
        n = s.split('.')[0]
        if n not in ex.SPECIAL:
            par, recs = ex.stream(s)
            x = Model(**par)
            for r in recs:
                x.push(r)
            played[n] = par, recs, x

    def day(n, iso):                                        # approvals by the network with a time of that day
        par, recs, x = played[n]
        t = ex.A.ts(iso)
        return sum(r[22] == 1 and r[20] == 2 and t <= u(r, 8, 8) < t + 86_400 * 10**9 and x.slot(u(r, 68, 4)).response == 6 for r in recs)
    for n, text, iso in (('S46', '2 January', '2028-01-02T00:00:00'), ('S47', '1 January', '2028-01-01T00:00:00')):
        says(E, r'(?s)### %s\..*?(\w+) approvals carry times of %s, with a limit of (\w+)' % (n, text), WORDS[day(n, iso)].capitalize(), WORDS[played[n][0]['STANDIN_DAY_COUNT']])
    x = played['S62'][2]
    says(E, r'There are (\w+) statements for each account here, so the APPROVAL slots of account 0 begin at (\d+)', WORDS[x.C], x.P0)
    asked = [(u(r, 68, 4) - played['S65'][2].P0) % 300 for r in played['S65'][1] if r[22] == 1 and r[20] == 2]
    top = next(q for q in asked if q > 16)                  # the first request beyond the log
    says(E, r'Request (\d+) leaves (\d+) numbers out', top, top - sum(q < top for q in set(asked[:asked.index(top)])))
    added = sum(len(l) for _, l in w.additions({**w.old.limits, **w.STANDIN, 'R': 6}, [], dict(advices=0, advices_beyond_range=0)))
    says(E, r'the (\w+) lines that version 5 does not have', WORDS[added])
    # the rules design
    for k, d in (('STANDIN_TIMER_MS', 'timer'), ('STANDIN_MAX_AMOUNT', 'max_amount'), ('STANDIN_DAY_SUM', 'day_sum'), ('STANDIN_DAY_COUNT', 'day_count')):
        lo, hi = w.ACCEPTED[k.lower()]
        says(D, r'\| `%s` \| [^|]* \| `(\d+) \.\.= ([\d,]+)` \| ([\d,]+) \|' % k, lo, comma(hi), comma(w.STANDIN[d]))
    s = w.STANDIN
    says(D, r'HR-S2 [^\n]*\| ([\d,]+) ms', comma(s['timer']))
    says(D, r'HR-S3 \| Limits \| ([\d,]+) cents for one approval, ([\d,]+) cents and (\w+) approvals', comma(s['max_amount']), comma(s['day_sum']), WORDS[s['day_count']])
    says('decisions/stand-in.md', r'a timer of ([\d,]+) ms, an approval of at most ([\d,]+) cents, and at most ([\d,]+) cents and (\w+) approvals',
         comma(s['timer']), comma(s['max_amount']), comma(s['day_sum']), WORDS[s['day_count']])
    titles = {n: s.split('\n')[0] for s in ex.sections() for n in [s.split('.')[0]]}
    named = lambda *words: [n for word in words for n, title in titles.items() if word in title]
    for row, *words in ((r'\*\*Request limit\*\*, version 5', "the network's answer stands", 'declines uses one up'),       # section 7
                        ('— on a request that is not routed', 'wrong issuer number at a limit'), ('— on a repeat', 'from before the limit'),
                        ('— beyond the log', 'Beyond the log and under a limit'), ('— on a request the network declines', 'Declined by the network at'), ('— after the reset', 'outlives the reset'), (r'\*\*Expiry\*\*, version 4', 'never advised waits'),
                        ('— an advice after that day', 'after the day on which the hold'), ('— a clearing after the end of an advised hold', 'hold that has ended'),
                        (r'\*\*Late fee\*\*, version 3', 'late fee'), (r'\*\*Payments out of turn\*\*, version 3', 'payment out of turn'),
                        (r'\*\*A stop\*\*, every version', 'A stop in the middle', "both parties' books open")):
        n = named(*words)
        says(D, r'\| %s \|[^\n]*\| %s \|\n' % (row, ', '.join([r'(S\d+)'] * len(n))) if row.startswith('—') or 'stop' in row else
             r'\| %s[^\n]*\| %s \|\n' % (row, ', '.join([r'(S\d+)'] * len(n))), *n)
    says(D, r'a UTC day meets at most two sets of limits \(example (S\d+)\)', *named('Two sets of limits'))
    says(D, r'It uses the new counters \(example (S\d+)\)', *named('behind the TICK that closed'))
    says(D, r'whose answer depends on the counters \(example (S\d+)\)', *named('A stop in the middle'))
    says(D, r'says nothing about these (\w+) bytes', WORDS[4 + 1])
    # the world design
    says(W_, r'version 6 (\w+) more, after those', WORDS[len(w.KINDS)])
    says(W_, r'a version 6 manifest (\w+) more, a version 7 manifest', WORDS[added])
    says(W_, r'and (\w+) more\. (\w+) are parameter lines, directly after `request_limit_spread_days`', WORDS[added], WORDS[len(w.LINES)].capitalize())
    says(W_, r'Version 6 adds the kinds (\d+) to (\d+)', min(w.KINDS), max(w.KINDS))
    for k, name in w.KINDS.items():
        says(W_, r'\| %d \| `(\w+)` \|' % k, name)
    says(W_, r'MUTATION_KINDS: \[&str; (\d+)\]', len(re.findall(r"^\| \d+ \| `\w+` \|", documents()[W_], re.M)))
    # the proof design
    streams = [n for n in (s.split('.')[0] for s in ex.sections()) if n not in ex.SPECIAL]
    says(P, r'S44, S45 and S66 are about parameters[^\n]*?The other \*\*(\d+)\*\* are one stream each, (S\d+) at rules version 5', len(streams), *[n for n in streams if played[n][0]['R'] == 5])
    says('proof/proof-specs.md', r'fail if it ran other than (\d+) stand-in cases', len(streams))
    all_, above, needed = noon()
    says(P, r'find (\d+) of its (\d+) barriers with a counter above 0, and (\d+) on which an answer depends', above, all_, needed)
    says(P, r'`hostile-standin` and one for each of the (\w+) new mutation kinds', WORDS[len(w.KINDS)])
    parts = 2**3
    says(P, r'and 18 for each of the seven others, (\d+) in all', 6 + (parts - 1) * 18)
    says(P, r'\| `matrix` \| `standin`, (\d+) cells', parts + 1 + 16)
    says('proof/proof-specs.md', r'its \*cases\* are the (\d+) of `proof-design\.md` §11\.4, of which (\d+) run below', 7 * 2 * 2 + 11 * 4, 7 * 2 * 2)
    d, recs = ex.stream(ex.named('S41'))
    x = Model(**d)
    for r in recs:
        x.push(r)
        if r[22] == 0xFF:
            break
    a = x.auth(0)
    says(P, r'Its image has `standin_sum` ([\d,]+) and `standin_count` (\d+)', comma(a.standin_sum), a.standin_count)
    for name, (slot, off, size, v), ingress, want in c.PLANTED:
        if slot == 1:
            field = {32: '`standin_sum`', 36: '`network_next`', 38: '`standin_count`', 39: 'reserved byte 39'}[off]
            says(P, r'\| %s \| ([\d,]+) \| %s \| (\w+) \| (\w+) \|' % (field, comma(v)), comma(u(x.slot(slot).b, off, size)), 'yes' if ingress else 'no', want.replace('INV-013', 'V13'))
    x, _, _, rows = c.well_formed_images()
    (three, _, _), (four, _, _), (five, _, _) = rows
    says(P, r'\| `standin_sum` and `standin_count` of AUTH slot (\d+) \| 0 and 0 \| (\d) and (\d) \| the ingress \| (\w+) \|', three[0][0], three[0][3], three[1][3], rows[0][2])
    says(P, r'\| `request_amount` of APPROVAL slot (\d+), which waits for its advice \| ([\d,]+) \| ([\d,]+) \| the ingress and the egress file \| (\w+) \|',
         four[0][0], comma(x.slot(four[0][0]).request_amount), comma(four[0][3]), rows[1][2])
    says(P, r'\| `flags` of APPROVAL slot (\d+), `CLEARED` with `response` 1 \| (\d) \| (\d) \|', five[0][0], x.slot(five[0][0]).flags, five[0][3])
    # the flags of a well-formed stream, as the approvals of `standin` have them at its end
    lower, higher = versions()
    flags = {(q.response, q.flags) for q in map(x.slot, range(x.P0, x.slot_count)) if q.flags}
    (code, flag), = flags
    name, = [k for k in ('NO_APPROVAL', 'OVER_CLEARED', 'AFTER_END') if getattr(ex.A, k) == flag]
    PS = 'proof/proof-specs.md'
    says(PS, r'PROOF-186\*\*[^\n]*? or, where the rules version of the manifest is ([\d, or]+), when an approval has a flag set\.', lower)
    says(PS, r'PROOF-1376\*\* — Where the rules version of the manifest is (\d) and[^\n]*? `response` is not (\d) has a flag set, or one whose `response` is (\d) has another flag set than `(\w+)`\.',
         higher, code, code, name)
    says(P, r'at version (\d) `(\w+)` is allowed on an approval with `response` (\d), and nothing else', higher, name, code)
    # P6 runs with as many operators as the engine leaf gives that version
    chain = re.search(r'three up to 4, (\w+) from 5 on', open(os.path.join(ROOT, 'engine/engine-design.md'), encoding='utf-8').read())[1]
    says(PS, r'PROOF-397\*\*[^\n]*? set `(\w+)` at rules version (\d) [^\n]*? in the partition `(\d)` at batch size (\d)\.', 'standin', w.standin['R'], WORDS.index(chain), 1)
    says(P, r'\| P6 \|[^\n]*? over the set `(\w+)` at rules version (\d) and in the partition `(\d)`', 'standin', w.standin['R'], WORDS.index(chain))
    # S12: at the TICK of START_NS the counters stand, so VS3 leaves that barrier out
    d, recs = ex.stream(ex.named('S12'))
    x, stands = Model(**d), None
    for r in recs:
        x.push(r)
        if r[22] == 0xFC and u(r, 8, 8) == x.START_NS:
            stands = x.auth(0).standin_count > 0
    word = 'not' if stands else 'also'
    says(P, r'\| VS3 \|[^\n]*?stands at 00:00 UTC and (\w+) at `START_NS`', word)
    says('proof/proof-specs.md', r'PROOF-1342\*\*[^\n]*?stands at 00:00 UTC and (\w+) at `START_NS`', word)
    says(D, r'\| VS3 \| after a step at midnight, (other than) the one at `START_NS`', 'other than' if stands else 'also')
    # what two documents say of one plan
    text = open(os.path.join(ROOT, 'proof/proof-specs.md'), encoding='utf-8').read()
    says(P, r'`standin-noon`: (\d+) seeds with (\d+) kills each', *re.search(r'PROOF-1336\*\*[^\n]*?`standin-noon` under (\d+) seeds with (\d+) kills', text).groups())
    return out


def mutants(docs):
    """The table of stand-in mutants names each misreading of standin_check.py, with an example that it breaks."""
    t = docs['proof/proof-design.md'].split('Stand-in has these mutants')[1].split('\n\n')[1]
    rows = {k[0].upper() + k[1:]: n for k, n in re.findall(r'^\| (.*?) \| (S\d+)', t.replace('| `network_next`', '| network_next').replace('| `window_next`', '| window_next'), re.M)}
    err = [('mutant without a row', x[0]) for x in c.W if x[0][0].upper() + x[0][1:] not in rows]
    for what, *pairs in c.W:
        n = rows.get(what[0].upper() + what[1:])
        if n and not c.broken(ex.named(n), lambda d, mod=c.plant(pairs): c.new_b(d, mod)):
            err.append(('passes the example named', what, n))
    print(len(c.W), 'misreadings,', len(rows), 'rows that name an example')
    return err


def place(text, pattern, nth=0, places=None):
    found = list(re.finditer(pattern, text))
    return found[nth] if nth < len(found) and places in (None, len(found)) else None


def told(docs, found):
    err = []
    for doc, pattern, want, *nth in found:
        got = place(docs[doc], pattern, *nth)
        if not got or got.groups() != want:
            err.append((doc, pattern[:70], 'text', got and got.groups(), 'worked out', want))
    return err


def planted(docs, found):
    n, silent = 0, []
    for doc, pattern, want, *nth in found:
        got = place(docs[doc], pattern, *nth)
        for k in range(1, len(want) + 1):
            a, b = got.span(k)
            old = got[k]
            new = format(int(old.replace(',', '')) + 1, ',' if ',' in old else 'd') if re.fullmatch(r'[\d,]+', old) else \
                'S%d' % (int(old[1:]) + 1) if re.fullmatch(r'S\d+', old) else old + 'x'
            n += 1
            if not told({**docs, doc: docs[doc][:a] + new + docs[doc][b:]}, [(doc, pattern, want, *nth)]):
                silent.append((doc, old))
    print(n, 'numbers and names changed, one at a time;', len(silent), 'not noticed')
    return silent


def main(cmd):
    docs = documents()
    if cmd == 'lines':
        err = lines(docs)
    elif cmd == 'facts':
        found = facts()
        print(len(found), 'places,', sum(len(f[2]) for f in found), 'numbers and names')
        err = told(docs, found) + mutants(docs)
    else:
        err = planted(docs, facts())
    for e in err:
        print('  ', *e)
    print(cmd, 'FAILED' if err else 'ok')
    return not err


if __name__ == '__main__':
    sys.exit(not main((sys.argv[1:] or ['lines'])[0]))
