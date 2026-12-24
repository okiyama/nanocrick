"""The stream `calendar` of proof-design 9.3, built from its description (the binary has no fixture of that name).
Checks the marks the text promises on the model alone, then holds the pipeline against the model at every epoch."""
import datetime, struct, sys, subprocess, os
import fuzz as f, oracle as o
os.chdir(f.H); D, HOUR = o.DAY_NS, f.HOUR
d = 'base/calendar'
if not os.path.exists(d+'/ingress.manifest'):
    q = f.sh(f.B,'generate','--rules-version','2','--accounts','112','--start-date','2027-12-01','--end-date','2028-03-31','--approvals-per-account','4','--issuers','4',
             '--activity-classes','1:0','--burst-permille','0','--settlement-period-s','43200','--dir',d); assert q.returncode == 0, q.stderr
text = open(d+'/ingress.manifest').read(); p = o.read_params(text.encode())
E = lambda y,m,dd: datetime.date(y,m,dd).toordinal()-o.EPOCH
def due_days(cd): return [E(y,m,cd+23) for y,m in ((2027,12),(2028,1),(2028,2),(2028,3))] if cd <= 5 else [E(2028,m,cd-5) for m in (1,2,3)]
ev = []
for cd in range(1,29):
    for k in range(4):
        a = 4*(cd-1)+k; t = p.OPEN_NS+12*HOUR+a; ev.append((t,f.rec(1,1,t,p.auth(a),1,0xA0,500_000,bytes([cd]))))
        pl = struct.pack('<IIIHH',p.auth(a),p.approval(a,0),9,5411,p.issuer_of(a)); t = p.START_NS+9*HOUR+a
        ev += [(t,f.rec(1,2,t,p.auth(a),2,0xA0,100_000,pl)),(t,f.rec(1,2,t,p.approval(a,0),3,0xA0,100_000,pl))]; t += 6*HOUR
        ev.append((t,f.rec(1,3,t,p.approval(a,0),4,0xA0,100_000,pl))); m = 0
        for due in due_days(cd):
            last = due*D+18*HOUR+a
            for t,x in ([(last,2500)],[(last-D,1000),(last,1500)],[(due*D+D+6*HOUR+a,2500)],[(last,2499)])[k]:
                ev.append((t,f.rec(1,4,t,p.ledger(a),5,0xA0,x,struct.pack('<IH',p.auth(a),m)))); m += 1
e = 0
for k in range(2*p.DAYS+1):
    t = p.START_NS+k*12*HOUR; ev.append(((t,0),f.rec(0xFC,k+1,t)))
    if k%2 == 0: e += 1; ev.append(((t,1),f.rec(0xFF,e,t)))
ev.sort(key=lambda z: z[0] if isinstance(z[0], tuple) else (z[0], 2))
data = b''.join(r for _,r in ev) + f.rec(0xFE,0,p.END_NS)
m = o.Model(p); marks = [0]*p.A; was = [0]*p.A; dead = 0
for i in range(len(data)//128):
    r = data[128*i:128*i+128]; dead += m.push(r)[1] is not None
    if r[22] == 0xFC:
        for a,l in enumerate(m.ledgers): marks[a] += l.past_due and not was[a]; was[a] = l.past_due
for a in range(p.A):
    cd, k = a//4+1, a%4; assert marks[a] == (0,0,len(due_days(cd)),len(due_days(cd)))[k], (a, marks[a])
    z = [m.statements[p.statement(a,c)] for c in range(4)]; assert all(s.minimum_due == 2500 for s in z), a
    assert [s.due_day for s in z][:len(due_days(cd))] == due_days(cd), a
assert dead == 0
print('the marks, minimums and due days of the text hold in the model:', sum(marks), 'marks')
sys.exit(0 if f.compare_dir('calendar', text, data, sys.stdout) else 1)
