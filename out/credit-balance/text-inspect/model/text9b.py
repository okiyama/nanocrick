"""Own errors in the TEXT, judged by the author's prose check and example check in one process."""
import sys, re, io, contextlib
S='/tmp/claude-1000/s/932045526554/scratchpad/v9insp.q87z'; sys.path[:0]=[S+'/plant',S+'/wtp/gym/card-year/third-model/refunds']
import text9 as T, refunds_prose as P, refunds_examples as ex, refunds_check as ck
MOD={'rules/refunds-examples.md':'EXAMPLES','rules/refunds-design.md':'DESIGN','decisions/refunds.md':'DECISION','rules/refunds-interest-examples.md':'INTEREST','proof/proof-design.md':'PROOF9'}
def found():
    secs=['## '+s for s in re.split(r'^## ',P.EXAMPLES,flags=re.M)[1:]]
    return {k:v for k,v in {'equations':[e for t in (P.EXAMPLES,P.DESIGN,P.DECISION,P.INTEREST) for e in P.equations(t)],'numbers':[(s[3:8],P.loose(s)) for s in secs if P.loose(s)],
      'wrong programs':P.wrong_programs(P.DESIGN),'mutants':P.mutants(P.PROOF9),'images':P.images(P.PROOF9),'names':P.names(P.DESIGN,P.EXAMPLES,P.DECISION,P.INTEREST,P.PROOF9)}.items() if v}
assert not found()
for f,o,n,k,w in T.C:
    if not w: continue
    try: t=T.swap(f,o,n,k)
    except ValueError: print('NOT FOUND |',w,flush=True); continue
    if f not in MOD: print('NOT NOTICED (no script reads the file\'s sentences) |',w,flush=True); continue
    name=MOD[f]; keep=getattr(P,name)
    setattr(P,name,t[t.index('## 18. Rules Version 9'):] if name=='PROOF9' else t)
    r=found()
    if name=='EXAMPLES':
        for sec in re.split(r'^## ',t,flags=re.M)[1:]:
            if sec not in keep:
                e=ex.example(sec,ck.new_a)[1]
                if e: r['examples']=str(e)[:80]
    setattr(P,name,keep)
    print(('noticed: '+'; '.join(f'{a} {str(b)[:60]}' for a,b in r.items())) if r else 'NOT NOTICED','|',w,flush=True)
