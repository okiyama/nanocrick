import subprocess,re,sys,collections
W='/home/julian/Projects/nanocrick-fop-text'; P='docs/intent/gym/card-year/'
F=[x for x in subprocess.run(['git','-C',W,'ls-tree','-r','--name-only','8834ce61',P],capture_output=True,text=True).stdout.split() if x.endswith('-specs.md')]
def get(h,f):
    r=subprocess.run(['git','-C',W,'show',f'{h}:{f}'],capture_output=True,text=True); return r.stdout if r.returncode==0 else ''
L=re.compile(r'^- \[(.)\] \*\*(NC-GYM-CARD-[A-Z]+(?:-[A-Z]+)*-\d+)\*\* — (.*)$',re.M)
def load(h):
    d={}; dup=[]; n=0
    for f in F:
        t=get(h,f)
        raw=len(re.findall(r'^- \[',t,re.M)); ms=L.findall(t); n+=raw
        if raw!=len(ms): print('unparsed lines',f,raw,len(ms))
        for m,i,b in ms:
            if i in d: dup.append(i)
            d[i]=(m,b,f)
    return d,dup,n
old,_,no=load('11759274'); new,dup,nn=load('8834ce61')
print(no,nn,'dup',dup,'lost',[i for i in old if i not in new])
add=[i for i in new if i not in old]; ch=[i for i in old if i in new and old[i][:2]!=new[i][:2]]
print('new',len(add),collections.Counter(new[i][0] for i in add),'changed',len(ch),'marker changed',[i for i in ch if old[i][0]!=new[i][0]])
print('shall !=1',[i for i in add if len(re.findall(r'\bshall\b',new[i][1]))!=1])
page=open('/home/julian/Projects/nanocrick-notes/out/fop/text/FOR-INSPECTOR.md').read()
listed=set(re.findall(r'^\| ((?:RULES|ENGINE|WORLD|PROOF)(?:-[A-Z]+)?-\d+) \|',page,re.M)); mine={i.replace('NC-GYM-CARD-','') for i in ch}
print('listed',len(listed),'missing on page',mine-listed,'extra on page',listed-mine)
print('networks in specs',[ (f,m) for f in F for m in re.findall(r'(?i)\b(visa|mastercard|amex|american express|discover|unionpay|emv|m/chip)\b',get('8834ce61',f))])
# cited ids
short={i.replace('NC-GYM-CARD-',''):i for i in new}; tails=collections.defaultdict(list)
for i in new: tails['-'.join(i.split('-')[-2:])].append(i)
bad=set()
import glob
for f in subprocess.run(['git','-C',W,'diff','--name-only','11759274','8834ce61'],capture_output=True,text=True).stdout.split():
    if f.endswith('.md'):
        for c in re.findall(r'\b([A-Z]+-\d{3})\b',get('8834ce61',f)):
            if c not in tails and not c.startswith(('SHA','RFC','FIPS','CRC')): bad.add((f.split('/')[-1],c))
print('cited, not existing',sorted(bad))
wd=[i for i in add if not re.search(r'(10 or higher|is 10|version 10|versions? .*10|9 or lower|below 10|`R` below)',new[i][1])]
print('new lines naming no version',len(wd)); [print(' ',i,new[i][1][:230]) for i in wd]
