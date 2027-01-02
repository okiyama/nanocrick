"""puts version 19 into every list of versions that goes from 18 to 20 (called by docs.py); a list of record kinds has no 18.  usage: lists19.py CLONE"""
import re,sys,glob,os
n=0; out=[]
for f in sorted(glob.glob(os.path.abspath(sys.argv[1])+'/docs/intent/gym/card-year/**/*.md',recursive=True)+glob.glob(sys.argv[1]+'/gym/card-year/*.md')):
    if 'acquirers' in f or f.endswith(('BREAKS.md','versions-together-examples.md')): continue
    s=open(f,encoding='utf-8').read(); o=s
    s=re.sub(r'(?<![\d.,`§-])(\d+) to 18(?:, 20 (?:and|or) 21)(?![\d`]|,\d{3}(?!\d))',r'\1 to 21',s)
    s=re.sub(r'(?<![\d.,`§-])(\d+) to 18((?:, | and | or )20)(?![\d`]|,\d{3}(?!\d))',r'\1 to 19\2',s)
    s=re.sub(r'(?<![\d.`§-])18((?:, |\|| \| ))20(?![\d`]|,\d{3}(?!\d))',r'18\g<1>19\g<1>20',s)
    s=re.sub(r'(?<![\d.`§-])18 (and|or) 20(?![\d`]|,\d{3}(?!\d))',r'18, 19 \1 20',s)
    if s!=o:
        for a,b in zip(o.split('\n'),s.split('\n')):
            if a!=b:
                n+=1
                for m in re.finditer(r'19',b):
                    if b[max(0,m.start()-4):m.start()]==('18, ') or 'to 19' in b[max(0,m.start()-3):m.end()]: out.append(f.split('/')[-1]+': …'+b[max(0,m.start()-110):m.end()+70]+'…')
                for m in re.finditer(r'\d+ to 21\b',b): out.append(f.split('/')[-1]+': …'+b[max(0,m.start()-70):m.end()+70]+'…')
        open(f,'w',encoding='utf-8').write(s)
open(os.path.dirname(os.path.abspath(__file__))+'/lists.19.txt','w').write('\n'.join(out)+'\n'); print('   lists:',n,'lines')
