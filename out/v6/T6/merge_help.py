#!/usr/bin/env python3
"""Sorts the conflicts of a merge of two card-year texts, and settles those that need no decision.

git -c merge.conflictStyle=diff3 merge --no-commit join/B      in a clone; "ours" is the line, "theirs" the later version
python3 merge_help.py CLONE [--write] [--report F]

Without --write it only counts. With it, it writes back what it settled; what it did not settle keeps its conflict marks, cut down to
the lines that both sides changed. Nothing is staged and nothing is committed.
--take-new is for trials: it settles what is left with the later version's text, which is wrong as a text.

  append   both sides added at one place: the line's text first, then the later version's                                   settled
  beside   one side changed the one line and the other side the next: each line has one change                              settled
  marker   one side changed only the marker [ ] or [x] of a line, the other its words                                       settled
  words    both changed one line, at different words                                                                        settled, TO BE READ
  list     both added to one list of versions: "4, 5 and 6" and "4, 5 and 7" make "4, 5, 6 and 7";
           also "neither 5 nor 6" and "neither 5 nor 7" make "none of 5, 6 and 7"                    settled, TO BE READ
  bound    both changed the same words of one line, and these words are numbers and bounds                                  left
  other    anything else                                                                                                    left
"""
import argparse, collections, os, re, subprocess, sys, tempfile

LIST = r'\d{1,2}(?:(?:, and |, or |, | and | or | to )\d{1,2})+'
NOT = r'neither \d{1,2}(?:, \d{1,2})* nor \d{1,2}|none of ' + LIST + r'|(?<=\bis )not \d{1,2}(?=,| or lower| and|$)'
TOKEN = re.compile(NOT + '|' + LIST + r'|`[^`]*`|\w+|\s+|[^\w\s]')
BOUND = re.compile(r'^(?:\d+|[\s,.;:()`§|<>=–-]|and|or|to|is|at|of|the|a|in|from|on|higher|lower|versions?|rules_version|R|where|Where|run|parameter|also|none|neither|nor|other|than|only|those|with|both|either|below|up|alone)*$')


def three(o, b, t):
    """diff3 over three lists of tokens -> list of ('ok', tokens) and ('clash', ours, base, theirs)"""
    with tempfile.TemporaryDirectory() as d:
        for name, x in (('o', o), ('b', b), ('t', t)):
            open(os.path.join(d, name), 'w').write(''.join(repr(q) + '\n' for q in x))
        r = subprocess.run(['git', 'merge-file', '-p', '--diff3', 'o', 'b', 't'], cwd=d, capture_output=True, text=True).stdout
    out, state, part = [], None, []
    for l in r.split('\n')[:-1]:
        if l.startswith('<<<<<<<'): state, part = 0, [[], [], []]
        elif l.startswith('|||||||'): state = 1
        elif l.startswith('=======') and state is not None: state = 2
        elif l.startswith('>>>>>>>'): out.append(('clash', *part)); state = None
        elif state is None: out.append(('ok', [eval(l)]))
        else: part[state].append(eval(l))
    return out


def versions(s):
    """A list of versions, "2 to 5 and 7" or "4, 5 or 6" -> (the numbers, the last word between them, was there a "to"), or None"""
    if not re.fullmatch(LIST + r'|\d{1,2}', s):
        return None
    n = set()
    for lo, hi in re.findall(r'(\d+)(?: to (\d+))?', s):
        n |= set(range(int(lo), int(hi or lo) + 1))
    return n, (re.findall(r' (and|or) ', s) or [None])[-1], ' to ' in s


def excluded(o, b, t):
    """"not 7" and "neither 7 nor 9" over "not 7": a line that two texts take themselves out of -> all of them, in the words of the documents"""
    v = [''.join(x) for x in (o, b, t)]
    if not all(re.fullmatch(NOT.replace(r'(?<=\bis )', '').replace(r'(?=,| or lower| and|$)', ''), x) for x in v):
        return None
    o, b, t = (set(map(int, re.findall(r'\d+', x))) for x in v)
    if not b <= o & t or any(' to ' in x for x in v):
        return None
    n = sorted(o | t)
    return 'neither %d nor %d' % tuple(n) if len(n) == 2 else 'none of %s and %d' % (', '.join(map(str, n[:-1])), n[-1])


def union(o, b, t):
    if (x := excluded(o, b, t)):
        return x
    o, b, t = (versions(''.join(x)) for x in (o, b, t))
    if not (o and b and t) or not b[0] <= o[0] & t[0] or max(o[0] | t[0]) > 30:
        return None
    n = sorted(o[0] | t[0])
    if (o[2] or t[2]) and len(n) > 3 and n[-1] - n[0] + 1 == len(n):
        return '%d to %d' % (n[0], n[-1])
    if o[2] or t[2]:                                             # a "to" that does not close: no guess
        return None
    return ', '.join(map(str, n[:-1])) + ' %s %d' % (o[1] or t[1] or 'and', n[-1])


MARK = re.compile(r'^- \[(.)\]')


def line(o, b, t):
    """One line that both sides changed -> (class, text or None)"""
    mo, mb, mt = (MARK.match(x) for x in (o, b, t))
    if mo and mb and mt and mb[1] != mo[1] and o[5:] == b[5:]:
        return 'marker', '- [%s]' % (mo[1] if mt[1] == mb[1] else mt[1]) + t[5:]
    if mo and mb and mt and mb[1] != mt[1] and t[5:] == b[5:]:
        return 'marker', '- [%s]' % (mt[1] if mo[1] == mb[1] else mo[1]) + o[5:]
    got = three(*(TOKEN.findall(x) for x in (o, b, t)))
    text, kind = '', 'words'
    for g in got:
        if g[0] == 'ok':
            text += ''.join(g[1])
            continue
        u = union(*g[1:])
        if u is None:
            return ('bound' if all(BOUND.match(''.join(x)) for x in g[1:]) else 'other'), None
        text, kind = text + u, 'list'
    return kind, text


def hunk(o, b, t):
    """-> list of (class, ours, base, theirs, settled lines or None)"""
    full = lambda x: [q for q in x if q.strip()]
    if not full(b):
        blank = [''] if o and t and (o[-1].strip() and t[0].strip()) and not (o[-1][0] == t[0][0] and o[-1][0] in '|-/ ') else []
        return [('append', o, b, t, o + blank + t)]
    if len(o) == len(b) == len(t):
        rows = [(x, [y], z) for x, y, z in zip(o, b, t)]
    else:                                                        # new lines after or before the changed ones
        rows = align(o, b, t)
        if rows is None:
            return [('other', o, b, t, None)]
    out = []
    for x, y, z in rows:
        x, z = x if isinstance(x, list) else [x], z if isinstance(z, list) else [z]
        if not y:
            out.append(('append' if x and z else 'beside', x, y, z, x + z))
        elif x == y or z == y or x == z:
            out.append(('beside', x, y, z, z if x == y else x))
        elif len(x) == len(y) == len(z) == 1:
            k, s = line(x[0], y[0], z[0])
            out.append((k, x, y, z, None if s is None else [s]))
        else:
            out.append(('other', x, y, z, None))
    return out


def key(l):
    m = re.match(r'- \[.\] \*\*(NC-[A-Z-]+-\d+)', l) or re.match(r'\| ([^|]+) \|', l) or re.match(r'(.{12,40}?)[ :.,]', l)
    return m[1] if m else l


def align(o, b, t):
    """Every base line stands in both sides under its key, in order -> rows of ours, base, theirs with the added lines between."""
    kb = [key(x) for x in b]
    rows, i, j = [], 0, 0
    for n, k in enumerate(kb):
        ko, kt = [key(x) for x in o[i:]], [key(x) for x in t[j:]]
        if k not in ko or k not in kt or kb.count(k) > 1:
            return None
        a, c = i + ko.index(k), j + kt.index(k)
        if o[i:a] or t[j:c]:
            rows.append((o[i:a], [], t[j:c]))
        rows.append(([o[a]], [b[n]], [t[c]]))
        i, j = a + 1, c + 1
    if o[i:] or t[j:]:
        rows.append((o[i:], [], t[j:]))
    return rows


def main():
    a = argparse.ArgumentParser(); a.add_argument('clone'); a.add_argument('--write', action='store_true'); a.add_argument('--report')
    a.add_argument('--take-new', action='store_true', help='for a trial only: settle what is left with the text of the later version')
    a = a.parse_args()
    git = lambda *x: subprocess.run(['git', '-C', a.clone, *x], capture_output=True, text=True, check=True).stdout
    files = [f for f in git('diff', '--name-only', '--diff-filter=U').split('\n') if f]
    count, hunks, read, left = collections.defaultdict(collections.Counter), collections.Counter(), [], []
    for f in files:
        path = os.path.join(a.clone, f)
        try:
            src = open(path, encoding='utf-8').read().split('\n')
        except FileNotFoundError:
            left.append((f, 0, 'other', '', '', 'deleted on one side')); continue
        out, state, part = [], None, None
        for l in src:
            if l.startswith('<<<<<<< '): state, part = 0, [[], [], []]; head = l
            elif state == 0 and l.startswith('||||||| '): state, mid = 1, l
            elif state == 1 and l == '=======': state = 2
            elif state == 2 and l.startswith('>>>>>>> '):
                state = None; hunks[f] += 1
                for k, x, y, z, s in hunk(*part):
                    count[f][k] += 1
                    if s is None:
                        left.append((f, len(out) + 1, k, x, y, z))
                        if a.take_new: out += z; continue
                        out += [head, *x, mid, *y, '=======', *z, l]
                    else:
                        if k in ('words', 'list'): read.append((f, len(out) + 1, k, s[0]))
                        out += s
            elif state is None: out.append(l)
            else: part[state].append(l)
        if state is not None or part is None:
            left.append((f, 0, 'other', '', '', 'marks not understood')); continue
        if a.write: open(path, 'w', encoding='utf-8').write('\n'.join(out))
    kinds = ('append', 'beside', 'marker', 'words', 'list', 'bound', 'other')
    rep = open(a.report, 'w') if a.report else sys.stdout
    print('| File | Conflicts | ' + ' | '.join(kinds) + ' |\n|' + '---|' * 9, file=rep)
    for f in files:
        print('| `%s` | %d | %s |' % (f.split('card-year/')[-1], hunks[f], ' | '.join(str(count[f][k]) for k in kinds)), file=rep)
    print('| **all** | **%d** | %s |' % (sum(hunks.values()), ' | '.join('**%d**' % sum(c[k] for c in count.values()) for k in kinds)), file=rep)
    cut = lambda x: (x if isinstance(x, str) else '\n'.join(x))
    print('\n## Left: %d' % len(left), file=rep)
    for f, n, k, x, y, z in left:
        print('\n### %s:%d %s\n- base: %s\n- line: %s\n- new: %s' % (f.split('card-year/')[-1], n, k, cut(y), cut(x), cut(z)), file=rep)
    print('\n## Settled, to be read: %d\n' % len(read), file=rep)
    for f, n, k, s in read:
        print('- %s:%d %s: %s' % (f.split('card-year/')[-1], n, k, s), file=rep)
    if a.report: print('conflicts', sum(hunks.values()), {k: sum(c[k] for c in count.values()) for k in kinds}, 'left', len(left), 'to read', len(read))


main()
