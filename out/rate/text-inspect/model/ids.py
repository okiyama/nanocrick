import re,subprocess,collections,glob,os
R='/home/julian/Projects/nanocrick-rate-text'
def show(rev,path):
    r=subprocess.run(['git','-C',R,'show',f'{rev}:{path}'],capture_output=True,text=True); return r.stdout if r.returncode==0 else ''
def specs(rev):
    fs=subprocess.run(['git','-C',R,'ls-tree','-r','--name-only',rev,'docs/intent/gym/card-year'],capture_output=True,text=True).stdout.split()
    out={}; dup=[]
    for f in fs:
        if not f.endswith('-specs.md'): continue
        for l in show(rev,f).splitlines():
            m=re.match(r'- \[(.)\] \*\*(NC-GYM-CARD-[A-Z]+(?:-[A-Z]+)?-\d+)\*\*',l)
            if m:
                if m[2] in out: dup.append(m[2])
                out[m[2]]=(m[1],l,f)
    return out,dup
b,d1=specs('0b46ff5a'); h,d2=specs('57f830b2')
print('base',len(b),'head',len(h),'dups',d1,d2,'lost',set(b)-set(h))
new=[i for i in h if i not in b]; print('new',len(new),'not open',[i for i in new if h[i][0]!=' ']); print(collections.Counter(re.sub(r'-\d+$','',i) for i in new))
ch=[i for i in b if i in h and b[i][1]!=h[i][1]]; print('changed',len(ch),'marker changed',[i for i in ch if b[i][0]!=h[i][0]], collections.Counter(b[i][0] for i in ch))
page=open('/home/julian/Projects/nanocrick-notes/out/rate/text/FOR-INSPECTOR.md').read(); listed=set('NC-GYM-CARD-'+x for x in re.findall(r'^\| ((?:RULES|ENGINE|WORLD|PROOF)-[A-Z-]*\d+) \|',page,re.M)); print('listed',len(listed),'diff',listed^set(ch))
# one shall each, cited ids exist
allids=set(h); 
for i in new:
    t=h[i][1]
    if t.count(' shall ')!=1: print('shall',t.count(' shall '),i)
    for c in re.findall(r'(?:NC-GYM-CARD-)?((?:RULES-)?(?:OFFER|INTEREST|LIFE|LIMIT|SWITCH|WIRE|INV|STMT|SETTLE|PAY|WORLD|ENGINE-[A-Z]+|PROOF)-\d{2,4})',t):
        if not any(a.endswith('-'+c) for a in allids): print('cites unknown',i,c)
docs=''.join(show('57f830b2',f) for f in subprocess.run(['git','-C',R,'ls-tree','-r','--name-only','57f830b2','docs/intent/gym/card-year'],capture_output=True,text=True).stdout.split() if f.endswith('design.md'))
print('new ids that no design cites',[i for i in new if i not in docs and i.replace('NC-GYM-CARD-RULES-','') not in docs][:20], len([i for i in new if i not in docs]))
print('networks', [ (f) for f in subprocess.run(['git','-C',R,'grep','-ilE','visa|mastercard|amex|american express|discover card','57f830b2','--','docs/intent/gym/card-year/*specs.md'],capture_output=True,text=True).stdout.split()])
# x lines widened
for i in ch:
    if b[i][0]=='x' and 'RV' in h[i][1]: pass
print('x lines widened to RV:',sum(b[i][0]=='x' and 'RV`' in h[i][1] for i in ch))
