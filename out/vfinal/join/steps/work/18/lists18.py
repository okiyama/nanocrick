"""puts version 18 into every list of versions that goes from 17 to 20; the files of version 18 left out.  usage: lists18.py CLONE"""
import re,sys,glob,os
n=0; out=[]
for f in sorted(glob.glob(sys.argv[1]+'/docs/intent/gym/card-year/**/*.md',recursive=True)):
    if 'account-openings' in f: continue
    s=open(f,encoding='utf-8').read(); o=s
    s=re.sub(r'(?<![\d.,`§-])(\d+) to 17((?:, | and | or )20)(?![\d`]|,\d{3}(?!\d))',r'\1 to 18\2',s)
    s=re.sub(r'(?<![\d.`§-])17((?:, |\|| \| ))20(?![\d`]|,\d{3}(?!\d))',r'17\g<1>18\g<1>20',s)
    s=re.sub(r'(?<![\d.`§-])17 (and|or) 20(?![\d`]|,\d{3}(?!\d))',r'17, 18 \1 20',s)
    if s!=o:
        for a,b in zip(o.split('\n'),s.split('\n')):
            if a!=b: n+=1; out.append(f.split('/')[-1]+': '+b)
        open(f,'w',encoding='utf-8').write(s)
open(os.path.dirname(os.path.abspath(__file__))+'/lists.18.txt','w').write('\n'.join(out)+'\n'); print(n)
