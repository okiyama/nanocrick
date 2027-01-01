import subprocess,re
W='/tmp/claude-1000/s/932045526554/scratchpad/join/wfix/'; D='docs/intent/gym/card-year/'; T='gym/card-year/third-model/'
def head(f): return subprocess.run(['git','-C',W,'show','HEAD:'+f],capture_output=True,text=True,check=True).stdout
def ed(f,*p,base=True):
    t=head(f) if base else open(W+f,encoding='utf-8').read()
    for a,b in p:
        assert t.count(a)==1,(f,t.count(a),a[:120]); t=t.replace(a,b)
    open(W+f,'w',encoding='utf-8').write(t)
