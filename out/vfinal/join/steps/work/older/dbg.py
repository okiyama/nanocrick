import sys
sys.path.insert(0,'.')
import joined_rate as j, joined_a, joined_b
seed,d0,d1=int(sys.argv[1]),float(sys.argv[2]),float(sys.argv[3])
par,recs=j.drawn(seed); a=joined_a.Model(**par); b=joined_b.Model(**par)
for x in recs:
    t=(int.from_bytes(x[8:16],'little')-a.START_NS)/joined_a.DAY_NS+1
    if d0<=t<=d1 and x[22]==1: print('%.2f'%t,'kind',x[20],int.from_bytes(x[24:32],'little'),'slot',a.kind(int.from_bytes(x[16:20],'little')),int.from_bytes(x[16:20],'little'),'app',int.from_bytes(x[68:72],'little'))
    a.push(x);b.push(x)
    if d0<=t<=d1 and x[22]==0xFC:
        l,o=a.ledger(0),a.offer(0)
        v=l.cycles_closed
        print('%.2f'%t,'A posted',l.posted_balance,'offer',o.offer_balance,'pay',l.cycle_payments,'st',o.state,'v',v,'| B offer',b.g(b.O0,40,8), '| S,O,m',(a.parts_left(0,v-1,[]) if v else ''))
        for q in a.refunds(0):
            if q.state: print('      refund',q.approval_slot,q.refund_amount,'new',q.new_part,'state',q.state,'cyc',q.credited_cycle,q.taken_back_cycle,'marks',q.marks,'flag',a.at(q.approval_slot).flags if q.approval_slot else '-')
