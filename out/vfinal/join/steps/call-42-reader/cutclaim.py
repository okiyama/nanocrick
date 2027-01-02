"""H6: a claim made while a refund stood is cut to what was left, and stays cut when the refund goes; then the same claim again, and one with the other reason."""
from rh import *
head=[opened(9_000_000,15,0),buy('1 Jan 10:10',0,100000)]
tail=[claim('5 Jan 12:10',0,0,100000,1,0),('5 Jan 13:00',)]
end=[verdict('7 Jan 10:10',0,100000),('7 Jan 11:00',),claim('8 Jan 10:10',1,0,100000,1,0),('8 Jan 11:00',)]
P=dict(R=14,F=2,D=3,DAYS=31,end='stop')
print('with the refund, taken back'); go(head+[refund('5 Jan 10:10',0,0,60000)]+tail+[back('6 Jan 10:10',0,60000),('6 Jan 11:00',)]+end,**P)
print('without it'); go(head+tail+end,**P)
