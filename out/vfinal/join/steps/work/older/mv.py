"""mv.py FILE 'section head regex' 'head regex to stand before': moves a ## section."""
import re,sys
f,a,b=sys.argv[1:4]; s=open(f,encoding='utf-8').read()
heads=[(m.start(),m[1]) for m in re.finditer(r'^## (.*)$',s,re.M)]
i=[k for k,(p,h) in enumerate(heads) if re.match(a,h)]; assert len(i)==1,(f,i)
p=heads[i[0]][0]; q=heads[i[0]+1][0] if i[0]+1<len(heads) else len(s)
sec=s[p:q].rstrip('\n')+'\n\n'; s=s[:p]+s[q:]
m=[x.start() for x in re.finditer(r'^## (.*)$',s,re.M) if re.match(b,x[1])]; assert len(m)==1,(f,b,len(m))
s=(s[:m[0]]+sec+s[m[0]:]).rstrip('\n')+'\n'
open(f,'w',encoding='utf-8').write(s)
