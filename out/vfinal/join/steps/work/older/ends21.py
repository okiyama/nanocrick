import re,subprocess
g=lambda *a: subprocess.run(['git',*a],capture_output=True,text=True,check=True).stdout
def ids(ref):
    a=['grep','-hE',r'^- \[.\] \*\*NC-GYM-CARD-']+([ref] if ref else [])+['--','docs']
    return {m[2]:m[3] for m in re.finditer(r'^- \[(.)\] \*\*NC-GYM-CARD-([A-Z-]+\d+)\*\* — (.*)$',g(*a),re.M)}
B=g('merge-base','HEAD','origin/cc/line-in-numbers-text').strip()
b,v,o,n=ids(B),ids('origin/cc/line-in-numbers-text'),ids('HEAD'),ids(None)
E=re.compile(r'(?:is|versions?) [^.;]{0,12}?(?:\d+ to 20|20 or lower)|1 to 20')
for i in v:
    if i in b and b[i]!=v[i] and re.search(r'to 20|20 or lower|below 21|not 21|21',v[i][:0]+v[i]) and re.search(r'\bto 20\b|20 or lower|below 21',v[i]):
        print(i,'| line:',n.get(i,'GONE')[:110],'| text:',v[i][:90])
