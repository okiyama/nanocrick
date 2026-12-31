"""Marks [x] every open line of version 3 all of whose plants went red; writes the table of plants for the notes."""
import re,sys,glob
S='/tmp/claude-1000/s/932045526554/scratchpad/l6'; W='/home/julian/Projects/nanocrick-v3/docs/intent/gym/card-year/'
rows=[]
for l in open(S+'/plants.out'):
    m=re.match(r'(RED|GREEN)\s+(\S+) \| (\S+) (\S+ )?\| (\S+) \| (\d+) red of (\d+) \| (.*?) \| (\d+)s',l)
    if m: rows.append((m[1],m[2],[x for x in (m[3],m[4] and m[3].rsplit('-',1)[0]+'-'+m[4].strip()) if x],m[5],m[8],m[6],m[7])); continue
    m=re.match(r'(RED|GREEN)\s+doc: (\S+) (.*?) \| (\d+) red of (\d+) \| (.*)',l)
    if m: rows.append((m[1],'document: '+m[3],[m[2]],'documents',m[6],m[4],m[5]))
last={}
for r in rows: last[(r[1],tuple(r[2]),r[3])]=r     # a rerun replaces the first run
rows=list(last.values()); by={}
for r in rows:
    for line in r[2]: by.setdefault(line,[]).append(r)
opened=[]; flipped=[]; left=[]
for f in glob.glob(W+'*/*-specs.md'):
    t=open(f).read()
    def one(m):
        k=m[1]; opened.append(k); rs=by.get(k,[])
        if rs and all(r[0]=='RED' for r in rs): flipped.append(k); return m[0].replace('- [ ]','- [x]',1)
        left.append((k,[r[1] for r in rs if r[0]!='RED'] or 'no plant')); return m[0]
    n=re.sub(r'- \[ \] \*\*NC-GYM-CARD-([A-Z]+-(?:[A-Z]+-)?\d+)\*\*',one,t)
    if '--write' in sys.argv and n!=t: open(f,'w').write(n)
print(len(opened),'open;',len(flipped),'to [x]; left:',left)
with open(S+'/plants-table.md','w') as o:
    for k in flipped:
        o.write(f'| {k} | '+'; '.join(f'`{r[1]}` ({r[5]} of {r[6]} red)' for r in by[k])+' | '+', '.join(sorted({f"`{x}`" for r in by[k] for x in r[4].split(", ")}))+' |\n')
