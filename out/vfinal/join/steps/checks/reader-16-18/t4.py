from t3 import *
print('\n\n\nMIXED')
y=x+[buy('5 Mar 10:10',1,100_000),claim('5 May 10:10',1,1,60_000,65,3),pay('10 May 10:10',1,80_000),verdict('20 May 10:10',1,60_000)]
three('two credits',y,'11 May 10:10','25 May 10:10',1000,['25 May 12:00'],DAYS=180,N=4,D=3)
