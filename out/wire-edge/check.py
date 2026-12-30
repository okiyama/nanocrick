import re,sys,glob
sys.path.insert(0,sys.argv[1]+'/tool'); import tree
D,W=sys.argv[1:3]; R=W+'/docs/intent/gym/card-year/rules/'
rules=open(R+'rules-design.md').read(); mid=open(R+'mid-year-rule-design.md').read()
m=open(R+'wire-edge-mapping.md').read(); bad=0
def need(ok,what):
    global bad
    if not ok: bad+=1; print('MISSING',what)
def sec(t,a,b): i=t.index(a); return t[i:t.index(b,i+len(a))]
# 1 kinds: heading; payload fields and primary_value: a row in the section of the kind
s32=sec(rules,'### 3.2','### 3.3'); kinds=re.findall(r'^\| (\d) \| `(\w+)`',s32,re.M)
src=open(W+'/gym/card-year/src/wire/record.rs').read()
for n in set(re.findall(r'=> "([A-Z_]+)"',src)): need(n in dict((b,a) for a,b in kinds),'kind only in code '+n)
print('kinds',kinds)
leg=re.findall(r'^\| \d+ \| u\d+ \| `(\w+)`',sec(s32,'**Payload of `AUTH_DECIDE`','**Payload of `PAYMENT`'),re.M)
pay=re.findall(r'^\| \d+ \| u\d+ \| `(\w+)`',s32[s32.index('**Payload of `PAYMENT`'):],re.M)
F={'ACCOUNT_OPEN':['cycle_day'],'AUTH_DECIDE':leg,'AUTH_RECORD':leg,'CLEARING':leg,'PAYMENT':pay,'LIMIT_SET':[]}
heads=re.split(r'^(?=###? )',m,flags=re.M)
def section(k): return next((h for h in heads if h.startswith('### ') and '`'+k+'`' in h.split('\n')[0]),'')
def rows(t): return [l.split('|')[1] for l in t.split('\n') if l.startswith('| ')]
print('payload',F)
for _,k in kinds:
    r=' '.join(rows(section(k)))
    for f in ['sequence_id','timestamp_ns','primary_value']+F[k]: need('`'+f+'`' in r,k+' '+f)
for k in ['TICK','CHECKPOINT','END_OF_STREAM']:
    r=' '.join(rows(section(k)))
    for f in ['sequence_id','timestamp_ns']: need('`'+f+'`' in r,k+' '+f)
env=re.findall(r'^\| \d+ \| [\w ×]+ \| `(\w+)`',sec(rules,'### 3.1','### 3.2'),re.M)
common=' '.join(rows(next(h for h in heads if h.startswith('## 3.'))))
for f in env:
    if f not in('sequence_id','timestamp_ns','primary_value','payload'): need('`'+f+'`' in common,'envelope '+f)
print('envelope',env)
codes=dict(re.findall(r'\| (\d+) `(\w+)` \|',sec(rules,'### 5.3','### 5.4'))); codes['15']='UNLOGGED'
r=' '.join(rows(next(h for h in heads if h.startswith('### 4.3'))))
for c,n in codes.items(): need(f'{c} `{n}`' in r,'code '+n)
print('codes',codes)
# 2 names in the rows: P in moov's table, M in the manual, ATICA paths in the copy
man=open('/home/julian/Projects/mc-tpr-2026-06-09.txt').read()
moov=set(re.findall(r'^\t\t(\d+): field',open(D+'/moov/m/specs/spec87ascii.go').read(),re.M))
T={}
for f in glob.glob(D+'/crate/u/*/src/generated/cain/*_0[45].rs'): 
    x=tree.load(f); T[f[-18:-3]]=x
def ok(path,types):
    b=tree.base(dict((n,t) for n,t,_ in types['Document'][1])[types['Document'][1][0][0]])[0]
    for p in path.split('/'):
        d=dict((n,t) for n,t,_ in types[b][1]) if b in types and types[b][0]=='struct' else {}
        if p not in d: return False
        b=tree.base(d[p])[0]
    return True
n=0
for l in m.split('\n'):
    c=[x.strip() for x in l.split('|')]
    if len(c)>5 and l.startswith('| '):
        for d in re.findall(r'DE (\d+)',c[2]):
            g=c[3]; n+=1
            if 'P' in g and d not in moov: print('not in moov',d,c[1])
            if 'M' in g and not re.search(r'\bDE ?%s\b'%d,man): print('not in manual',d,c[1])
        if c[3]=='—' and 'DE ' in c[2]: print('ungraded',c[1])
paths=set(re.findall(r'`((?:Hdr|TxId|TxAmts|TxChrtcs|Card|AcctFr|Accptr|Cntxt|Issr|Acqrr|Sndr|Rcvr|Termnl|PrcgRslt|Rcncltn)/\w+)`',m))|{'Tkn','AcctBal','AddtlAmt','AddtlFee','SctyTrlr','OrgnlDataElmts','ICCRltdData','Vrfctn'}
for p in sorted(paths):
    w=[k for k in T if ok(p,T[k])]
    miss=[x for x in('cain_001_001_05','cain_002_001_05','cain_003_001_05','cain_005_001_05') if x not in w]
    if miss: print('path',p,'absent in',miss)
need(ok('DsptData',T['cain_003_001_05']),'DsptData')
print('DE cells',n,'paths',len(paths),'missing',bad)
for a in re.findall(r'\b(0[1-4]\d0|1240|1442)\b',m): 
    if not re.search(r'\b%s\b'%a,man): print('type not in manual',a)
# 3 carriers (§9.1): every field of the envelope and of a kind has a carrier in each format, or the companion file
s91=sec(m,'### 9.1','### 9.2'); car={}
for l in s91.split('\n'):
    c=[x.strip() for x in l.split('|')]
    if l.startswith('| `') and len(c)==6:
        for f in re.findall(r'`(\w+)`',c[1]): car[f]=c[2:5]
def carried(x): return bool(re.search(r'DE \d|`\w+/\w+`|computed|constant|zero|companion|message type|the message',x))
for _,k in kinds:
    msg=k in('AUTH_DECIDE','AUTH_RECORD','CLEARING')
    for f in [e for e in env if e!='payload']+F[k]:
        c=car.get(f); need(c and all(carried(x) for x in (c[:2] if msg else c[2:])),f'carrier {k} {f}')
for f,c in car.items():       # a field without an element in §4 may not claim one, and must say it is computed
    row=[l for l in section('CLEARING').split('\n') if l.startswith(f'| `{f}` | none')]
    if row: need('computed' in c[0],'no element, not computed: '+f)
# a 1240 row graded by the 1987 table alone must say so
for l in section('CLEARING').split('\n'):
    c=[x.strip() for x in l.split('|')]
    if len(c)>5 and re.match(r'DE \d',c[2]): need('M' in c[3] or '1987 only' in c[3],'1240 row on P alone '+c[1])
# 4 the grades of the registry: none pointed at by position, each grade in use defined
reg=open(W+'/docs/intent/gym/card-year/card-year-design.md').read(); g=next(l for l in reg.split('\n') if l.startswith('**Grades.**'))
need(not re.search(r'\b(last|first|former|latter|above|following)\b[^.]*\bgrades?\b',g),'a grade named by position')
names=[x.lower() for x in re.findall(r'\*([^*]+)\*:',g)]
for x in re.findall(r'graded \*([^*]+)\* or \*([^*]+)\*',g): 
    for y in x: need(y.lower() in names,'grade not defined '+y)
for l in sec(reg,'### 8.1','### 8.2').split('\n'):
    c=[x.strip() for x in l.split('|')]
    if len(c)>7 and (c[1].isdigit() or c[1]=='—'): need(any(c[5].lower().startswith(n.split(',')[0]) for n in names),'registry grade '+c[5][:40])
print('carriers',len(car),'grades',names,'missing in all',bad)
