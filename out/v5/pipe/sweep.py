#!/usr/bin/env python3
"""sweep.py show|partitions <binary> <work dir>"""
import subprocess,sys,os,shutil,hashlib,re,itertools
mode,B,W=sys.argv[1:4]; os.makedirs(W,exist_ok=True); os.chdir(W)
def run(*a): 
    r=subprocess.run([B,*a],capture_output=True,text=True,timeout=120); return r.returncode,(r.stderr.strip().split('\n') or [''])[-1]
def state(d):
    out={}
    for root,ds,fs in os.walk(d):
        for n in ['.',*fs]:
            p=os.path.join(root,n); s=os.lstat(p)
            out[os.path.relpath(p,d)]=(s.st_ino,s.st_size,s.st_mtime_ns,s.st_mode,hashlib.sha256(open(p,'rb').read()).hexdigest() if n!='.' else '')
    return out
def relabel(d,v,extra=''):
    p=d+'/ingress.manifest'; t=open(p).read(); t=re.sub(r'^identity = .*\n','',t,flags=re.M); t=re.sub(r'^rules_version = \d+$',f'rules_version = {v}',t,flags=re.M)
    open(p,'w').write(t+'identity = '+hashlib.sha256(t.encode()).hexdigest()+'\n')
def fresh_copy(src,dst):
    shutil.rmtree(dst,ignore_errors=True); shutil.copytree(src,dst,symlinks=True)
if not os.path.isdir('v1'):
    assert run('run','--fixture','short','--dir','v1')[0]==0
    assert run('run','--world','payments','--accounts','24','--end-date','2028-01-20','--dir','v2')[0]==0
plan=lambda p:f'commit:2:9:57@{p}/b7/r2/v1+0,0,0x0000000000000000'
if mode=='show':
    for v in (6,5,0):
        fresh_copy('v1','d'); relabel('d',v)
        for a in (['--partition','1,1,1'],['--fresh','--partition','3'],['--kill-at',plan('1,2')],['--partition','2,2'],['--fresh','--partition','4'],['--kill-at',plan('1,1,1,1')],[]):
            s=state('d'); code,err=run('run','--dir','d',*a); print(v,' '.join(a)[:44],'|',code,'|',err[:150],'|','same' if state('d')==s else 'CHANGED')
else:
    parts=['4','3,1','1,3','2,2','2,1,1','1,2,1','1,1,2','1,1,1,1','5','2','1','6','1,1','0,3','3,0','0','2,2,2','1,1,1,1,1']; n=bad=0
    forms=[lambda p:['--partition',p],lambda p:['--fresh','--partition',p],lambda p:['--kill-at',plan(p)],lambda p:['--kill-at',plan('1,2'),'--kill-at',plan(p)],
           lambda p:['--partition',p,'--keep-images','1'],lambda p:['--check-invariants','--partition',p],lambda p:['--fresh','--kill-at',plan(p)],lambda p:['--fresh','--keep-images','1','--partition',p]]
    for v,(p,f) in itertools.product(('v1','v2'),itertools.product(parts,forms)):
        fresh_copy(v,'d'); s=state('d'); code,err=run('run','--dir','d',*f(p)); n+=1
        if code!=64 or state('d')!=s: bad+=1; print('BAD',v,f(p),code,err[:150])
    print(n,'calls,',bad,'not refused with 64 or with a file changed')
