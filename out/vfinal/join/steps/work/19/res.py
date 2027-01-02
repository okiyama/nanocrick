"""Step 19: the conflicts of the merge.  Ours everywhere, then what version 19 adds.  usage: res.py CLONE (a merge with diff3 markers)"""
import re,sys,subprocess,glob
W=sys.argv[1]+'/'
H=re.compile(r'<<<<<<< [^\n]*\n(.*?)\|\|\|\|\|\|\| [^\n]*\n(.*?)=======\n(.*?)>>>>>>> [^\n]*\n',re.S)
for f in subprocess.run(['git','-C',W,'diff','--name-only','--diff-filter=U'],capture_output=True,text=True,check=True).stdout.split():
    t=open(W+f,encoding='utf-8').read(); t=H.sub(lambda m:m[1],t); assert '<<<<<<<' not in t and '>>>>>>>' not in t,f
    open(W+f,'w',encoding='utf-8').write(t)
