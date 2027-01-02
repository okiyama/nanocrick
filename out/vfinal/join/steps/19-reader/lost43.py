import subprocess,re,difflib
R='/home/julian/projects/cy-scratch/reader19.XaEJ/line'
def lines(rev):
    o=subprocess.run(['git','-C',R,'grep','-hE',r'^- \[.\] \*\*NC-GYM-CARD-',rev,'--','docs/intent/gym/card-year'],capture_output=True,text=True).stdout
    return {re.search(r'\*\*(NC-[A-Z0-9-]+)\*\*',l).group(1)[13:]:l for l in o.splitlines()}
base,acq,old,new=map(lines,('ef6f246f','9c187223','7d935085','495191fe'))
for i in acq:
    if i in base and i in new and base[i]!=acq[i] and new[i]==old.get(i):
        a,b=base[i].split(),acq[i].split()
        d=[' '.join(a[x:y])+' => '+' '.join(b[u:v]) for t,x,y,u,v in difflib.SequenceMatcher(None,a,b,False).get_opcodes() if t!='equal']
        hit=re.search(r'Where[^,]*,',new[i])
        print(i,'| NEW:',hit.group(0) if hit else '(no where)','|',' ;; '.join(d)[:420])
