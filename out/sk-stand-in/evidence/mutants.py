"""Plausible wrong readings of stand-in, one text change each in model.py. A reading counts as caught when a worked example fails."""
import re,subprocess,tempfile,os,shutil
M=[("timer < instead of <=","ans>m.T","ans>=m.T"),
("limits tested with >= (amount)","x>m.MX","x>=m.MX"),("limits tested with >= (sum)","su+x>m.DS","su+x>=m.DS"),("sixth approval allowed","cn+1>m.DC","cn>m.DC"),
("count not limited","or cn+1>m.DC",""),("sum not limited","or su+x>m.DS",""),("amount not limited","x>m.MX or",""),
("repeat counts twice (no network_next test)","n<m.g(s,'network_next') or",""),
("network_next only when late","if m.R>=4: m.p(s,'network_next'","if code in(5,6): m.p(s,'network_next'"),
("declined request uses the limit","code=6\n","code=6; m.p(s,'standin_count',cn+1)\n"),
("counters never reset","if m.R>=4 and len(days):","if 0:"),("counters reset at every step","if m.R>=4 and len(days):","if m.R>=4:"),
("reset for open accounts only","if m.R>=4 and len(days):","if m.R>=4 and len(days) and m.g(m.au(a),'status'):"),
("hold without an advice","r==5 and l&4)","r==5)"),("unadvised approval becomes DECLINED","elif not(m.R>=4 and r==5):","else:"),
("stand-in approval added to holds_window","if code==1: m.add","if code in(1,5): m.add"),
("no egress for a stand-in approval","if code in(1,5):\n","if code==1:\n"),
("stand-in asks whether the account is open","if n<m.g(s,'network_next')","if not m.g(s,'status') or n<m.g(s,'network_next')"),
("stand-in asks for credit","if n<m.g(s,'network_next')","if x>m.g(s,'open_to_buy') or n<m.g(s,'network_next')"),
("late wins over a wrong route","if iss!=1+a%m.I: code=4","if iss!=1+a%m.I and ans<=m.T: code=4"),
("network leaves unlogged requests uncounted","else: code=5; m.p(s,'standin_sum',su+x); m.p(s,'standin_count',cn+1)","else:\n                code=5\n                if n-m.g(s,'window_base')<16: m.p(s,'standin_sum',su+x); m.p(s,'standin_count',cn+1)"),
("recon counts entries of 5","15==1 and B+i","15 in(1,5) and B+i"),
("advice on a cleared approval clears the flag","def c6(m,b,ts,s,x):","def c6(m,b,ts,s,x):\n        m.p(s,'flags',0);"),
("advice ignored before its request","def c6(m,b,ts,s,x):","def c6(m,b,ts,s,x):\n        if not m.g(s,'legs')&1: return('dropped',)\n       "),
("advice confirms any approval code","elif not(m.R>=4 and r==5):","elif r==6 and l&4: m.p(s,'state',1); h=m.g(s,'request_amount'); m.p(s,'hold',h); m.add(le,'confirmed_holds',h)\n                    elif not(m.R>=4 and r==5):"),
("post before confirm sees no advice in the clearing's window","r==5 and l&4)","r==5 and l&4 and not l&2)"),
("answer_ms allowed at version 3","84 if cat in(2,3) and m.R>=4","84 if cat in(2,3)"),
("answer_ms allowed on clearings","84 if cat in(2,3) and m.R>=4","84 if m.R>=4"),
("first step resets","if m.R>=4 and len(days):","if m.R>=4 and (len(days) or not last):"),
]
src=open('model.py').read(); miss=0
for name,a,b in M:
    assert src.count(a)==1,(name,src.count(a)); d=tempfile.mkdtemp(dir='/home/claude/nc/scratch/sk-stand-in')
    open(d+'/model.py','w').write(src.replace(a,b)); shutil.copy('examples.py',d); shutil.copy('examples_head.md',d)
    r=subprocess.run(['python3','examples.py','out.md'],cwd=d,capture_output=True,text=True); w=re.search(r"\('(S\d\d)'",r.stderr)
    last=r.stderr.strip().split('\n')[-1][:70]; print(('caught by '+w[1] if w else 'caught by an invariant check' if 'AssertionError' in last else 'NOT CAUGHT' if r.returncode==0 else 'BROKEN MUTANT '+last).ljust(30),name); miss+=r.returncode==0; shutil.rmtree(d)
print(len(M),'readings,',miss,'not caught')
