#!/usr/bin/env python3
"""count_page.py REPO : per example the values on the page, those no barrier shows, those repeated at a barrier, those asked for."""
import re,sys
page=open(sys.argv[1]+'/docs/intent/gym/card-year/rules/approval-life-examples.md').read()
num=lambda s:int(re.match(r'[−\d,]+',s.strip()).group(0).replace(',','').replace('−','-'))
B={'Jan':21183,'Feb':21214,'Mar':21243,'Dec':21518}
tot=[0]*4; left=[]
for id,body in re.findall(r'^## ((?:L|X)\d+): .*?\n(.*?)(?=^## |\Z)',page,re.M|re.S):
    if id=='X2': continue
    run=re.search(r'^Run: (.*)$',body,re.M).group(1)
    g=lambda n,d:num(re.search(rf'`{n} = ([\d,]+)`',run).group(1)) if f'`{n} = ' in run else d
    s,d=g('START_DAY',21184),g('DAYS',31)
    def at(t):
        m=re.match(r'(\d+) (\w{3})(?: (\d{4}))? (\d\d):(\d\d)',t.strip()); b=B[m[2]]
        if m[3]=='2038': b=24836
        if m[3]=='2027': b=21183-31
        if id=='L19' and m[2]=='Jan': b=21549
        return (b+int(m[1]))*24*60+int(m[4])*60+int(m[5])
    bars=[(s+i)*1440 for i in range(d+1)]
    m=re.search(r'No TICK after (.*?) and before (.*?)\.',run)
    if m: a,b=at(m[1]),at(m[2]); bars=[x for x in bars if not a<x<b]
    if id=='L31': bars.append(at('9 Jan 12:00')); bars.sort()
    if id=='L30': bars=[at('1 Jan 2028 00:00'),at('7 Jan 2038 00:00'),at('8 Jan 2038 00:00')]
    held={}; over=rep=0
    rows=[r.strip('|').split('|') for r in body.partition('| After the TICK')[2].split('\n') if r.startswith('|')][1:]
    c=[]
    for r in rows:
        t=at(r[0]); br=next(i for i,x in enumerate(bars) if x>=t)
        for k,v in enumerate(r[2:]): c.append((br,num(r[1]) if k<6 else 3 if k<10 else 1,k,t,num(v),r[0]))
    for x in c:
        last=max((y for y in c if y[:3]==x[:3]),key=lambda y:y[3])
        if last[3]==x[3]: held[x[:3]]=x[4]
        elif last[4]!=x[4]: over+=1; left.append((id,x[5].strip(),x[1],x[2],x[4]))
    rep=len(c)-over-len(held)
    st=re.findall(r'^`statement\(.*?\)`, slot (\d+): (.*)$',body,re.M); asked=len(held)+1
    for slot,l in st: cut=num(re.search(r'`cut_day` ([\d,]+)',l)[1]); asked+=11*sum(x//1440>=cut for x in bars)
    held_extra={'L21':sum(x>=at('2 Jan 00:00') for x in bars)*2-4 if id=='L21' else 0,'L28':4}.get(id,0)
    asked+=held_extra
    v=[11*len(rows)+11*len(st)+1,over,rep,asked]; tot=[a+b for a,b in zip(tot,v)]
    print(f'    ("{id}", {v}),')
print(tot); print(*left,sep='\n')
