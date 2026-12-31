import re,difflib,sys
sys.argv=['x']; src=open('/home/julian/Projects/nanocrick-notes/out/v3/L6/inspect/tests_diff.py').read().split("print('tests'")[0]
exec(src)
gone=[k for k in a if k not in b]; new=[k for k in b if k not in a]
asserts=lambda s: len(re.findall(r'assert|refused|expect\(|unwrap_err',s))
for f,n in gone:
    body=a[(f,n)][0][2]; best=[]
    for g_,m in new:
        w=b[(g_,m)][0][2]
        best.append((difflib.SequenceMatcher(None,body,w,autojunk=False).quick_ratio()*0.5+difflib.SequenceMatcher(None,n,m,autojunk=False).ratio()*0.5+(0.2 if g_==f else 0),g_,m,w))
    best.sort(key=lambda x:-x[0]); s,g_,m,w=best[0]
    print(f'## {f.replace("gym/card-year/","")} :: {n}\n   -> {m}{"" if g_==f else " IN "+g_} score {s:.2f} asserts {asserts(body)} -> {asserts(w)}')
    for l in difflib.unified_diff(body.split('\n')[1:],w.split('\n')[1:],lineterm='',n=0):
        if l.startswith('-') and not l.startswith('---'): print('     ',l[:190])
