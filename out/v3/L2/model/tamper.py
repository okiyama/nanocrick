import re,subprocess,sys,random
src=open(sys.argv[1],encoding='utf8').read().split('\n'); random.seed(7)
miss=0;n=0
for i,l in enumerate(src):
    m=re.search(r'RULES-((?:AUTH-0(?:5[89]|6\d|7[012]))|STMT-10[24-8])\*\*',l)
    if not m or 'stream consists' not in l: continue
    cut=l.index(', the card year shall') if ', the card year shall' in l else l.index('shall show them')
    tail_end=l.rindex('(case')
    vals=[v for v in re.finditer(r'(?<=` )−?\d[\d,]*(?=[ ,;)])|(?<=up to )\d+|(?<=late fee )\d+',l) if cut<v.start()<tail_end]
    for v in random.sample(vals,min(4,len(vals))):
        t=l[:v.start()]+str(int(v[0].replace(',','').replace('−','-'))+1)+l[v.end():]
        open('t.md','w',encoding='utf8').write(t); r=subprocess.run(['python3','lines.py','t.md'],capture_output=True,text=True); n+=1
        if ' 0 faults' in r.stdout: miss+=1; print('MISSED',m[1],l[v.start()-30:v.end()+5])
print(n,'tampered',miss,'missed')
