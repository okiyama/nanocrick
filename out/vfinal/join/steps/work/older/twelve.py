import re,subprocess,sys
g=lambda *a: subprocess.run(['git',*a],capture_output=True,text=True,check=True).stdout
D='docs/intent/gym/card-year/'
B=g('merge-base','HEAD','origin/cc/line-in-numbers-text').strip()
def p(r,f):
    try:return g('show',r+':'+f).split('\n')
    except subprocess.CalledProcessError:return []
for f in g('ls-tree','-r','--name-only','origin/cc/line-in-numbers-text',D).split():
    b=set(p(B,f)); now=open(f).read().split('\n') 
    for i,l in enumerate(now,1):
        if l in b: continue
        if l not in set(p('origin/cc/line-in-numbers-text',f)): continue
        for m in re.finditer(r'(?:versions? |`?R`? (?:=|is) |at |of |and |or )12\b',l):
            print(f[len(D):],i,re.search(r'(PROOF|WORLD|RUN|OPS|SETTLE|NUMBER)-\d+\*\*',l) and re.search(r'(PROOF|WORLD|RUN|OPS|SETTLE|NUMBER)-\d+\*\*',l)[0],'|',l[max(0,m.start()-110):m.end()+90].replace('\n',' '))
