import re,sys
def load(p):
    s=open(p).read(); types={}
    # structs
    for m in re.finditer(r'pub struct (\w+)\s*\{(.*?)\n\}',s,re.S):
        fs=[]
        for f in re.finditer(r'#\[yaserde\(([^\]]*?)\)\]\s*(?:#\[[^\]]*\]\s*)*pub (?:r#)?(\w+):\s*([^\n]+?),\n',m[2]+'\n',re.S):
            r=re.search(r'rename = "([^"]+)"',f[1]); fs.append((r[1] if r else f[2],f[3],'attribute' in f[1]))
        types[m[1]]=('struct',fs)
    for m in re.finditer(r'pub enum (\w+)\s*\{(.*?)\n\s*\}',s,re.S):
        types[m[1]]=('enum',re.findall(r'yaserde\([^)]*rename = "([^"]+)"',m[2]))
    return types
def base(t):
    t=t.replace(' ','')
    w=re.findall(r'\w+',t); return w[-1], ''.join(x[0] for x in w[:-1] if x in('Option','Vec'))
if __name__=='__main__':
    T=load(sys.argv[1]); root=sys.argv[2]; depth=int(sys.argv[3])
    def walk(t,ind,d,seen):
        k=T.get(t)
        if not k or d==0 or t in seen: return
        if k[0]=='enum': return
        for n,ft,a in k[1]:
            b,q=base(ft); e=T.get(b); x=''
            if e and e[0]=='enum': x=' {'+','.join(e[1])[:300]+'}'
            print('  '*ind+n,q,b+x); walk(b,ind+1,d-1,seen|{t})
    walk(root,0,depth,set())
