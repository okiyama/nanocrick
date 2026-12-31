#!/usr/bin/env python3
"""Merge the requirement lines of the card year by id, not by hunk.

usage: specs_merge.py REPO report            print, for each specs file, the ids that differ and what each side did
       specs_merge.py REPO write WORKTREE    write the merged engine-specs.md and proof-specs.md into WORKTREE
       specs_merge.py REPO check REV|WORKTREE  no id twice, no id lost, list every marker against both sides

Per id: the marker (between the brackets) and the text are merged apart, each three ways: a side that did not change
its part takes the other side's. Where both changed the text, the words are merged three ways (git merge-file, one word
a line). What that cannot decide is an entry of TEXT or MARK below, written by hand, each with its reason.
Then the line that carries both changes is put into both sides, and git merge-file merges what is left (prose, new lines).
"""
import re, subprocess, sys, tempfile, os

BASE, V3, V4 = 'e1e45c60', '84593f62', '5b469583'
DIR = 'docs/intent/gym/card-year/'
FILES = ['engine/engine-specs.md', 'proof/proof-specs.md', 'world/world-specs.md', 'rules/rules-specs.md', 'rules/approval-life-specs.md']
MERGED = [f for f in FILES if f.split('/')[0] in ('engine', 'proof', 'rules') and 'life' not in f]
LINE = re.compile(r'^- \[(.)\] \*\*(NC-GYM-CARD-[A-Z0-9-]+)\*\* — (.*)$')

# hand decisions: id -> (value, reason)
MARK = {}
TEXT = {}
exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'decisions.py')).read())

def show(repo, rev, path):
    r = subprocess.run(['git', '-C', repo, 'show', f'{rev}:{DIR}{path}'], capture_output=True, text=True)
    return r.stdout if r.returncode == 0 else ''

def ids(text):
    out, twice = {}, []
    for l in text.split('\n'):
        m = LINE.match(l)
        if m:
            if m[2] in out: twice.append(m[2])
            out[m[2]] = (m[1], m[3])
        elif re.match(r'^\s*- \[.\]', l): sys.exit(f'not read: {l[:120]}')
    return out, twice

def merge_file(a, b, c):
    with tempfile.TemporaryDirectory() as d:
        names = []
        for n, t in zip('abc', (a, b, c)):
            p = os.path.join(d, n); open(p, 'w').write(t); names.append(p)
        r = subprocess.run(['git', 'merge-file', '-p', '-L', 'v4', '-L', 'base', '-L', 'v3', '--diff3', names[0], names[1], names[2]], capture_output=True, text=True)
        return r.stdout, r.returncode

def three(b, o, t):
    """the side that changed wins; None when both did, differently"""
    if o == t or t == b: return o
    if o == b: return t
    return None

def words(b, o, t):
    f = lambda s: '\n'.join(re.findall(r'\S+', s)) + '\n'
    m, bad = merge_file(f(o), f(b), f(t))
    return None if bad else ' '.join(m.split())

def resolve(b, o, t):
    """b, o (v4), t (v3) are dicts of one file; gives id -> (mark, text, note)"""
    out = {}
    for i in list(dict.fromkeys([*b, *o, *t])):
        B, O, T = b.get(i), o.get(i), t.get(i)
        if B is None and O and T: sys.exit(f'{i} is new on both sides')
        if B and (O is None or T is None): sys.exit(f'{i} was removed on a side')
        if B is None:
            out[i] = (*(O or T), 'new in ' + ('v4' if O else 'v3')); continue
        mark, note = three(B[0], O[0], T[0]), []
        if B == O == T: note.append('same')
        text = three(B[1], O[1], T[1])
        if text is None:
            text = words(B[1], O[1], T[1]); note.append('text changed on both')
        if mark is None and i not in MARK: sys.exit(f'{i}: marker {B[0]} {O[0]} {T[0]}')
        out[i] = (mark, text, ', '.join(note))
    for i, (v, why) in MARK.items():
        if i in out: out[i] = (v, out[i][1], out[i][2] + f'; marker by hand: {why}')
    for i, (v, why) in TEXT.items():
        if i in out: out[i] = (out[i][0], v, out[i][2] + f'; text by hand: {why}')
    return out

def sub(text, res):
    f = lambda l: (lambda m: f'- [{res[m[2]][0]}] **{m[2]}** — {res[m[2]][1]}' if m else l)(LINE.match(l))
    return '\n'.join(map(f, text.split('\n')))

def main():
    repo, what = sys.argv[1], sys.argv[2]
    if what == 'check':
        where = sys.argv[3]
        get = (lambda p: open(os.path.join(where, DIR, p)).read()) if os.path.isdir(where) else (lambda p: show(repo, where, p))
    bad = 0
    for path in FILES:
        tb, to, tt = (show(repo, r, path) for r in (BASE, V4, V3))
        (b, d1), (o, d2), (t, d3) = ids(tb), ids(to), ids(tt)
        res = resolve(b, o, t)
        co = [i for i in b if o[i] != b[i]]; ct = [i for i in b if t[i] != b[i]]
        both = [i for i in co if i in ct]
        print(f'== {path}: ids base {len(b)}, v4 {len(o)} ({len(o)-len(b)} new), v3 {len(t)} ({len(t)-len(b)} new); '
              f'changed on v4 alone {len(co)-len(both)}, on v3 alone {len(ct)-len(both)}, on both {len(both)}; twice {d1+d2+d3}')
        if what == 'report':
            for i in both:
                r = res[i]
                print(f'\n{i} [{b[i][0]}] v4 [{o[i][0]}] v3 [{t[i][0]}] -> [{r[0]}] {r[2]}')
                for n, x in (('base', b), ('v4', o), ('v3', t)): 
                    if n == 'base' or x[i][1] != b[i][1]: print(f'   {n:5}{x[i][1]}')
                if r[1] not in (b[i][1], o[i][1], t[i][1]): print(f'   =>   {r[1]}')
            print('\n   undecided:', [i for i, r in res.items() if r[1] is None or r[0] is None])
        if what == 'write' and path in MERGED:
            m, n = merge_file(sub(to, res), sub(tb, res), sub(tt, res))
            print(f'   conflicts left in the prose: {n}')
            open(os.path.join(sys.argv[3], DIR, path), 'w').write(m)
        if what == 'check':
            h, twice = ids(get(path))
            lost = [i for i in {**o, **t} if i not in h]
            wrong = [i for i in h if i not in res or h[i] != res[i][:2]]
            print(f'   merged tree: {len(h)} ids; lost {len(lost)} {lost}; twice {len(twice)} {twice}; not as resolved {len(wrong)} {wrong}')
            up = [i for i in h if h[i][0] == 'x' and (b.get(i) or ' ')[0] != 'x']
            print(f'   [x] in v4 {sum(v[0]=="x" for v in o.values())}, in v3 {sum(v[0]=="x" for v in t.values())}, merged {sum(v[0]=="x" for v in h.values())}')
            for i in h:
                ms = [x[i][0] if i in x else '-' for x in (b, o, t)]
                if h[i][0] == 'x' and i in o and i in t and o[i][1] != t[i][1] and ms[1] != ms[2]: print(f'   [x] on one side, wordings differ: {i} base/v4/v3 {ms}')
                if h[i][0] != 'x' and 'x' in ms[1:]: print(f'   [x] on a side, open here: {i} base/v4/v3 {ms}')
            bad += bool(lost or twice)
    sys.exit(bad)
main()
