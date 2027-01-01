import re,sys,subprocess
R=re.compile(r'<<<<<<< [^\n]*\n(.*?)\|\|\|\|\|\|\| [^\n]*\n(.*?)=======\n(.*?)>>>>>>> [^\n]*\n',re.S)
f=sys.argv[1]; want=set(map(int,sys.argv[2].split(','))) if len(sys.argv)>2 else None
s=open(f,encoding='utf-8').read()
for n,m in enumerate(R.finditer(s)):
    if want and n not in want: continue
    print('#### %d at line %d'%(n,s[:m.start()].count('\n')+1))
    for k,x in zip(('LINE','BASE','V11 '),m.groups()): print('--',k); print(x,end='')
