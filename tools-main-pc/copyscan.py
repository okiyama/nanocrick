# copyscan.py DIR...: report runs of N or more words in the text files under DIR that stand
# word for word in the rule documents of ~/card-year-docs. Prints the place and the first words.
import re, glob, os, sys
def norm(t): return re.sub(r'[^a-z0-9]+',' ',t.lower()).split()
N=10
grams=set()
for f in glob.glob(os.path.expanduser('~/card-year-docs/mc-docs/*.txt'))+[os.path.expanduser('~/card-year-docs/mc-tpr-2026-06-09.txt')]:
    w=norm(open(f,errors='replace').read())
    for i in range(len(w)-N+1): grams.add(hash(tuple(w[i:i+N])))
tot=0; nf=0
for d in sys.argv[1:]:
    for p in glob.glob(os.path.join(d,'**','*'),recursive=True):
        if not (os.path.isfile(p) and p.endswith(('.md','.txt','.py','.sh','.json'))): continue
        nf+=1
        w=norm(open(p,errors='replace').read())
        hits=[i for i in range(len(w)-N+1) if hash(tuple(w[i:i+N])) in grams]
        if not hits: continue
        runs=[]; s=prev=hits[0]
        for i in hits[1:]:
            if i!=prev+1: runs.append((s,prev)); s=i
            prev=i
        runs.append((s,prev))
        for a,b in runs:
            L=b-a+N; tot+=1
            print("%s: %d words: %s" % (p, L, ' '.join(w[a:a+min(L,24)])))
print("files",nf,"runs",tot)
