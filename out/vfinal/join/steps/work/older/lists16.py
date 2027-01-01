"""inserts version 16 into every list of versions that goes from 15 to 17; the files of version 17, 20, 21 included, those of 16 alone left out"""
import re,sys
n=0; out=[]
for f in sys.argv[1:]:
    s=open(f,encoding='utf-8').read(); o=s
    s=re.sub(r'(?<![\d.`§-])(\d+) to 15((?:, | and | or )17)(?![\d`])',r'\1 to 17',s)          # "2 to 15, 17, 20 and 21" -> "2 to 17, 20 and 21"
    s=re.sub(r'(?<![\d.`§-])15((?:, |\|| \| ))17(?![\d`])',r'15\g<1>16\g<1>17',s)
    s=re.sub(r'(?<![\d.`§-])15 (and|or) 17(?![\d`])',r'15, 16 \1 17',s)
    if s!=o:
        for a,b in zip(o.split('\n'),s.split('\n')):
            if a!=b: n+=1; out.append(f.split('/')[-1]+': '+b)
        open(f,'w',encoding='utf-8').write(s)
open('/tmp/claude-1000/s/932045526554/scratchpad/join/lists.16.txt','w').write('\n'.join(out)); print(n)
