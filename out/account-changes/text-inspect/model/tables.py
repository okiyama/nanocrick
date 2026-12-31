# proof-design 18.7: does the named example break under each mutant?  18.4: does my own checker name the wanted invariant on each planted image?
import sys,re,collections; sys.dont_write_bytecode=True
T='/tmp/claude-1000/s/932045526554/scratchpad/insp24.D0Rw'; sys.path.insert(0,T+'/author/gym/card-year/third-model/account-changes')
import changes_check as cc, changes_examples as ex
pd=open('/home/julian/Projects/nanocrick-changes-text/docs/intent/gym/card-year/proof/proof-design.md',encoding='utf-8').read()
s=pd[pd.index('### 18.7'):]; s=s[:s.index('\n### ',5) if '\n### ' in s[5:] else None]
rows=re.findall(r'^\| ([^|]+) \| ([^|]+) \|$',s,re.M); names={w[0].lower():w for w in cc.W}
secs={x.split(':')[0]:x for x in ex.sections()}; ok=0; un=[]
for rule,caught in rows[1:]:
    if set(rule)<=set('- '): continue
    w=names.get(rule.strip().lower()); case=re.findall(r'\b[NOLRX]\d+\b',caught)
    if not w: un.append((rule,caught)); continue
    mod=cc.plant(w[1:]); r=[bool(ex.example(secs[c],lambda d:cc.new_b(d,mod))[1]) for c in case]
    ok+=all(r) and bool(r)
    if not all(r) or not r: print('NOT CAUGHT',rule,case,r)
print(len(rows)-1,'rows',ok,'mutants break the named example; not a misreading of the author:',un)
print('misreadings without a row:',[w[0] for w in cc.W if w[0].lower() not in {r[0].strip().lower() for r in rows}])
for k in [m for m in list(sys.modules) if m.startswith('changes_')]: pass
