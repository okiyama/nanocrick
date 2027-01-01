import sys,re,difflib
sys.path.insert(0,'.')
def words(a,b,n=300):
    A,B=a.split(' '),b.split(' '); o=[]
    for k,p,q,r,t in difflib.SequenceMatcher(None,A,B,False).get_opcodes():
        if k!='equal': o.append('[%s]→[%s]'%(' '.join(A[max(0,p-3):q+1])[:n],' '.join(B[max(0,r-3):t+1])[:n]))
    return ' ;; '.join(o)
f=sys.argv[1]; s=open(f,encoding='utf-8').read(); N=int(sys.argv[2]) if sys.argv[2:] else 300
for i,m in enumerate(re.finditer(r'<<<<<<<[^\n]*\n(.*?)\|\|\|\|\|\|\|[^\n]*\n(.*?)=======\n(.*?)>>>>>>>[^\n]*\n',s,re.S)):
    o,b,n=(x.rstrip('\n') for x in m.groups())
    print('#%d line %d | base %d line %d new %d chars\n   HEAD %s'%(i,s[:m.start()].count('\n')+1,len(b),len(o),len(n),b[:90].replace('\n','⏎')))
    if b and len(b)<20000:
        print('   LINE',words(b.replace('\n',' ⏎ '),o.replace('\n',' ⏎ '),N)[:4*N]); print('   NEW ',words(b.replace('\n',' ⏎ '),n.replace('\n',' ⏎ '),N)[:4*N])
    else: print('   LINE',o[:3*N]); print('   NEW ',n[:3*N])
