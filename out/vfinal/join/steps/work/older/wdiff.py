import re,difflib,sys
t=open(sys.argv[1]).read(); left=t[t.index('## Left'):t.index('## Settled')]
tok=lambda s: re.findall(r'\w+|\s+|[^\w\s]',s)
def wd(a,b):
    A,B=tok(a),tok(b); o=[]
    for op,i,j,k,l in difflib.SequenceMatcher(None,A,B,False).get_opcodes():
        if op=='equal':
            s=''.join(A[i:j]); o.append(s if len(s)<90 else s[:40]+' ~ '+s[-40:])
        else: o.append('[-'+''.join(A[i:j])+'-]{+'+''.join(B[k:l])+'+}')
    return ''.join(o)
for n,sec in enumerate(left.split('\n### ')[1:],1):
    h,body=sec.split('\n',1); m=re.match(r'- base: (.*?)\n- line: (.*?)\n- new: (.*)',body,re.S)
    if not m: print(n,h,body[:1500]); continue
    b,l,w=m.groups()
    print(f'### {n} {h}\n  L: {wd(b,l)}\n  N: {wd(b,w.rstrip())}')
