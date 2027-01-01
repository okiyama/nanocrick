exec(open('../../../../../w16/try.py').read().split("LO=[")[0])
LO=[('LEDGER',0,('posted_balance',)),('OFFER',0,('offer_balance',))]
two=A+buy('10 Jan 10:10',0,'9,000','10 Jan 10:20')+buy('12 Jan 10:10',1,'60,000','12 Jan 10:20')+[('10 Feb 10:10','`PAYMENT` account 0, payment 0, 2,500','dropped')]
R1=[('12 Feb 10:10','`REFUND` account 0, refund 0 of request 1, 60,000','dropped')]
T1=[('13 Feb 10:10','`REFUND_TAKE_BACK` account 0, refund 0, 60,000, reason 1','dropped')]
S2=[('OFFER_STATEMENT',2,('offer_paid','offer_balance','offer_interest_sum')),('STATEMENT',2,('interest_sum','new_balance','flags'))]
print('RO1'); show(P,two+R1,('12 Feb 10:00','12 Feb 11:00','2 Mar 00:00'),LO+S2)
print('RO2'); show(P,two+R1+T1,('13 Feb 11:00','2 Mar 00:00'),LO+S2)
print('RO3 unnamed'); show(P,two+[('12 Feb 10:10','`REFUND` account 0, refund 0 of no request, 4,000','dropped')],('12 Feb 11:00',),LO)
print('RO4 new'); show(P,A+buy('12 Jan 10:10',0,'60,000','12 Jan 10:20')+[('15 Jan 10:10','`REFUND` account 0, refund 0 of request 0, 20,000','dropped')],('15 Jan 11:00','2 Feb 00:00'),LO+[('REFUND',0,('new_part',)),('OFFER',0,('offer_purchases',)),('OFFER_STATEMENT',1,('offer_balance','offer_purchases','offer_paid'))])
print('RO5 later cycle'); show(P,two+[('1 Mar 10:10','`REFUND` account 0, refund 0 of request 1, 60,000','dropped'),('2 Mar 10:10','`REFUND_TAKE_BACK` account 0, refund 0, 60,000, reason 1','dropped')],('1 Mar 11:00','2 Mar 00:00','2 Mar 11:00'),LO+S2+[('OFFER',0,('offer_purchases',))])
D=A[:1]+[('1 Jan 10:10','`RATE_OFFER` account 0, deferred, least 10,000, window 1, further 6','dropped')]
print('RO6 deferred'); show({**P,'DAYS':215},D+buy('12 Jan 10:10',0,'60,000','12 Jan 10:20')+buy('13 Jan 10:10',1,'20,000','13 Jan 10:20')+[('11 Feb 10:10','`REFUND` account 0, refund 0 of request 0, 60,000','dropped'),('20 Feb 10:10','`PAYMENT` account 0, payment 0, 19,999','dropped')],('11 Feb 11:00','20 Feb 11:00','1 Aug 00:00','2 Aug 00:00'),LO+[('OFFER',0,('accrued_sum','state')),('OFFER_STATEMENT',7,('accrued_sum',)),('STATEMENT',7,('new_balance',))])
print('RO7 estimate'); show({**P,'F':0},A+[('10 Jan 10:10','request: account 0, request 0, 5,000, estimate','**emitted**'),('11 Jan 10:10','request: account 0, request 1, 8,000, extends request 0','**emitted**'),('12 Jan 10:20','`CLEARING` account 0, request 0, 13,000, part 0, `more` 0','dropped')],('12 Jan 11:00',),LO+[('APPROVAL',0,('request_amount','flags','posted'))])
net=lambda adv: A+[('10 Jan 10:10','request: account 0, request 0, 12,000, `answer_ms` never','**emitted**')]+([('10 Jan 10:20','`ADVICE` account 0, request 0, 12,000','dropped')] if adv else [])+[('3 Feb 10:20','`CLEARING` account 0, request 0, 12,000, part 0, `more` 0','dropped')]
print('RO8 silent'); [show({**P,'F':0},net(x),('3 Feb 11:00',),LO+[('APPROVAL',0,('response','flags','posted','legs'))]) for x in (1,0)]
late=A+[('10 Jan 10:10','request: account 0, request 0, 90,000, `answer_ms` never','dropped'),('10 Jan 10:20','`LATE_ANSWER` account 0, request 0, 90,000','dropped'),('3 Feb 10:20','`CLEARING` account 0, request 0, 90,000, part 0, `more` 0','dropped')]
print('RO9 late'); show({**P,'F':0,'R':17},late,('3 Feb 11:00',),LO+[('APPROVAL',0,('response','flags','posted','legs'))])
