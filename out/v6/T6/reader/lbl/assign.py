"""Assignment of the old lines that version 6 reaches to the lanes of P6.md.
Used by make.py. Inputs: ../../reopened.txt (T6), cites.tsv (which source areas cite each id, by grep),
the specs files of the repository given as argument (head a3964d8f of cc/v6)."""
import re, os, collections

HERE = os.path.dirname(os.path.abspath(__file__))
EXTRA_OPEN = ['RULES-AUTH-052', 'RULES-AUTH-054']          # opened by b1d502ea, "R >= 2" without an end
YEAR_CHANGE = ['ENGINE-RUN-045', 'ENGINE-RUN-137', 'ENGINE-RUN-222', 'PROOF-174', 'PROOF-573']

def read_specs(repo):
    d0 = os.path.join(repo, 'docs/intent/gym/card-year')
    info = {}
    for d, _, fs in os.walk(d0):
        for f in sorted(fs):
            if not f.endswith('-specs.md'): continue
            sec = sub = ''
            for n, l in enumerate(open(os.path.join(d, f), encoding='utf-8'), 1):
                if l.startswith('## '): sec, sub = l[3:].strip(), ''
                elif l.startswith('### '): sub = l[4:].strip()
                m = re.match(r'- \[(.)\] \*\*NC-GYM-CARD-([A-Z-]+\d+)\*\* — (.*)', l)
                if m: info[m.group(2)] = dict(file=f, sec=sec, sub=sub, mark=m.group(1), n=n, text=m.group(3))
    return info

def read_reopened():
    rows = {}
    for l in open(os.path.join(HERE, '../../reopened.txt'), encoding='utf-8'):
        p = l.rstrip('\n').split('\t')
        if p[2] == '6': rows[p[0]] = dict(cls=p[1], upto=p[3])
    for i in EXTRA_OPEN: rows[i] = dict(cls='open-ended', upto='no end')
    return rows

def read_cites():
    c = {}
    for l in open(os.path.join(HERE, 'cites.tsv'), encoding='utf-8'):
        i, s = l.rstrip('\n').split('\t')
        c[i] = {k: int(v) for k, v in (x.split('=') for x in s.split())}
    return c

NOT_ORACLE = {'RULES-WIRE-013', 'RULES-WIRE-143', 'RULES-STMT-063', 'RULES-STMT-064', 'RULES-STMT-103',
              'RULES-INV-019', 'RULES-INV-020', 'RULES-INV-021', 'RULES-LIFE-003', 'RULES-LIFE-004'}
W6_ENGINE = {'ENGINE-RUN-036', 'ENGINE-RUN-145', 'ENGINE-RUN-146', 'ENGINE-RUN-148',
             'ENGINE-RUN-202', 'ENGINE-RUN-207', 'ENGINE-RUN-209'}
W6_RULES_BY_HAND = {'RULES-LIMIT-004', 'RULES-LIMIT-005'}
PROOF_LANE = {}
for lane, nums in {
    'J6a': '004 050 575 577 646 666',
    'C6': '579 580 582 583 584 585 1052 1053 1055 1170 1194 1196 1240 1242 1243 '
          '175 176 182 586 587 588 589 590 591 644 1056 1171 1174 1197 1198 1200 1270 1271 1272 1278',
    'X6': '639 1068 1177 1234',
    'O6': '206 597 1065 1067 1205',
    'S6': '083 088 397 435 642 1253',
}.items():
    for n in nums.split(): PROOF_LANE['PROOF-' + n] = lane

def is_invariant(i, s):
    return i.startswith('RULES-') and s['sec'] in ('INV: invariants V1 to V25', 'LIFE: invariants', 'LIMIT: invariants')

def assign(repo):
    info, rows, cites = read_specs(repo), read_reopened(), read_cites()
    out = collections.OrderedDict()
    for i in sorted(rows, key=lambda i: (info[i]['file'], info[i]['n'])):
        s, c = info[i], cites.get(i, {})
        r = dict(id=i, **s, **rows[i], cites=c, oracle='-', pipe='-', proof='-')
        pipe_e = any(k in c for k in ('ops', 'settle', 'run', 't:ops', 't:settle', 't:request-limit', 't:run-start', 't:run-assemble'))
        impl_e = any(k in c for k in ('ops', 'settle', 'run'))
        pipe_w = 'wire' in c or 't:wire' in c
        if i.startswith('WORLD-'):
            r['holder'] = 'G6'
        elif i.startswith('PROOF-'):
            r['holder'] = PROOF_LANE[i]
        elif i.startswith('ENGINE-'):
            r['holder'] = 'W6' if i in W6_ENGINE else 'E6'
            r['pipe'] = r['holder']
        else:
            if i not in NOT_ORACLE and 'oracle' in c: r['oracle'] = 'O6'
            if i in W6_RULES_BY_HAND or ('wire' in c and not impl_e): r['pipe'] = 'W6'
            elif pipe_e or pipe_w: r['pipe'] = 'E6' if pipe_e else 'W6'
            if 'p:check' in c: r['proof'] = 'C6'
            if 'p:report_cmd' in c: r['proof'] = 'C6'
            if is_invariant(i, s):
                r['holder'] = 'J6b'; r['kind'] = 'invariant'
            elif i in ('RULES-INV-019', 'RULES-INV-020', 'RULES-INV-021'):
                r['holder'] = 'C6'; r['kind'] = 'checker'
            elif i in ('RULES-STMT-063', 'RULES-STMT-064', 'RULES-STMT-103'):
                r['holder'] = 'C6'; r['kind'] = 'text'; r['oracle'] = '-'
            elif i in ('RULES-WIRE-013', 'RULES-WIRE-143', 'RULES-LIFE-003'):
                r['holder'] = 'J6a'; r['kind'] = 'command'; r['proof'] = 'J6a'
                r['pipe'] = 'G6' if i != 'RULES-WIRE-013' else 'W6'
            elif i == 'RULES-LIFE-004':
                r['holder'] = 'E6'; r['kind'] = 'manifest'; r['pipe'] = 'E6'
            else:
                r['holder'] = 'J6a'; r['kind'] = 'both'
                assert r['oracle'] == 'O6' and r['pipe'] in ('W6', 'E6'), (i, c)
        out[i] = r
    return out, info, cites

if __name__ == '__main__':
    import sys
    a, info, cites = assign(sys.argv[1])
    print(len(a))
    n = collections.Counter((r['holder'], r['file'].replace('-specs.md', ''), r['sec'], r['sub']) for r in a.values())
    for k, v in sorted(n.items()): print(v, *k, sep=' | ')
    print(collections.Counter(r['holder'] for r in a.values()))
    print('both', collections.Counter((r['pipe']) for r in a.values() if r.get('kind') == 'both'))
    print('inv', [(r['id'][6:], r['oracle'], r['pipe'], r['proof']) for r in a.values() if r.get('kind') == 'invariant'])
