"""left.py REPORT [from to]: word changes of the text in each item left, compact"""
import sys,re,difflib
s=open(sys.argv[1]).read(); a=s.index('## Left'); b=s.find('\n## ',a+5); L=s[a:b]
items=re.split(r'^### ',L,flags=re.M)[1:]
lo,hi=(int(x) for x in sys.argv[2:4]) if len(sys.argv)>2 else (0,999)
def toks(t): return re.findall(r'\S+|\n',t)
for n,it in enumerate(items):
    if not lo<=n<hi: continue
    head,body=it.split('\n',1)
    k=re.split(r'^- (base|line|new): ',body,flags=re.M)
    d=dict(zip(k[1::2],k[2::2])); base=d.get('base','').strip(); text=d.get('new','').strip()
    if not text: print(n,head,'??',sorted(d),[l[:40] for l in body.split('\n') if l.startswith('- ')][:5]); continue
    print(f'## {n} {head}')
    A,B=toks(base),toks(text); sm=difflib.SequenceMatcher(None,A,B,autojunk=False)
    for op,i1,i2,j1,j2 in sm.get_opcodes():
        if op=='equal': continue
        ctx=' '.join(A[max(0,i1-7):i1]); post=' '.join(A[i2:i2+4])
        print('   …',ctx.replace('\n','¶'),'[',' '.join(A[i1:i2])[:300].replace('\n','¶'),'→',' '.join(B[j1:j2])[:1100].replace('\n','¶'),']',post.replace('\n','¶'))
