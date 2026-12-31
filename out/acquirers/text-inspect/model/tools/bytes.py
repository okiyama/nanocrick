"""Every sentence of the other text branches about payload bytes 36..38 or byte 2 of REFUND that their base does not have."""
import re,subprocess
R='/home/julian/Projects/nanocrick'
sh=lambda *a: subprocess.run(['git','-C',R,*a],capture_output=True,text=True).stdout
T='docs/intent/gym/card-year'
def docs(b): return {f:sh('show',f'{b}:{f}') for f in sh('ls-tree','-r','--name-only',b,T).split() if f.endswith('.md')}
B={l for s in docs('c9e66137').values() for l in s.split('\n')}
for b in [x.strip(' *+') for x in sh('branch','--list','cc/*-text').split('\n') if x.strip()]:
    if b=='cc/acq-text': continue
    out=[]
    for f,s in docs(b).items():
        head=''
        for n,l in enumerate(s.split('\n'),1):
            if l.startswith('#'): head=l
            if l in B: continue
            # layout rows: a leading offset cell; REFUND byte 2; payload ranges that touch 36..38
            m=re.match(r'\| *`?(\d+)(?:(?:\.\.|–|-| to )(\d+))?`? *\|',l)
            rng=[(int(x),int(y)) for x,y in re.findall(r'(?<![\d.])(\d{1,3})(?: to |\.\.=?|–)(\d{1,3})(?!\d)',l)]
            hit=('payload' in l.lower() or 'record byte' in l.lower()) and (any(x<=37 and y>=36 and y<=64 for x,y in rng) or any(x<=101 and y>=100 and y<=128 for x,y in rng) or re.search(r'bytes? (36|37|100|101)\b',l))
            hit2=m and re.search(r'payload|record',head,re.I) and int(m[1])<=37 and int(m[2] or m[1])>=36
            hit3=re.search(r'refund',(l+head+f),re.I) and (re.search(r'\bbyte `?2`?\b',l) or (m and int(m[1])<=2 and 2<=int(m[2] or m[1])<=8 and 'layout' in (head+f).lower()))
            if hit or hit2 or hit3: out.append(f"{f.split('card-year/')[-1]}:{n} [{head[:45]}] {l[:300]}")
    print('##',b,len(out)); print('\n'.join('   '+o for o in out[:14]))
