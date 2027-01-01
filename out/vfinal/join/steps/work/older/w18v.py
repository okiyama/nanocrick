import re,sys,difflib
R=re.compile(r'<<<<<<< [^\n]*\n(.*?)\|\|\|\|\|\|\| [^\n]*\n(.*?)=======\n(.*?)>>>>>>> [^\n]*\n',re.S)
f=sys.argv[1]; lim=int(sys.argv[2])
VL=re.compile(r'[\d, ]*(?:and|or|to|nor)? ?\d*')
s=open(f).read()
for n,m in enumerate(R.finditer(s)):
    o,b,t=m.groups(); A,C=b.split(' '),t.split(' '); ch=[]
    for op,i,j,k,l in difflib.SequenceMatcher(None,A,C,autojunk=False).get_opcodes():
        if op!='equal':
            x,y=' '.join(A[i:j]),' '.join(C[k:l])
            if re.sub(r'[\d,\s|]|and|or|to','',x)==re.sub(r'[\d,\s|]|and|or|to','',y) : ch.append('L'); continue
            ch.append('..%s [[%s]] -> [[%s]]'%(' '.join(A[max(0,i-4):i]),x[:lim],y[:lim]))
    print('== %d o%d b%d t%d |'%(n,len(o),len(b),len(t)),'\n   '.join(ch).replace('\n','⏎'))
