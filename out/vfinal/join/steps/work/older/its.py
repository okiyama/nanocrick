import re,sys
s=open('../reports/15.merge.md').read(); a=s.index('## Left'); b=s.find('\n## ',a+5); L=s[a:b]
items=re.split(r'^### ',L,flags=re.M)[1:]
W=int(sys.argv[1])
for n in map(int,sys.argv[2:]):
    it=items[n]; m=re.search(r'^- line: (.*?)(?=^- (?:new|base): |\Z)',it,re.M|re.S); print('##',n,it.split('\n')[0]); print(m[1][:W])
