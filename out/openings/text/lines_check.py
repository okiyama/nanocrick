"""Requirement lines of cc/openings-text against the base 8836746e. python3 lines_check.py [bounds]"""
import re,subprocess,sys,glob,os
W='/home/julian/Projects/nanocrick-openings-text'; D='docs/intent/gym/card-year'; BASE='8836746e'
git=lambda *a: subprocess.run(['git','-C',W,*a],capture_output=True,text=True,check=True).stdout
now=sorted(glob.glob(f'{W}/{D}/**/*.md',recursive=True)); rel=lambda p: os.path.relpath(p,W)
old={p:git('show',f'{BASE}:{p}') for p in git('ls-tree','-r','--name-only',BASE,D).split() if p.endswith('.md')}
new={rel(p):open(p,encoding='utf-8').read() for p in now}
LINE=re.compile(r'^- \[(.)\] \*\*(NC-[A-Z-]+-\d+)\*\* — (.*)$',re.M)
def table(docs):
    t,dup={},[]
    for p,s in docs.items():
        for m,i,w in LINE.findall(s):
            if i in t: dup.append(i)
            t[i]=(m,w,p)
    return t,dup
a,_=table(old); b,dup=table(new); fresh=[i for i in b if i not in a]
print('lines before',len(a),'now',len(b),'new',len(fresh),'duplicates',dup,'lost',[i for i in a if i not in b])
print('new lines not [ ]',[i for i in fresh if b[i][0]!=' '])
print('markers changed',[(i,a[i][0],b[i][0]) for i in a if a[i][0]!=b[i][0]])
print('one shall each:',[i for i in fresh if len(re.findall(r'\bshall\b',b[i][1]))!=1],'weak words:',[i for i in fresh if re.search(r'\b(should|may|might|could|must|will|can)\b',b[i][1])])
cited={}
for p,s in new.items():
    if p.endswith('-specs.md'): continue
    for m in re.finditer(r'(NC-GYM-CARD-[A-Z]+(?:-[A-Z]+)?)-(\d+)(?:`? (?:to|bis) `?(?:(NC-GYM-CARD-[A-Z]+(?:-[A-Z]+)?)-)?(\d+))?',s):
        lo=int(m[2]); hi=int(m[4]) if m[4] and int(m[4])>=lo else lo
        for k in range(lo,hi+1): cited.setdefault('%s-%03d'%(m[1],k),set()).add(p)
# the rules leaf's own documents name OPEN lines by their short form, also as "`OPEN-001` to `OPEN-003`"
for p,s in new.items():
    if p.endswith('-specs.md'): continue
    for m in re.finditer(r'\bOPEN-(\d{3})\b`?(?:(?:, | and | to )`?(?:OPEN-)?(\d{3})\b)?',s):
        r=range(int(m[1]),int(m[2])+1) if m[2] and ' to ' in m[0] else [int(x) for x in m.groups() if x]
        for k in r: cited.setdefault('NC-GYM-CARD-RULES-OPEN-%03d'%k,set()).add(p)
s=new[D+'/rules/account-openings-design.md']; sec=s[s.index('## 15. '):]
for m in re.finditer(r'\b(\d{3})(?: to (\d{3}))?\b',sec):
    for k in range(int(m[1]),int(m[2] or m[1])+1): cited.setdefault('NC-GYM-CARD-RULES-OPEN-%03d'%k,set()).add('design')
print('new lines no design document cites',[i for i in fresh if i not in cited])
add={p:'\n'.join(l[1:] for l in git('diff','-U0',BASE,'--',p).split('\n') if l.startswith('+') and not l.startswith('+++')) for p in new}
add.update({p:new[p] for p in new if p not in old})
miss=set()
for p,s in add.items():
    for i in re.findall(r'NC-GYM-CARD-[A-Z]+(?:-[A-Z]+)?-\d+',s):
        if i not in b: miss.add((i,p))
    for f,k in re.findall(r'(?<![A-Z-])(OPEN|AUTH|STMT|MONEY|LIFE|LIMIT|SWITCH|INV|WIRE|WORLD|OPS|TICK|SETTLE|RUN|PROOF)-(\d{2,4})\b',s):
        pre={'WORLD':'WORLD','PROOF':'PROOF','OPS':'ENGINE-OPS','TICK':'ENGINE-TICK','SETTLE':'ENGINE-SETTLE','RUN':'ENGINE-RUN'}.get(f,'RULES-'+f)
        if f'NC-GYM-CARD-{pre}-{k}' not in b and f'NC-GYM-CARD-RULES-{f}-{k}' not in b: miss.add((f+'-'+k,p))
print('cited in added text and missing',sorted(miss))
print('network names in specs files',[(p,m) for p,s in new.items() if p.endswith('-specs.md') for m in re.findall(r'(?i)mastercard|visa\b|maestro|discover\b|american express|amex',s)])
chg=[i for i in a if i in b and a[i][1]!=b[i][1]]
print('lines of the base reworded',len(chg),{p.split('/')[-1]:sum(b[i][2]==p for i in chg) for p in {b[i][2] for i in chg}},'of them [x]',sum(b[i][0]=='x' for i in chg))
if sys.argv[1:]==['bounds']:
    import difflib
    for i in chg:
        x,y=re.split(r'(\s+)',a[i][1]),re.split(r'(\s+)',b[i][1]); out=[]
        for t,i1,i2,j1,j2 in difflib.SequenceMatcher(None,x,y,autojunk=False).get_opcodes():
            if t!='equal': out.append('"%s" -> "%s"'%(''.join(x[max(0,i1-4):i2+2]).strip(),''.join(y[max(0,j1-4):j2+2]).strip()))
        print('- %s [%s]: %s'%(i.replace('NC-GYM-CARD-',''),b[i][0],'; '.join(out)))
