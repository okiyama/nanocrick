#!/usr/bin/env python3
"""Checks NOTES/out/v6/LINES-BY-LANE.md: every old line that version 6 reaches stands in exactly one lane.

It reads the page, T6/reopened.txt and the specs files of two commits (through `git show`, nothing is
checked out or written), and shares no code with the scripts that wrote the page.

    ~/projects/light.sh python3 lines_by_lane_check.py                 # all checks, counts by lane
    ~/projects/light.sh python3 lines_by_lane_check.py --lane E6       # the work list of one lane
    options: --repo PATH (default ~/projects/nanocrick)  --rev REV (default cc/v6)  --built REV (default e09a6038)

Checks:
 1. each line of T6/reopened.txt with first version 6, and each line of OPENED_LATER, stands once in
    column "Lines" of section 3, under one lane of P6.md, and nothing else stands there;
 2. each line of section 6 stands once there, with a lane, and not in section 3;
 3. the lines of section 3 are `[ ]` at REV; those of section 6 are `[x]` there (or `[ ]`, if the page
    says "open now");
 4. section 4 has one row for each rules line of section 3 and no other, its column "marker" is the
    lane of section 3, and a row that J6a marks for both programs names O6 and W6 or E6;
 5. section 5 has one row for each proof line of section 3 and no other, with the lane of section 3;
 6. "(to 6)" in section 3 and the column "to" of sections 4 and 5 agree with reopened.txt;
 7. the lines that are `[x]` at BUILT and `[ ]` at REV are exactly those of section 3, those of
    section 8 and those of section 6 that say "open now": no opened line is missing from the page;
 8. no line of section 8 stands in sections 3 to 6.
Exit 0 when all hold, 1 otherwise.
"""
import argparse, collections, os, re, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
LANES = ['O6', 'W6', 'E6', 'G6', 'J6a', 'C6', 'X6', 'J6b', 'S6', 'Z6']
OPENED_LATER = ['RULES-AUTH-052', 'RULES-AUTH-054']                     # commit b1d502ea, version 6's
YEAR_CHANGE_LATER = ['ENGINE-RUN-137', 'ENGINE-RUN-222', 'PROOF-573']   # commit b1d502ea, the year change's
ID = re.compile(r'\b(?:RULES-(?:LIFE|LIMIT|WIRE|AUTH|SETTLE|STMT|INV)|ENGINE-(?:OPS|TICK|SETTLE|RUN)|WORLD|PROOF)-\d{3,4}\b')
SPECS = 'docs/intent/gym/card-year'

def git(repo, *a):
    return subprocess.run(['git', '-C', repo] + list(a), check=True, capture_output=True, text=True).stdout

def markers(repo, rev):
    m = {}
    for path in git(repo, 'ls-tree', '-r', '--name-only', rev, SPECS).split():
        if not path.endswith('-specs.md'): continue
        for l in git(repo, 'show', f'{rev}:{path}').splitlines():
            x = re.match(r'- \[(.)\] \*\*NC-GYM-CARD-([A-Z-]+\d+)\*\*', l)
            if x:
                if x.group(2) in m: raise SystemExit(f'{x.group(2)} stands twice in the specs files at {rev}')
                m[x.group(2)] = x.group(1)
    return m

def cells(line):
    return [c.strip() for c in line.strip().strip('|').split('|')]

def sections(text):
    sec, cur = collections.OrderedDict(), None
    for l in text.splitlines():
        x = re.match(r'## (\d+)\. ', l)
        if x: cur = int(x.group(1)); sec[cur] = []
        elif l.startswith('## '): cur = None
        elif cur is not None: sec[cur].append(l)
    return sec

def table_rows(lines):
    return [cells(l) for l in lines if l.startswith('|') and not re.match(r'\|[-| ]+\|$', l.strip())][0:]

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--repo', default=os.path.expanduser('~/projects/nanocrick'))
    ap.add_argument('--rev', default='cc/v6')
    ap.add_argument('--built', default='e09a6038')
    ap.add_argument('--lane')
    ap.add_argument('--page', default=os.path.join(HERE, 'LINES-BY-LANE.md'))
    a = ap.parse_args()
    bad = []
    def fail(s): bad.append(s)

    reopened = {}
    for l in open(os.path.join(HERE, 'T6', 'reopened.txt'), encoding='utf-8'):
        p = l.rstrip('\n').split('\t')
        reopened[p[0]] = (p[2], p[3])
    expect = {i for i, (first, _) in reopened.items() if first == '6'} | set(OPENED_LATER)
    elsewhere = {i for i, (first, _) in reopened.items() if first != '6'} | set(YEAR_CHANGE_LATER)
    ends_at_6 = {i for i in expect if reopened.get(i, ('', ''))[1] == '6'}

    sec = sections(open(a.page, encoding='utf-8').read())
    for n in (3, 4, 5, 6, 8):
        if n not in sec: raise SystemExit(f'the page has no section {n}')

    # section 3: lanes and their lines
    stand, to6, lane = collections.defaultdict(list), set(), None
    for l in sec[3]:
        x = re.match(r'### (\S+)', l)
        if x:
            lane = x.group(1)
            if lane not in LANES: fail(f'section 3: {lane} is no lane of P6.md')
            continue
        if not l.startswith('|') or re.match(r'\|[-| ]+\|$', l.strip()) or l.startswith('| Leaf and section'): continue
        c = cells(l)
        if len(c) != 4: fail(f'section 3: a row of {lane} has {len(c)} cells'); continue
        found = ID.findall(c[1])
        left = ID.sub('', c[1]).replace('(to 6)', '').replace(',', '').strip()
        if left: fail(f'section 3, {lane}: cell "Lines" holds more than ids: {left[:40]!r}')
        x = re.match(r'.*\((\d+)\)$', c[0])
        if not x or int(x.group(1)) != len(found): fail(f'section 3, {lane}: the count in {c[0][:50]!r} is not {len(found)}')
        for i in found: stand[i].append(lane)
        to6 |= set(re.findall(r'(' + ID.pattern + r') \(to 6\)', c[1]))
    in3 = set(stand)
    for i in sorted(expect - in3): fail(f'{i} is open for version 6 and stands in no lane')
    for i in sorted(in3 - expect): fail(f'{i} stands in section 3 and is not among the lines opened for version 6')
    for i, ls in sorted(stand.items()):
        if len(ls) != 1: fail(f'{i} stands {len(ls)} times in section 3: {", ".join(ls)}')
    for i in sorted(to6 ^ ends_at_6): fail(f'{i}: "(to 6)" in section 3 disagrees with reopened.txt')

    # section 6: the version-less lines
    vless, open_now = collections.OrderedDict(), set()
    for c in table_rows(sec[6]):
        if c[0] == 'Line': continue
        if len(c) != 5 or not ID.fullmatch(c[0]): fail(f'section 6: bad row {c[:2]}'); continue
        if c[0] in vless: fail(f'{c[0]} stands twice in section 6')
        if c[1] not in LANES: fail(f'section 6: {c[0]} has the lane {c[1]!r}')
        if c[2] not in ('stays', 'open now'): fail(f'section 6: {c[0]} has the marker word {c[2]!r}')
        if c[2] == 'open now': open_now.add(c[0])
        vless[c[0]] = c[1]
    for i in sorted(set(vless) & in3): fail(f'{i} stands in section 3 and in section 6')

    # the specs files
    now, built = markers(a.repo, a.rev), markers(a.repo, a.built)
    for i in sorted(in3):
        if now.get(i) != ' ': fail(f'{i} stands in section 3 and is [{now.get(i, "missing")}] at {a.rev}')
    for i in vless:
        if now.get(i) not in (('x', ' ') if i in open_now else ('x',)): fail(f'{i} stands in section 6 and is [{now.get(i, "missing")}] at {a.rev}')
    opened = {i for i in now if now[i] == ' ' and built.get(i) == 'x'}
    for i in sorted(opened - in3 - elsewhere - open_now): fail(f'{i} was [x] at {a.built}, is open at {a.rev} and is not on the page')
    for i in sorted((in3 | elsewhere) - opened): fail(f'{i} is on the page as opened and is not ([{built.get(i)}] at {a.built}, [{now.get(i)}] at {a.rev})')

    # section 8
    in8 = set(ID.findall('\n'.join(sec[8])))
    for i in sorted(elsewhere - in8): fail(f'{i} is open, not version 6\'s, and missing from section 8')
    for i in sorted(in8 & (in3 | set(vless))): fail(f'{i} stands in section 8 and in a lane')

    # section 4: the rules lines
    rules, ev = {}, collections.defaultdict(list)
    for c in table_rows(sec[4]):
        if c[0] == 'Line': continue
        if len(c) != 7 or not ID.fullmatch(c[0]): fail(f'section 4: bad row {c[:2]}'); continue
        if c[0] in rules: fail(f'{c[0]} stands twice in section 4')
        rules[c[0]] = c
        i, _, oracle, pipe, proof, marker, to = c
        if stand.get(i) != [marker]: fail(f'{i}: section 4 gives the marker to {marker}, section 3 has {stand.get(i)}')
        if oracle not in ('O6', '-') or pipe not in ('W6', 'E6', 'G6', '-') or proof not in ('C6', 'J6a', '-'): fail(f'{i}: section 4 names a lane that cannot be meant')
        if marker == 'J6a' and proof == '-' and not (oracle == 'O6' and pipe in ('W6', 'E6')): fail(f'{i}: J6a marks it for both programs, and one of them has no lane')
        if (to == '6') != (i in ends_at_6): fail(f'{i}: column "to" of section 4 disagrees with reopened.txt')
        for l in (oracle, pipe, proof):
            if l not in ('-', marker): ev[l].append(i)
    want = {i for i in expect if i.startswith('RULES-')}
    for i in sorted(want ^ set(rules)): fail(f'{i}: section 4 and the rules lines of section 3 differ')

    # section 5: the proof lines
    proof5 = {}
    for c in table_rows(sec[5]):
        if c[0] == 'Line': continue
        if len(c) != 6 or not ID.fullmatch(c[0]): fail(f'section 5: bad row {c[:2]}'); continue
        if c[0] in proof5: fail(f'{c[0]} stands twice in section 5')
        proof5[c[0]] = c
        if stand.get(c[0]) != [c[2]]: fail(f'{c[0]}: section 5 has the lane {c[2]}, section 3 has {stand.get(c[0])}')
        if (c[5] == '6') != (c[0] in ends_at_6 or c[0] == 'PROOF-397'): fail(f'{c[0]}: column "to" of section 5 disagrees with reopened.txt')
    want = {i for i in expect if i.startswith('PROOF-')}
    for i in sorted(want ^ set(proof5)): fail(f'{i}: section 5 and the proof lines of section 3 differ')

    if a.lane:
        L = a.lane
        print(f'{L} holds:')
        for i in sorted(i for i, ls in stand.items() if ls == [L]): print('  ' + i)
        print(f'{L} owes evidence for lines another lane holds (section 4):')
        for i in ev.get(L, []): print(f'  {i}  (marker: {rules[i][5]})')
        print(f'{L} proves again at version 6 (section 6):')
        for i, l in vless.items():
            if l == L: print(f'  {i}' + ('  (open now)' if i in open_now else ''))
    else:
        print(f'{"lane":5} {"stand":>5} {"rules":>5} {"engine":>6} {"world":>5} {"proof":>5} {"evidence":>8} {"version-less":>12}')
        for L in LANES:
            mine = [i for i, ls in stand.items() if ls == [L]]
            n = collections.Counter(i.split('-')[0] for i in mine)
            print(f'{L:5} {len(mine):5} {n["RULES"]:5} {n["ENGINE"]:6} {n["WORLD"]:5} {n["PROOF"]:5} {len(ev.get(L, [])):8} {sum(1 for l in vless.values() if l == L):12}')
        print(f'{"all":5} {len(in3):5} {"":5} {"":6} {"":5} {"":5} {"":8} {len(vless):12}')
        print(f'expected for version 6: {len(expect)}; open and not version 6\'s: {len(elsewhere)}; opened since {a.built}: {len(opened)}')
    if bad:
        print(f'\n{len(bad)} FAILED:')
        for b in bad: print('  ' + b)
        return 1
    print('\nevery line stands in exactly one lane; all checks hold')
    return 0

if __name__ == '__main__':
    sys.exit(main())
