import subprocess,re
B='docs/intent/gym/card-year/'; g=lambda r,f: subprocess.run(['git','-C','/home/julian/Projects/nanocrick','show',f'{r}:{B}{f}'],capture_output=True,text=True).stdout
F=('rules/rules-specs.md','engine/engine-specs.md','world/world-specs.md','proof/proof-specs.md')
ids=lambda r:{i for f in F for i in re.findall(r'^- \[.\] \*\*(NC-GYM-CARD-[A-Z-]*?-?\d+)\*\*',g(r,f),re.M)}
base=ids('8836746e'); mine=ids('752a3bb9')-base; txt={r:{f:g(r,f) for f in ('world/world-design.md','world/world-specs.md','proof/proof-design.md','engine/engine-design.md','rules/rules-design.md')} for r in ('8836746e','752a3bb9')}
def facts(r):
    w=g(r,'world/world-design.md'); e=g(r,'engine/engine-design.md'); p=g(r,'proof/proof-design.md')
    return dict(kinds=set(re.findall(r'^\| (\d+) \| `[a-z_]+` \|',w,re.M)), W=set(re.findall(r'^\| (W\d+) \|',w,re.M)), concerns=set(re.findall(r'^\| (\d+) \| [^`|]',w,re.M)),
      we=set(re.findall(r'^## (\d+)\. ',w,re.M)),en=set(re.findall(r'^## (\d+)\. ',e,re.M)),pr=set(re.findall(r'^## (\d+)\. ',p,re.M)), heads=[x for t in (e,w,p) for x in re.findall(r'^## (\d+\. Rules Version[^\n]*|\d+\. [^\n]*[Vv]ersion[^\n]*)',t,re.M)])
b=facts('8836746e'); m=facts('752a3bb9'); print('mine',len(mine),{k:(sorted(m[k]-b[k]) if k!='heads' else m[k]) for k in m})
for r in 'v6 v8 v9 fop v11 v12 v13 rate standin2 statement year-change'.split():
    R=f'cc/{r}-text'; i=ids(R)-base; f=facts(R); c=mine&i
    import collections
    print(r,'same ids',len(c),dict(collections.Counter(x.rsplit('-',1)[0][13:] for x in c)),{k:sorted((m[k]-b[k])&(f[k]-b[k])) for k in m if k!='heads'}, 'LEDGER 28..32:', sorted(set(re.findall(r'LEDGER[^\n|]{0,40}?(?:28|30)[^\n|]{0,40}',g(R,'rules/rules-design.md'))))[:3])
