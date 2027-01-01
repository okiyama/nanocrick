import subprocess,re,sys
g=lambda *a: subprocess.run(['git',*a],capture_output=True,text=True,check=True).stdout
def ids(ref):
    a=['grep','-hE',r'^- \[.\] \*\*NC-GYM-CARD-']+([ref] if ref else [])+['--','docs']
    return {m[2]:m[3] for m in re.finditer(r'^- \[(.)\] \*\*NC-GYM-CARD-([A-Z-]+\d+)\*\* — (.*)$',g(*a),re.M)}
v=sys.argv[1]
b,h,o,n=ids(g('merge-base','HEAD',v).strip()),ids('HEAD'),ids(v),ids(None)
for i in o:
    if i in b and o[i]!=b[i] and i in n and n[i]==h.get(i): print('KEPT HEAD',i,'\n   base ',b[i][:200],'\n   v    ',o[i][:200],'\n   now  ',n[i][:200])
