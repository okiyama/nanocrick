import sys,re
s=open(sys.argv[1],encoding='utf-8').read(); want=set(map(int,sys.argv[2].split(',')))
for i,m in enumerate(re.finditer(r'<<<<<<<[^\n]*\n(.*?)\|\|\|\|\|\|\|[^\n]*\n(.*?)=======\n(.*?)>>>>>>>[^\n]*\n',s,re.S)):
    if i in want: print('#%d LINE\n%s\n#%d NEW\n%s'%(i,m[1],i,m[3]))
