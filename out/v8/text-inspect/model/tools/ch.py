from lines import *
import difflib
a,_=lines(A); b,_=lines(B)
for k in a:
    if a[k]!=b[k] and a[k][1]=='x':
        x=a[k][2].split(' '); y=b[k][2].split(' ')
        s=difflib.SequenceMatcher(None,x,y,autojunk=False)
        out=[]
        for t,i,j,p,q in s.get_opcodes():
            if t!='equal': out.append(' '.join(x[max(0,i-3):j+2])+'  =>  '+' '.join(y[max(0,p-3):q+2]))
        print(k[12:],'|',' || '.join(out)[:700])
