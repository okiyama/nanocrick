from lines import *
import re
b,_=lines(B)
pat=re.compile(r"`R` is 7(?! or higher)|\b7 or lower|\b[2-6] to 7\b|3 to 6|rules version (?:of the manifest )?is 7\b(?! or)|R = 7")
new=' '.join(v[2] for k,v in b.items() if 'INTEREST' in k)
for k,(f,m,t) in b.items():
    if 'INTEREST' in k: continue
    h=pat.findall(t)
    if h:
        s=k[12:].replace('RULES-','')
        print(m,s,h[:2],'cited by INTEREST' if s in new else 'NOT cited','|',t[:170])
