import re,subprocess,sys
g=lambda *a: subprocess.run(['git','-C','/home/julian/Projects/nanocrick',*a],capture_output=True,text=True).stdout
fr=[23,24,26,27,28,29,31,32,33,34,35,36,37,44,45,50,52,53]; op=[107,108,109,110,111,114]
ids={'FRONT':{'%03d'%x for x in fr},'OPS':{str(x) for x in op}}
print(sum(map(len,ids.values())))
def cites(line):
    out=set()
    # full ids, short ids, ranges and "-0nn" continuations
    for fam in ids:
        for m in re.finditer(r'(?:NC-GYM-CARD-)?(?:RULES-|ENGINE-)?'+fam+r'-(\d{3})((?:`?(?:,| and| to| or|;|/)? ?`?-(?:%s-)?\d{3})*)'%fam,line):
            out.add((fam,m[1])); last=m[1]
            for sep,x in re.findall(r'((?:,| and| to| or|;|/)?) ?`?-(?:%s-)?(\d{3})'%fam,m[2]):
                if sep.strip()=='to': out|={(fam,'%03d'%k) for k in range(int(last),int(x)+1)}
                out.add((fam,x)); last=x
        for m in re.finditer(fam+r'-(\d{3})`? (?:to|–|through) `?(?:NC-GYM-CARD-)?(?:RULES-|ENGINE-)?(?:'+fam+r')?-?(\d{3})',line): out|={(fam,'%03d'%k) for k in range(int(m[1]),int(m[2])+1)}
    return sorted(f'{f}-{n}' for f,n in out if n in ids[f])
for br in ['cc/fop-text','cc/v12-text','cc/entry-text','cc/numbers-text','cc/standin2-text']:
    print('##',br,g('rev-parse','--short=8',br).strip())
    files=[l for l in g('grep','-lE',r'(FRONT|OPS)-[0-9]{3}',br,'--','docs','gym').split('\n') if l]
    n=0
    for f in files:
        t=g('show',f); sec=''
        for no,l in enumerate(t.split('\n'),1):
            if l.startswith('#'): sec=l.strip('# ')[:50]
            c=cites(l)
            if c: n+=1; print('  ',f.split(':',1)[1].replace('docs/intent/gym/card-year/',''),no,'['+sec+']',' '.join(c),'|',re.sub('NC-GYM-CARD-','',l)[:110])
    base=g('merge-base',br,'cc/fop-text').strip()[:8]; print('  lines citing:',n,'merge base with fop-text',base,'contains 8834ce61:',subprocess.run(['git','-C','/home/julian/Projects/nanocrick','merge-base','--is-ancestor','8834ce61',br]).returncode==0)
