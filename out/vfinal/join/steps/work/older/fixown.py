import sys,os,re
os.chdir(sys.argv[1]+'/gym/card-year/third-model')
p='mid-year-rule/limit_check.py'; s=open(p).read()
s=s.replace("def named_streams():",'''def joined(command, folder):
    """The joined models write and check the vectors of a folder whose own models lack what later versions bring."""
    return not subprocess.run([sys.executable, os.path.join(HERE, '..', 'joined', 'joined_vectors.py'), command, folder]).returncode


def named_streams():''',1)
s=s.replace("import random\nimport sys\n","import random\nimport subprocess\nimport sys\n",1)
assert 'import subprocess' in s, [l for l in s.split('\n') if l.startswith('import')]
open(p,'w').write(s)
for f,folder in (('front-of-path/front_check','front-of-path'),('tokens/tokens_check','tokens'),('stand-in-complete/complete_check','stand-in-complete'),('entry-limits/entry_check','entry-limits'),('card-numbers/numbers_check','card-numbers')):
    p=f+'.py'; s=open(p).read()
    a=s.index('def vectors():'); b=s.index("if __name__ == '__main__':")
    v=s[a:b]
    head=v.split("    for v in ")[0]
    if folder=='front-of-path':
        i=v.index("    for v in whole['vectors']"); new=v[:i].replace("    bad, seen = [], collections.Counter()","    bad = []")+"    print(len(whole['values']), 'values;', len(bad), 'differences', bad[:5])\n"
    elif folder in('tokens','card-numbers'):
        new=head+"    print(len(whole['numbers']), 'numbers;', len(bad), 'differences', bad[:5])\n"
    else: new='def vectors():\n'
    new+=("    return not bad and five.joined('check', '%s')\n\n\n" if 'bad' in new else "    return five.joined('check', '%s')\n\n\n")%folder
    s=s[:a]+new+s[b:]
    a=s.index('def write(n):'); b=s.index('\n\n\n',a); w=s[a:b]
    print(folder, repr(w[-160:]))
    w2=re.sub(r"return True$","return five.joined('write', '%s')"%folder,w); assert w2!=w,folder
    s=s[:a]+w2+s[b:]
    s=re.sub(r"(python3 \w+\.py write \[N\], vectors +writes vectors\.json from N streams;) both models against it",r"\1 what the joined models make of them goes in, and is checked",s)
    if folder=='stand-in-complete' and 'limit_check' not in s: s=s.replace("import standin_check as six\n","import standin_check as six\nimport limit_check as five\n")
    open(p,'w').write(s)
