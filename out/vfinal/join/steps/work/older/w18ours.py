import re,subprocess,sys
R=re.compile(r'<<<<<<< [^\n]*\n(.*?)\|\|\|\|\|\|\| [^\n]*\n(.*?)=======\n(.*?)>>>>>>> [^\n]*\n',re.S)
for f in sys.argv[1:]:
    s=open(f).read(); open(f,'w').write(R.sub(lambda m:m[1],s))
