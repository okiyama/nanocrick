"""show.py [both-prefix]: the lines the line rewords, as a compact word difference: {-old-}{+new+}"""
import sys,re,difflib
from specs3 import *
ts,(b,o,t)=load()
def wd(a,c):
    A,C=re.findall(r'\s+|[^\s]+',a),re.findall(r'\s+|[^\s]+',c); out=''
    for op,i,j,k,l in difflib.SequenceMatcher(None,A,C,False).get_opcodes():
        if op=='equal': out+=''.join(A[i:j])
        else: out+=('{-'+''.join(A[i:j])+'-}' if j>i else '')+('{+'+''.join(C[k:l])+'+}' if l>k else '')
    return out
n=0
for i in t:
    if i in b and t[i][1]!=b[i][1]: n+=1; print(i[len(P):],'|',t[i][0],'|',wd(b[i][1],t[i][1]))
