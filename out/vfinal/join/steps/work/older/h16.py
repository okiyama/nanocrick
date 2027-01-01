import re,sys,difflib
R=re.compile(r'^<<<<<<< [^\n]*\n(.*?)^\|{7}[^\n]*\n(.*?)^=======\n(.*?)^>>>>>>> [^\n]*\n',re.S|re.M)
def w(a,b):
    A,B=re.findall(r'\S+|\n',a),re.findall(r'\S+|\n',b); o=[]
    for k,p,q,r,t in difflib.SequenceMatcher(None,A,B,False).get_opcodes():
        if k!='equal': o.append('   [%s] -> [%s]'%(' '.join(A[max(0,p-3):q])[:600],' '.join(B[max(0,r-3):t])[:1600]))
    return '\n'.join(o)
f=sys.argv[1]; s=open(f).read(); cap=int(sys.argv[2])
sel=set(map(int,sys.argv[3].split(','))) if len(sys.argv)>3 else None
for n,m in enumerate(R.finditer(s)):
    if sel and n not in sel: continue
    print('=== %d L%d'%(n,s[:m.start()].count('\n')+1)); print('O:',m[1][:cap]); print('T over B:'); print(w(m[2],m[3]))
