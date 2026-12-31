import re,subprocess,collections
R='/home/julian/Projects/nanocrick-rate-text'
g=lambda *a: subprocess.run(['git','-C',R,*a],capture_output=True,text=True).stdout
def specs(rev):
    out={}
    for f in g('ls-tree','-r','--name-only',rev,'docs/intent/gym/card-year').split():
        if f.endswith('-specs.md'):
            for l in g('show',f'{rev}:{f}').splitlines():
                m=re.match(r'- \[(.)\] \*\*(NC-GYM-CARD-[A-Z]+(?:-[A-Z]+)?-\d+)\*\*',l)
                if m: out[m[2]]=l
    return out
b,h=specs('0b46ff5a'),specs('57f830b2'); new={i for i in h if i not in b}
rg=lambda ids: '; '.join(f'{p[12:]} '+', '.join(f'{a}-{z}' if a!=z else str(a) for a,z in runs(sorted(int(i.rsplit("-",1)[1]) for i in ids if i.rsplit("-",1)[0]==p))) for p in sorted({i.rsplit('-',1)[0] for i in ids}))
def runs(n):
    r=[]
    for x in n:
        if r and r[-1][1]==x-1: r[-1][1]=x
        else: r.append([x,x])
    return r
brs=[x.strip().lstrip('*+ ') for x in g('branch','-a','--list','cc/v6*','cc/v9*','cc/fop*','cc/v1*','cc/op*','cc/state*','cc/v7*','cc/v8*').splitlines()]
print(brs); moved=set()
for br in ['cc/v6-text','cc/v9-text','cc/fop-text','cc/v11-text','cc/v12-text','cc/v13-text','cc/v14-text','cc/statement-text','cc/openings-text']:
    if not g('rev-parse','--verify','-q',br): print(br,'not there'); continue
    s=specs(br); c={i for i in new if i in s}; moved|=c
    print(br,g('rev-parse','--short',br).strip(),'base of ours is ancestor:',subprocess.run(['git','-C',R,'merge-base','--is-ancestor','0b46ff5a',br]).returncode==0,'| of',len(new),'new ids taken:',len(c),'|',rg(c))
    print('    lines of the base that both changed:',sum(i in s and i in b and s[i]!=b[i] and h[i]!=b[i] for i in h))
print('ids that must move',len(moved),rg(moved)); print('do not collide',len(new-moved),rg(new-moved))
for br in ['cc/v6-text','cc/v9-text','cc/fop-text','cc/v11-text','cc/v12-text','cc/v13-text','cc/v14-text','cc/statement-text','cc/openings-text']:
    t=g('grep','-hnE',r'W2[4-9]|HR-A[0-9]|\bVA[0-9]|concern.*(19|20)\b|\b7[3-9]\b.*mutation|category_code. (9|1[0-9])\b',br,'--','docs/intent/gym/card-year')
    print(br,collections.Counter(re.findall(r'\bW2[4-9]\b|\bHR-A\d+\b|\bVA\d\b',t)).most_common(12))
