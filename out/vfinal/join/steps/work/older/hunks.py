import re,sys,difflib
R=re.compile(r'<<<<<<< [^\n]*\n(.*?)\|\|\|\|\|\|\| [^\n]*\n(.*?)=======\n(.*?)>>>>>>> [^\n]*\n',re.S)
def w(a,b):
    A,B=re.findall(r'\S+|\n',a),re.findall(r'\S+|\n',b); o=[]
    for k,p,q,r,t in difflib.SequenceMatcher(None,A,B,False).get_opcodes():
        if k!='equal': o.append('   [%s] -> [%s]'%(' '.join(A[max(0,p-3):q])[:500],' '.join(B[max(0,r-3):t])[:1400]))
    return '\n'.join(o)
s=open(sys.argv[1]).read()
for n,m in enumerate(R.finditer(s)):
    print('=== hunk',n,'line',s[:m.start()].count('\n')+1,'ours lines',m[1].count('\n'),'theirs',m[3].count('\n'),'base',m[2].count('\n')); print(' OURS:',m[1][:int(sys.argv[2])].replace('\n','\n   ')); print(' THEIRS over base:'); print(w(m[2],m[3]))
