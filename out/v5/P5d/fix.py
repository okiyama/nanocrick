import re,glob
for p in glob.glob('gym/card-year/src/proof/change/*.rs'):
    t=open(p).read(); t=re.sub(r"\nimpl Judge<'_> \{\s*\}\n","\n",t); t=re.sub(r'\n// ---- [^\n]*\n','\n',t); t=re.sub(r'\n{3,}','\n\n',t); t=t.rstrip()+'\n'
    open(p,'w').write(t)
p='gym/card-year/src/proof/change.rs'; t=open(p).read()
i=t.index('\nuse '); t=t[:i]+'\n#![allow(unused)]\n'+t[i:]; t=re.sub(r'\n{3,}','\n\n',t); open(p,'w').write(t)
d='gym/card-year/src/proof/'
p=d+'change/runs.rs'; t=open(p).read()
t=t.replace("pub struct Executable {\n}","pub struct Executable {}").replace("Ok(Executable { path: path.to_owned(), seen: seen(path)?, sha256: hash_of(path)? })","Ok(Executable {})")
i=t.index("fn seen("); j=t.index("/// What every run of a comparison"); t=t[:i]+t[j:]; open(p,'w').write(t)
p=d+'change/judge.rs'; t=open(p).read(); t=t.replace("{one_stage, ","{"); open(p,'w').write(t)
p=d+'change/report.rs'; t=open(p).read(); t=t.replace("{stamp, ","{"); open(p,'w').write(t)
p=d+'change.rs'; t=open(p).read(); i=t.index("impl Making"); j=t.index("/// A stream of a comparison with"); t=t[:i]+t[j:]; open(p,'w').write(t)
