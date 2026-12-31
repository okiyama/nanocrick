"""Second look, point 1: 40 lines below version 23 without an end, that neither the author's script holds nor his search words touch. Fixed draw."""
import re,glob,random,sys
sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/cbinsp.ooJH/tm2/gym/card-year/third-model/chargebacks')
src=open('/tmp/claude-1000/s/932045526554/scratchpad/cbinsp.ooJH/tm2/gym/card-year/third-model/chargebacks/chargebacks_old_lines.py').read()
import chargebacks_old_lines as o
held=set(re.findall(r"'([A-Z][A-Z-]*-\d+)'",src))|set(o.SAME)|set(o.BY_NAME.values())
D='/tmp/claude-1000/s/932045526554/scratchpad/cbinsp.ooJH/tm2/docs/intent/gym/card-year/'
al=[];
for f in sorted(glob.glob(D+'**/*specs.md',recursive=True)):
    if 'chargebacks' in f: continue
    for n,t in ((n,t) for n,t in re.findall(r'^- \[.\] \*\*NC-GYM-CARD-(?:RULES-)?([A-Z-]+-\d+)\*\* — (.*)$',open(f).read(),re.M) if int(n.split('-')[-1])<dict(WORLD=629,PROOF=1461).get(n[:n.rindex('-')],59 if n.startswith('ENGINE-TICK') else 10**6)): al.append((n,t))
old=[(n,t) for n,t in al if not re.search(r'(?:`R`|version)[^.]{0,40}?(?:is|=) (?:23|\d+ to \d+|\d+ or lower|\d+(?! or higher)(?! to))\b|versions? below|or lower',t)]
print(len(al),'lines; without an end',len(old))
rest=[(n,t) for n,t in old if n not in held and '22' not in t]
W=r'APPROVAL|DISPUTE|flags|posted|slot_count|dlq|category_code|print|slot table'
aimed=[x for x in rest if re.search(W,x[1])]; plain=[x for x in rest if not re.search(W,x[1])]
print(len(rest),'not held by the script;',len(aimed),'with a word of slots, records or printed lines;',len(plain),'without')
r=random.Random(23_2026)
for tag,s,k in (('A',aimed,int(sys.argv[1])),('B',plain,int(sys.argv[2]))):
    for n,t in sorted(r.sample(s,k)): print(tag,n,'::',t[:620])
