import re,glob
n=0
for p in glob.glob('docs/**/*.md',recursive=True):
    s=open(p,encoding='utf-8').read()
    if '<<<<<<< ' not in s: continue
    s,k=re.subn(r'^<<<<<<< [^\n]*\n(.*?)^\|\|\|\|\|\|\| [^\n]*\n.*?^=======\n.*?^>>>>>>> [^\n]*\n',lambda m:m[1],s,flags=re.M|re.S); n+=k
    open(p,'w',encoding='utf-8').write(s)
print(n)
