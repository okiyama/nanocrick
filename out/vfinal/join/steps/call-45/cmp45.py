"""Call 45: the built models against the copy R4.G.F of the draw, seed by seed.  python3 cmp45.py DIR ROW...
For each row the seed lines of DIR/draw-ROW-*.txt (candidate R4.G.F) and DIR/built-ROW-*.txt (copy W on the built tree): kind, cents and SET_ASIDE must be equal."""
import glob
import re
import sys

DIR = sys.argv[1]
for row in sys.argv[2:]:
    got = {}
    for pre, name in (('draw', 'R4.G.F'), ('built', 'W')):
        d, n, differ = {}, 0, 0
        for f in glob.glob('%s/%s-%s-[0-9]*.txt' % (DIR, pre, row)):
            for l in open(f):
                m = re.match(r'seed (\d+) \| %s (.*?) (-?\d+) (\[.*?\]) first' % re.escape(name), l)
                if m:
                    d[int(m[1])] = m.groups()[1:]
                s = re.match(r'd45 .*?: (\d+) runs \| A and B differ: (\[.*?\])', l)
                if s:
                    n, differ = n + int(s[1]), differ + (s[2] != '[]')
        got[pre] = (d, n, differ)
    a, b = got['draw'][0], got['built'][0]
    apart = sorted(s for s in set(a) | set(b) if a.get(s, ('same', '0')) [:2] != b.get(s, ('same', '0'))[:2] or (s in a and s in b and a[s] != b[s]))
    print('%-14s runs %d and %d | built: A and B differ in %d pieces | seeds named %d and %d | apart: %s' % (row, got['draw'][1], got['built'][1], got['built'][2], len(a), len(b), apart[:10] or 'none'))
