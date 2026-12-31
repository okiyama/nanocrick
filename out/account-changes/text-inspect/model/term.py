# LIFE-117: which examples show a program that never starts the term of an approval at the confirm, or starts it late.
import subprocess,shutil,os
T='/tmp/claude-1000/s/932045526554/scratchpad/insp24.D0Rw'; X=T+'/c2/docs/intent/gym/card-year/rules/account-changes-examples.md'
a="            q.settled_s = now\n            if q.response == 1: q.state = 1;"
for name,b in (('never',"            if q.response == 1: q.state = 1;"),('an hour late',a.replace('= now\n','= now + 3600\n')),('a day late',a.replace('= now\n','= now + 86400\n')),('second of the request',a.replace('= now\n','= q.request_s\n'))):
    shutil.rmtree(T+'/m2',ignore_errors=True); shutil.copytree(T+'/model',T+'/m2'); f=T+'/m2/cardrules/model.py'; s=open(f).read(); assert s.count(a)==1; open(f,'w').write(s.replace(a,b))
    o=subprocess.run(['python3','-B','stated_v24.py',X,'-q'],cwd=T+'/m2',capture_output=True,text=True).stdout
    print(name,'|',[l.split()[0] for l in o.splitlines() if '[' in l and l[0] in 'NOLRX'])
shutil.rmtree(T+'/m2')
