import re,sys
R=re.compile(r'<<<<<<< [^\n]*\n(.*?)\|\|\|\|\|\|\| [^\n]*\n(.*?)=======\n(.*?)>>>>>>> [^\n]*\n',re.S)
s=open(sys.argv[1]).read(); want=[int(x) for x in sys.argv[3:]]; L=int(sys.argv[2])
for n,m in enumerate(R.finditer(s)):
    if n in want: print('== %d OURS\n%s'%(n,'\n'.join(l if len(l)<=L else l[:L//2]+' ... '+l[-L//2:] for l in m[1].split('\n'))))
