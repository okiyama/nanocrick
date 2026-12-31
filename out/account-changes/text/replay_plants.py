"""The inspector's 23 plants in documents, one at a time, on copies under my scratch folder; noticed by changes_values.py?"""
import re, subprocess, sys, os, shutil
W='/home/julian/Projects/nanocrick-changes-text'; S='/tmp/claude-1000/s/932045526554/scratchpad/changes-jm4s/replay'
src=open('/home/julian/Projects/nanocrick-notes/out/account-changes/text-inspect/model/plants.py').read()
ns={'P':'','T':''}
exec(src[src.index("P=T+'/plant'; ")+len("P=T+'/plant'; "):src.index('def sh(')],ns)
shutil.rmtree(S,ignore_errors=True); shutil.copytree(W+'/docs/intent/gym/card-year',S+'/docs')
R='docs/intent/gym/card-year/'; DS=R+'rules/account-changes-design.md'
NEW=[('n1 PROOF-1421: state 2',[(R+'proof/proof-specs.md',"there shall be at the last barrier a change with `state` 3.","there shall be at the last barrier a change with `state` 2.")]),
('n2 OPS-095: 16..60',[(R+'engine/engine-specs.md',"no operator shall write a byte in `16..64` of a CHANGE slot","no operator shall write a byte in `16..60` of a CHANGE slot")]),
('n3 mid-year paragraph: LIMIT-023',[(R+'rules/mid-year-rule-specs.md',"with `CHANGE-043` in the place of `LIMIT-024`","with `CHANGE-043` in the place of `LIMIT-023`")]),
('n4 WORLD-616: numbered from 1',[(R+'world/world-specs.md',"number the changes of an account from 0 in","number the changes of an account from 1 in")]),
('n5 successor: 12.1, L24 pays 50,000',[(DS,"a new hold of 60,000 | 10,000 | 0 | L24","a new hold of 60,000 | 10,000 | 50,000 | L24")]),
('p1 12.1, the extension: 40,000 for 50,000',[(DS,"and 50,000 would be paid","and 40,000 would be paid")]),
('p2 decision, two cuts: 40,000 for 50,000',[(R+'decisions/account-changes.md',"pays 50,000, as before the second cut","pays 40,000, as before the second cut")]),
('p3 PROOF-1391: 63 streams',[(R+'proof/proof-specs.md',"other than 69 changes","other than 63 changes")]),
('p4 CHANGE-068: next_request for kind 2',[(R+'rules/account-changes-specs.md',"when a settlement step applies a change of kind 1, the card year shall set its `CHANGE.next_request`","when a settlement step applies a change of kind 2, the card year shall set its `CHANGE.next_request`")]),
('p5 RUN-240: 60..64 reserved',[(R+'engine/engine-specs.md',"`49..52` and `62..64`","`49..52` and `60..64`")])]
n=0
for name,edits in ns['W']+NEW:
    if name[:3]=='d06': edits=[(DS,'| 30,000 | 5,000 | L21 |','| 20,000 | 5,000 | L21 |')]   # its sentence is the table of 12.1 now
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
