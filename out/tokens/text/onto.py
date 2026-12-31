"""Makes the shared-file edits of rules version 12 over the final text of version 10: python3 onto.py COMMIT WORKTREE

COMMIT is the final version 10 (cc/fop-text at 7d730d73 or later), WORKTREE a tree in which it is checked out and the files of version 12's
own are added. It runs shared_edits.py with these other places. What it prints as MISSED has to be put in by hand."""
import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
commit, tree = sys.argv[1:3]
OTHER = {
    ('rd', 'one more response code, and one byte more of an approval |\n'): 'before anything reads the account, and one byte more of an approval |\n',
    ('rd', 'Codes 9 to 14 are reserved, below version 10 code 8 is too,'): 'Codes 8 to 14 are reserved, below version 6 codes 6 and 7 are too,',
    ('rd', 'and a refused request has no clearing and no advice (`front-of-path-design.md` §9).\n'):
        'the only ones that a well-formed stream has (`front-of-path-design.md` §9).\n',
    ('cy', 'which the network tests when the issuer is late;'): 'is rejected before the issuer or the network sees it;',
    ('cy', 'is believed, and no attack can find him. A year is run under version 10 as a whole.\n'):
        'No attack can find him, and he can lock an account out. A year is run under version 10 as a whole.\n',
}
DOOR = 'It is a dead letter and has no response code (`front-of-path-design.md` §5.1).\n'
DECLINES = 'code 7 is a decline, and no stream produces 8 to 14.'
s = open(os.path.join(HERE, 'shared_edits.py'), encoding='utf-8').read()
s = re.sub(r"^W = .*$", 'W = %r' % tree, s, count=1, flags=re.M)
s = re.sub(r"^BASE = .*$", 'BASE = %r' % commit, s, count=1, flags=re.M)
s = s.replace('def rep(', 'def rep_(', 1).replace('def after(', '''MISSED = []


def rep(f, a, b, within=None, count=1):
    other = OTHER.get((f, a))
    if other:
        a, b = other, other + b[len(a):] if b.startswith(a) else b
        if 'below version 6 codes 6 and 7' in a:
            b = 'Codes 8 and 11 to 14 are reserved, below version 12 codes 9 and 10 are too, below version 6 codes 6 and 7,'
            T[f] = T[f].replace('codes 6 and 7 are too, and below version 5 code 5', 'codes 6 and 7 are too, below version 5 code 5')
            a += ' below version 5 code 5'
            b += ' and below version 5 code 5'
    elif a.startswith('gets code 8, `DECLINED_PRESENTATION`'):
        a, b = DOOR, DOOR + b[b.index('\\n') + 1:]
    elif a.startswith('In version 10 code 8 is a decline'):
        a, b = DECLINES, DECLINES + ' ' + b
    try:
        rep_(f, a, b, within, count)
    except AssertionError as e:
        MISSED.append(e.args[0])


def after(''', 1)
s = s.replace("\nif 'dry' not in sys.argv:", '''
for n in ('028', '031', '033', '039', '044', '046', '063', '077'):
    rep('ss', '`R` is 6 or higher', '`R` is 6 to 11', 'STANDIN-%s**' % n)
for n in ('081', '082', '089', '090'):
    rep('es', '`R` is 6 or higher', '`R` is 6 to 11', 'OPS-%s**' % n)
rep('es', '`R` is 10 or higher', '`R` is 10 or 11', 'OPS-113**')
row = '| `NC-GYM-CARD-ENGINE-OPS-113` | `NC-GYM-CARD-ENGINE-OPS-130`, `NC-GYM-CARD-ENGINE-OPS-131`, `NC-GYM-CARD-ENGINE-OPS-134` |\\n'
i = T['es'].index('| `NC-GYM-CARD-ENGINE-OPS-120` | `NC-GYM-CARD-ENGINE-OPS-125` |')
mark = '| A number that is not good is answered before the value is tested | T09%s |'     # VF4 of the final version 10 sees it
rep('pd', mark % '. The invariant checker misses it', mark % '')
T['es'] = T['es'][:i] + row + T['es'][i:]
for e in MISSED:
    print('MISSED', *[str(x)[:230] for x in e])
if 'dry' not in sys.argv:''', 1)
sys.argv = [sys.argv[0]]
exec(compile(s, 'shared_edits.py', 'exec'), {'__name__': '__main__', '__file__': os.path.join(HERE, 'shared_edits.py'), 'OTHER': OTHER, 'DOOR': DOOR, 'DECLINES': DECLINES})

# ---- the checker of version 10 has to know that a line of its own may end at version 11
p = os.path.join(tree, 'gym/card-year/third-model/front-of-path/front_docs.py')
t = open(p, encoding='utf-8').read()
for a, b in ((r"r'MUTATION_KINDS: \[&str; (\d+)\]', max(w.KINDS)", r"r'the first (\d+) those of 10\.', max(w.KINDS)"),
             ("*((9, 'lower') if low else (10, 'higher'))", "*((9, 'lower') if low else (10, '11') if '`R` is 10 or 11' in t else (10, 'higher'))"),
             (r"(?:of the manifest )?is \d+ or higher', t):", r"(?:of the manifest )?is \d+ or (?:higher|11)', t):"),
             (r"(?:of the manifest )?is (\d+) or (\w+)', 10, 'higher')", r"(?:of the manifest )?is (\d+) or (\w+)', 10, '11' if ' is 10 or 11' in t else 'higher')"),
             (r"is (not |below |)(\d+)", r"is (not |neither |below |)(\d+)"),
             ("'not ' if i == 'WORLD-580'", "('neither ' if ' neither 10' in t else 'not ') if i == 'WORLD-580'")):
    if t.count(a) != 1:
        print('MISSED front_docs.py', t.count(a), a)
    t = t.replace(a, b)
open(p, 'w', encoding='utf-8').write(t)
