"""Ids and bytes on the other text branches against version 19's."""
import re,subprocess
R='/home/julian/Projects/nanocrick'
sh=lambda *a: subprocess.run(['git','-C',R,*a],capture_output=True,text=True).stdout
T='docs/intent/gym/card-year'
IDS=re.compile(r'^- \[[ xD]\] \*\*(NC-GYM-CARD-[A-Z-]+-\d+)\*\*',re.M)
def files(b): return [f for f in sh('ls-tree','-r','--name-only',b,T).split() if f.endswith('.md')]
def ids(b): return {i for f in files(b) if f.endswith('specs.md') for i in IDS.findall(sh('show',f'{b}:{f}'))}
base=ids('c9e66137'); new=ids('1b5f84ab')-base
print('new',len(new))
def span(s):
    d={}
    for i in s:
        p,n=i.rsplit('-',1); d.setdefault(p.replace('NC-GYM-CARD-',''),[]).append(int(n))
    return {p:(min(v),max(v),len(v)) for p,v in sorted(d.items())}
print(span(new))
BASE={l for f in files('c9e66137') for l in sh('show',f'c9e66137:{f}').split('\n')}
bs=[b.strip(' *+') for b in sh('branch','--list','cc/*-text').split('\n') if b.strip()]
for b in bs:
    if b=='cc/acq-text': continue
    mb=sh('merge-base',b,'c9e66137').strip()
    i=ids(b); own=i-ids(mb)
    print(f'{b:28}',sh('rev-parse','--short',b).strip(),'ids',len(i),'own',len(own),'shared with 19:',sorted(new&i)[:4],len(new&i),{k:v for k,v in span(own-base).items() if k in ('ENGINE-OPS','ENGINE-RUN','ENGINE-TICK','PROOF','WORLD','RULES-WIRE')})
    # bytes
    for f in files(b):
        for n,l in enumerate(sh('show',f'{b}:{f}').split('\n'),1):
            if re.search(r'payload.{0,40}\b(36|37|38)\b|\b36\.\.38\b|record bytes? (100|101)\b|wrong_bank|VQ\d|HR-Q\d|ACQUIRER-0|W25\b|kinds? 8\d\b|^\| 8\d \|',l) :
                if l not in BASE: print('   ',f.split('card-year/')[-1],n,l[:230])
