"""Clauses of the invariants taken out one at a time: does acquirers_check.py planted (PROOF-1469's table) still pass?  weak.py AUTHORDIR"""
import sys,os
sys.dont_write_bytecode=True
D=os.path.abspath(sys.argv[1]); sys.path.insert(0,D); os.chdir(D)
import acquirers_check, acquirers_judge as J, acquirers_invariants as I
SRC=open(I.__file__,encoding='utf-8').read()
P=[('VQ1: no upper bound',(" and bank <= m.Q + 1, 'VQ1'",", 'VQ1'")),
('VQ1: a bank without money is not seen',("(bank != 0) == (q.posted != 0)","(bank != 0 or not q.posted)")),
('VQ1: money without a bank is not seen',("(bank != 0) == (q.posted != 0)","(q.posted != 0 or not bank)")),
('VQ2: unassigned without NO_APPROVAL',("need(q.flags & NO_APPROVAL, 'VQ2', h)","pass")),
('VQ2: a named bank without a record',("need(q.legs & 1 and bank ==","need(bank ==")),
('VQ3: refunds are not taken off',("owed[m.bank_of(r.merchant)] -= r.refund_amount","pass")),
('VQ3: the unassigned bank is not judged',("for q in range(1, m.Q + 2):","for q in range(1, m.Q + 1):")),
('VQ4: refunds are not added',("claims[i] += r.refund_amount","pass")),
('VQ5: position',("for f in 'position', 'day_net', 'last_net'","for f in 'day_net', 'last_net'")),
('VQ5: day_net',("for f in 'position', 'day_net', 'last_net'","for f in 'position', 'last_net'")),
('VQ6: last_day of a table without a closed day',("m.START_DAY + closed - 1 if closed else 0)","m.START_DAY + closed - 1 if closed else p.last_day)")),
('VQ6: day_net = position before a day is closed',("need(closed or p.day_net == p.position, 'VQ6', h)","pass")),
('VQ6: position = last_net + day_net after one closed day',("need(closed != 1 or p.position == p.last_net + p.day_net, 'VQ6', h)","pass")),
('VQ6: no net left open behind midnight',("need(not closed or m.slot(0).last_settle_ns % (86_400 * 10**9) or not p.day_net, 'VQ6', h)","pass")),
('VQ7: a named bank stays',("need(old[1][h] in (0, bank), 'VQ7', h)","pass")),
('VQ7: the mark stays',("need(not old[1][h][0] or old[1][h][1] == r.wrong_bank, 'VQ7', h)","pass")),
('VQ7: nets of one day',("need(p.position - pos == p.day_net - net and p.last_net == last, 'VQ7', h)","pass")),
('VQ7: nets over one closed day',("need(p.position - pos == p.last_net - net + p.day_net, 'VQ7', h)","pass")),
('VQ8: the bank of an approval',("need(bank == history.bank(h), 'VQ8', h)","pass")),
('VQ8: the mark of a refund',("need(r.wrong_bank == history.mark.get(h, 0), 'VQ8', h)","pass")),
('V13: byte 1 of a refund',("need(not r.b[1] and","need(")),
('V13: byte 3 of a refund',(" and not r.b[3], 'V13'",", 'V13'")),
('V13: bytes 28 to 63 of a bank',("need(not any(p.b[28:]), 'V13', h)","pass"))]
for what,(a,b) in P:
    assert SRC.count(a)==1,(a,SRC.count(a)); exec(compile(SRC.replace(a,b),'weak','exec'),I.__dict__)
    miss=[(r[0],r[-1]) for r in J.PLANTED if J.image(*r[:-1])!=([],[r[-1]])]
    print(what,'| planted images that notice:',miss or 'NONE',flush=True)
