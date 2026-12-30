# own reader of the generated types: python3 -I atica.py CAIN_DIR MAPPING
import re,sys
D,M=sys.argv[1:3]
def load(p):
    T={};cur=None;ren=None
    for l in open(p):
        m=re.match(r'\s*pub (struct|enum) (\w+)\s*(\{?)(.*)',l)
        if m: cur=m[2];T.setdefault(cur,[]);ren=None;continue
        m=re.search(r'yaserde\(.*?rename = "([^"]+)"',l)
        if m: ren=m[1]
        m=re.match(r'\s*pub (?:r#)?(\w+): (.+),\s*$',l)
        if m and cur: T[cur].append((ren or m[1],m[2]));ren=None;continue
        m=re.match(r'\s*([A-Z]\w*)(?:\((.+)\))?,\s*$',l)
        if m and cur and ren: T[cur].append((ren,m[2] or '='));ren=None
    s=open(p).read();V={}
    for m in re.finditer(r'impl Validate for (\w+) \{(.*?)\n\}',s,re.S):
        V[m[1]]=sorted(set(re.findall(r'(?:chars\(\)\.count\(\)|len\(\)) *[<>=!]+ *[^{ ]+(?: as usize)?|pattern[^\n]*|"\^?[\[\(][^\n]*|totalDigits[^\n]*|must[^\n]*|exceeds[^\n]*',m[2])))[:5]
    return T,V
last=lambda t: re.findall(r'\w+',t)[-1]
txt=open(M).read()
paths=set(re.findall(r'`((?:[A-Z]\w+/)+[A-Z]\w+)`',txt))|set('Tkn AcctBal AddtlAmt AddtlFee SctyTrlr OrgnlDataElmts ICCRltdData Vrfctn DsptData Accptr/NmAndLctn'.split())
MS=['001_001_05','002_001_05','003_001_05','004_001_05','005_001_05','006_001_05','027_001_04','028_001_04']
A={k:load(f'{D}/cain_{k}.rs') for k in MS}
for k in MS:
    T,V=A[k]; root=T['Document']; h=open(f'{D}/cain_{k}.rs').read(); print(k,root,re.search(r'sha256: (\w+)',h)[1] in txt)
    body=last(root[0][1]); print('   root children',[(n,t) for n,t in T[body]])
for p in sorted(paths):
    print(p)
    for k in MS:
        T,V=A[k]; b=last(T['Document'][0][1]); kids=T[b]
        # descend into the single body element below the root if needed
        starts=[(b,'')]+[(last(t),n+'/') for n,t in kids]
        for s,pre in starts:
            t=s;ft=None
            for e in p.split('/'):
                d=dict(T.get(t,[]));ft=d.get(e)
                if ft is None: break
                t=last(ft)
            if ft: print('   ',k[:3],pre,ft.replace(' ',''),V.get(t),[x for x in T.get(t,[])][:4]); 
