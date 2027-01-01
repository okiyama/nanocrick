#!/usr/bin/env python3
"""srcnames.py REV... : test functions by file, read from the source of each revision without running anything."""
import re,subprocess,sys
def g(*a): return subprocess.run(['git',*a],capture_output=True,text=True,check=True).stdout
def tests(r):
    s=set()
    for f in g('ls-tree','-r','--name-only',r,'gym/card-year').split('\n'):
        if f.endswith('.rs'):
            for m in re.finditer(r'^\s*#\[test\]\s*\n(?:\s*(?:#\[|//).*\n)*\s*fn (\w+)',g('show',f'{r}:{f}'),flags=re.M): s.add((f,m[1]))
    return s
a,b,c=map(tests,sys.argv[1:4])
print('tests',len(a),len(b),len(c))
for w,x in(('in first, gone',a-c),('in second, gone',b-c),('in neither, new',c-a-b)):
    print(w,len(x)); [print('  ',*i) for i in sorted(x)]
