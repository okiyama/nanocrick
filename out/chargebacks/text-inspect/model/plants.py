"""Errors of my own, put one at a time into a copy of the branch, and what of the author's evidence notices each. plants.py models|examples|prose|lines"""
import sys,os,re,subprocess
ROOT=os.path.abspath(sys.argv[2] if len(sys.argv)>2 else 'pl'); D=ROOT+'/docs/intent/gym/card-year/'; T=ROOT+'/gym/card-year/third-model/chargebacks'
NOTES='/home/julian/Projects/nanocrick-notes/out/chargebacks/text/'
E=dict(os.environ,PYTHONDONTWRITEBYTECODE='1',PYTHONHASHSEED='0')
def sh(*a): 
    r=subprocess.run(['python3','-B',*a],cwd=T,env=E,capture_output=True,text=True); return r.returncode,r.stdout+r.stderr
def edit(f,old,new):
    s=open(f,encoding='utf-8').read(); assert s.count(old)>=1,(f,old); open(f,'w',encoding='utf-8').write(s.replace(old,new,1)); return s
MODELS=[ # in chargebacks_b.py
 ('what an answer may take back is not capped at the chargeback in the running sum',"gone=sum(x.amount - lost(x) for x in xs if x.state != OPEN)","gone=sum(x.amount - lost(x) for x in xs)"),
 ('an open exchange for a dispute counts as contested',"open_auth=sum(x.amount for x in xs if x.state == OPEN and x.reason == 2)","open_auth=sum(x.amount for x in xs if x.state == OPEN and x.legs & 1)"),
 ('an answer at the end of the year is taken',"< self.end_ns:","<= self.end_ns:"),
 ('the second amount of an answer is not looked at',"or second or account","or account"),
 ('the reserved bytes of an answer are not looked at',"return rec[72:] == bytes(56)","return True"),
 ('the last byte of an order is not looked at',"rec[77:] == bytes(51)","rec[77:127] == bytes(50)"),
 ('an order may name the dispute of another account',"and mine)","and case >= self.dp0)"),
 ('the open-to-buy of the last part decides',"more > self.g(self.auth(a), 8, 8, True)","posted + more > self.g(self.auth(a), 8, 8, True)"),
 ('the hold days run from the approval',"else 0","else 0") ,
 ('last_cycle_posted is not added up within a cycle',"            more += self.g(h, 32, 4)\n","            pass\n"),
 ('good standing on the due day itself is the older one',"32, 4) >= self.lo:","32, 4) > self.lo:"),
 ('the mark of an answer above the amount also at the amount',"2 * (x.back > x.amount)","2 * (x.back >= x.amount)"),
 ('an answer for another purchase ends the exchange as silence',"                self.deal(h, marks=x.marks | 4)\n","                self.over(a, h, SILENCE, day, first)\n"),
 ('a refused order keeps the days to answer',"            if x.state == OPEN:\n                x = self.deal(h, by","            if x.state:\n                x = self.deal(h, by"),
 ('the credit is judged as after the test only once the due day itself is over',"32, 4) < first","32, 4) <= first"),
 ('the day of a verdict on a late order is that of the claim, a day less',"cause = self.p.start_day + c.day","cause = self.p.start_day + c.day - 1"),
 ('a denied claim credited in full has state 3',"state = 2 if x == c.disputed else 3","state = 3"),
 ('a claim is cut at what is left without open claims',"room = b.posted - b.back - b.claims","room = b.posted - b.back"),
 ('a third due test overwrites the second note',"k = 0 if not x.f0 else 1 if not x.f1 else 2","k = 0 if not x.f0 else 1"),
 ('a lapsing dispute is judged like a denied one',"if self.R >= 23 and state != 5 and c.reason != 4:","if self.R >= 23 and c.reason != 4:")]
EXA=[ # in chargebacks-examples.md: (what, regex, replacement function)
 ('an event moved by a day in RB4',r'(## RB4:.*?\n\| )(\d+)( Jan)',lambda m:m[1]+str(int(m[2])+1)+m[3]),
 ('a row of events taken out of RB1',r'(## RB1:.*?)\n\| [^\n]*chargeback 0: purchase[^\n]*',lambda m:m[1]),
 ('no approval in place of a dispute',r'(chargeback \d+: purchase \d+, [\d,]+, )dispute \d+',lambda m:m[1]+'no approval'),
 ('the title of an example names another ground',r'(## RB4: )([^\n]*)',lambda m:m[1]+'An answer the day after'),
 ('a date in a sentence of an example',None,None),
 ('silence for answer in a sentence of an example',None,None)]
PROSE=[ # file, old, new
 ('rules/chargebacks-design.md','60 days','61 days'),('rules/chargebacks-design.md','30 days','29 days'),('rules/chargebacks-design.md','2.8','2.9'),
 ('rules/chargebacks-design.md','comment 13(c)(2)-2','comment 13(c)(2)-1'),('rules/chargebacks-design.md','last_cycle_posted','last_cycle_opened'),
 ('rules/chargebacks-design.md','bit 6','bit 5'),('rules/chargebacks-design.md','the issuer bears','the cardholder bears'),
 ('world/world-design.md','chargeback_answer_days = 30','chargeback_answer_days = 31'),('decisions/chargebacks.md','at most 50','at most 51')]
SPEC=[ # requirement lines
 ('CHARGEBACK-069','less','plus'),('CHARGEBACK-085','2','3'),('CHARGEBACK-045','or if','and if'),('CHARGEBACK-046','never clear it','clear it at a cut'),
 ('CHARGEBACK-113','at most','at least'),('CHARGEBACK-032','32 to 35','40 to 43'),('CHARGEBACK-072','no ','a '),('CHARGEBACK-110','the lesser of','the greater of')]
CHECKS=[('examples',['chargebacks_check.py','examples']),('prose',['chargebacks_prose.py']),('lines',None),('sections',None),('values',['chargebacks_values.py'])]
def run(what):
    out=[]
    for k,a in CHECKS:
        if k in what:
            if a: rc,o=sh(*a); bad=rc!=0
            else:
                src=open(NOTES+('lines_check.py' if k=='lines' else 'sections_check.py')).read().replace('/home/julian/Projects/nanocrick-cb-text',ROOT)
                p=subprocess.run(['python3','-B','-c',src],env=E,capture_output=True,text=True); bad=(p.returncode,p.stdout+p.stderr)!=CLEAN[k]
            if bad: out.append(k)
    return out
CLEAN={}
for k in('lines','sections'):
    src=open(NOTES+k+'_check.py').read().replace('/home/julian/Projects/nanocrick-cb-text',ROOT); p=subprocess.run(['python3','-B','-c',src],env=E,capture_output=True,text=True); CLEAN[k]=(p.returncode,p.stdout+p.stderr)
if __name__=='__main__':
    kind=sys.argv[1]; n=miss=0
    def one(name,f,old,new,what):
        global n,miss
        try: s=edit(f,old,new)
        except AssertionError as e: print('   not applicable',e); return
        try: got=run(what)
        finally: open(f,'w',encoding='utf-8').write(s)
        n+=1; miss+=not got; print(kind,'|',name,'|',', '.join(got) or 'NOTHING',flush=True)
    if kind=='models':
        for name,o,w in MODELS:
            if o!=w: one(name,T+'/chargebacks_b.py',o,w,['examples'])
    if kind=='examples':
        f=D+'rules/chargebacks-examples.md'
        for name,rx,fn in EXA:
            if rx:
                s=open(f).read(); m=re.search(rx,s,re.S if 'RB' in rx else 0)
                if not m: print('no match',name); continue
                one(name,f,m[0],fn(m),['examples','prose','values'])
    if kind=='prose':
        for f,o,w in PROSE: one(f'{f}: {o} -> {w}',D+f,o,w,['prose','lines','sections','values'])
    if kind=='lines':
        f=D+'rules/chargebacks-specs.md'
        for i,o,w in SPEC:
            l=re.search(r'^- \[ \] \*\*NC-GYM-CARD-RULES-%s\*\*.*$'%i,open(f).read(),re.M)[0]; h,t=l.split(' — ',1)
            if o not in t: print('   not in line',i,o,'::',t[:300]); continue
            one(f'{i}: {o} -> {w}',f,l,h+' — '+t.replace(o,w,1),['prose','lines','sections','values'])
    print(kind,n,'planted',miss,'noticed by nothing')
