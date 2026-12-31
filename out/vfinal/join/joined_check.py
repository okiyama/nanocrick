#!/usr/bin/env python3
"""Looks at a joined tree (a clone's worktree, or a commit in it) for what two texts written side by side leave behind.

python3 joined_check.py CLONE [--at COMMIT] [--landed 5,6,7] [--read]

Errors (exit 1): conflict marks; an id, mutation kind, draw concern, world property, rank, defective subject or section number that is
defined twice; two model scripts of one name; a full citation of an id that no line defines; with --landed an id that lies neither in the
base nor in a block that id-plan.json keeps for a landed text (6 stands for the year change too).
To be read (never an error; --read prints them): lists of versions that skip a landed version, sentences that say that a landed version
does not exist, short citations and section references that lead nowhere, ranges of ids with holes.
"""
import argparse, collections, json, os, re, subprocess, sys

D, T = 'docs/intent/gym/card-year/', 'gym/card-year/'
SHARED = {'world': 'world/world-design', 'engine': 'engine/engine-design', 'proof': 'proof/proof-design'}


def main():
    a = argparse.ArgumentParser(); a.add_argument('clone'); a.add_argument('--at'); a.add_argument('--landed', default=''); a.add_argument('--read', action='store_true')
    a = a.parse_args()
    git = lambda *x: subprocess.run(['git', '-C', a.clone, *x], capture_output=True, text=True, check=True).stdout
    paths = [p for p in (git('ls-tree', '-r', '--name-only', a.at, '--', D, T) if a.at else git('ls-files', '--', D, T)).split('\n') if p.endswith(('.md', '.py')) and not p.endswith(('RESULTS.md', 'BREAKS.md'))]
    paths = sorted(set(paths))
    if a.at:
        blob = subprocess.run(['git', '-C', a.clone, 'cat-file', '--batch'], input=''.join('%s:%s\n' % (a.at, p) for p in paths).encode(), capture_output=True).stdout
        doc, at = {}, 0
        for p in paths:
            nl = blob.index(b'\n', at); n = int(blob[at:nl].split()[2]); doc[p] = blob[nl + 1:nl + 1 + n].decode(); at = nl + n + 2
    else:
        doc = {p: open(os.path.join(a.clone, p), encoding='utf-8').read() for p in paths}
    md = {p: t for p, t in doc.items() if p.startswith(D) and p.endswith('.md')}
    bad, read = collections.defaultdict(list), collections.defaultdict(list)
    for p, t in doc.items():
        n = len(re.findall(r'^<<<<<<< ', t, re.M))
        if n:
            bad['conflict marks'].append('%s: %d' % (p, n))      # the rest is judged with the line's side of each conflict
            doc[p] = re.sub(r'^<<<<<<< [^\n]*\n(.*?)^\|{7}[^\n]*\n.*?^>>>>>>> [^\n]*\n', r'\1', t, flags=re.M | re.S)
    md = {p: doc[p] for p in md}
    seen = collections.Counter(m for t in md.values() for m in re.findall(r'^- \[.\] \*\*NC-GYM-CARD-([A-Z-]+-\d+)\*\*', t, re.M))
    bad['id defined twice'] = [k for k, n in seen.items() if n > 1]
    for p, t in doc.items():
        for m in re.finditer(r'NC-GYM-CARD-([A-Z]+(?:-[A-Z]+)?-\d+)(?!\d)', t):
            if m[1] not in seen: bad['cited, not defined'].append('%s in %s' % (m[1], p))
        for m in re.finditer(r'(?<![A-Z-])(OPS|TICK|RUN|WORLD|PROOF|LIFE|STANDIN|SWITCH)-(\d{3,4})\b', t):
            if not any(q + m[0] in seen for q in ('', 'ENGINE-', 'RULES-')): read['short citation that leads nowhere'].append('%s in %s' % (m[0], p))
    ref = lambda k: D + SHARED[k] + '.md'
    w, pr = doc[ref('world')], doc[ref('proof')]
    twice = lambda what, rows: bad[what].extend('%s (%d times)' % (k, n) for k, n in collections.Counter(rows).items() if n > 1)
    twice('mutation kind defined twice', re.findall(r'^\| (\d+) \| `\w+` \|', w, re.M))
    twice('draw concern defined twice', dict.fromkeys(re.findall(r'^\| `([A-Z_]+)` \| (\d+) \|', w, re.M)) and [n for _, n in dict.fromkeys(re.findall(r'^\| `([A-Z_]+)` \| (\d+) \|', w, re.M))])
    twice('draw concern name defined twice', [x for x, _ in dict.fromkeys(re.findall(r'^\| `([A-Z_]+)` \| (\d+) \|', w, re.M))])
    rows = re.findall(r'^\| (W\d+) \| ([A-Z].*)$', w, re.M)    # a row of §7 that only points to the version's own section is no second one
    rows = [r for i, r in enumerate(rows) if int(r[0][1:]) > 20 or i < 20 or r[0] not in [q[0] for q in rows[:i]]]   # W1 to W20 said again for one version
    twice('world property defined twice', [k for k, x in rows if not re.search(r'are those of §|(?:is|as) (?:that of|in) §|\(§[\d.]+\) \|$', x) or len(x) > 200])
    twice('rank defined twice', re.findall(r'^\| (\d+|last) \| [A-Z]', w.split('### 5.1 ')[1].split('\n### ')[0], re.M))
    twice('defective subject defined twice', re.findall(r'^\| (D\d+) \| .*\|.*\|$', pr, re.M))
    twice('"how a pass could mean nothing" row defined twice', re.findall(r'^\| (X\d+) \| ', pr.split('\n## 14. ')[1].split('\n## ')[0], re.M))
    heads = {p: re.findall(r'^#{2,3} (\d+(?:\.\d+)?)\.? ', t, re.M) for p, t in md.items()}
    for p, h in heads.items():
        twice('section number twice', ['§%s of %s' % (x, p) for x in h])
        top = [int(x) for x in h if '.' not in x]
        if top != sorted(top): read['sections out of order'].append('%s: %s' % (p, top))
    twice('two scripts of one name', [os.path.basename(p) for p in doc if p.endswith('.py') and '/third-model/' in p])
    landed = sorted(int(x) for x in a.landed.split(',') if x)
    if landed:
        plan = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'id-plan.json')))
        base = set(re.findall(r'\*\*NC-GYM-CARD-([A-Z-]+-\d+)\*\*', git('grep', '-hE', r'^- \[.\] \*\*NC-GYM-CARD-', plan['root'], '--', D)))
        kept = [(k, v['start'], v['reserved_to']) for x in plan['branches'].values() if int(x['version']) in landed for k, v in x['ids'].items()]
        for i in sorted(set(seen) - base):
            k, n = i.rsplit('-', 1)
            if not any(k == q and lo <= int(n) <= hi for q, lo, hi in kept): bad['id outside the base and every landed block'].append(i)
        for p, t in md.items():
            for n, l in enumerate(t.split('\n'), 1):
                for m in re.finditer(r'(?<![\d.,§-])\d{1,2}(?:(?:, and |, or |, | and | or | to )\d{1,2})+(?![\d,.]*\d|%)', l):
                    if not re.search(r'[Vv]ersions?|`R`|\bR\b', l[max(0, m.start() - 60):m.start()]): continue
                    v = set()
                    for lo, hi in re.findall(r'(\d+)(?: to (\d+))?', m[0]): v |= set(range(int(lo), int(hi or lo) + 1))
                    skip = [x for x in landed if min(v) < x < max(v) and x not in v]
                    if skip: read['list of versions that skips a landed one'].append('%s:%d: "%s" lacks %s' % (p, n, m[0], skip))
                for m in re.finditer(r'(?:[Nn]o (?:rules|version) (?:have the number )?|has no version |held for stand-in|a version (?:other than|that is none of) )[^.;|]{0,60}', l):
                    if re.search(r'\b(%s)\b|stand-in' % '|'.join(map(str, landed[1:])), m[0]): read['may say that a landed version does not exist'].append('%s:%d: %s' % (p, n, m[0]))
    for p, t in md.items():
        for m in re.finditer(r'NC-GYM-CARD-([A-Z]+(?:-[A-Z]+)?)-(\d+)`? to `?(?:NC-GYM-CARD-)?(?:[A-Z]+-)*-?(\d+)`?', t):
            hole = [i for i in range(int(m[2]), int(m[3]) + 1) if '%s-%03d' % (m[1], i) not in seen]
            if hole: read['range of ids with holes'].append('%s: %s, %d missing' % (p, m[0], len(hole)))
    ok = True
    for k, v in bad.items():
        if v: ok = False; print('ERROR %s: %d: %s' % (k, len(v), '; '.join(v[:8])))
    print('errors: none' if ok else 'errors: %d' % sum(map(len, bad.values())))
    for k, v in read.items():
        print('to read, %s: %d' % (k, len(v)))
        if a.read: print(*('  ' + x for x in v), sep='\n')
    sys.exit(not ok)


main()
