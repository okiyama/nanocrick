#!/usr/bin/env python3
"""Moves the numbers that a design branch of the card year took for itself to the numbers the joined line gives it.

python3 renumber.py plan  --repo R [--plan P]             reads the branch heads, writes P (id-plan.json) and ID-PLAN tables on stdout.
                                                          Starts already in P are kept; a block that no longer fits is an error.
python3 renumber.py apply --repo CLONE --branch B [--plan P] [--report F]
                                                          writes a commit and the branch join/B into CLONE; no worktree is touched.
python3 renumber.py verify --repo CLONE --branch B [--plan P]
                                                          reads join/B back and compares it with B (needs no trust in `apply`).

`--repo` of `apply` must not be the original repository (it refuses a repository that has linked worktrees).
A branch is looked up as cc/NAME, then as origin/cc/NAME. How it works, and what it cannot do: ID-PLAN.md.
"""
import argparse, ast, collections, json, os, re, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
D, T = 'docs/intent/gym/card-year/', 'gym/card-year/'
ROOT = 'c73a4fde4d0a0896414c6fc9bc2daa887127e1fd'           # the common base of versions 6 and 7 on cc/v5
WORLD, PROOF, ENGINE, PSPEC = D + 'world/world-design.md', D + 'proof/proof-design.md', D + 'engine/engine-design.md', D + 'proof/proof-specs.md'

# order of the line: branch, version, the branch it was written on, is it still being written
LINE = [('v6-text', 6, None, 0), ('year-change-text', 6.5, 'v6-text', 0), ('v7-text', 7, None, 0), ('v8-text', 8, 'v7-text', 0),
        ('v9-text', 9, 'v7-text', 0), ('fop-text', 10, 'v6-text', 0), ('v11-text', 11, 'v8-text', 0), ('v12-text', 12, 'fop-text', 0),
        ('v13-text', 13, 'v7-text', 1), ('v14-text', 14, 'v9-text', 1), ('pay-text', 15, 'v8-text', 1), ('rate-text', 16, 'v8-text', 0),
        ('standin2-text', 17, 'v6-text', 0), ('openings-text', 18, 'v7-text', 0), ('acq-text', 19, 'v9-text', 1), ('entry-text', 20, 'v12-text', 1),
        ('numbers-text', 21, 'v12-text', 1), ('statement-text', 22, 'v8-text', 0), ('cb-text', 23, 'v11-text', 1), ('changes-text', 24, 'v7-text', 1)]
VERSION, PARENT, OPEN = ({r[0]: r[i] for r in LINE} for i in (1, 2, 3))
SHARED = ('ENGINE-OPS', 'ENGINE-TICK', 'ENGINE-SETTLE', 'ENGINE-RUN', 'WORLD', 'PROOF')
# ids kept free after each block, and ids reserved for a branch that has none yet
HEAD = {'ENGINE-OPS': 5, 'ENGINE-TICK': 5, 'ENGINE-SETTLE': 5, 'ENGINE-RUN': 5, 'WORLD': 15, 'PROOF': 15}
GUESS = {'ENGINE-OPS': 20, 'ENGINE-TICK': 10, 'ENGINE-SETTLE': 10, 'ENGINE-RUN': 15, 'WORLD': 85, 'PROOF': 65}
DENSE = {'kind': 53, 'concern': 13, 'W': 20, 'rank': 6, 'D': 36, 'X': 18, 'P': 6}      # the last number of each at ROOT
# number of the one section a version adds to each document: version + this
SECTION = {'engine': 4, 'world': 8, 'proof': 10, 'proofspec': 5}
DOCS = {'engine': ENGINE, 'world': WORLD, 'proof': PROOF, 'proofspec': PSPEC}


class Git:
    def __init__(s, repo):
        s.repo, s.cache = repo, {}
        s.cat = subprocess.Popen(['git', '-C', repo, 'cat-file', '--batch'], stdin=subprocess.PIPE, stdout=subprocess.PIPE)

    def run(s, *a, data=None, env=None, ok=True):
        r = subprocess.run(['git', '-C', s.repo, *a], input=data, capture_output=True, env={**os.environ, **(env or {})})
        if ok and r.returncode:
            sys.exit('git %s: %s' % (' '.join(a), r.stderr.decode()))
        return r.stdout

    def rev(s, name):
        r = s.run('rev-parse', '--verify', '-q', name + '^{commit}', ok=False).decode().strip()
        return r or None

    def branch(s, b):
        return s.rev('refs/heads/cc/' + b) or s.rev('refs/remotes/origin/cc/' + b) or sys.exit('no branch cc/' + b)

    def tree(s, c):
        """path -> (mode, blob) of everything the card year holds"""
        out = {}
        for e in s.run('ls-tree', '-r', '-z', c, '--', D, T).split(b'\0'):
            if e:
                meta, p = e.split(b'\t', 1)
                mode, kind, sha = meta.decode().split()
                if kind == 'blob':
                    out[p.decode()] = (mode, sha)
        return out

    def blob(s, sha):
        if sha not in s.cache:
            s.cat.stdin.write(sha.encode() + b'\n'), s.cat.stdin.flush()
            n = int(s.cat.stdout.readline().split()[2])
            s.cache[sha] = s.cat.stdout.read(n)
            s.cat.stdout.read(1)
        return s.cache[sha]


def is_text(p):
    return p.endswith(('.md', '.py', '.json', '.txt', '.tsv', '.manifest', '.rs', '.toml'))


# -- what a tree defines ------------------------------------------------------------------------------------------------------
DEF = re.compile(r'^- \[.\] \*\*NC-GYM-CARD-([A-Z]+(?:-[A-Z]+)?)-(\d+)\*\*', re.M)


class Tree:
    """The numbers that one commit defines, namespace by namespace: name or text by number."""
    def __init__(s, git, commit):
        s.git, s.commit, s.files = git, commit, git.tree(commit)
        s.req, s.dup = collections.defaultdict(dict), []
        for p in s.files:
            if p.startswith(D) and p.endswith('.md'):
                for m in DEF.finditer(s.text(p)):
                    if int(m[2]) in s.req[m[1]]:
                        s.dup.append('%s-%s' % m.groups())
                    s.req[m[1]][int(m[2])] = p
        w, pr = s.text(WORLD), s.text(PROOF)
        row = lambda rx, t: {int(m[1]): m[2] for m in re.finditer(rx, t, re.M)}
        s.dense = {
            'kind': row(r'^\| (\d+) \| `(\w+)` \|', w),
            'concern': {int(m[2]): m[1] for m in re.finditer(r'^\| `([A-Z_]+)` \| (\d+) \|', w, re.M)},
            'W': row(r'^\| W(\d+) \| (.{0,60})', w),
            'rank': {**row(r'^\| (\d+) \| ([A-Z][^|]*) \| (?!.*\d \|$)[^|]*\|$', w.split('### 5.1 ')[1].split('\n### ')[0]),
                     **{int(m[1]): 'prose' for m in re.finditer(r'\b(?:has|have) rank (\d+)\b|\(rank (\d+),', w) if m[1]},
                     **{int(m[1]): 'prose' for m in re.finditer(r'\(rank (\d+),', w)},
                     **{int(m[2]): 'prose' for m in re.finditer(r'\b(?:has|have) rank (\d+)[^.]*? and [^.]*? (\d+)[,. ]', w) if int(m[2]) == int(m[1]) + 1}},
            'D': row(r'^\| D(\d+) \| (.{0,60})', pr),
            'X': row(r'^\| X(\d+) \| (.{0,60})', pr),
            'P': row(r'^\| P(\d+) \| (.{0,60})', pr.split('### 12.3 ')[1].split('\n## ')[0])}
        s.heads = {k: {m[1]: m[2] for m in re.finditer(r'^#{2,3} (\d+(?:\.\d+)?)\.? (.*)$', s.text(p), re.M)} for k, p in DOCS.items()}

    def text(s, p):
        return s.git.blob(s.files[p][1]).decode('utf-8')


def own(tree, fork):
    """What `tree` defines and `fork` does not."""
    o = {'req': {f: sorted(set(n) - set(fork.req.get(f, ()))) for f, n in tree.req.items() if set(n) - set(fork.req.get(f, ()))}}
    for k in DENSE:
        o[k] = sorted(n for n in tree.dense[k] if n not in fork.dense[k] and n > DENSE[k])
    o['section'] = {}
    for k in DOCS:
        o['section'][k] = [int(n) for n in tree.heads[k] if '.' not in n and n not in fork.heads[k] and tree.heads[k][n] not in fork.heads[k].values()]
    return o


# -- the plan ---------------------------------------------------------------------------------------------------------------
def plan(git, path, only=None):
    """With `only`, the other branches keep what the plan at `path` says of them: a branch that lands is refreshed by itself."""
    before = json.load(open(path)) if os.path.exists(path) else {'branches': {}}
    out, trees = {'root': ROOT, 'headroom': HEAD, 'reserved_for_unwritten': GUESS, 'branches': {}}, {}
    tree = lambda c: trees.setdefault(c, Tree(git, c)) if c not in trees else trees[c]
    root, notes = tree(ROOT), []
    after = {f: max(root.req[f]) for f in root.req}              # the last id given out, headroom included
    dense = dict(DENSE)
    for b, v, parent, still in LINE:
        if only and b not in only:
            e = out['branches'][b] = before['branches'][b]
            for f in e['ids']:
                after[f] = max(after.get(f, 0), e['ids'][f]['reserved_to'])
            for k in DENSE:
                dense[k] += len(e['dense'][k]['new'])
            continue
        head = git.branch(b)
        fork = git.run('merge-base', head, git.branch(parent) if parent else ROOT).decode().strip()
        t, was = tree(head), before['branches'].get(b, {})
        o = own(t, tree(fork))
        if t.dup:
            sys.exit('%s defines twice: %s' % (b, t.dup))
        e = {'version': v, 'written_on': parent, 'fork': fork, 'head': head, 'still_written': bool(still), 'ids': {}, 'dense': {}, 'sections': {}}
        for f in sorted(set(SHARED) | set(o['req'])):
            n = o['req'].get(f, [])
            lo, hi = (n[0], n[-1]) if n else (None, None)
            old = was.get('ids', {}).get(f)
            size = (hi - lo + 1) if n else 0
            if old:
                start, end = old['start'], old['reserved_to']
                if size and old['old'][0] is not None and old['old'][0] != lo:
                    sys.exit('%s %s: the first own id moved from %s to %s; look at the branch before refreshing' % (b, f, old['old'][0], lo))
                if start + size - 1 > end:
                    sys.exit('%s %s: %d ids do not fit the block %d to %d. Give the branch a new, larger block behind the last one: change start and reserved_to in the plan by hand' % (b, f, size, start, end))
            elif v == 6 or f not in SHARED and f not in after:   # version 6 keeps its numbers, and so does a facet of the branch's own
                start = lo or after.get(f, 0) + 1
                end = start + size - 1 + HEAD.get(f, 0)
            elif f == 'RULES-STANDIN':                           # version 6 is accepted and closed: nothing moves
                start, end = lo, hi
            else:
                room = max(size, GUESS[f] if still and f in GUESS else 0)
                start = after[f] + 1
                end = -(-(start + room - 1 + HEAD.get(f, 10)) // 10) * 10
            after[f] = max(after.get(f, 0), end)
            e['ids'][f] = {'old': [lo, hi], 'count': len(n), 'holes': [i for i in range(lo or 0, (hi or -1) + 1) if n and i not in n],
                           'start': start, 'new': [start, start + size - 1] if n else [None, None], 'reserved_to': end}
        for k in DENSE:
            n = o[k]
            if n and n != list(range(n[0], n[-1] + 1)):
                notes.append('%s: own numbers of %s have a hole: %s' % (b, k, n))
            e['dense'][k] = {'old': n, 'new': list(range(dense[k] + 1, dense[k] + 1 + len(n)))}
            dense[k] += len(n)
            if was and was['dense'][k]['new'] != e['dense'][k]['new']:
                notes.append('%s: %s moved since the last plan: %s, now %s' % (b, k, was['dense'][k]['new'], e['dense'][k]['new']))
        for k, add in SECTION.items():
            n = o['section'][k]
            if len(n) > 1:
                notes.append('%s adds more than one section to %s: %s' % (b, k, n))
            # version 6 and the landing after it add subsections; in proof-specs.md they have the numbers 10 and 11
            new = n if v < 7 else [int(v) + add] if n or still else []
            e['sections'][k] = {'old': n, 'new': new if not n else new + n[1:]}
        out['branches'][b] = e
    json.dump(out, open(path, 'w'), indent=1)
    return out, notes


def tables(p):
    say = lambda *a: print('| ' + ' | '.join(str(x) for x in a) + ' |')
    rng = lambda a: '—' if not a or a[0] is None else str(a[0]) if a[0] == a[-1] else '%s–%s' % (a[0], a[-1])
    say('Version', 'Branch', 'Head', *SHARED), say(*['---'] * (3 + len(SHARED)))
    for b, e in p['branches'].items():
        say(e['version'] if e['version'] != 6.5 else 'year change', '`%s`%s' % (b, ' (being written)' if e['still_written'] else ''), '`%s`' % e['head'][:8],
            *['%s → **%s** (to %s)' % (rng(i['old']), rng(i['new']), i['reserved_to']) if i['count'] else '— (%s–%s)' % (i['start'], i['reserved_to']) for i in (e['ids'][f] for f in SHARED)])
    print(), say('Version', 'Branch', 'Rules facet', 'Own ids', 'Final'), say(*['---'] * 5)
    for b, e in p['branches'].items():
        for f, i in e['ids'].items():
            if f not in SHARED:
                say(e['version'], '`%s`' % b, '`%s`' % f, rng(i['old']), rng(i['new']) + (' (moves)' if i['old'] != i['new'] else ''))
    print(), say('Version', 'Branch', 'Mutation kinds', 'Draw concerns', 'World properties', 'Ranks', 'D', 'X', 'P', 'engine §', 'world §', 'proof §', 'proof-specs §'), say(*['---'] * 13)
    for b, e in p['branches'].items():
        arrow = lambda x: '—' if not x['old'] and not x['new'] else rng(x['new']) + ' (planned)' if not x['old'] else rng(x['old']) if x['old'] == x['new'] else '%s → **%s**' % (rng(x['old']), rng(x['new']))
        say(e['version'], '`%s`' % b, *[arrow(e['dense'][k]) for k in DENSE], *[arrow(e['sections'][k]) for k in SECTION])


# -- the map of one branch: its own numbers, and those it inherited from the branches below it ---------------------------------
def chain(b):
    return ([] if b is None else chain(PARENT[b]) + [b])


def mapping(git, p, b, commit=None):
    """old -> new for every number that stands in the tree of `commit` (default: the planned head of b) and that b or a branch
    below it added."""
    steps = chain(b)
    ends = [p['branches'][c]['fork'] for c in steps[1:]] + [commit or p['branches'][b]['head']]
    m = {'req': {}, 'section': {k: {} for k in DOCS}, 'blocks': [], **{k: {} for k in DENSE}}
    for c, end in zip(steps, ends):
        e = p['branches'][c]
        o = own(Tree(git, end), Tree(git, e['fork']))
        for f, n in o['req'].items():
            i = e['ids'].get(f) or sys.exit('%s has ids of %s that the plan does not know; refresh the plan' % (c, f))
            for x in n:
                y = x - i['old'][0] + i['start']
                if x < i['old'][0] or y > i['reserved_to']:
                    sys.exit('%s-%d of %s is outside its block; refresh the plan' % (f, x, c))
                m['req'][f, x] = y
            m['blocks'].append((c, f, n[0], n[-1]))
        for k in DENSE:
            for x in o[k]:
                if x not in e['dense'][k]['old']:
                    sys.exit('%s: %s %d is not in the plan; refresh it' % (c, k, x))
                m[k][x] = e['dense'][k]['new'][e['dense'][k]['old'].index(x)]
        for k in DOCS:
            for x in o['section'][k]:
                m['section'][k][x] = e['sections'][k]['new'][e['sections'][k]['old'].index(x)]
    for k in list(DENSE) + ['req']:
        if len(set((f[0] if k == 'req' else 0, y) for f, y in m[k].items())) != len(m[k]):
            sys.exit('the plan gives one number twice in %s for %s' % (k, b))
    return m


# -- rewriting one file ------------------------------------------------------------------------------------------------------
LISTED = r'\d+(?:(?:,? (?:to|and|or) |, |–| to | and | or )\d+)*'


DONE = '\x02'                                                  # stands behind a dense number that has been judged; taken out at the end


class Rewriter:
    """All the substitutions of one tree. `count` counts by namespace; `doubt` holds what a reader has to look at."""
    def __init__(s, m, tree, root):
        s.m, s.tree, s.root, s.count, s.doubt = m, tree, root, collections.Counter(), []
        s.facets = sorted(tree.req, key=len, reverse=True)
        s.short = {}                                             # SHORT name -> facets that end in it
        for f in s.facets:
            s.short.setdefault(f.split('-')[-1], []).append(f)
        names = '|'.join(sorted(set(s.facets) | set(s.short), key=len, reverse=True))
        s.id = re.compile(r'(?<![A-Za-z0-9])(NC-GYM-CARD-)?(?:(%s)-)(\d{2,4})(?!\d)' % names)
        s.tail = re.compile(r'(`?(?:,? (?:to|and|or) |, |–|,? ?bis )`?)-(\d{2,4})\b')

    def note(s, p, n, what, line, at=0):
        s.doubt.append((what, p, n, ' '.join(line[max(0, at - 60):at + 70].split())))

    def facet(s, name, num, p):
        """The facet that a citation means, or None when it cannot be told."""
        if name in s.tree.req and num in s.tree.req[name]:
            return name
        c = [f for f in s.short.get(name, ()) if num in s.tree.req[f]]
        if len(c) > 1:                                           # RULES-SETTLE and ENGINE-SETTLE share a short name and some numbers
            c = [f for f in c if f.startswith('ENGINE')] if '/engine/' in p else [f for f in c if f.startswith('RULES')] if '/rules/' in p else c
        return c[0] if len(c) == 1 else (c or None)

    def ids(s, p, n, line):
        out, at, last = [], 0, None
        while True:
            m = s.id.search(line, at)
            t = s.tail.match(line, at) if last else None
            if t:
                f, x = last, int(t[2])
                y = s.m['req'].get((f, x), x)
                out.append(t[1] + '-%0*d' % (len(t[2]) if y == x else 3, y))
                s.count[f] += y != x
                s.pair(p, n, line, f, prev, x, t[1], t.start())
                prev, at = x, t.end()
                continue
            if not m:
                out.append(line[at:])
                return ''.join(out)
            f, x = s.facet(m[2], int(m[3]), p), int(m[3])
            if isinstance(f, list):
                if any((g, x) in s.m['req'] for g in f):
                    s.note(p, n, 'id of two facets', line, m.start())
                f = None
            y = s.m['req'].get((f, x), x)
            gap = line[at:m.start()]
            out.append(gap)
            out.append(line[m.start():m.start(3)] + ('%03d' % y if y != x else m[3]))
            s.count[f] += y != x
            if last == f and f and at:
                s.pair(p, n, line, f, prev, x, gap, m.start())
            last, prev, at = f, x, m.end()

    def pair(s, p, n, line, f, a, b, between, at):
        """A range A to B has to stay a range of the same ids."""
        if re.fullmatch(r'[`*]*(?: to | bis |–|\.\.=?)[`*]*', between) and b > a:
            new = [s.m['req'].get((f, i), i) for i in range(a, b + 1) if i in s.tree.req[f]]
            if new != list(range(new[0], new[0] + len(new))) if new else True:
                s.note(p, n, 'range over two blocks', line, at)

    def numbers(s, text, k):
        """Every number in a list that the script has recognised as numbers of namespace k."""
        def one(m):
            x = int(m[0])
            y = s.m[k].get(x, x)
            s.count[k] += y != x
            return str(y) + (DONE if x in s.m[k] else '')
        return re.sub(r'\d+', one, text)

    # the kinds of place where a dense number stands, in prose
    def dense(s, p, n, line, in_kinds, own_kinds):
        keep = line
        if s.m['kind']:
            if p == WORLD and in_kinds and re.match(r'\| \d+ \| `\w+` \|', line):
                a, b = line.split('|', 2)[1:]
                b = re.sub(r'(?<=\| )as (\d+)|(?<=offers as )\d+', lambda m: s.numbers(m[0], 'kind'), b)
                line = '|' + s.numbers(a, 'kind') + '|' + b
            else:
                line = re.sub(r'\b[Kk]inds? (?:from )?(?!\d+ (?:of|records?)\b)(%s)' % LISTED, lambda m: m[0] if not any(int(x) in s.m['kind'] for x in re.findall(r'\d+', m[1])) else s.numbers(m[0], 'kind'), line)
                if in_kinds:                                     # "- **Repeats (54, 55, 61, 62).**"
                    line = re.sub(r'\((%s)\)' % LISTED, lambda m: s.numbers(m[0], 'kind') if all(int(x) in own_kinds for x in re.findall(r'\d+', m[1])) else m[0], line)
                    if line.startswith('- **'):                  # "but for 76 on the last account"
                        line = re.sub(r'(?<=[Ff]or )(\d{2,3})(?= (?:on|in|the|at|a|and|it)\b)', lambda m: s.numbers(m[0], 'kind') if int(m[1]) in own_kinds else m[0], line)
        if s.m['concern']:
            line = re.sub(r'(\bconcerns? (?:`[A-Z_]+`, number )?)(%s)' % LISTED, lambda m: m[1] + s.numbers(m[2], 'concern'), line)
            if p == WORLD:
                line = re.sub(r'^(\| `[A-Z_]+` \| )(\d+)(?= \|)', lambda m: m[1] + s.numbers(m[2], 'concern'), line)
                line = re.sub(r'(?<=, and )(\d+ and \d+)(?= those of version)', lambda m: s.numbers(m[0], 'concern'), line)
        if s.m['rank'] and p.startswith(D):
            line = re.sub(r'\branks? (%s)' % LISTED, lambda m: s.numbers(m[0], 'rank'), line)
            if p == WORLD:
                line = re.sub(r'^\| (\d+)(?= \| [A-Z][^|]* \| [^|]*\|$)', lambda m: s.numbers(m[0], 'rank'), line)
                line = re.sub(r'(\brank \d+, after [^.]*? and [^.]*? )(\d+)(?=[,.])', lambda m: m[1] + s.numbers(m[2], 'rank'), line)
        for k, rx in (('W', r'(?<![A-Za-z0-9\-])([Ww])(\d{2})(?!\d)'), ('D', r'(?<![A-Za-z0-9\-])(D)(\d{2})(?!\d)'), ('X', r'(?<![A-Za-z0-9\-])(X)(\d{2})(?!\d)')):
            if any(x != y for x, y in s.m[k].items()):
                def one(m, k=k):
                    x = int(m[2])
                    if x not in s.m[k] or s.m[k][x] == x:
                        return m[0]
                    if re.search(r'\b(?:examples?|cases?) (?:[A-Z]\d+,? (?:and |to )?)*$', line[:m.start()]) or s.examples(p, m[1].upper() + m[2]):
                        s.note(p, n, 'left: an example of that name', line, m.start())
                        return m[0]
                    s.count[k] += 1
                    return m[1] + str(s.m[k][x])
                line = re.sub(rx, one, line)
        if s.m['kind'] and (not p.endswith('.py') or 'utation' in keep) and (re.search(r'\bkinds?\b', keep) or in_kinds and not line.startswith('|')):
            for m in re.finditer(r'(?<![\w.,§`\-+(×=])(\d{2,3})(?![\w,%' + DONE + r']|\.\d)', line):
                x = int(m[1])
                if s.m['kind'].get(x, x) != x and not re.search(r'(?:exit |code |version |byte |bytes |[Cc]omment |to )$', line[:m.start()]):
                    s.note(p, n, 'perhaps a mutation kind', line.replace(DONE, ''), m.start())
        if p.startswith(D) and any(x != y for x, y in s.m['kind'].items()) and (q := re.search(r'\[&str; \d+\]|\bthe \d+ kinds of version|\bhas the \d+ kinds', line)):
            s.note(p, n, 'a count of kinds, not moved', line.replace(DONE, ''), q.start())
        if s.m['concern'] and re.search(r'\bconcerns?\b', keep):
            for m in re.finditer(r'(?<![\w.,§`\-+(×=])(\d{2})(?![\w,%' + DONE + r']|\.\d)', line):
                x = int(m[1])
                if s.m['concern'].get(x, x) != x:
                    s.note(p, n, 'perhaps a draw concern', line.replace(DONE, ''), m.start())
        return line

    def examples(s, p, name):
        """Is `name` an example of the leaf in the files that belong to one area alone?"""
        if p in DOCS.values() or p.endswith(('world-specs.md', 'engine-specs.md', '_world.py')):
            return False
        if not hasattr(s, 'ex'):
            s.ex = {m[1] for q in s.tree.files if q.endswith('examples.md') for m in re.finditer(r'^#+ ([A-Z]+\d+)\b', s.tree.text(q), re.M)}
        return name in s.ex

    # -- sections of the four shared documents ----------------------------------------------------------------------------
    NAMES = re.compile(r'`?(?:\.\./)*(?:[\w./-]*/)?([\w-]+-(?:design|specs|examples)|[\w-]+)\\?\.md`?|\b([Ww]orld|[Ee]ngine|[Pp]roof)(?: (?:design|leaf))?(?= §| design| leaf)|\b(this (?:design|leaf|document|page))\b')
    REF = re.compile(r"(§|\b[Ss]ections? |\.md,? (?=\d+\.\d)|'\\?n?#{2,3} (?=\d)|(?<=[ '\"()])#{2,3} (?=\d)|\((?=1\d\.\d\)|2\d\.\d\)))(\d+)(?:(\\?\.)(\d+))?(?![\d,]*\d)")

    def home(s, p):
        q = p.replace('-specs.md', '-design.md')
        if p == PSPEC:
            return 'proof'
        for k in ('engine', 'world', 'proof'):
            if q == DOCS[k]:
                return k
        return 'world' if p.endswith('_world.py') else 'own'

    def ownheads(s, p):
        q = p.replace('-specs.md', '-design.md') if p.endswith('.md') else None
        if q not in s.tree.files:
            return None
        return {m[1] for m in re.finditer(r'^#{2,3} (\d+(?:\.\d+)?)\.? ', s.tree.text(q), re.M)}

    def sections(s, p, n, line, prev):
        moved = {x for k in DOCS for x, y in s.m['section'][k].items() if x != y}
        if not moved:
            return line
        if p in DOCS.values():                                   # a heading of the document itself
            m = re.match(r'(#{2,3} )(\d+)(?=[. ])', line)
            if m:
                k = next(k for k in DOCS if DOCS[k] == p)
                y = s.m['section'][k].get(int(m[2]), int(m[2]))
                s.count['§ ' + k] += y != int(m[2])
                return m[1] + str(y) + line[m.end():]
        py, out, at, cur, home = p.endswith('.py'), [], 0, None, s.home(p)
        cur = home
        if py:                                                   # a docstring goes on over the line end
            for m in s.NAMES.finditer(prev):
                cur = s.named(m, home)
        ends = [m.end() for m in re.finditer(r'[.;:|](?=\s|$)', line)] if not py else []
        names, head = list(s.NAMES.finditer(line)), None
        for m in s.REF.finditer(line):
            x = int(m[2])
            lo = max([0] + [e for e in ends if e <= m.start()])
            here = [q for q in names if lo <= q.start() < m.start() + (4 if py else 0)]
            doc = s.named(here[-1], home) if here else (cur if py else home)
            sure = bool(here) and here[-1].end() >= m.start() - 1 or not here
            after = re.match(r"(?:'|\\?`)?(?:[^.;|§]{0,3})? of (`?(?:\.\./)*(?:[\w./-]*/)?([\w-]+)\.md`?|the (world|engine|proof) (?:design|leaf))", line[m.end():])
            if after:
                doc, sure = {'world-design': 'world', 'engine-design': 'engine', 'proof-design': 'proof', 'proof-specs': 'proofspec'}.get(after[2], after[3] or 'other'), True
            if py and '#' in m[1]:
                doc, sure = s.pyheading(line, m, doc)
                if doc == 'other' and head and re.search(r"\.(?:split|index)\($", line[:m.start()]):
                    if x in s.m['section'][head]:                # .split('### 17.5 Mutants')[1].split('### 17.6')[0]
                        out.append(line[at:m.start(2)] + str(s.m['section'][head][x]))
                        at = m.end(2)
                        s.count['§ ' + head] += s.m['section'][head][x] != x
                    continue
                head = doc if doc in DOCS else head
            if x not in moved:
                continue
            ref = m[2] + ('.' + m[4] if m[4] else '')
            has = [k for k in DOCS if x in s.m['section'][k] and ref in s.tree.heads[k]]
            if doc == 'other' and not py and here and home in DOCS and ref in s.tree.heads[home] and not sure:
                q = next((q for q in s.tree.files if q.endswith('/%s.md' % (here[-1][1] or '').split('/')[-1])), None)
                if q and ref not in s.ownheads(q.replace('-specs.md', '-design.md')):
                    doc = home                                   # "(`payments-design.md`), has `PLACES`, which travels as §13.4 says" in the engine design
                else:
                    s.note(p, n, 'section %s, left: of the file named before it, or of this one?' % ref, line, m.start())
            mine = s.ownheads(p) if doc == 'own' else None
            if doc in ('own', 'other'):
                if doc == 'own' and mine is not None and ref not in mine and has:
                    s.note(p, n, 'section %s is in no document that the line names' % ref, line, m.start())
                elif mine is None and has and doc == 'own' and re.search(r'§|ection', m[1]):
                    s.note(p, n, 'section %s, left: no document named' % ref, line, m.start())
                continue
            if x not in s.m['section'][doc]:
                if ref not in s.tree.heads[doc] and has:
                    s.note(p, n, 'section %s is not in the %s design' % (ref, doc), line, m.start())
                continue
            if ref not in s.tree.heads[doc]:
                s.note(p, n, 'section %s is not in the %s design' % (ref, doc), line, m.start())
                continue
            y = s.m['section'][doc][x]
            if y == x:
                continue
            if not sure and len(has) > 1 and not (len(here) == 1 and re.fullmatch(r'(?:[§\d.,`*() ]|and|or|to|of)*', line[here[-1].end():m.start()])) and (py or doc != home):
                s.note(p, n, 'moved as a section of the %s design' % doc, line, m.start())
            out.append(line[at:m.start(2)] + str(y))
            at = m.end(2)
            s.count['§ ' + doc] += 1
        return ''.join(out) + line[at:]

    def named(s, m, home):
        if m[3]:
            return home
        w = (m[1] or m[2]).lower()
        return {'world-design': 'world', 'world': 'world', 'engine-design': 'engine', 'engine': 'engine', 'proof-design': 'proof', 'proof': 'proof',
                'world-specs': 'world', 'engine-specs': 'engine', 'proof-specs': 'proofspec'}.get(w, 'other')

    def pyheading(s, line, m, doc):
        """A heading inside a string of a script: by its words when they are there, else by the name that the string is searched in."""
        words = re.match(r"\\?\.? ([A-Z][\w :-]+)", line[m.end():])
        ref = m[2] + ('.' + m[4] if m[4] else '')
        if words:
            k = [k for k in DOCS if s.tree.heads[k].get(ref, '').startswith(words[1].strip())]
            if len(k) == 1:
                return k[0], True
        before = re.findall(r"\b(PROOF|WORLD|ENGINE|DESIGN|W_|P_|P|G|w|D|R_|text|SPECS)\b(?=[\[.,\]])", line[:m.start()])
        return ({'PROOF': 'proof', 'WORLD': 'world', 'ENGINE': 'engine', 'W_': 'world', 'w': 'world', 'P_': 'proof', 'P': 'proof', 'G': 'engine'}.get(before[-1], 'other') if before else 'other'), True

    # -- numbers in the code of the models --------------------------------------------------------------------------------------
    def python(s, p, src):
        """Mutation kinds, draw concerns and blocks of ids that stand in the code as plain integers. -> src with new integers"""
        edits, K, C = {}, {x: y for x, y in s.m['kind'].items() if x != y}, {x: y for x, y in s.m['concern'].items() if x != y}
        try:
            t = ast.parse(src)
        except SyntaxError:
            s.note(p, 0, 'does not parse', '')
            return src
        ints = lambda e: isinstance(e, ast.Constant) and type(e.value) is int
        def put(e, table, k):
            if ints(e) and e.value in table:
                edits[e.lineno, e.col_offset] = (str(e.value), str(table[e.value]))
                s.count[k] += 1
        for f in s.m['blocks']:                                  # 'WORLD': (602, 644)
            pass
        for e in ast.walk(t):
            if isinstance(e, ast.Dict):
                for k, v in zip(e.keys, e.values):
                    if isinstance(k, ast.Constant) and k.value in s.tree.req and isinstance(v, ast.Tuple) and len(v.elts) == 2 and all(map(ints, v.elts)):
                        for x in v.elts:
                            y = s.m['req'].get((k.value, x.value), x.value)
                            if y != x.value:
                                edits[x.lineno, x.col_offset] = (str(x.value), str(y))
                                s.count[k.value] += 1
        world = p.endswith('_world.py')
        if world and K:
            all_own = lambda es: es and all(ints(x) and x.value in s.m['kind'] for x in es)
            top = max(s.m['kind']) + 1
            Kr = {**K, **({top: s.m['kind'][top - 1] + 1} if s.m['kind'][top - 1] != top - 1 else {})}
            iskind = lambda e: isinstance(e, ast.Name) and e.id in ('kind', 'k', 'no') or isinstance(e, ast.Name) and e.id == 'kinds'
            names = set(s.tree.dense['kind'].values())
            def ranged(c):
                if isinstance(c, ast.Call) and isinstance(c.func, ast.Name) and c.func.id == 'range' and len(c.args) == 2 and ints(c.args[0]) and c.args[0].value in s.m['kind']:
                    [put(a, Kr, 'kind') for a in c.args]
            for e in ast.walk(t):
                if isinstance(e, ast.Compare) and iskind(e.left):
                    for x in e.comparators:
                        put(x, K, 'kind')
                        if isinstance(x, (ast.Tuple, ast.Set, ast.List)) and all_own(x.elts):
                            [put(q, K, 'kind') for q in x.elts]
                        ranged(x)
                if isinstance(e, ast.Dict) and all_own(e.keys):
                    [put(k, K, 'kind') for k in e.keys]
                if isinstance(e, ast.Tuple) and len(e.elts) == 2 and isinstance(e.elts[1], ast.Constant) and e.elts[1].value in names:
                    put(e.elts[0], K, 'kind')
                if isinstance(e, (ast.For, ast.comprehension)):
                    ranged(e.iter)
                    if iskind(e.target) and isinstance(e.iter, ast.Tuple) and all_own(e.iter.elts):
                        [put(q, K, 'kind') for q in e.iter.elts]
                if isinstance(e, ast.BoolOp):
                    [ranged(q) for q in e.values]
                if isinstance(e, ast.arguments):
                    [ranged(q) for q in e.defaults]
                if isinstance(e, ast.Subscript) and isinstance(e.value, ast.Name) and e.value.id in ('got', 'ok'):
                    put(e.slice, K, 'kind')
                if isinstance(e, ast.Call) and isinstance(e.func, ast.Name) and e.func.id == 'enumerate' and len(e.args) == 2 and 'KINDS' in ast.dump(e.args[0]):
                    put(e.args[1], K, 'kind')
                if isinstance(e, ast.Call):
                    for kw in e.keywords:
                        if kw.arg in ('kind', 'kinds'):
                            put(kw.value, K, 'kind'), ranged(kw.value)
        if C:
            upper = {x for x in s.tree.dense['concern'].values()}
            for e in ast.walk(t):
                if isinstance(e, ast.Call) and isinstance(e.func, ast.Name) and e.func.id in ('D', 'd', 'Draw', 'draw', 'key') and len(e.args) > 2:
                    put(e.args[1], C, 'concern')
                if isinstance(e, ast.Assign) and isinstance(e.targets[0], ast.Tuple) and isinstance(e.value, ast.Tuple) and all(ints(x) and x.value in s.m['concern'] for x in e.value.elts):
                    [put(x, C, 'concern') for x in e.value.elts]
        lines = src.split('\n')
        for (l, c), (a, b) in sorted(edits.items(), reverse=True):
            raw = lines[l - 1].encode()
            assert raw[c:c + len(a)] == a.encode(), (p, l, c, a)
            lines[l - 1] = (raw[:c] + b.encode() + DONE.encode() + raw[c + len(a):]).decode()
        if world and (K or C):
            old = src.split('\n')
            prose = {l for e in ast.walk(t) if isinstance(e, ast.Constant) and isinstance(e.value, str) for l in range(e.lineno, e.end_lineno + 1) if e.end_lineno > e.lineno or re.match(r'\s*(?:"""|#)', src.split('\n')[e.lineno - 1])}
            touched = {(l, a) for (l, c), (a, b) in edits.items()}
            for l, text in enumerate(old, 1):
                code = text.split('#')[0]
                if l not in prose and re.search(r'\bkinds?\b|\bk\b.*[=<>]=? ?\d\d', code):
                    for q in re.finditer(r'(?<![\w.\[(])(\d{2,3})(?![\w.\]])', code):
                        if int(q[1]) in K and (l, q[1]) not in touched and not re.search(r'u\([\w\[\]]+, $|put\(.*$|return $', code[:q.start()]):
                            s.note(p, l, 'perhaps a mutation kind in code', text, q.start())
        return '\n'.join(lines)

    def file(s, p, text, was):
        old = set(was.split('\n')) if was is not None else set()
        if p.endswith('.py'):
            text2 = s.python(p, text)
        else:
            text2 = text
        a, b = text.split('\n'), text2.split('\n')
        own_kinds, in_kinds, bare = set(s.m['kind']), False, None
        out, prev = [], ''
        for n, (l0, l) in enumerate(zip(a, b), 1):
            if l0.startswith('#') and p.endswith('.md'):
                in_kinds = p == WORLD and bool(re.search(r'[Mm]utation kinds|Mutations', l0))
                if l0.startswith('## '):
                    bare = None
            m = re.search(r'numbers stand for `NC-GYM-CARD-([A-Z-]+?)-…', l0)
            if m:
                bare = m[1]
            if l0 in old and l0.strip():                         # a line of the base cannot name what came after it
                out.append(l), setattr(s, 'x', 0)
                prev = l0
                continue
            if bare and l0.startswith('|') and bare in s.tree.req:
                h, r = l.rsplit('|', 2)[0], '|' + '|'.join(l.rsplit('|', 2)[1:])
                def one(q):
                    y = s.m['req'].get((bare, int(q[0])), int(q[0]))
                    s.count[bare] += y != int(q[0])
                    return '%03d' % y
                l = h + re.sub(r'\b\d{3}\b', one, r)
            l = s.ids(p, n, l)
            l = s.sections(p, n, l, prev)
            l = s.dense(p, n, l, in_kinds, own_kinds)
            if p.endswith('.py') and s.m['concern'] and (q := re.search(r"\| `(\w+)` \\\| \(\\d\+\) \\\|', (\d+)\)", l)) and q[1] == s.tree.dense['concern'].get(int(q[2])):
                l = l[:q.start(2)] + s.numbers(q[2], 'concern') + l[q.end(2):]
            if p.endswith('.py') and 'OFFERS[' in l:             # says(W_, r'\| 84 \| ...', w.OFFERS[84])
                l = re.sub(r'(?<=OFFERS\[)\d+(?=\])|(?<=\\\| )\d+(?= \\\|)', lambda q: s.numbers(q[0], 'kind'), l)
            out.append(l)
            prev = l0
        return '\n'.join(out).replace(DONE, '')


# -- apply ---------------------------------------------------------------------------------------------------------------------
def identity(m):
    return all(x == y for k in DENSE for x, y in m[k].items()) and all(k[1] == y for k, y in m['req'].items()) and all(x == y for k in DOCS for x, y in m['section'][k].items())


def rewrite(git, p, b, commit):
    """The tree of `commit` with every number of b, and of the branches below it, moved. -> (Rewriter, path -> new text)"""
    m = mapping(git, p, b, commit)
    tree, root = Tree(git, commit), git.tree(p['root'])
    r, new = Rewriter(m, tree, root), {}
    if not identity(m):
        for q, (mode, sha) in sorted(tree.files.items()):
            if q in root and root[q][1] == sha or not is_text(q) or q.endswith('.json') and b'NC-GYM' not in git.blob(sha):
                continue
            text = tree.text(q)
            t = r.file(q, text, git.blob(root[q][1]).decode() if q in root else None)
            if t != text:
                new[q] = t
    return r, new


def check(git, r, new, tree):
    """Refuses what must not happen: an id lost, doubled, or touched though no branch of the chain added it."""
    text = lambda q: new.get(q) if q in new else tree.text(q)
    want = collections.Counter()
    for f, n in tree.req.items():
        for x in n:
            want[f, r.m['req'].get((f, x), x)] += 1
    have = collections.Counter((m[1], int(m[2])) for q in tree.files if q.startswith(D) and q.endswith('.md') for m in DEF.finditer(text(q)))
    bad = ['%s-%d: %d times, %d wanted' % (k[0], k[1], have[k], want[k]) for k in set(have) | set(want) if have[k] != want[k] or have[k] > 1]
    full = re.compile(r'NC-GYM-CARD-([A-Z]+(?:-[A-Z]+)?)-(\d+)(?!\d)')
    a, z = collections.Counter(), collections.Counter()
    for q in new:
        a.update((m[1], r.m['req'].get((m[1], int(m[2])), int(m[2]))) for m in full.finditer(tree.text(q)))
        z.update((m[1], int(m[2])) for m in full.finditer(new[q]))
    bad += ['%s-%d is written %d times, %d wanted' % (k[0], k[1], z[k], a[k]) for k in set(a) | set(z) if a[k] != z[k]]
    return bad


def moved(git, p, b, commit, made, landed=None):
    """The renumbered commit for `commit` of branch b: the same commit when nothing moves, else a commit on top of it, whose second
    parent is the renumbered fork, so that a merge finds the renumbered fork as its base."""
    if (b, commit) in made:
        return made[b, commit]
    e = p['branches'][b]
    below = moved(git, p, PARENT[b], e['fork'], made) if PARENT[b] else None
    # a branch that got a fix round after others were written on it: the commits they stand on are ancestors of its renumbered head too
    # and so is a commit of the branch that is on the line already (--landed)
    inner = [moved(git, p, b, f, made)[0] for f in dict.fromkeys([x['fork'] for x in p['branches'].values() if x['written_on'] == b] + (landed or []))
             if f != commit and git.run('merge-base', f, commit).decode().strip() == f]
    r, new = rewrite(git, p, b, commit)
    if not new:
        made[b, commit] = (commit, r)
        return made[b, commit]
    bad = check(git, r, new, r.tree)
    if bad:
        sys.exit('%s: refused.\n%s' % (b, '\n'.join(bad)))
    index = os.path.join(git.run('rev-parse', '--absolute-git-dir').decode().strip(), 'renumber.index.%d' % os.getpid())
    env = {'GIT_INDEX_FILE': index}
    if os.path.exists(index):
        os.remove(index)
    git.run('read-tree', commit, env=env)
    info = b''
    for q, t in new.items():
        sha = git.run('hash-object', '-w', '--stdin', data=t.encode()).decode().strip()
        info += ('%s %s\t%s\n' % (r.tree.files[q][0], sha, q)).encode()
    git.run('update-index', '--index-info', data=info, env=env)
    tree = git.run('write-tree', env=env).decode().strip()
    os.remove(index)
    date = git.run('log', '-1', '--format=%cI', commit).decode().strip()      # the same input gives the same commit
    who = {k: v for k, v in zip(('GIT_AUTHOR_NAME', 'GIT_AUTHOR_EMAIL', 'GIT_COMMITTER_NAME', 'GIT_COMMITTER_EMAIL'),
                                git.run('log', '-1', '--format=%an%n%ae%n%cn%n%ce', commit).decode().split('\n'))}
    lines = ['card year: the numbers of cc/%s as the joined line gives them' % b, '',
             'Made by out/vfinal/join/renumber.py from %s. Numbers alone change:' % commit[:12], '']
    lines += ['- %s: %d places' % (k, n) for k, n in sorted(r.count.items(), key=str) if n and k]
    lines += ['', 'Renumbered-From: ' + commit]
    ps = ['-p', commit] + (['-p', below[0]] if below and below[0] != e['fork'] else []) + [w for i in inner for w in ('-p', i)]
    c = git.run('commit-tree', tree, *ps, data='\n'.join(lines).encode(), env={**who, 'GIT_AUTHOR_DATE': date, 'GIT_COMMITTER_DATE': date}).decode().strip()
    made[b, commit] = (c, r)
    return made[b, commit]


def apply(git, p, b, report, landed=None):
    if git.run('worktree', 'list', '--porcelain').count(b'worktree ') > 1:
        sys.exit('%s has linked worktrees: this looks like the original repository. Clone it first' % git.repo)
    head = git.branch(b)
    if 'Renumbered-From: ' in git.run('log', '-1', '--format=%B', head).decode():
        return print('cc/%s stands on a renumbered commit already: nothing to do' % b)
    if head != p['branches'][b]['head']:
        print('note: cc/%s is at %s, the plan was made at %s' % (b, head[:8], p['branches'][b]['head'][:8]))
        t = own(Tree(git, head), Tree(git, p['branches'][b]['fork']))
        for f, n in t['req'].items():
            i = p['branches'][b]['ids'].get(f)
            if not i or not i['count'] or n[0] != i['old'][0] or i['start'] + n[-1] - n[0] > i['reserved_to']:
                sys.exit('%s: %s has grown out of its block; refresh the plan' % (b, f))
        for k in DENSE:
            if t[k] != p['branches'][b]['dense'][k]['old']:
                sys.exit('%s: the numbers of %s are other than in the plan; refresh it' % (b, k))
    made = {}
    c, r = moved(git, p, b, head, made, landed)
    git.run('update-ref', 'refs/heads/join/' + b, c)
    for (x, f), (y, q) in made.items():                          # the same fork renumbered twice in two ways would hide the merge base
        there = git.rev('refs/heads/join/' + x)
        if x != b and there and there != y and git.run('merge-base', there, y).decode().strip() != y:
            git.run('update-ref', '-d', 'refs/heads/join/' + b)
            sys.exit('join/%s was made with another plan or another renumber.py than this run: apply cc/%s again first, then cc/%s' % (x, x, b))
    out = open(report, 'w') if report else sys.stdout
    print('# cc/%s %s -> join/%s %s%s' % (b, head[:8], b, c[:8], ' (nothing moves: the same commit)' if c == head else ''), file=out)
    for (x, f), (y, q) in made.items():
        if (x, f) != (b, head):
            print('%s: %s at %s -> %s' % ('below it' if x != b else 'its own earlier commit, on which others stand', x, f[:8], y[:8]), file=out)
    print('\n| Namespace | Places changed |\n|---|---|', file=out)
    for k, n in sorted(r.count.items(), key=str):
        if n and k:
            print('| %s | %d |' % (k, n), file=out)
    left = collections.Counter(d[0].split(' ')[0] + ' ' + ' '.join(d[0].split(' ')[1:4]) for d in r.doubt)
    print('\nTo read by hand: %d places' % len(r.doubt), file=out)
    for what, q, n, text in r.doubt:
        print('- %s: %s:%d: %s' % (what, q.replace(D, '').replace(T, ''), n, text), file=out)
    print('%s: join/%s = %s, %d places changed, %d to read' % (b, b, c[:8], sum(r.count.values()), len(r.doubt)))


def verify(git, p, b):
    """An independent look: with every digit masked the two trees are equal, no id is defined twice, and every full citation resolves
    exactly when it did before."""
    old, new = Tree(git, git.branch(b)), Tree(git, git.rev('refs/heads/join/' + b) or sys.exit('no join/' + b))
    mask, bad = lambda t: re.sub(r'\d+', '#', t), []
    for q in set(old.files) | set(new.files):
        if (q in old.files) != (q in new.files) or old.files[q][1] != new.files[q][1] and mask(old.text(q)) != mask(new.text(q)):
            bad.append('more than numbers changed in ' + q)
    if new.dup:
        bad.append('defined twice: %s' % new.dup)
    full = re.compile(r'NC-GYM-CARD-([A-Z]+(?:-[A-Z]+)?)-(\d+)(?!\d)')
    loose = lambda t: {(q, m[0]) for q in t.files if is_text(q) and q.endswith(('.md', '.py')) for m in full.finditer(t.text(q)) if int(m[2]) not in t.req.get(m[1], ())}
    a, z = loose(old), loose(new)
    if len(a) != len(z):
        bad.append('full citations without a line: %d before, %d after: %s' % (len(a), len(z), sorted(z - a)[:5]))
    heads = lambda t: {k: list(h.values()) for k, h in t.heads.items()}
    if heads(old) != heads(new):
        bad.append('headings differ')
    n = sum(old.files[q][1] != new.files[q][1] for q in old.files if q in new.files)
    print('%s: %d files changed, %s' % (b, n, 'digits alone, no id twice, every citation as before' if not bad else '; '.join(bad)))
    return bool(bad)


if __name__ == '__main__':
    a = argparse.ArgumentParser()
    a.add_argument('do', choices=('plan', 'apply', 'verify')), a.add_argument('--repo', required=True)
    a.add_argument('--branch'), a.add_argument('--plan', default=os.path.join(HERE, 'id-plan.json')), a.add_argument('--report')
    a.add_argument('--only', help='plan: refresh these branches alone, separated by commas')
    a.add_argument('--landed', help='apply: the commit of this branch, by its number on cc/…, whose renumbered copy is on the line already')
    o = a.parse_args()
    g = Git(o.repo)
    if o.do == 'plan':
        q, notes = plan(g, o.plan, o.only and o.only.split(','))
        tables(q)
        print('\n'.join(['', *('- ' + x for x in notes)]))
    elif o.do == 'apply':
        apply(g, json.load(open(o.plan)), o.branch.replace('cc/', ''), o.report,
              o.landed and [g.run('rev-parse', '--verify', o.landed + '^{commit}').decode().strip()])
    else:
        sys.exit(verify(g, json.load(open(o.plan)), o.branch.replace('cc/', '')))
