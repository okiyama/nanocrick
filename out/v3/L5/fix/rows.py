import re,sys; sys.path.insert(0,sys.argv[2]); import scan
t=open(sys.argv[1]+'/gym/card-year/tests/proof-evidence/tiers.rs').read()
t=t[t.index('fn a_suite_is_reported_as_not_run'):t.index('// Each of two cases waits')]
un=lambda s:s.encode().decode('unicode_escape')
lit=r'"((?:[^"\\]|\\.)*)"'
g=lambda n:un(re.search(r'let '+n+' = '+lit,t).group(1))
report,ws,wc,helped,full=map(g,['report','with_scale','with_case','helped','in_full'])
D=un(re.search(r'format!\('+lit+r'\);\n    let in_full',t).group(1))
direct=lambda c:D.replace('{context}',c).replace('{{','{').replace('}}','}')
by_helper=ws+report+helped; by_scale=ws+direct('context("suite", Scale::Fast)'); by_case=wc+direct('context("suite", None)')
env=dict(by_helper=by_helper,by_scale=by_scale,by_case=by_case)
miss=lambda s: not scan.missing({'tests/a.rs':s})['sim']
for n,s in [*env.items(),('full',direct(full)),('direct call',by_scale.replace('sim(&context)','sim(&context("suite", Scale::Fast))'))]: print('ok' if not miss(s) else 'WRONG',n)
print('ok' if scan.missing({'tests/a.rs':ws,'tests/a/b.rs':report+helped})['sim'] else 'WRONG','module')
class R(str):
    pass
for line in re.findall(r'^        \((".*)\),$',t,re.M):
    what,expr=re.match(lit+r', (.*)',line).groups()
    e=re.sub(lit,lambda m:repr(un(m.group(1))),expr).replace('&','').replace('.to_owned()','') if False else expr
    # to python: strings stay valid; & outside strings goes
    parts=re.split(r'("(?:[^"\\]|\\.)*")',expr); e=''.join(p if i%2 else p.replace('&','').replace('in_full','full') for i,p in enumerate(parts))
    s=eval(e,{**env,'direct':direct,'full':full})
    changed=s not in (by_helper,by_scale,by_case,direct(full))
    print('ok' if miss(s) and changed else 'WRONG',what)
