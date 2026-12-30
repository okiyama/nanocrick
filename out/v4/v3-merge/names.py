#!/usr/bin/env python3
"""names.py REPO V3.log V4.log MERGED.log : the tests of each side against the merged tree, by program and name.
For a name that the merged tree lacks: whether the base has it, and the commit of the other side that took it out."""
import re,subprocess,sys
repo,*logs=sys.argv[1:]; BASE,V3,V4='29448e9f','80e9dedc','7c39fd22'
def names(f):
    d={};t=''
    for l in open(f,errors='replace'):
        m=re.search(r'Running (?:unittests )?(\S+)|Doc-tests (\S+)',l)
        if m: t=m.group(1) or m.group(2)
        m=re.match(r'test (.+?) \.\.\. (ok|FAILED|ignored)',l)
        if m: d[(t,m.group(1).replace(' - should panic',''))]=m.group(2)
    return d
def git(*a): return subprocess.run(['git','-C',repo,*a],capture_output=True,text=True).stdout
def has(rev,fn): return bool(git('grep','-l',f'fn {fn}(',rev,'--','gym/card-year'))
v3,v4,m=map(names,logs)
print('v3',len(v3),'v4',len(v4),'merged',len(m),'; on both sides',len(set(v3)&set(v4)),'; merged and on neither',len(set(m)-set(v3)-set(v4)))
for k in sorted(set(m)-set(v3)-set(v4)): print('   new  ',*k)
for side,mine,rev,other,o in (('v3',v3,V3,v4,V4),('v4',v4,V4,v3,V3)):
    gone=[k for k in mine if k not in m]
    print(f'on {side} and not merged: {len(gone)}')
    for k in gone:
        fn=k[1].split('::')[-1]
        by=git('log','--format=%h %s',f'{BASE}..{o}','-S',f'fn {fn}(','--','gym/card-year').splitlines()
        print('  ',*k,'| base has it:',has(BASE,fn),'| other side has it:',has(o,fn),'| taken out by',by[0] if by else None)
    print(f'on {side} and not as there:',[(k,mine[k],m[k]) for k in mine if k in m and mine[k]!=m[k]])
