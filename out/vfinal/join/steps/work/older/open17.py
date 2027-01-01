import re,sys,glob
# requirement lines open at R=17 that match a regex
rx=re.compile(sys.argv[2]); W=int(sys.argv[3]) if len(sys.argv)>3 else 400
for f in sorted(glob.glob('*/*-specs.md')):
    if 'stand-in-complete' in f: continue
    s=open(f).read()
    if 'rules' not in f: s=s.split('tand-in completed (rules version 17)')[0]
    for l in s.split('\n'):
        m=re.match(r'- \[.\] \*\*NC-GYM-CARD-(%s\S*?)\*\* — (.*)'%sys.argv[1],l)
        if not m: continue
        x=m[2]; h=x[:140]
        e=re.search(r'(?:`R`|rules version(?: of the manifest)?) is (\d+(?:, \d+)*(?: (?:to|or|and) \d+)?)(,| and| the| when| if|$| or (?:lower|higher))',h)
        if e and 'higher' not in e[0]:
            t=e[1]
            nums=[int(v) for v in re.findall(r'\d+',t)]
            if '17' not in t and 'none of' not in h: continue
        z=re.search(r'below (\d+)|is (\d+) or lower',h)
        if z and int(z[1] or z[2])<=17: continue
        if rx.search(x): print(m[1],x[:W].replace('the card year shall','TCYS').replace('Where the run parameter ','').replace('in any stream (a barrier)','[barrier]'),'\n')
