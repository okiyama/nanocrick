import re,sys,glob,difflib
R=re.compile(r'<<<<<<< [^\n]*\n(.*?)\|\|\|\|\|\|\| [^\n]*\n(.*?)=======\n(.*?)>>>>>>> [^\n]*\n',re.S)
for f in sys.argv[1:]:
    s=open(f).read()
    for n,m in enumerate(R.finditer(s)):
        o,b,t=m.groups()
        print('=====',f.split('/')[-1],n); 
        if 'specs' in f and len(o)<1500:
            print('O:',o); print('T:',t); continue
        print('O:',o)
        # theirs vs base
        a=b.split(' ');c=t.split(' ')
        for op,i,j,k,l in difflib.SequenceMatcher(None,a,c,autojunk=False).get_opcodes():
            if op!='equal': print('  T:',op,'...',' '.join(a[max(0,i-4):i]),'[[',' '.join(a[i:j]),']] -> [[',' '.join(c[k:l]),']]')
