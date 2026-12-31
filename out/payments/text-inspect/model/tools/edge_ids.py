import re,random,glob
def lines(t):
    d={}
    for f in sorted(glob.glob(t+'/docs/intent/gym/card-year/**/*-specs.md',recursive=True)):
        for l in open(f):
            m=re.match(r'- \[(.)\] \*\*NC-GYM-CARD-(\S+?)\*\* — (.*)',l)
            if m: d[m[2]]=(m[1],m[3])
    return d
new,old=lines('tree_new'),lines('tree')
import subprocess
base='/home/julian/Projects/nanocrick-pay-text'
b={}
for f in subprocess.run(['git','-C',base,'ls-tree','-r','--name-only','0b46ff5a','docs/intent/gym/card-year'],capture_output=True,text=True).stdout.split():
    if f.endswith('-specs.md'):
        for l in subprocess.run(['git','-C',base,'show','0b46ff5a:'+f],capture_output=True,text=True).stdout.splitlines():
            m=re.match(r'- \[(.)\] \*\*NC-GYM-CARD-(\S+?)\*\* — (.*)',l)
            if m: b[m[2]]=(m[1],m[3])
N=[i for i in new if i not in b]; print('new lines',len(N),'since 2c95f5f4',len([i for i in N if i not in old]))
O=[i for i in old if i not in b]
json=__import__('json'); json.dump([N,O],open('newids.json','w'))
