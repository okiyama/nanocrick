import re,subprocess,sys,difflib,glob
g=lambda *a: subprocess.run(['git','-C','line14',*a],capture_output=True,text=True,check=True).stdout
def ids(ref): return {m[2]:m[3] for m in re.finditer(r'^- \[(.)\] \*\*NC-GYM-CARD-(?:RULES-)?([A-Z-]+\d+)\*\* — (.*)$',g('grep','-hE',r'^- \[.\] \*\*NC-GYM-CARD-',ref,'--','docs'),re.M)}
def words(a,b):
    A,B=a.split(' '),b.split(' '); o=[]
    for k,p,q,r,t in difflib.SequenceMatcher(None,A,B,False).get_opcodes():
        if k!='equal': o.append('[%s] → [%s]'%(' '.join(A[max(0,p-1):q])[:200],' '.join(B[max(0,r-1):t])[:260]))
    return '; '.join(o)
b,n=ids('ef6f246f'),ids('join/v14-text')
if __name__=='__main__':
    pre=sys.argv[1:]
    for i in b:
        if i in n and n[i]!=b[i] and (not pre or i.split('-')[0] in pre): print(i,words(b[i],n[i])[:600])
    print('gone',[i for i in b if i not in n],'new',len([i for i in n if i not in b]))
