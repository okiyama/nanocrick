from h import *
x=[opened(),buy('1 Jan 10:10',0,200_000),claim('3 Jan 10:10',0,0,50_000,1,0),verdict('4 Jan 10:10',0,50_000),refund('5 Jan 10:10',0,0,100_000),refund('5 Jan 12:10',1,0,100_000),('5 Jan 14:00',),back('6 Jan 10:10',0,100_000),('6 Jan 12:00',)]
print('claim won before both refunds, the earlier taken back'); go(x,R=14,end='stop')
print('the same without that refund'); go([r for i,r in enumerate(x) if i not in(4,7)],R=14,end='stop')
print('two over-refunds, second keeps no debit')
x=[opened(),buy('1 Jan 10:10',0,100_000),claim('3 Jan 10:10',0,0,100_000,1,0),verdict('4 Jan 10:10',0,100_000),refund('5 Jan 10:10',0,0,100_000),refund('5 Jan 12:10',1,0,100_000),back('6 Jan 10:10',0,100_000),('6 Jan 12:00',)]
go(x,R=14,end='stop'); go([r for i,r in enumerate(x) if i not in(4,6)],R=14,end='stop')
