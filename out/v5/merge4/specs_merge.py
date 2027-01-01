#!/usr/bin/env python3
"""specs_merge.py REPO list | write WORKTREE | check WORKTREE. Marker and text of a requirement line apart, three ways, by id.
No id is new on both sides and no line was reworded by both (specs_report.py), so only the markers need a decision."""
import re, subprocess, sys, tempfile, os
REPO, what = sys.argv[1], sys.argv[2]; B, V4, V5 = '7c39fd22', 'a58113c7', 'cc6ee683'
D = 'docs/intent/gym/card-year/'; P = 'NC-GYM-CARD-'
FILES = [D + f for f in ('engine/engine-specs.md', 'proof/proof-specs.md', 'world/world-specs.md', 'rules/rules-specs.md', 'rules/approval-life-specs.md')]
L = re.compile(r'^- \[(.)\] \*\*(NC-GYM-CARD-[A-Z0-9-]+)\*\* — (.*)$')
def num(s):
    out = []
    for part in s.split():
        fam, r = part.rsplit('-', 1) if '..' not in part else (part[:part.index('..')].rsplit('-', 1)[0], part.rsplit('-', 1)[1])
        a, *z = r.split('..'); out += [f'{P}{fam}-{n:03}' for n in range(int(a), int(z[0] if z else a) + 1)]
    return set(out)
# marked on version 4's side, but they claim version 5 as well, where no code or no evidence stands yet (P5a)
HOLD = num('PROOF-174 PROOF-188 PROOF-586..591 PROOF-644 PROOF-1056 PROOF-1171..1174 PROOF-1197 PROOF-1198 PROOF-1200 PROOF-1201 RULES-LIFE-034 RULES-LIFE-036 '
  'RULES-INV-002..004 RULES-INV-013 RULES-INV-019..021 RULES-INV-030..034 RULES-INV-036 RULES-INV-037 PROOF-579 PROOF-580 PROOF-583 PROOF-584 PROOF-1052 PROOF-1053 '
  'PROOF-1055 PROOF-1170 PROOF-1196 RULES-STMT-063 RULES-STMT-064 RULES-STMT-103 RULES-WIRE-013')
# marked on both sides, and say what the checker does, which does nothing at version 5 until it follows it
REOPEN = num('PROOF-175 PROOF-183..187 PROOF-189..193 PROOF-197 PROOF-545 PROOF-559 PROOF-702 PROOF-1013')
exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'decisions.py')).read()) if os.path.exists(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'decisions.py')) else None
show = lambda r, f: subprocess.run(['git', '-C', REPO, 'show', f'{r}:{f}'], capture_output=True, text=True).stdout
ids = lambda s: {m[2]: (m[1], m[3]) for m in map(L.match, s.split('\n')) if m}
three = lambda b, o, t: o if o == t or t == b else t if o == b else None
def resolve(b, o, t):
    out = {}
    for i in {**o, **t}:
        if i not in b: out[i] = o.get(i) or t[i]; continue
        mark, text = three(b[i][0], o[i][0], t[i][0]), three(b[i][1], o[i][1], t[i][1])
        assert mark and text, i
        out[i] = (' ' if i in HOLD | REOPEN else mark, text)
    return out
def sub(s, res): return '\n'.join((lambda m: f'- [{res[m[2]][0]}] **{m[2]}** — {res[m[2]][1]}' if m else l)(L.match(l)) for l in s.split('\n'))
seen, bad = set(), 0
for f in FILES:
    tb, to, tt = (show(r, f) for r in (B, V4, V5)); b, o, t = ids(tb), ids(to), ids(tt); res = resolve(b, o, t); seen |= set(res)
    if what == 'list':
        for i in res:
            if i in b and o[i][0] == 'x' and t[i][0] == ' ' and i not in HOLD: print(f'{i[len(P):]}: {res[i][1]}')
    if what == 'write':
        with tempfile.TemporaryDirectory() as d:
            for n, s in (('o', tt), ('b', tb), ('t', to)): open(f'{d}/{n}', 'w').write(sub(s, res))
            r = subprocess.run(['git', 'merge-file', '-p', '--diff3', f'{d}/o', f'{d}/b', f'{d}/t'], capture_output=True, text=True)
            print(f, 'conflicts left', r.returncode); open(f'{sys.argv[3]}/{f}', 'w').write(r.stdout)
    if what == 'check':
        s = open(f'{sys.argv[3]}/{f}').read(); h = ids(s); n = sum(1 for l in s.split('\n') if L.match(l))
        wrong = [i for i in {**h, **res} if h.get(i) != res.get(i)]; bad += len(wrong) + n - len(h)
        print(f, len(h), 'twice', n - len(h), 'not as resolved', wrong, 'open', sum(v[0] == ' ' for v in h.values()))
print('HOLD', len(HOLD), 'REOPEN', len(REOPEN), 'unknown ids', (HOLD | REOPEN) - seen); sys.exit(bool(bad))
