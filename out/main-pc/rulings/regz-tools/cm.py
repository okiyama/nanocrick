# cm.py FILE HEADING-REGEX [PARA-REGEX ...]: print paragraphs under a "## heading" of a txt file
import re, sys
f, head = sys.argv[1], sys.argv[2]
pats = sys.argv[3:] or ['.']
W = int(__import__('os').environ.get('W', '1500'))
lines = open('/home/julian/card-year-docs/regz/txt/' + f, encoding='utf-8').read().split('\n')
inside = False; cur = None
for i, l in enumerate(lines):
    if l.startswith('## '):
        inside = re.search(head, l) is not None
        if inside: print('[%s:%d] %s' % (f, i + 1, l))
        continue
    if inside and l.strip():
        if any(re.search(p, l) for p in pats):
            print('[%d] %s' % (i + 1, l[:W])); print()
