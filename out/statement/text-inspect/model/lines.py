"""Requirement lines of the branch against its base and against the neighbours. My own reading of the files."""
import re, subprocess, collections
W = '/home/julian/Projects/nanocrick-statement-text'; P = 'docs/intent/gym/card-year'
git = lambda *a: subprocess.run(['git', '-C', W, *a], capture_output=True, text=True, check=True).stdout
L = re.compile(r'^\s*[-*] \[(.)\] \*\*([A-Z][A-Z-]*-\d+)\*\*\s*(?:—|:|-)?\s*(.*)$')
def tree(rev):
    out = {}; dup = []; other = []
    for f in git('ls-tree', '-r', '--name-only', rev, P).split():
        if not f.endswith('.md'): continue
        for s in git('show', f'{rev}:{f}').split('\n'):
            m = L.match(s)
            if m:
                if m[2] in out: dup.append(m[2])
                out[m[2]] = (m[1], m[3], f)
            elif re.match(r'^\s*[-*] \[.\]', s): other.append((f, s[:80]))
    return out, dup, other
base, d0, _ = tree('0b46ff5a'); head, d1, odd = tree('5d0c1a30'); new = [i for i in head if i not in base]; chg = [i for i in base if i in head and head[i][:2] != base[i][:2]]
print('base', len(base), 'head', len(head), 'new', len(new), 'dup', d1, 'lost', [i for i in base if i not in head], 'odd', odd[:3])
print('new not [ ]:', [i for i in new if head[i][0] != ' '], 'marker changed:', [i for i in chg if head[i][0] != base[i][0]], 'changed', len(chg), 'moved', [i for i in base if i in head and head[i][2] != base[i][2]])
page = open('/home/julian/Projects/nanocrick-notes/out/statement/text/FOR-INSPECTOR.md').read(); listed = {m for m in re.findall(r'^\| ([A-Z-]+-\d+) \|', page, re.M)}
short = lambda i: i.replace('NC-GYM-CARD-', ''); print('changed list equals the diff:', {short(i) for i in chg} == listed, {short(i) for i in chg} ^ listed)
print('by leaf', collections.Counter(re.sub(r'-\d+$', '', short(i)) for i in new))
print('network names', [(i, re.findall(r'(?i)mastercard|\bvisa\b|amex|american express|discover card|maestro', head[i][1])) for i in head if re.search(r'(?i)mastercard|\bvisa\b|amex|american express|maestro', head[i][1])])
for i in new:
    t = head[i][1]
    if len(re.findall(r'\bshall\b', t)) != 1: print('shall count', i)
    if re.search(r'\b(R_[A-Z]+|22)\b', t) and re.search(r'\b22\b', t): print('names 22:', short(i), t[:150])
for b in ('cc/v11-text', 'cc/rate-text', 'cc/pay-text'):
    o, _, _ = tree(b); on = [i for i in o if i not in base]; same = [i for i in on if i in new]; both = [i for i in base if i in o and o[i][1] != base[i][1] and i in chg]
    print(b, git('rev-parse', '--short', b).strip(), 'new', len(on), 'ids used by both', len(same), collections.Counter(re.sub(r'-\d+$', '', short(i)) for i in same), [short(x) for x in (same[:1] + same[-1:])], 'old lines reworded by both', [short(i) for i in both])
