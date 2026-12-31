"""The inspector's 23 plants in documents, one at a time, on copies under my scratch folder; noticed by changes_values.py?"""
import re, subprocess, sys, os, shutil
W='/home/julian/Projects/nanocrick-changes-text'; S='/tmp/claude-1000/s/932045526554/scratchpad/changes-jm4s/replay'
src=open('/home/julian/Projects/nanocrick-notes/out/account-changes/text-inspect/model/plants.py').read()
ns={'P':'','T':''}
exec(src[src.index("P=T+'/plant'; ")+len("P=T+'/plant'; "):src.index('def sh(')],ns)
shutil.rmtree(S,ignore_errors=True); shutil.copytree(W+'/docs/intent/gym/card-year',S+'/docs')
n=0
for name,edits in ns['W']:
    if name[0]=='m': continue
    keep={}
    try:
        for f,a,b in edits:
            p=S+'/docs/'+f.split('card-year/',1)[1]; t=open(p,encoding='utf-8').read(); keep[p]=t
            if t.count(a)!=1:                                  # text reworded since: the same change on today's words
                a,b={'d01':(a,b),'d04':('| 1026.9(c)(2)(vi), (g)(4) | When','| 1026.9(c)(2)(iv), (g)(4) | When'),'d06':(a,b)}.get(name[:3],(a,b))
            assert t.count(a)==1,(name,t.count(a))
            open(p,'w',encoding='utf-8').write(t.replace(a,b))
        q=subprocess.run(['nice','-n','15','python3','-B',W+'/gym/card-year/third-model/account-changes/changes_values.py',S+'/docs'],capture_output=True,text=True)
        hit=[l for l in q.stdout.splitlines() if not l.endswith(': right')]; n+=bool(hit)
        print(name[:60],'|',hit[0][:130] if hit else 'NOTHING',q.stderr[-200:])
    finally:
        for p,t in keep.items(): open(p,'w',encoding='utf-8').write(t)
print(n)
