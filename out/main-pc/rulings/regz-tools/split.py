# Split the eCFR XML of 12 CFR Part 1026 into plain-text files, one per section,
# and Supplement I into one file per commented section.
import re, sys, html, os
src, out = sys.argv[1], sys.argv[2]
x = open(src, encoding='utf-8').read()
def text(frag):
    frag = re.sub(r'<(HEAD|HD\d?)[^>]*>', '\n\n## ', frag)
    frag = re.sub(r'</(HEAD|HD\d?)>', '\n', frag)
    frag = re.sub(r'<XREF[^>]*>(.*?)</XREF>', r'\n[eCFR note: \1]\n', frag, flags=re.S)
    frag = re.sub(r'<(P|FP|CITA|EXTRACT|NOTE|AUTH|SOURCE|TR|LI)[^>]*>', '\n', frag)
    frag = re.sub(r'</(TD|TH)>', ' | ', frag)
    frag = re.sub(r'<[^>]+>', '', frag)
    frag = html.unescape(frag)
    frag = re.sub(r'[ \t]+', ' ', frag)
    frag = re.sub(r'\n\s*\n+', '\n\n', frag)
    return frag.strip() + '\n'
isup = x.find('<DIV9 N="Supplement I to Part 1026"')
body, sup = x[:isup], x[isup:]
os.makedirs(out, exist_ok=True)
for m in re.finditer(r'<DIV8 N="([^"]+)".*?</DIV8>', body, flags=re.S):
    n = m.group(1)
    open(os.path.join(out, 'sec-%s.txt' % n), 'w', encoding='utf-8').write(text(m.group(0)))
# Supplement I: cut at "Section 1026.N—" headings
cuts = [(m.start(), m.group(1)) for m in re.finditer(r'<HD\d?[^>]*>\s*Section 1026\.(\d+)[^<]*</HD\d?>', sup)]
pre = sup[:cuts[0][0]]
open(os.path.join(out, 'supp-I-introduction.txt'), 'w', encoding='utf-8').write(text(pre))
for k, (pos, n) in enumerate(cuts):
    end = cuts[k+1][0] if k+1 < len(cuts) else len(sup)
    frag = sup[pos:end]
    # the appendices' commentary follows the last section: cut it off there
    if k+1 == len(cuts):
        a = re.search(r'<HD\d?[^>]*>\s*Appendi', frag)
        if a:
            open(os.path.join(out, 'supp-I-appendices.txt'), 'w', encoding='utf-8').write(text(frag[a.start():]))
            frag = frag[:a.start()]
    name = os.path.join(out, 'supp-I-1026.%s.txt' % n)
    mode = 'a' if os.path.exists(name) and k > 0 and any(c[1] == n for c in cuts[:k]) else 'w'
    open(name, mode, encoding='utf-8').write(text(frag))
print(len(cuts), 'commentary sections')
