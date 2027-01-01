from h import *
print('== item 3: two refunds'); 
base=[opened(),buy('1 Jan 10:10',0,200_000),claim('3 Jan 10:10',0,0,50_000,1,0),refund('5 Jan 10:10',0,0,100_000),refund('5 Jan 12:10',1,0,100_000)]
go(base+[('5 Jan 14:00',),back('6 Jan 10:10',0,100_000),('6 Jan 12:00',),verdict('7 Jan 10:10',0,50_000),('7 Jan 12:00',)],R=14,end='stop')
print('== won before'); go(base+[verdict('5 Jan 15:10',0,50_000),back('6 Jan 10:10',0,100_000),('6 Jan 12:00',)],R=14,end='stop')
print('== later one taken back'); go(base+[back('6 Jan 10:10',1,100_000),verdict('7 Jan 10:10',0,50_000),('7 Jan 12:00',)],R=14,end='stop')
print('== exception smallest')
x=[opened(),buy('1 Jan 10:10',0,100_000),claim('5 Feb 10:10',0,0,60_000,1,0),pay('10 Feb 10:10',0,80_000),verdict('20 Feb 10:10',0,60_000)]
go(x+[('20 Feb 12:00',),('25 Feb 12:00',),('1 Mar 12:00',),],R=15)
go(x+[pay('11 Feb 10:10',1,1_000),bounce('25 Feb 10:10',1,1_000,'11 Feb 10:10'),('20 Feb 12:00',),('25 Feb 12:00',),('1 Mar 12:00',)],R=15)
