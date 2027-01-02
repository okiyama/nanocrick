"""The seeds of rdense.py that are wrong, with the refunds of one day played by their stamp: rstamp.py FIRST N"""
import rdense,cured,joined_a,sys
M=cured.make(*cured.STAMPS); first,n=map(int,sys.argv[1:3]); before=[];after=[]
for s in range(first,first+n):
    rows=rdense.draw(s); w=rdense.judge(rows)
    if w[0]=='wrong': before.append(s)
    keep=joined_a.Model; joined_a.Model=M
    try: w2=rdense.judge(rows)
    finally: joined_a.Model=keep
    if w2[0]=='wrong': after.append((s,w2[1]))
print('wrong as built',len(before),'wrong by stamp',len(after),after[:30],'cured',[s for s in before if s not in [x for x,_ in after]][:20])
