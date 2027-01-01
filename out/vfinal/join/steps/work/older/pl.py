import sys; sys.path.insert(0,'..')
from live13 import ids; from cite import L; from compact import c
fs=sys.argv[1].split(',')
for i,f,lo,h,n in ids:
    if f[:-9] in fs: print(i+': '+c(L[i][1]))
