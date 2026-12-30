import subprocess,re,collections
G='/home/julian/Projects/nanocrick'; P='docs/intent/gym/card-year/'
H={'fop':'8834ce61','v6':'792f11d5','v7':'8836746e','v8':'0b46ff5a','v9':'cc/v9-text','base':'11759274','old':'c73a4fde'}
def git(*a): r=subprocess.run(['git','-C',G,*a],capture_output=True,text=True); return r.stdout if r.returncode==0 else ''
for k,h in H.items(): print(k,git('log','-1','--format=%h %s',h).strip())
def specs(h):
    d={}
    for f in git('ls-tree','-r','--name-only',h,P).split():
        if f.endswith('-specs.md'):
            for m,i,b in re.findall(r'^- \[(.)\] \*\*NC-GYM-CARD-([A-Z]+(?:-[A-Z]+)*-\d+)\*\* — (.*)$',git('show',f'{h}:{f}'),re.M): d[i]=b
    return d
S={k:specs(h) for k,h in H.items()}
base=S['base']; old=S['old']
new={'fop':{i for i in S['fop'] if i not in S['base']},'v6':{i for i in S['v6'] if i not in S['base']}}
for k in('v7','v8','v9'): new[k]={i for i in S[k] if i not in S['old']}
def rng(s):
    g=collections.defaultdict(list)
    for i in s: a,b=i.rsplit('-',1); g[a].append(int(b))
    o=[]
    for a,l in sorted(g.items()):
        l.sort(); st=pv=l[0]; r=[]
        for x in l[1:]+[None]:
            if x!=(pv+1 if pv is not None else None): r.append(f'{st:03}' if st==pv else f'{st:03}-{pv:03}'); st=x
            pv=x
        o.append(a+' '+','.join(r))
    return '; '.join(o)
for k,s in new.items(): print('\nNEW',k,len(s),rng(s))
for k in('v6','v7','v8','v9'):
    c=new['fop']&{i for i in S[k]}; print('\nCOLLIDE fop with',k,len(c),rng(c) if c else '')
# same lines changed
cb={i for i in base if S['fop'].get(i)!=base[i]}
for k,b in(('v6',base),('v7',old),('v8',old),('v9',old)):
    ck={i for i in b if S[k].get(i)!=b[i]}; print('\nlines changed by both fop and',k,len(cb&ck),rng(cb&ck) if cb&ck else '')
    print('  highest numbers of',k,{p:max(int(i.rsplit('-',1)[1]) for i in S[k] if i.rsplit('-',1)[0]==p) for p in {i.rsplit('-',1)[0] for i in S[k]}})
